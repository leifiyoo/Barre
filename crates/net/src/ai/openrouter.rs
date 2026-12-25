//! Signing in to OpenRouter in the browser. The user gets a key for Barre there
//! without having to copy it. https://openrouter.ai/docs/guides/overview/auth/oauth

use oauth2::{CsrfToken, PkceCodeChallenge};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde_json::json;
use url::Url;

use super::{Ai, AiConnection, AiError, AiProvider, plain, read};
use crate::oauth::{Listener, OAuthError, PATIENCE};

const HOST: &str = "https://openrouter.ai";

impl Ai {
    /// `open` gets the address for the browser. Dropping the future ends the wait.
    pub async fn connect_openrouter(
        &self,
        open: impl FnOnce(String) + Send,
    ) -> Result<AiConnection, AiError> {
        let listener = Listener::open().await?;
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let state = CsrfToken::new_random();
        let back = format!("http://localhost:{}/callback", listener.port());
        let page = Url::parse_with_params(
            &format!("{HOST}/auth"),
            [
                ("callback_url", back.as_str()),
                ("code_challenge", challenge.as_str()),
                ("code_challenge_method", "S256"),
                ("state", state.secret()),
                ("key_label", "Barre"),
            ],
        );
        open(page.map_err(|_| OAuthError::Refused)?.into());
        let back = listener.back("/callback", state.secret(), PATIENCE).await?;
        let ai = self.clone();
        let exchange = move || {
            let body = json!({
                "code": back.code.expose_secret(),
                "code_verifier": verifier.secret(),
                "code_challenge_method": "S256",
            });
            let request = ai.web.post(ai.at(HOST, "/api/v1/auth/keys"));
            let request = request.content_type("application/json");
            let body = read(request.send(body.to_string())).map_err(|error| match error {
                AiError::Unreachable | AiError::Busy | AiError::TooMany | AiError::Plan(_) => error,
                _ => OAuthError::Refused.into(),
            })?;
            let key = key(&body)?;
            ai.keep(AiProvider::OpenRouter, Some(key))
        };
        let done = tokio::task::spawn_blocking(exchange).await;
        done.unwrap_or(Err(AiError::Unreachable))
    }
}

fn key(body: &[u8]) -> Result<SecretString, AiError> {
    #[derive(Deserialize)]
    struct Answer {
        key: SecretString,
    }
    let answer: Answer = serde_json::from_slice(body).map_err(|_| AiError::Unclear)?;
    plain(&answer.key)?;
    Ok(answer.key)
}
