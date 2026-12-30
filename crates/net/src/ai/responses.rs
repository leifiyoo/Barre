//! The API of OpenAI, with a key or with the ChatGPT plan of the user. The answer
//! comes in pieces, because a plan allows nothing else.

use secrecy::SecretString;
use serde::Deserialize;
use serde_json::json;

use super::error::Failure;
use super::{Ai, AiError, AiProvider, Question, bearer, read, said};

pub(super) const HOST: &str = "https://api.openai.com";

impl Ai {
    pub(super) fn check_openai(&self, key: &SecretString) -> Result<(), AiError> {
        let request = self.web.get(self.at(HOST, "/v1/models"));
        read(request.header("authorization", bearer(key)?).call()).map(|_| ())
    }

    pub(super) fn ask_responses(
        &self,
        provider: AiProvider,
        key: &SecretString,
        model: &str,
        question: &Question,
    ) -> Result<String, AiError> {
        let mut body = json!({
            "model": model,
            "instructions": question.task,
            "input": [{
                "role": "user",
                "content": [{ "type": "input_text", "text": question.text }],
            }],
            // OpenAI keeps answers for 30 days otherwise.
            "store": false,
            "stream": true,
        });
        // The models of a plan differ, and not all take this.
        if provider == AiProvider::OpenAi {
            body["reasoning"] = json!({ "effort": question.effort.word() });
        }
        let request = self
            .web
            .post(self.at(HOST, "/v1/responses"))
            .header("authorization", bearer(key)?)
            .header("accept", "text/event-stream")
            .content_type("application/json");
        answer(&read(request.send(body.to_string()))?)
    }
}

#[derive(Deserialize)]
struct Piece {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    delta: serde_json::Value,
    response: Option<End>,
    error: Option<Failure>,
    code: Option<String>,
}

#[derive(Deserialize)]
struct End {
    error: Option<Failure>,
    incomplete_details: Option<Incomplete>,
}

#[derive(Deserialize)]
struct Incomplete {
    reason: Option<String>,
}

fn answer(body: &[u8]) -> Result<String, AiError> {
    let body = std::str::from_utf8(body).map_err(|_| AiError::Unclear)?;
    let mut text = String::new();
    let mut event = String::new();
    for line in body.lines().chain([""]) {
        if let Some(data) = line.strip_prefix("data:") {
            if !event.is_empty() {
                event.push('\n');
            }
            event.push_str(data.strip_prefix(' ').unwrap_or(data));
            continue;
        }
        // Comments and fields such as event: and id: are not payloads.
        if !line.is_empty() || event.is_empty() {
            continue;
        }
        // Do not show a partial answer with a missing word as complete.
        let piece: Piece = serde_json::from_str(&event).map_err(|_| AiError::Unclear)?;
        event.clear();
        match piece.kind.as_str() {
            "response.output_text.delta" => text += piece.delta.as_str().ok_or(AiError::Unclear)?,
            "response.refusal.delta" => return Err(AiError::Declined),
            "response.completed" => return said(&text),
            "response.incomplete" => {
                let details = piece.response.and_then(|end| end.incomplete_details);
                let reason = details.and_then(|details| details.reason);
                return Err(match reason.as_deref() {
                    Some("content_filter") => AiError::Declined,
                    _ => AiError::TooLong,
                });
            }
            "response.failed" | "error" => {
                // An "error" piece may have its name at the top.
                let top = || piece.code.map(Failure::named);
                let error = piece.response.and_then(|end| end.error);
                let error = error.or(piece.error).or_else(top);
                let meaning = error.and_then(|error| error.meaning(None));
                return Err(meaning.unwrap_or(AiError::Failed));
            }
            _ => {}
        }
    }
    // It was cut off. A part of a text could say the opposite of it.
    Err(AiError::Unreachable)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(pieces: &[&str]) -> Result<String, AiError> {
        let body: String = pieces
            .iter()
            .map(|piece| format!("event: x\r\ndata: {piece}\r\n\r\n"))
            .collect();
        answer(body.as_bytes())
    }

    const HI: &str = r#"{"type":"response.output_text.delta","delta":" Hi "}"#;
    const YOU: &str = r#"{"type":"response.output_text.delta","delta":"you\n"}"#;
    const DONE: &str = r#"{"type":"response.completed","response":{"error":null}}"#;

    #[test]
    fn one_event_may_have_multiple_data_lines() {
        let response = concat!(
            ": keepalive\r\n\r\n",
            "event: change\r\ndata: {\"type\":\"response.output_text.delta\",\r\n",
            "data: \"delta\":\"Hi\"}\r\n\r\n",
            "data: {\"type\":\"response.completed\"}\r\n\r\n",
        );
        assert_eq!(answer(response.as_bytes()).as_deref(), Ok("Hi"));
    }

    #[test]
    fn a_damaged_delta_never_looks_like_a_finished_answer() {
        for broken in ["{", r#"{"type":"response.output_text.delta","delta":3}"#] {
            assert_eq!(read(&[HI, broken, DONE]), Err(AiError::Unclear));
        }
    }

    #[test]
    fn only_a_finished_answer_counts() {
        let new = r#"{"type":"response.new","delta":{"x":1}}"#;
        assert_eq!(read(&[new, HI, YOU, DONE]).as_deref(), Ok("Hi you"));
        assert_eq!(read(&[HI, YOU]), Err(AiError::Unreachable));
        assert_eq!(read(&[DONE]), Err(AiError::Unclear));
        let long = r#"{"type":"response.incomplete","response":{"incomplete_details":{"reason":"max_output_tokens"}}}"#;
        assert_eq!(read(&[HI, long]), Err(AiError::TooLong));
        let failed =
            r#"{"type":"response.failed","response":{"error":{"code":"rate_limit_exceeded"}}}"#;
        assert_eq!(read(&[HI, failed]), Err(AiError::TooMany));
        let top = r#"{"type":"error","code":"usage_limit_reached"}"#;
        assert_eq!(read(&[top]), Err(AiError::Plan(None)));
        let nested = r#"{"type":"error","error":{"type":"usage_limit_reached","resets_at":7}}"#;
        assert_eq!(read(&[nested]), Err(AiError::Plan(Some(7))));
        let odd = r#"{"type":"response.failed","response":{"error":{"code":"new"}}}"#;
        assert_eq!(read(&[odd]), Err(AiError::Failed));
    }
}
