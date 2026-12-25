use serde::Deserialize;

use crate::oauth::OAuthError;

/// Why there is no answer. The sentences are for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AiError {
    #[error("This key does not work.")]
    Key,
    #[error("Barre knows keys from Claude, OpenAI, Gemini and OpenRouter. This is none of them.")]
    UnknownKey,
    #[error("The sign-in has ended. Connect the AI again in the settings.")]
    SignIn,
    #[error(transparent)]
    Browser(#[from] OAuthError),
    #[error("ChatGPT does not let this account be used in other apps.")]
    NotEligible,
    #[error("You may not use this model. Choose another one in the settings.")]
    NotAllowed,
    #[error("There is no credit left on this account.")]
    Credit,
    #[error("You have reached the limit of your plan. Try again later.")]
    Plan,
    #[error("Too many requests. Try again in a minute.")]
    TooMany,
    #[error("The AI is busy. Try again in a minute.")]
    Busy,
    #[error("The text is too long for this AI.")]
    TooLong,
    #[error("The AI declined to answer.")]
    Declined,
    #[error("The AI cannot be reached.")]
    Unreachable,
    #[error("The AI gave an answer that Barre does not understand.")]
    Unclear,
    #[error("Ollama is not running on this computer.")]
    NoOllama,
    #[error("There is no model yet. Get one in Ollama first.")]
    NoModel,
    #[error("Install Claude Code and sign in there first.")]
    NoClaudeCode,
    #[error("Sign in to Claude Code first.")]
    ClaudeCodeSignedOut,
}

/// Only names that Barre knows count. The text of the server may repeat what it
/// got.
pub(super) fn refusal(status: u16, body: &[u8]) -> AiError {
    if let Some(error) = named(&name(body)) {
        return error;
    }
    match status {
        401 => AiError::Key,
        402 => AiError::Credit,
        403 | 404 => AiError::NotAllowed,
        413 => AiError::TooLong,
        429 => AiError::TooMany,
        500..=599 => AiError::Busy,
        _ => AiError::Unclear,
    }
}

pub(super) fn named(name: &str) -> Option<AiError> {
    Some(match name {
        "subscription_sharing_user_not_eligible" => AiError::NotEligible,
        "subscription_sharing_usage_limit_exceeded" => AiError::Plan,
        "subscription_sharing_usage_unavailable" => AiError::Busy,
        "subscription_sharing_invalid_user" => AiError::SignIn,
        "insufficient_quota" => AiError::Credit,
        "context_length_exceeded" => AiError::TooLong,
        "rate_limit_exceeded" => AiError::TooMany,
        _ => return None,
    })
}

/// The name of an error, as the services of OpenAI write it.
fn name(body: &[u8]) -> String {
    #[derive(Deserialize)]
    struct Outer {
        error: Inner,
    }
    #[derive(Deserialize)]
    struct Inner {
        code: Option<serde_json::Value>,
    }
    let outer = serde_json::from_slice::<Outer>(body).ok();
    let code = outer.and_then(|outer| outer.error.code);
    let code = code.as_ref().and_then(serde_json::Value::as_str);
    code.unwrap_or_default().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_has_a_reason() {
        let plain = |status| refusal(status, b"<html>");
        assert_eq!(plain(401), AiError::Key);
        assert_eq!(plain(402), AiError::Credit);
        assert_eq!(plain(529), AiError::Busy);
        assert_eq!(plain(400), AiError::Unclear);
        assert_eq!(plain(302), AiError::Unclear);
        let quota = br#"{"error":{"code":"insufficient_quota","message":"x"}}"#;
        assert_eq!(refusal(429, quota), AiError::Credit);
        let plan = br#"{"error":{"code":"subscription_sharing_usage_limit_exceeded"}}"#;
        assert_eq!(refusal(429, plan), AiError::Plan);
        // OpenRouter writes numbers.
        assert_eq!(refusal(402, br#"{"error":{"code":402}}"#), AiError::Credit);
    }
}
