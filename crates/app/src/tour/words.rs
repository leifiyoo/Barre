//! What each question says.

use barre_i18n::t;

use super::Question;

pub struct Words {
    pub title: &'static str,
    pub note: &'static str,
    pub yes: &'static str,
    pub no: &'static str,
}

pub fn words(question: Question, accounts: usize) -> Words {
    let (title, note, yes, no) = match question {
        Question::Accounts => (
            t("Another mailbox?"),
            t("All your mail in one place."),
            t("Add one"),
            match accounts > 1 {
                true => t("That’s all"),
                false => t("Not now"),
            },
        ),
        Question::Lock => (
            t("Lock Barre?"),
            t("A passphrase protects your mail on this computer."),
            t("Yes"),
            t("No"),
        ),
        Question::Autostart => (
            t("Start with your computer?"),
            t("So new mail reaches you right away."),
            t("Yes"),
            t("No"),
        ),
        Question::Images => (
            t("Show pictures in mail?"),
            t("Senders then see that you read their mail."),
            t("Always"),
            t("Ask first"),
        ),
        Question::MailApp => (
            t("Open mail links with Barre?"),
            t("A click on an email address then writes a mail here."),
            t("Yes"),
            t("No"),
        ),
        Question::Statistics => (
            t("Share anonymous statistics?"),
            t("Version, system, language and country. No mail, no ID."),
            t("Share"),
            t("No thanks"),
        ),
        Question::Done => (t("All set."), "", t("Open my inbox"), ""),
    };
    Words {
        title,
        note,
        yes,
        no,
    }
}
