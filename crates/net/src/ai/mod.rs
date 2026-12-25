//! Asks an AI that the user connected. It gets text and gives text: no tools, no
//! files, and nothing that it says does anything.

mod chat;
mod chatgpt;
mod claude;
mod error;
mod openrouter;
mod provider;
mod responses;
#[cfg(test)]
mod tests;

use secrecy::{ExposeSecret, SecretString};
use ureq::http::Response;
use ureq::tls::RootCerts;
use ureq::{Agent, Body, Error};

pub use chatgpt::ChatGptApp;
pub use error::AiError;
pub use provider::{AiModel, AiProvider};

use crate::http::{agent_for_ai, agent_for_this_computer};

/// Far more than any answer or list of models needs.
const LARGEST: u64 = 4 * 1024 * 1024;
const LONGEST_KEY: usize = 512;

/// How much the AI thinks first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effort {
    Low,
    Medium,
}

impl Effort {
    pub fn word(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
        }
    }
}

/// It has no `Debug`, because it holds mail.
#[derive(Clone)]
pub struct Question {
    /// What the AI is to do. Only Barre writes this.
    pub task: String,
    /// The text of the user and of the mail.
    pub text: String,
    pub effort: Effort,
}

/// What opens an AI. No `Debug`: it holds secrets.
#[derive(Clone)]
pub struct AiAccess {
    pub provider: AiProvider,
    /// A key or an access token. `None` if the AI runs on this computer.
    pub secret: Option<SecretString>,
    /// Only a sign-in that ends has it.
    pub renewal: Option<Renewal>,
    /// Who signed in, for the user to read.
    pub account: Option<String>,
}

#[derive(Clone)]
pub struct Renewal {
    pub client_id: String,
    /// It works once. The answer brings the next one.
    pub token: SecretString,
    /// In seconds since 1970.
    pub expires_at: u64,
}

/// An AI that works, and what it offers.
#[derive(Clone)]
pub struct AiConnection {
    pub access: AiAccess,
    pub models: Vec<AiModel>,
    /// The `id` of one of `models`.
    pub model: String,
}

impl AiConnection {
    /// With the first model. `None` if there is none.
    pub fn new(access: AiAccess, models: Vec<AiModel>) -> Option<Self> {
        let model = models.first()?.id.clone();
        Some(Self {
            access,
            models,
            model,
        })
    }
}

/// It blocks, except where it waits for the browser. Clones share their
/// connections.
#[derive(Clone)]
pub struct Ai {
    web: Agent,
    /// Without encryption, so it may only ask this computer.
    here: Agent,
    /// Tests put their own server in place of all others.
    #[cfg(test)]
    host: Option<String>,
}

impl Ai {
    pub fn new() -> Self {
        Self::trusting(RootCerts::PlatformVerifier)
    }

    fn trusting(roots: RootCerts) -> Self {
        Self {
            web: agent_for_ai(roots),
            here: agent_for_this_computer(),
            #[cfg(test)]
            host: None,
        }
    }

    fn at(&self, host: &str, path: &str) -> String {
        #[cfg(test)]
        let host = self.host.as_deref().unwrap_or(host);
        format!("{host}{path}")
    }

    /// Tries a key without a question that costs money.
    pub fn connect_key(&self, key: &SecretString) -> Result<AiConnection, AiError> {
        let key = SecretString::from(key.expose_secret().trim());
        let provider = AiProvider::of_key(plain(&key)?).ok_or(AiError::UnknownKey)?;
        match provider {
            AiProvider::Claude => self.check_claude(&key),
            AiProvider::OpenAi => self.check_openai(&key),
            _ => self.check_chat(provider, &key),
        }?;
        self.keep(provider, Some(key))
    }

    /// Looks for Ollama on this computer.
    pub fn connect_ollama(&self) -> Result<AiConnection, AiError> {
        let access = AiAccess {
            provider: AiProvider::Ollama,
            secret: None,
            renewal: None,
            account: None,
        };
        AiConnection::new(access, self.ollama_models()?).ok_or(AiError::NoModel)
    }

    fn keep(
        &self,
        provider: AiProvider,
        secret: Option<SecretString>,
    ) -> Result<AiConnection, AiError> {
        let access = AiAccess {
            provider,
            secret,
            renewal: None,
            account: None,
        };
        AiConnection::new(access, provider.models()).ok_or(AiError::NoModel)
    }

    pub fn ask(
        &self,
        access: &AiAccess,
        model: &str,
        question: &Question,
    ) -> Result<String, AiError> {
        let key = access.secret.as_ref();
        let answer = match access.provider {
            AiProvider::Claude => self.ask_claude(key.ok_or(AiError::Key)?, model, question),
            AiProvider::OpenAi | AiProvider::ChatGpt => {
                let key = key.ok_or(AiError::Key)?;
                self.ask_responses(access.provider, key, model, question)
            }
            AiProvider::Gemini | AiProvider::OpenRouter | AiProvider::Ollama => {
                self.ask_chat(access.provider, key, model, question)
            }
            // A program and not a server.
            AiProvider::ClaudeCode => Err(AiError::NoClaudeCode),
        };
        answer.map_err(|error| match error {
            AiError::Key if access.provider.signs_in() => AiError::SignIn,
            // A plan has no other reason to be asked too much.
            AiError::Plan(None) | AiError::TooMany if access.provider == AiProvider::ChatGpt => {
                AiError::ChatGptLimit
            }
            error => error,
        })
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self::new()
    }
}

/// Anything else cannot be a key, and could add a line to the request.
fn plain(key: &SecretString) -> Result<&str, AiError> {
    let key = key.expose_secret();
    let fits = !key.is_empty() && key.len() <= LONGEST_KEY;
    match fits && key.bytes().all(|letter| letter.is_ascii_graphic()) {
        true => Ok(key),
        false => Err(AiError::Key),
    }
}

/// An access token is longer than a key.
fn bearer(token: &SecretString) -> Result<String, AiError> {
    let token = token.expose_secret();
    let fits = !token.is_empty() && token.len() <= 16 * 1024;
    match fits && token.bytes().all(|letter| letter.is_ascii_graphic()) {
        true => Ok(format!("Bearer {token}")),
        false => Err(AiError::Key),
    }
}

fn read(answer: Result<Response<Body>, Error>) -> Result<Vec<u8>, AiError> {
    let mut answer = answer.map_err(|_| AiError::Unreachable)?;
    let status = answer.status().as_u16();
    let wait = answer.headers().get("retry-after");
    let wait = wait.and_then(|wait| wait.to_str().ok()?.trim().parse().ok());
    let body = answer.body_mut().with_config().limit(LARGEST);
    let body = body.read_to_vec();
    if status != 200 {
        return Err(error::refusal(status, wait, &body.unwrap_or_default()));
    }
    body.map_err(|error| match error {
        Error::BodyExceedsLimit(_) => AiError::Unclear,
        _ => AiError::Unreachable,
    })
}

/// An answer without words is none.
fn said(text: &str) -> Result<String, AiError> {
    match text.trim() {
        "" => Err(AiError::Unclear),
        text => Ok(text.to_owned()),
    }
}
