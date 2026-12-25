use secrecy::SecretString;
use ureq::Agent;
use ureq::tls::RootCerts;

use crate::http::agent_for_sign_in;

/// Who offers a sign-in in the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Service {
    Google,
    Microsoft,
}

impl Service {
    pub const ALL: [Self; 2] = [Self::Google, Self::Microsoft];

    pub fn name(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Microsoft => "Microsoft",
        }
    }
}

/// Where a service signs people in, and as which app Barre comes. No `Debug`:
/// it holds the client secret.
#[derive(Clone)]
pub struct OAuthProvider {
    pub(super) client_id: String,
    pub(super) client_secret: Option<SecretString>,
    pub(super) authorize_url: String,
    pub(super) token_url: String,
    /// `None` if the service has no way to take a token back.
    pub(super) revoke_url: Option<String>,
    /// What the browser is sent back to. The port follows.
    pub(super) back_to: &'static str,
    /// Without these there is no mail.
    pub(super) mail_scopes: &'static [&'static str],
    pub(super) other_scopes: &'static [&'static str],
    pub(super) agent: Agent,
}

impl OAuthProvider {
    /// `None` if this build has no client for the service. See
    /// `docs/providers/`.
    pub fn of(service: Service) -> Option<Self> {
        Self::with_own(service, "")
    }

    /// `own` is the client that the user registered at Microsoft, or empty. It
    /// goes before the one of the build.
    pub fn with_own(service: Service, own: &str) -> Option<Self> {
        let set = |value: Option<&'static str>| value.filter(|value| !value.is_empty());
        match service {
            Service::Google => Some(Self::google(
                set(option_env!("BARRE_GOOGLE_CLIENT_ID"))?,
                set(option_env!("BARRE_GOOGLE_CLIENT_SECRET")),
            )),
            Service::Microsoft => {
                let built = set(option_env!("BARRE_MICROSOFT_CLIENT_ID"));
                Some(Self::microsoft(
                    Some(own).filter(|own| !own.is_empty()).or(built)?,
                ))
            }
        }
    }

    pub(super) fn google(id: &str, secret: Option<&str>) -> Self {
        Self {
            client_id: id.into(),
            client_secret: secret.map(SecretString::from),
            authorize_url: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token_url: "https://oauth2.googleapis.com/token".into(),
            revoke_url: Some("https://oauth2.googleapis.com/revoke".into()),
            back_to: "http://127.0.0.1",
            mail_scopes: &["https://mail.google.com/"],
            other_scopes: &["openid", "email"],
            agent: agent_for_sign_in(RootCerts::PlatformVerifier),
        }
    }

    /// Without a secret: Microsoft refuses one from a desktop app.
    pub(super) fn microsoft(id: &str) -> Self {
        let page = |name| format!("https://login.microsoftonline.com/common/oauth2/v2.0/{name}");
        Self {
            client_id: id.into(),
            client_secret: None,
            authorize_url: page("authorize"),
            token_url: page("token"),
            revoke_url: None,
            // It ignores the port for this name only.
            back_to: "http://localhost",
            mail_scopes: &[
                "https://outlook.office.com/IMAP.AccessAsUser.All",
                "https://outlook.office.com/SMTP.Send",
            ],
            other_scopes: &["offline_access", "openid", "email"],
            agent: agent_for_sign_in(RootCerts::PlatformVerifier),
        }
    }

    /// True if the user left mail access ticked. Without a list, everything
    /// that was asked for is granted.
    pub(super) fn grants_mail(&self, granted: Option<&[String]>) -> bool {
        let Some(granted) = granted else {
            return true;
        };
        // Microsoft may leave out the address in front.
        let same = |wanted: &str, one: &str| {
            one.eq_ignore_ascii_case(wanted)
                || (!one.is_empty()
                    && wanted
                        .rsplit_once('/')
                        .is_some_and(|(_, short)| one.eq_ignore_ascii_case(short)))
        };
        self.mail_scopes
            .iter()
            .all(|wanted| granted.iter().any(|one| same(wanted, one)))
    }
}
