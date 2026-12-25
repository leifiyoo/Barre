//! The older API of OpenAI, which Gemini, OpenRouter and Ollama speak as well.

use secrecy::SecretString;
use serde::Deserialize;
use serde_json::json;

use super::error::inside;
use super::{Ai, AiError, AiModel, AiProvider, Question, bearer, read, said};

const GEMINI: &str = "https://generativelanguage.googleapis.com/v1beta/openai";
const OPENROUTER: &str = "https://openrouter.ai/api/v1";
/// Where Ollama listens unless the user moves it.
const OLLAMA: &str = "http://127.0.0.1:11434/v1";
/// More would not fit a menu.
const MOST_MODELS: usize = 30;

impl Ai {
    pub(super) fn check_chat(
        &self,
        provider: AiProvider,
        key: &SecretString,
    ) -> Result<(), AiError> {
        let url = match provider {
            // Its list of models is open to everybody.
            AiProvider::OpenRouter => self.at(OPENROUTER, "/key"),
            _ => self.at(GEMINI, "/models"),
        };
        let request = self.web.get(url).header("authorization", bearer(key)?);
        read(request.call())
            .map(|_| ())
            .map_err(|error| match error {
                // Google says 400 to a wrong key.
                AiError::Unclear => AiError::Key,
                error => error,
            })
    }

    pub(super) fn ollama_models(&self) -> Result<Vec<AiModel>, AiError> {
        #[derive(Deserialize)]
        struct List {
            /// Older versions send `null` if there is none.
            data: Option<Vec<One>>,
        }
        #[derive(Deserialize)]
        struct One {
            id: String,
        }
        let answer = self.here.get(self.at(OLLAMA, "/models")).call();
        let body = read(answer).map_err(|_| AiError::NoOllama)?;
        let list: List = serde_json::from_slice(&body).map_err(|_| AiError::NoOllama)?;
        let models = list.data.unwrap_or_default().into_iter().take(MOST_MODELS);
        let models = models.map(|one| AiModel {
            name: one.id.trim_end_matches(":latest").to_owned(),
            id: one.id,
        });
        Ok(models.collect())
    }

    pub(super) fn ask_chat(
        &self,
        provider: AiProvider,
        key: Option<&SecretString>,
        model: &str,
        question: &Question,
    ) -> Result<String, AiError> {
        let mut body = json!({
            "model": model,
            "messages": [
                { "role": "system", "content": question.task },
                { "role": "user", "content": question.text },
            ],
        });
        let (agent, host) = match provider {
            AiProvider::Ollama => (&self.here, OLLAMA),
            AiProvider::OpenRouter => {
                body["reasoning"] = json!({ "effort": question.effort.word() });
                // Only companies that do not keep what they get for training.
                body["provider"] = json!({ "data_collection": "deny" });
                (&self.web, OPENROUTER)
            }
            _ => {
                body["reasoning_effort"] = question.effort.word().into();
                (&self.web, GEMINI)
            }
        };
        let mut request = agent
            .post(self.at(host, "/chat/completions"))
            .content_type("application/json");
        if provider != AiProvider::Ollama {
            request = request.header("authorization", bearer(key.ok_or(AiError::Key)?)?);
        }
        let answered = read(request.send(body.to_string()));
        let body = answered.map_err(|error| match (provider, error) {
            (AiProvider::Ollama, AiError::Unreachable) => AiError::NoOllama,
            (_, error) => error,
        })?;
        answer(&body)
    }
}

#[derive(Deserialize)]
struct Answer {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Message {
    content: Option<String>,
}

fn answer(body: &[u8]) -> Result<String, AiError> {
    // OpenRouter can fail after it has said that all is well.
    let unclear = || inside(body).unwrap_or(AiError::Unclear);
    let answer: Answer = serde_json::from_slice(body).map_err(|_| unclear())?;
    let choice = answer.choices.into_iter().next().ok_or(AiError::Unclear)?;
    match choice.finish_reason.as_deref() {
        Some("stop") => said(&choice.message.content.unwrap_or_default()),
        Some("length") => Err(AiError::TooLong),
        Some("content_filter") => Err(AiError::Declined),
        Some("error") => Err(AiError::Busy),
        _ => Err(AiError::Unclear),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_finished_answer_counts() {
        let read = |stop: &str| {
            let body = format!(
                r#"{{"choices":[{{"message":{{"content":" Hi\n"}},"finish_reason":"{stop}"}}]}}"#
            );
            answer(body.as_bytes())
        };
        assert_eq!(read("stop").as_deref(), Ok("Hi"));
        assert_eq!(read("length"), Err(AiError::TooLong));
        assert_eq!(read("content_filter"), Err(AiError::Declined));
        assert_eq!(read("tool_calls"), Err(AiError::Unclear));
        assert_eq!(answer(br#"{"choices":[]}"#), Err(AiError::Unclear));
        let full = br#"{"error":{"code":429,"message":"x"}}"#;
        assert_eq!(answer(full), Err(AiError::TooMany));
    }
}
