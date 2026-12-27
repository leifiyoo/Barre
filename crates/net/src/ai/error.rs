use std::time::{SystemTime, UNIX_EPOCH};

use barre_i18n::{t, tf, translate};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Deserialize;
use serde_json::Value;

use crate::oauth::OAuthError;

/// A wait that is longer than this gets a time, not "later".
const SHORT: u64 = 120;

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
    /// With the time when it works again, in seconds since 1970, if the AI
    /// says it.
    #[error("Your AI limit is reached. Try again {}.", when(*.0))]
    Plan(Option<u64>),
    /// Also an app can have a limit of its own there.
    #[error("Your ChatGPT limit is reached. Check Settings > Usage in ChatGPT.")]
    ChatGptLimit,
    #[error("Too many requests. Try again later.")]
    TooMany,
    #[error("The AI is busy. Try again in a minute.")]
    Busy,
    #[error("The text is too long for this AI.")]
    TooLong,
    #[error("The AI could not answer. Try again later.")]
    Failed,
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

/// What a service says about a failure. They write it in different ways, and
/// none of its words get to the user.
#[derive(Debug, Default, Deserialize)]
pub(super) struct Failure {
    /// A name, or with OpenRouter and Google a number.
    #[serde(default)]
    code: Value,
    #[serde(default, rename = "type")]
    kind: Value,
    #[serde(default)]
    message: Value,
    #[serde(default)]
    details: Value,
    #[serde(default)]
    resets_at: Value,
    #[serde(default)]
    resets_in_seconds: Value,
}

impl Failure {
    pub(super) fn named(code: String) -> Self {
        Self {
            code: code.into(),
            ..Self::default()
        }
    }

    /// `None` if nothing in it is known. `wait` is what the server asked for in
    /// its head, in seconds.
    pub(super) fn meaning(&self, wait: Option<u64>) -> Option<AiError> {
        let names = [&self.code, &self.details["error_code"], &self.kind];
        let named = names
            .iter()
            .filter_map(|name| name.as_str())
            .find_map(named);
        let error = named.or_else(|| self.read())?;
        Some(match error {
            AiError::Plan(None) => AiError::Plan(self.until(wait)),
            error => error,
        })
    }

    /// Some limits have no name of their own, only a sentence.
    fn read(&self) -> Option<AiError> {
        let message = self.message.as_str().unwrap_or_default();
        let says = |words: &str| message.contains(words);
        if says("credit balance is too low") {
            Some(AiError::Credit)
        } else if says("usage limits") && says("reached") || says("Key limit exceeded") {
            Some(AiError::Plan(None))
        } else if says("API key not valid") || says("API key expired") {
            Some(AiError::Key)
        } else {
            None
        }
    }

    fn until(&self, wait: Option<u64>) -> Option<u64> {
        let wait = self.resets_in_seconds.as_u64().or(wait);
        let later = wait.map(|wait| now().saturating_add(wait));
        self.resets_at.as_u64().or(later)
    }
}

fn named(name: &str) -> Option<AiError> {
    Some(match name {
        "subscription_sharing_user_not_eligible" => AiError::NotEligible,
        "subscription_sharing_usage_limit_exceeded"
        | "usage_limit_reached"
        | "usage_limit_exceeded"
        | "enforced_spend_limit_reached"
        | "organization_usage_limit_exceeded"
        | "organization_spend_limit_exceeded"
        | "project_spend_limit_exceeded"
        | "api_key_spend_limit_exceeded" => AiError::Plan(None),
        "subscription_sharing_usage_unavailable"
        | "subscription_sharing_user_unavailable"
        | "server_is_overloaded"
        | "slow_down"
        | "server_error"
        | "overloaded_error" => AiError::Busy,
        "subscription_sharing_invalid_user" => AiError::SignIn,
        "usage_not_included" => AiError::NotEligible,
        "insufficient_quota" | "billing_error" => AiError::Credit,
        "context_length_exceeded" => AiError::TooLong,
        "rate_limit_exceeded" => AiError::TooMany,
        _ => return None,
    })
}

pub(super) fn refusal(status: u16, wait: Option<u64>, body: &[u8]) -> AiError {
    let failure = failure(body).unwrap_or_default();
    if let Some(error) = failure.meaning(wait) {
        return error;
    }
    match status {
        429 => match wait {
            Some(wait) if wait > SHORT => AiError::Plan(failure.until(Some(wait))),
            _ => AiError::TooMany,
        },
        status => of_status(status),
    }
}

/// An answer that holds an error although its status was fine.
pub(super) fn inside(body: &[u8]) -> Option<AiError> {
    let failure = failure(body)?;
    let number = failure.code.as_u64().and_then(|n| u16::try_from(n).ok());
    let known = failure.meaning(None);
    Some(known.unwrap_or_else(|| number.map_or(AiError::Failed, of_status)))
}

fn of_status(status: u16) -> AiError {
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

fn failure(body: &[u8]) -> Option<Failure> {
    #[derive(Deserialize)]
    struct Outer {
        error: Failure,
    }
    let mut value: Value = serde_json::from_slice(body).ok()?;
    // Google puts it in a list.
    if let Some(first) = value.get_mut(0) {
        value = first.take();
    }
    serde_json::from_value::<Outer>(value)
        .ok()
        .map(|outer| outer.error)
}

fn when(until: Option<u64>) -> String {
    let zone = TimeZone::system();
    let local = |seconds: u64| {
        let time = Timestamp::from_second(i64::try_from(seconds).ok()?).ok()?;
        Some(time.to_zoned_datetime(zone.clone()))
    };
    // A time that has passed would only confuse.
    let until = until
        .filter(|until| until.saturating_add(60) >= now())
        .and_then(local);
    let (Some(then), Some(today)) = (until, local(now())) else {
        return t("later").to_owned();
    };
    // Translated here: the sentence around it is translated where it is shown.
    let time = then.strftime("%-H:%M").to_string();
    if then.date() == today.date() {
        return tf("at {time}", &[("time", &time)]);
    }
    let month = then.strftime("%b").to_string();
    let pattern = t("%-d %b").replace("%b", &translate(&month));
    let date = jiff::fmt::strtime::format(pattern.as_bytes(), &then).unwrap_or_default();
    tf("on {date} at {time}", &[("date", &date), ("time", &time)])
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(status: u16, body: &str) -> AiError {
        refusal(status, None, body.as_bytes())
    }

    #[test]
    fn every_refusal_has_a_reason() {
        assert_eq!(of(401, "<html>"), AiError::Key);
        assert_eq!(of(402, "<html>"), AiError::Credit);
        assert_eq!(of(529, "<html>"), AiError::Busy);
        assert_eq!(of(400, "<html>"), AiError::Unclear);
        assert_eq!(of(302, "<html>"), AiError::Unclear);
        let quota = r#"{"error":{"code":"insufficient_quota","message":"x"}}"#;
        assert_eq!(of(429, quota), AiError::Credit);
        // OpenRouter writes numbers.
        assert_eq!(of(402, r#"{"error":{"code":402}}"#), AiError::Credit);
    }

    #[test]
    fn a_full_limit_is_called_a_limit() {
        let plan = r#"{"error":{"code":"subscription_sharing_usage_limit_exceeded"}}"#;
        assert_eq!(of(429, plan), AiError::Plan(None));
        let reset = r#"{"error":{"type":"usage_limit_reached","resets_at":1800000000}}"#;
        assert_eq!(of(429, reset), AiError::Plan(Some(1_800_000_000)));
        let cap = r#"{"error":{"type":"rate_limit_error","details":{"error_code":"enforced_spend_limit_reached"}}}"#;
        assert_eq!(of(429, cap), AiError::Plan(None));
        let own = r#"{"error":{"type":"invalid_request_error","message":"You have reached your specified API usage limits."}}"#;
        assert_eq!(of(400, own), AiError::Plan(None));
        let empty = r#"{"error":{"message":"Your credit balance is too low to access the API."}}"#;
        assert_eq!(of(400, empty), AiError::Credit);
        let google = r#"[{"error":{"code":400,"message":"API key not valid."}}]"#;
        assert_eq!(of(400, google), AiError::Key);
        assert_eq!(refusal(429, Some(5), b""), AiError::TooMany);
        let long = refusal(429, Some(3600), b"");
        assert!(matches!(long, AiError::Plan(Some(_))), "{long:?}");
    }

    #[test]
    fn the_time_is_said_only_if_known() {
        assert_eq!(
            AiError::Plan(None).to_string(),
            "Your AI limit is reached. Try again later."
        );
        let today = AiError::Plan(Some(now())).to_string();
        assert!(
            today.starts_with("Your AI limit is reached. Try again at "),
            "{today}"
        );
        let later = AiError::Plan(Some(now() + 3 * 86_400)).to_string();
        assert!(later.contains("Try again on "), "{later}");
        let past = AiError::Plan(Some(7)).to_string();
        assert!(past.ends_with("Try again later."), "{past}");
    }
}
