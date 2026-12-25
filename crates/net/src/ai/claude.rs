//! The API of Anthropic, with a key.

use secrecy::SecretString;
use serde::Deserialize;
use serde_json::json;

use super::{Ai, AiError, Question, plain, read, said};

const HOST: &str = "https://api.anthropic.com";
const VERSION: &str = "2026-10-21";
/// Another model answers if the first one declines by mistake.
const FALLBACK: &str = "server-side-fallback-2026-07-01";
/// With what it thinks. Hardly any answer gets near it.
const MOST_TOKENS: u32 = 16_000;

impl Ai {
    pub(super) fn check_claude(&self, key: &SecretString) -> Result<(), AiError> {
        let request = self.web.get(self.at(HOST, "/v1/models"));
        let request = request.header("anthropic-version", VERSION);
        read(request.header("x-api-key", plain(key)?).call()).map(|_| ())
    }

    pub(super) fn ask_claude(
        &self,
        key: &SecretString,
        model: &str,
        question: &Question,
    ) -> Result<String, AiError> {
        let mut body = json!({
            "model": model,
            "max_tokens": MOST_TOKENS,
            "output_config": { "effort": question.effort.word() },
            "system": question.task,
            "messages": [{ "role": "user", "content": question.text }],
        });
        let mut request = self.web.post(self.at(HOST, "/v1/messages"));
        // Haiku has no other model to turn to.
        if !model.contains("haiku") {
            body["fallbacks"] = "default".into();
            request = request.header("anthropic-beta", FALLBACK);
        }
        let request = request
            .header("anthropic-version", VERSION)
            .header("x-api-key", plain(key)?)
            .content_type("application/json");
        answer(&read(request.send(body.to_string()))?)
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

fn answer(body: &[u8]) -> Result<String, AiError> {
    let answer: Answer = serde_json::from_slice(body).map_err(|_| AiError::Unclear)?;
    match answer.stop_reason.as_deref() {
        Some("end_turn") => {}
        Some("refusal") => return Err(AiError::Declined),
        Some("max_tokens" | "model_context_window_exceeded") => return Err(AiError::TooLong),
        _ => return Err(AiError::Unclear),
    }
    let text = answer.content.iter().filter(|part| part.kind == "text");
    let text: String = text.map(|part| part.text.as_str()).collect();
    said(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(read("refusal"), Err(AiError::Declined));
        assert_eq!(read("max_tokens"), Err(AiError::TooLong));
        assert_eq!(read("tool_use"), Err(AiError::Unclear));
        for broken in ["", "[]", "{\"content\":[],\"stop_reason\":\"end_turn\"}"] {
            assert_eq!(answer(broken.as_bytes()), Err(AiError::Unclear));
        }
    }
}
