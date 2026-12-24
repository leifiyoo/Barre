use std::fmt;
use std::time::{Duration, SystemTime};

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use oauth2::basic::{
    BasicErrorResponse, BasicErrorResponseType, BasicRevocationErrorResponse,
    BasicTokenIntrospectionResponse, BasicTokenType,
};
use oauth2::{
    AuthType, AuthUrl, ClientId, ClientSecret, EndpointNotSet, EndpointSet, ExtraTokenFields,
    HttpRequest, HttpResponse, RefreshToken, RequestTokenError, StandardRevocableToken,
    StandardTokenResponse, TokenResponse, TokenUrl,
};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use ureq::Agent;

use super::{OAuthError, OAuthProvider};

/// If the service does not say how long a token lasts.
const USUAL_LIFE: Duration = Duration::from_secs(60 * 60);
/// Many times the size of a real answer.
const LARGEST: u64 = 256 * 1024;

/// What a sign-in gives. No `Debug`: it holds secrets.
#[derive(Clone)]
pub struct Tokens {
    /// Opens the mailbox for about an hour.
    pub access: SecretString,
    /// Gets the next access token. When refreshing, `None` means that the old
    /// one stays valid.
    pub refresh: Option<SecretString>,
    pub expires_at: SystemTime,
    /// Who signed in, as the service says. Only a hint: the mail server
    /// decides.
    pub email: Option<String>,
}

pub(super) struct Answer {
    pub tokens: Tokens,
    pub scopes: Option<Vec<String>>,
}

/// A new access token. `Expired` means that the user has to sign in again.
pub async fn refresh(
    provider: &OAuthProvider,
    refresh: &SecretString,
) -> Result<Tokens, OAuthError> {
    let client = client(provider)?;
    let token = RefreshToken::new(refresh.expose_secret().to_owned());
    let agent = provider.agent.clone();
    let answer = ask(move || client.exchange_refresh_token(&token).request(&web(&agent)));
    Ok(answer.await?.tokens)
}

/// Tells the service that the token is no longer used. Does nothing if it has
/// no way to hear it.
pub async fn revoke(provider: &OAuthProvider, refresh: &SecretString) -> Result<(), OAuthError> {
    let Some(url) = provider.revoke_url.clone() else {
        return Ok(());
    };
    let (agent, token) = (provider.agent.clone(), refresh.clone());
    let call = move || {
        // In the body. An address may end up in a log on the way.
        agent
            .post(&url)
            .send_form([("token", token.expose_secret())])
            .map(|answer| answer.status().as_u16())
    };
    match blocking(call).await? {
        Ok(status) if status < 300 => Ok(()),
        // Google says so about a token that is gone already.
        Ok(400) => Ok(()),
        Ok(_) => Err(OAuthError::Refused),
        Err(_) => Err(OAuthError::Unreachable),
    }
}

/// The part of the answer that `oauth2` does not know.
#[derive(Serialize, Deserialize)]
pub(super) struct IdToken {
    id_token: Option<String>,
}

impl fmt::Debug for IdToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IdToken")
    }
}

impl ExtraTokenFields for IdToken {}

type Response = StandardTokenResponse<IdToken, BasicTokenType>;
pub(super) type Client = oauth2::Client<
    BasicErrorResponse,
    Response,
    BasicTokenIntrospectionResponse,
    StandardRevocableToken,
    BasicRevocationErrorResponse,
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointSet,
>;

pub(super) fn client(provider: &OAuthProvider) -> Result<Client, OAuthError> {
    let page = AuthUrl::new(provider.authorize_url.clone()).map_err(|_| OAuthError::Refused)?;
    let token = TokenUrl::new(provider.token_url.clone()).map_err(|_| OAuthError::Refused)?;
    let client = oauth2::Client::new(ClientId::new(provider.client_id.clone()))
        .set_auth_type(AuthType::RequestBody)
        .set_auth_uri(page)
        .set_token_uri(token);
    Ok(match &provider.client_secret {
        Some(secret) => {
            client.set_client_secret(ClientSecret::new(secret.expose_secret().to_owned()))
        }
        None => client,
    })
}

/// Errors of the connection carry nothing, so that nothing can leak from them.
#[derive(Debug, thiserror::Error)]
#[error("no connection")]
pub(super) struct NoConnection;

pub(super) fn web(agent: &Agent) -> impl Fn(HttpRequest) -> Result<HttpResponse, NoConnection> {
    let agent = agent.clone();
    move |request| {
        let answer = agent.run(request).map_err(|_| NoConnection)?;
        let (head, mut body) = answer.into_parts();
        // It has a problem of its own, whatever name it gives it.
        if head.status.is_server_error() || head.status.as_u16() == 429 {
            return Err(NoConnection);
        }
        let body = body.with_config().limit(LARGEST).read_to_vec();
        Ok(HttpResponse::from_parts(
            head,
            body.map_err(|_| NoConnection)?,
        ))
    }
}

type Failure = RequestTokenError<NoConnection, BasicErrorResponse>;

pub(super) async fn ask(
    call: impl FnOnce() -> Result<Response, Failure> + Send + 'static,
) -> Result<Answer, OAuthError> {
    let response = blocking(call).await?.map_err(|error| reason(&error))?;
    let life = response.expires_in().unwrap_or(USUAL_LIFE);
    let now = SystemTime::now();
    let secret = |text: &str| SecretString::from(text.to_owned());
    Ok(Answer {
        tokens: Tokens {
            access: secret(response.access_token().secret()),
            refresh: response.refresh_token().map(|token| secret(token.secret())),
            expires_at: now.checked_add(life).unwrap_or(now),
            email: response.extra_fields().id_token.as_deref().and_then(email),
        },
        scopes: response
            .scopes()
            .map(|all| all.iter().map(|scope| scope.to_string()).collect()),
    })
}

async fn blocking<T: Send + 'static>(
    call: impl FnOnce() -> T + Send + 'static,
) -> Result<T, OAuthError> {
    let done = tokio::task::spawn_blocking(call).await;
    done.map_err(|_| OAuthError::Unreachable)
}

/// Never the text of the server: it may repeat what it got.
fn reason(error: &Failure) -> OAuthError {
    match error {
        RequestTokenError::ServerResponse(answer) => match answer.error() {
            BasicErrorResponseType::InvalidGrant => OAuthError::Expired,
            BasicErrorResponseType::Extension(name)
                if ["interaction_required", "consent_required", "login_required"]
                    .contains(&name.as_str()) =>
            {
                OAuthError::Expired
            }
            BasicErrorResponseType::Extension(name)
                if ["temporarily_unavailable", "server_error"].contains(&name.as_str()) =>
            {
                OAuthError::Unreachable
            }
            _ => OAuthError::Refused,
        },
        // A hotel's sign-in page or a broken service. Later it may work.
        RequestTokenError::Request(_)
        | RequestTokenError::Parse(..)
        | RequestTokenError::Other(_) => OAuthError::Unreachable,
    }
}

/// The signature is not checked. The token came straight from the service over
/// TLS, and the address only helps to say what went wrong.
fn email(id_token: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Claims {
        email: Option<String>,
        preferred_username: Option<String>,
    }
    let claims = id_token.split('.').nth(1)?;
    let claims = BASE64_URL_SAFE_NO_PAD
        .decode(claims.trim_end_matches('='))
        .ok()?;
    let claims: Claims = serde_json::from_slice(&claims).ok()?;
    let email = claims.email.or(claims.preferred_username)?;
    let fine = email.contains('@') && email.len() <= 320 && !email.chars().any(char::is_control);
    fine.then_some(email)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_sound_address_is_taken_from_the_id_token() {
        let token = |claims: &str| format!("a.{}.c", BASE64_URL_SAFE_NO_PAD.encode(claims));
        let read = |claims: &str| email(&token(claims));
        assert_eq!(
            read(r#"{"email":"me@example.com","aud":"x"}"#).as_deref(),
            Some("me@example.com")
        );
        assert_eq!(
            read(r#"{"preferred_username":"me@work.example"}"#).as_deref(),
            Some("me@work.example")
        );
        for bad in [
            r#"{"email":"me"}"#,
            r#"{"email":"a@b\r\nX: y"}"#,
            "{}",
            "[",
            "",
        ] {
            assert_eq!(read(bad), None, "{bad}");
        }
        for bad in ["", "a", "a.b", "a.%%%.c", "...."] {
            assert_eq!(email(bad), None, "{bad}");
        }
        assert_eq!(
            read(&format!(r#"{{"email":"a@{}"}}"#, "b".repeat(400))),
            None
        );
    }
}
