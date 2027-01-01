use std::time::Duration;

use barre_net::{AiConnection, AiModel, AiProvider};
use serde::{Deserialize, Serialize};

use super::{AccountId, Filter};

/// Everything the user can change that is not part of one account.
///
/// Stored as JSON. Missing fields take their default, so old settings keep
/// working. The defaults are the safe choices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The language of Barre as `barre_i18n::Language::code` names it, or empty
    /// for that of the system.
    pub language: String,
    pub theme: ThemeChoice,
    pub text_size: TextSize,
    pub density: Density,
    /// The width of the list beside a mail, as the user dragged it. 0 is the
    /// usual one.
    pub list_width: u16,
    pub reduce_motion: MotionChoice,
    /// The desktop shines through the frame of the window.
    pub glass: bool,
    pub mark_read: MarkRead,
    /// Group messages that answer each other.
    pub conversations: bool,
    pub undo_send: UndoSend,
    /// The account that writes new mail. `None` is the first one.
    pub default_account: Option<AccountId>,
    /// Show sender, subject and the start of a mail in notifications. On, so that
    /// one knows what arrived without opening Barre.
    pub notification_details: bool,
    pub sound: bool,
    /// Closing the window leaves Barre by the clock, so that new mail is told.
    pub keep_running: bool,
    /// Windows said once that closing does not quit.
    pub told_still_running: bool,
    pub start_with_windows: bool,
    pub remote_images: RemoteImages,
    /// Get the pictures of companies from their sites.
    #[serde(rename = "logos")]
    pub sender_pictures: SenderPictures,
    /// Addresses whose remote images load without asking.
    pub trusted_senders: Vec<String>,
    /// Addresses whose new mail goes to spam.
    pub blocked_senders: Vec<String>,
    /// What happens to new mail on its own, in this order.
    pub filters: Vec<Filter>,
    pub strip_tracking: bool,
    pub confirm_links: ConfirmLinks,
    pub app_lock: bool,
    pub lock_after: LockAfter,
    pub hide_from_capture: bool,
    pub pinned_certificates: Vec<PinnedCertificate>,
    /// Texts for frequent answers, sorted by name.
    pub snippets: Vec<Snippet>,
    /// The AI that is connected. It is stored apart, with what opens it.
    #[serde(skip)]
    pub ai: Option<Ai>,
    /// The AI says one line about each new mail in the list. It costs the user,
    /// so it is off until they ask for it.
    pub list_summaries: bool,
    pub summaries_a_day: SummaryLimit,
    /// Every mail of the inbox gets a line, also read, old, short and list mail.
    pub summarize_all: bool,
    /// An opened mail is summed up without a click.
    pub summarize_opened: bool,
    /// The app that the user registered at Microsoft, or empty. It is not a
    /// secret.
    pub microsoft_client_id: String,
    /// Whether to tell once a day that Barre is used, without saying by whom.
    /// `None` until the user was asked.
    pub share_statistics: Option<bool>,
    /// The day of the last report, such as `2026-12-29`, or empty.
    pub statistics_sent: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: String::new(),
            theme: ThemeChoice::default(),
            text_size: TextSize::default(),
            density: Density::default(),
            list_width: 0,
            reduce_motion: MotionChoice::default(),
            glass: true,
            mark_read: MarkRead::default(),
            conversations: true,
            undo_send: UndoSend::default(),
            default_account: None,
            notification_details: true,
            sound: true,
            keep_running: true,
            told_still_running: false,
            start_with_windows: false,
            remote_images: RemoteImages::default(),
            sender_pictures: SenderPictures::default(),
            trusted_senders: Vec::new(),
            blocked_senders: Vec::new(),
            filters: Vec::new(),
            strip_tracking: true,
            confirm_links: ConfirmLinks::default(),
            app_lock: false,
            lock_after: LockAfter::default(),
            hide_from_capture: false,
            pinned_certificates: Vec::new(),
            snippets: Vec::new(),
            ai: None,
            list_summaries: false,
            summaries_a_day: SummaryLimit::default(),
            summarize_all: false,
            summarize_opened: false,
            microsoft_client_id: String::new(),
            share_statistics: None,
            statistics_sent: String::new(),
        }
    }
}

/// A text that the user puts into a mail by typing `;` and its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snippet {
    /// One word, or it could not be typed.
    pub name: String,
    pub text: String,
}

/// What the window may know about the AI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ai {
    pub provider: AiProvider,
    /// Who signed in.
    pub account: Option<String>,
    pub models: Vec<AiModel>,
    /// The `id` of one of `models`.
    pub model: String,
}

impl From<&AiConnection> for Ai {
    fn from(connection: &AiConnection) -> Self {
        Self {
            provider: connection.access.provider,
            account: connection.access.account.clone(),
            models: connection.models.clone(),
            model: connection.model.clone(),
        }
    }
}

/// A certificate the user accepted although the system does not trust it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedCertificate {
    pub host: String,
    /// One host can show another certificate for sending than for receiving.
    pub port: u16,
    pub sha256: [u8; 32],
}

impl PinnedCertificate {
    pub fn is_for(&self, host: &str, port: u16) -> bool {
        self.port == port && self.host.eq_ignore_ascii_case(host)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSize {
    Small,
    #[default]
    Normal,
    Large,
    Largest,
}

/// Whose site is asked for a logo. The sender is always one that the provider
/// checked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SenderPictures {
    /// Large sites and trusted senders. Someone who makes a site for a single mail
    /// learns nothing.
    #[default]
    WellKnown,
    All,
    Never,
}

/// Height of the rows in the list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

/// Whether things move on screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MotionChoice {
    #[default]
    System,
    Reduced,
    Full,
}

/// When an opened message counts as read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarkRead {
    AtOnce,
    #[default]
    AfterTwoSeconds,
    AfterFiveSeconds,
    Never,
}

impl MarkRead {
    pub fn delay(self) -> Option<Duration> {
        match self {
            Self::AtOnce => Some(Duration::ZERO),
            Self::AfterTwoSeconds => Some(Duration::from_secs(2)),
            Self::AfterFiveSeconds => Some(Duration::from_secs(5)),
            Self::Never => None,
        }
    }
}

/// How many mails in 24 hours the AI may sum up. The user pays for them, so the
/// user chooses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SummaryLimit {
    Ten,
    Thirty,
    Hundred,
    #[default]
    NoLimit,
}

impl SummaryLimit {
    pub fn most(self) -> Option<i64> {
        match self {
            Self::Ten => Some(10),
            Self::Thirty => Some(30),
            Self::Hundred => Some(100),
            Self::NoLimit => None,
        }
    }
}

/// How long a sent message can be taken back.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UndoSend {
    Off,
    FiveSeconds,
    #[default]
    TenSeconds,
    ThirtySeconds,
}

impl UndoSend {
    pub fn delay(self) -> Duration {
        Duration::from_secs(match self {
            Self::Off => 0,
            Self::FiveSeconds => 5,
            Self::TenSeconds => 10,
            Self::ThirtySeconds => 30,
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemoteImages {
    #[default]
    Ask,
    Always,
    Never,
}

/// When a link asks before it opens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConfirmLinks {
    Always,
    #[default]
    Suspicious,
    Never,
}

/// Idle time before the app locks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LockAfter {
    OneMinute,
    #[default]
    FiveMinutes,
    FifteenMinutes,
    OneHour,
}

impl LockAfter {
    pub fn time(self) -> Duration {
        let minutes = match self {
            Self::OneMinute => 1,
            Self::FiveMinutes => 5,
            Self::FifteenMinutes => 15,
            Self::OneHour => 60,
        };
        Duration::from_secs(minutes * 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_are_the_safe_ones() {
        let settings = Settings::default();
        assert_eq!(settings.remote_images, RemoteImages::Ask);
        assert_eq!(settings.confirm_links, ConfirmLinks::Suspicious);
        assert!(settings.strip_tracking);
        assert!(!settings.app_lock);
        assert_eq!(settings.share_statistics, None);
    }

    #[test]
    fn the_other_defaults_match_the_design() {
        let settings = Settings::default();
        assert_eq!(settings.mark_read, MarkRead::AfterTwoSeconds);
        assert_eq!(settings.undo_send, UndoSend::TenSeconds);
        assert_eq!(settings.lock_after, LockAfter::FiveMinutes);
        assert!(settings.conversations && settings.sound);
        assert!(settings.notification_details);
        assert!(!settings.hide_from_capture);
    }

    #[test]
    fn unknown_fields_are_ignored_and_missing_ones_defaulted() {
        let read: Settings =
            serde_json::from_str(r#"{ "sound": false, "from_the_future": [1] }"#).unwrap();
        let expected = Settings {
            sound: false,
            ..Settings::default()
        };
        assert_eq!(read, expected);
    }

    #[test]
    fn settings_survive_a_round_trip() {
        let settings = Settings {
            theme: ThemeChoice::Dark,
            trusted_senders: vec!["mia@example.com".into()],
            default_account: Some(AccountId(3)),
            ..Settings::default()
        };
        let text = serde_json::to_string(&settings).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&text).unwrap(), settings);
    }
}
