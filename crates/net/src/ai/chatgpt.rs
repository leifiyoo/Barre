//! Signing in with ChatGPT, so that the plan of the user pays. OpenAI offers this
//! to open source apps on the computer of the user:
//! https://developers.openai.com/siwc/token-sharing-open-source

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use oauth2::{CsrfToken, PkceCodeChallenge};
use rustls::crypto::aws_lc_rs;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use ureq::RequestBuilder;
use ureq::typestate::WithBody;
use url::Url;

use super::responses::HOST;
use super::{Ai, AiAccess, AiConnection, AiError, AiModel, AiProvider, Renewal, bearer, read};
use crate::oauth::{Listener, OAuthError, PATIENCE};

const SERVICE: &str = "https://auth.openai.com";
const TOKEN: &str = "/api/accounts/oauth/token";
const REVOKE: &str = "/api/accounts/oauth/revoke";
/// What the token opens.
const RESOURCE: &str = "https://api.openai.com/v1";
/// Without it the plan does not pay.
const USE: &str = "chatgpt.tokens.use.direct";
const SCOPES: &str =
    "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
/// The name of an app that has none yet.
const NEWCOMER: &str = "dynamic_agent_client";
const PATIENT: Duration = Duration::from_secs(20);
const USUAL_LIFE: u64 = 60 * 60;
/// A token that ends during a question is of no use.
const SOON: Duration = Duration::from_secs(120);

/// How ChatGPT knows Barre on this computer. It says nothing about the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatGptApp {
    pub host_id: String,
    /// `None` before the first sign-in.
    pub client_id: Option<String>,
}

impl ChatGptApp {
    /// `None` if the system has no random numbers.
    pub fn new() -> Option<Self> {
        let mut bytes = [0; 16];
        let random = aws_lc_rs::default_provider().secure_random;
        random.fill(&mut bytes).ok()?;
        // Version 4 of a UUID.
        let number = u128::from_be_bytes(bytes);
        let number = number & !(0xf << 76) | (0x4 << 76);
        let number = number & !(0x3 << 62) | (0x2 << 62);
        let part = |shift: u32, digits: u32| (number >> shift) & ((1 << (digits * 4)) - 1);
        Some(Self {
            host_id: format!(
                "urn:uuid:{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
                part(96, 8),
                part(80, 4),
                part(64, 4),
                part(48, 4),
                part(0, 12)
            ),
            client_id: None,
        })
    }
}

impl Renewal {
    pub fn is_due(&self) -> bool {
        self.expires_at <= now().saturating_add(SOON.as_secs())
    }
}

impl Ai {
    /// `open` gets the address for the browser. `named` gets the app with the name
    /// that it was given, which has to be kept even if the rest fails. Dropping
    /// the future ends the wait.
    pub async fn connect_chatgpt(
        &self,
        app: ChatGptApp,
        open: impl FnOnce(String) + Send,
        named: impl FnOnce(ChatGptApp) + Send,
    ) -> Result<AiConnection, AiError> {
        let listener = Listener::open().await?;
        let back_to = format!("http://127.0.0.1:{}/auth/callback", listener.port());
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let (state, nonce) = (CsrfToken::new_random(), CsrfToken::new_random());
        let mut asks = vec![
            ("client_id", app.client_id.as_deref().unwrap_or(NEWCOMER)),
            ("ext_agent_host_id", &app.host_id),
            ("response_type", "code"),
            ("redirect_uri", &back_to),
            ("scope", SCOPES),
            ("resource", RESOURCE),
            ("state", state.secret()),
            ("nonce", nonce.secret()),
            ("code_challenge_method", "S256"),
            ("code_challenge", challenge.as_str()),
        ];
        if app.client_id.is_none() {
            asks.push(("agent_name_hint", "Barre"));
        }
        let page = Url::parse_with_params(&format!("{SERVICE}/api/accounts/authorize"), asks);
        open(page.map_err(|_| OAuthError::Refused)?.into());
        let back = listener
            .back("/auth/callback", state.secret(), PATIENCE)
            .await?;
        let client_id = match (app.client_id.clone(), back.client_id) {
            (None, Some(given)) if is_name(&given) => {
                named(ChatGptApp {
                    client_id: Some(given.clone()),
                    ..app
                });
                given
            }
            (Some(known), None) => known,
            (Some(known), Some(given)) if known == given => known,
            _ => return Err(OAuthError::Refused.into()),
        };
        let ai = self.clone();
        let finish = move || {
            let answer = ai.token(&[
                ("grant_type", "authorization_code"),
                ("client_id", &client_id),
                ("code", back.code.expose_secret()),
                ("code_verifier", verifier.secret()),
                ("redirect_uri", &back_to),
                ("resource", RESOURCE),
            ]);
            // The code is seconds old, so this is not about an old sign-in.
            let answer = answer.map_err(|error| match error {
                AiError::SignIn => OAuthError::Refused.into(),
                error => error,
            })?;
            let granted = answer.scope.as_deref().unwrap_or_default();
            if !granted.split(' ').any(|scope| scope == USE) {
                return Err(AiError::NotEligible);
            }
            let claims = answer.id_token.as_deref().and_then(claims);
            let claims = claims.filter(|claims| claims.fits(&client_id, nonce.secret()));
            let account = claims.ok_or(OAuthError::Refused)?.email;
            let access = answer.access(client_id, account, None)?;
            let models = ai.plan_models(&access)?;
            AiConnection::new(access, models).ok_or(AiError::NotAllowed)
        };
        let done = tokio::task::spawn_blocking(finish).await;
        done.unwrap_or(Err(AiError::Unreachable))
    }

    /// The next access token. The old renewal is used up afterwards, so the answer
    /// has to be kept.
    pub fn renew(&self, access: &AiAccess) -> Result<AiAccess, AiError> {
        let Some(renewal) = &access.renewal else {
            return Ok(access.clone());
        };
        let answer = self.token(&[
            ("grant_type", "refresh_token"),
            ("client_id", &renewal.client_id),
            ("refresh_token", renewal.token.expose_secret()),
            ("resource", RESOURCE),
        ])?;
        let (id, account) = (renewal.client_id.clone(), access.account.clone());
        answer.access(id, account, Some(&renewal.token))
    }

    /// Tells ChatGPT that Barre no longer uses the sign-in.
    pub fn revoke(&self, access: &AiAccess) -> Result<(), AiError> {
        let Some(renewal) = &access.renewal else {
            return Ok(());
        };
        let form = [
            ("token", renewal.token.expose_secret()),
            ("token_type_hint", "refresh_token"),
            ("client_id", &renewal.client_id),
        ];
        read(self.service(REVOKE).send_form(form)).map(|_| ())
    }

    /// It does not have to think, so it gets less time than an AI.
    fn service(&self, path: &str) -> RequestBuilder<WithBody> {
        let request = self.web.post(self.at(SERVICE, path)).config();
        request.timeout_global(Some(PATIENT)).build()
    }

    fn token(&self, form: &[(&str, &str)]) -> Result<Tokens, AiError> {
        let body = read(self.service(TOKEN).send_form(form.iter().copied()));
        let body = body.map_err(|error| match error {
            AiError::Unreachable | AiError::Busy | AiError::NotEligible => error,
            AiError::TooMany | AiError::Plan(_) => error,
            _ => AiError::SignIn,
        })?;
        serde_json::from_slice(&body).map_err(|_| AiError::Unclear)
    }

    /// What the plan of the user offers.
    fn plan_models(&self, access: &AiAccess) -> Result<Vec<AiModel>, AiError> {
        #[derive(Deserialize)]
        struct List {
            models: Vec<One>,
        }
        #[derive(Deserialize)]
        struct One {
            slug: String,
            display_name: Option<String>,
            visibility: Option<String>,
        }
        let token = access.secret.as_ref().ok_or(AiError::SignIn)?;
        let request = self.web.get(self.at(HOST, "/v1/models"));
        let body = read(request.header("authorization", bearer(token)?).call())?;
        let list: List = serde_json::from_slice(&body).map_err(|_| AiError::Unclear)?;
        let shown = list.models.into_iter();
        let shown = shown.filter(|one| one.visibility.as_deref() == Some("list"));
        let model = |one: One| AiModel {
            name: one.display_name.unwrap_or_else(|| one.slug.clone()),
            id: one.slug,
        };
        Ok(shown.map(model).collect())
    }
}

#[derive(Deserialize)]
struct Tokens {
    access_token: SecretString,
    refresh_token: Option<SecretString>,
    expires_in: Option<u64>,
    scope: Option<String>,
    id_token: Option<String>,
}

impl Tokens {
    fn access(
        self,
        client_id: String,
        account: Option<String>,
        old: Option<&SecretString>,
    ) -> Result<AiAccess, AiError> {
        let token = self.refresh_token.or_else(|| old.cloned());
        Ok(AiAccess {
            provider: AiProvider::ChatGpt,
            secret: Some(self.access_token),
            renewal: Some(Renewal {
                client_id,
                token: token.ok_or(OAuthError::Refused)?,
                expires_at: now().saturating_add(self.expires_in.unwrap_or(USUAL_LIFE)),
            }),
            account,
        })
    }
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    aud: Audience,
    exp: u64,
    nonce: Option<String>,
    email: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Audience {
    One(String),
    Many(Vec<String>),
}

impl Claims {
    fn fits(&self, client_id: &str, nonce: &str) -> bool {
        let meant = match &self.aud {
            Audience::One(id) => id == client_id,
            Audience::Many(ids) => ids.iter().any(|id| id == client_id),
        };
        let same = self.nonce.as_deref() == Some(nonce);
        self.iss.trim_end_matches('/') == SERVICE && meant && same && self.exp > now()
    }
}

/// The signature is not checked. OpenID Connect allows that for a token that came
/// straight from the service over TLS, and nothing but a name is read from it.
fn claims(id_token: &str) -> Option<Claims> {
    let claims = id_token.split('.').nth(1)?.trim_end_matches('=');
    let claims = BASE64_URL_SAFE_NO_PAD.decode(claims).ok()?;
    let mut claims: Claims = serde_json::from_slice(&claims).ok()?;
    let fine = |email: &String| email.len() <= 320 && !email.chars().any(char::is_control);
    claims.email = claims.email.filter(fine);
    Some(claims)
}

fn is_name(id: &str) -> bool {
    !id.is_empty() && id.len() <= 256 && id.bytes().all(|letter| letter.is_ascii_graphic())
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}
