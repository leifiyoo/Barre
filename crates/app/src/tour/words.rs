//! What each line of the page says: what it is about, and what holds now.

use barre_core::protocol::{RemoteImages, Settings};
use barre_i18n::t;

use super::Question;

pub struct Words {
    pub label: &'static str,
    /// In the field, which a click changes.
    pub value: &'static str,
    /// Small, below the line. Only where a choice has a price.
    pub note: &'static str,
}

pub fn words(question: Question, settings: &Settings) -> Words {
    let yes = |yes: bool| match yes {
        true => t("Yes"),
        false => t("No"),
    };
    let (label, value, note) = match question {
        Question::Accounts => (t("More email accounts"), t("Add"), ""),
        Question::Autostart => (
            t("Start with your computer"),
            yes(settings.start_with_windows),
            "",
        ),
        Question::Images => (
            t("Load pictures in mails"),
            match settings.remote_images {
                RemoteImages::Always => t("Always"),
                _ => t("On click"),
            },
            t("“Always” tells senders that you read their mail."),
        ),
        Question::Lock => (t("Lock with a passphrase"), yes(settings.app_lock), ""),
        Question::MailApp => (t("Open mail links with Barre"), t("Set up"), ""),
        // No until there is a yes.
        Question::Statistics => (
            t("Send anonymous statistics"),
            yes(settings.share_statistics == Some(true)),
            t("Version, system, language and country. No mail, no ID."),
        ),
    };
    Words { label, value, note }
}
