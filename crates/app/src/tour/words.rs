//! What each step says: the start of a sentence, and two ways to end it.

use barre_i18n::t;

use super::Question;

pub struct Words {
    pub lead: &'static str,
    /// Small, below the two ends. Only where a choice has a price.
    pub note: &'static str,
    pub yes: &'static str,
    pub no: &'static str,
}

pub fn words(question: Question) -> Words {
    let (lead, note, yes, no) = match question {
        Question::Accounts => (
            t("Your addresses in Barre"),
            "",
            t("one more"),
            t("that’s all"),
        ),
        Question::Lock => (
            t("Whoever sits at this computer sees your mail"),
            "",
            t("after a passphrase"),
            t("right away"),
        ),
        Question::Autostart => (
            t("When you switch on your computer, Barre is"),
            "",
            t("already there"),
            t("still closed"),
        ),
        Question::Images => (
            t("Pictures in your mail show"),
            t("Right away, senders see that you read their mail."),
            t("right away"),
            t("on a click"),
        ),
        Question::MailApp => (
            t("A click on an email address opens"),
            "",
            "Barre",
            t("as before"),
        ),
        Question::Statistics => (
            t("Barre may count you, without a name"),
            t("Version, system, language and country. No mail, no ID."),
            t("count me"),
            t("rather not"),
        ),
        Question::Done => (t("All set."), "", t("to my mail"), ""),
    };
    Words {
        lead,
        note,
        yes,
        no,
    }
}
