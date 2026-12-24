//! Asks Claude, with the key of the user. It gets text and gives text: no tools,
//! no files, and nothing that it says does anything.

use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde_json::json;
use ureq::Agent;
use ureq::http::Response;
use ureq::tls::RootCerts;
use ureq::{Body, Error};

use crate::http::agent_for_claude;

const HOST: &str = "https://api.anthropic.com";
const VERSION: &str = "2026-10-21";
const MODEL: &str = "claude-opus-5-6";
/// Another model answers if the first one declines by mistake.
const FALLBACK: &str = "server-side-fallback-2026-07-01";
/// With what it thinks. Hardly any answer gets near it.
const MOST_TOKENS: u32 = 16_000;
/// Far more than `MOST_TOKENS` can fill.
const LARGEST: u64 = 1024 * 1024;
const LONGEST_KEY: usize = 512;

/// Why there is no answer. The sentences are for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ClaudeError {
    #[error("Claude does not accept this key.")]
    Key,
    #[error("This key may not use the model that Barre needs.")]
    NotAllowed,
    #[error("The account of this key has no credit left. You can add some in the Claude Console.")]
    Credit,
    #[error("Too many requests with this key. Try again in a minute.")]
    TooMany,
    #[error("Claude is busy. Try again in a minute.")]
    Busy,
    #[error("The text is too long for Claude.")]
    TooLong,
    #[error("Claude declined to answer.")]
    Declined,
    #[error("Claude cannot be reached.")]
    Unreachable,
    #[error("Claude gave an answer that Barre does not understand.")]
    Unclear,
}

/// How much Claude thinks first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effort {
    Low,
    Medium,
}

/// It has no `Debug`, because it holds mail.
#[derive(Clone)]
pub struct Question {
    /// What Claude is to do. Only Barre writes this.
    pub task: String,
    /// The text of the user and of the mail.
    pub text: String,
    pub effort: Effort,
}

/// It blocks. Clones share their connections.
#[derive(Clone)]
pub struct Claude {
    agent: Agent,
    host: String,
}

impl Claude {
    pub fn new() -> Self {
        Self {
            agent: agent_for_claude(RootCerts::PlatformVerifier),
            host: HOST.into(),
        }
    }

    /// Whether the key works, without a question that costs money.
    pub fn check(&self, key: &SecretString) -> Result<(), ClaudeError> {
        let url = format!("{}/v1/models/{MODEL}", self.host);
        let request = self.agent.get(url).header("anthropic-version", VERSION);
        let request = request.header("x-api-key", plain(key)?);
        read(request.call()).map(|_| ())
    }

    pub fn ask(&self, key: &SecretString, question: &Question) -> Result<String, ClaudeError> {
        let effort = match question.effort {
            Effort::Low => "low",
            Effort::Medium => "medium",
        };
        let body = json!({
            "model": MODEL,
            "max_tokens": MOST_TOKENS,
            "output_config": { "effort": effort },
            "fallbacks": "default",
            "system": question.task,
            "messages": [{ "role": "user", "content": question.text }],
        });
        let request = self
            .agent
            .post(format!("{}/v1/messages", self.host))
            .header("anthropic-version", VERSION)
            .header("anthropic-beta", FALLBACK)
            .header("x-api-key", plain(key)?)
            .content_type("application/json");
        answer(&read(request.send(body.to_string()))?)
    }
}

impl Default for Claude {
    fn default() -> Self {
        Self::new()
    }
}

/// Anything else cannot be a key, and could add a line to the request.
fn plain(key: &SecretString) -> Result<&str, ClaudeError> {
    let key = key.expose_secret();
    let fits = !key.is_empty() && key.len() <= LONGEST_KEY;
    match fits && key.bytes().all(|letter| letter.is_ascii_graphic()) {
        true => Ok(key),
        false => Err(ClaudeError::Key),
    }
}

fn read(answer: Result<Response<Body>, Error>) -> Result<Vec<u8>, ClaudeError> {
    let mut answer = answer.map_err(|_| ClaudeError::Unreachable)?;
    let status = answer.status().as_u16();
    if let Some(error) = refusal(status) {
        return Err(error);
    }
    let body = answer.body_mut().with_config().limit(LARGEST);
    body.read_to_vec().map_err(|error| match error {
        Error::BodyExceedsLimit(_) => ClaudeError::Unclear,
        _ => ClaudeError::Unreachable,
    })
}

fn refusal(status: u16) -> Option<ClaudeError> {
    match status {
        200 => None,
        401 => Some(ClaudeError::Key),
        402 => Some(ClaudeError::Credit),
        403 | 404 => Some(ClaudeError::NotAllowed),
        413 => Some(ClaudeError::TooLong),
        429 => Some(ClaudeError::TooMany),
        500..=599 => Some(ClaudeError::Busy),
        _ => Some(ClaudeError::Unclear),
    }
}

#[derive(Deserialize)]
struct Answer {
    content: Vec<Part>,
    stop_reason: Option<String>,
}

/// Only text has one. Claude can add kinds of parts at any time.
#[derive(Deserialize)]
struct Part {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    text: String,
}

fn answer(body: &[u8]) -> Result<String, ClaudeError> {
    let answer: Answer = serde_json::from_slice(body).map_err(|_| ClaudeError::Unclear)?;
    match answer.stop_reason.as_deref() {
        Some("end_turn") => {}
        Some("refusal") => return Err(ClaudeError::Declined),
        Some("max_tokens" | "model_context_window_exceeded") => return Err(ClaudeError::TooLong),
        _ => return Err(ClaudeError::Unclear),
    }
    let text = answer.content.iter().filter(|part| part.kind == "text");
    let text: String = text.map(|part| part.text.as_str()).collect();
    match text.trim() {
        "" => Err(ClaudeError::Unclear),
        text => Ok(text.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::tests::serve_with;

    fn question() -> Question {
        Question {
            task: "Be brief.".into(),
            text: "Hello \"you\"\r\nx-api-key: other".into(),
            effort: Effort::Low,
        }
    }

    #[test]
    fn only_finished_text_counts() {
        let body = |stop: &str| {
            format!(
                "{{\"content\":[{{\"type\":\"thinking\",\"thinking\":\"\"}},\
                 {{\"type\":\"new\",\"x\":1}},{{\"type\":\"text\",\"text\":\" Hi \"}},\
                 {{\"type\":\"text\",\"text\":\"you\\n\"}}],\"stop_reason\":\"{stop}\"}}"
            )
        };
        let read = |stop| answer(body(stop).as_bytes());
        assert_eq!(read("end_turn").as_deref(), Ok("Hi you"));
        assert_eq!(read("refusal"), Err(ClaudeError::Declined));
        assert_eq!(read("max_tokens"), Err(ClaudeError::TooLong));
        assert_eq!(read("tool_use"), Err(ClaudeError::Unclear));
        for broken in ["", "[]", "{\"content\":[],\"stop_reason\":\"end_turn\"}"] {
            assert_eq!(answer(broken.as_bytes()), Err(ClaudeError::Unclear));
        }
    }

    #[test]
    fn a_key_cannot_add_a_line() {
        for key in ["", "a b", "a\r\nx: y", "schlüssel", &"a".repeat(600)] {
            let key = SecretString::from(key);
            assert!(matches!(plain(&key), Err(ClaudeError::Key)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_key_goes_only_to_the_server_that_was_asked() {
        let (roots, port, asked) = serve_with(|line, _| match line.starts_with("POST") {
            true => {
                let body = "{\"content\":[{\"type\":\"text\",\"text\":\"Hi\"}],\
                            \"stop_reason\":\"end_turn\"}";
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                )
            }
            // It must not be followed with the key.
            false => "HTTP/1.1 302 Found\r\nLocation: /other\r\nContent-Length: 0\r\n\r\n".into(),
        })
        .await;
        let claude = Claude {
            agent: agent_for_claude(roots),
            host: format!("https://127.0.0.1:{port}"),
        };
        let key = SecretString::from("sk-test");
        let results = tokio::task::spawn_blocking(move || {
            (claude.ask(&key, &question()), claude.check(&key))
        });
        let (said, checked) = results.await.unwrap();
        assert_eq!(said.as_deref(), Ok("Hi"));
        assert_eq!(checked, Err(ClaudeError::Unclear));
        let asked = asked.lock().unwrap();
        assert_eq!(asked.len(), 2);
        assert!(asked[0].starts_with("POST /v1/messages "));
        assert!(asked[1].starts_with("GET /v1/models/"));
    }

    #[test]
    fn every_refusal_has_a_reason() {
        assert_eq!(refusal(200), None);
        assert_eq!(refusal(401), Some(ClaudeError::Key));
        assert_eq!(refusal(402), Some(ClaudeError::Credit));
        assert_eq!(refusal(529), Some(ClaudeError::Busy));
        assert_eq!(refusal(400), Some(ClaudeError::Unclear));
    }
}
