//! What a notification says.

use barre_i18n::{t, tn};
use barre_mime::is_bidi_control;

use crate::protocol::{MessageId, Row};

/// With more at once, one notification stands for all.
pub(crate) const MOST: usize = 3;
/// More does not fit into a notification.
const LONGEST: usize = 120;
/// The start of the text gets more room than a line: Windows wraps it.
const LONGEST_DETAIL: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    pub title: String,
    pub text: String,
    /// How the mail starts. Empty if it is not said or not here yet.
    pub detail: String,
    /// The message that a click opens.
    pub open: Option<MessageId>,
    /// It is one new mail, which can be marked read or archived right there.
    pub quick: bool,
}

/// Others can see the screen, so without `details` only the number is said.
pub fn announcements(new: &[Row], details: bool) -> Vec<Announcement> {
    if new.is_empty() {
        return Vec::new();
    }
    if details && new.len() <= MOST {
        let one = |row: &Row| Announcement {
            title: short(if row.from.trim().is_empty() {
                &row.address
            } else {
                &row.from
            }),
            text: match short(&row.subject) {
                subject if subject.is_empty() => "(No subject)".into(),
                subject => subject,
            },
            detail: cut(&row.preview, LONGEST_DETAIL),
            open: Some(row.id),
            quick: true,
        };
        return new.iter().map(one).collect();
    }
    let (text, open) = match new {
        [one] => (tn(1, "{n} new message", "{n} new messages"), Some(one.id)),
        all => (tn(all.len(), "{n} new message", "{n} new messages"), None),
    };
    vec![Announcement {
        title: "Barre".into(),
        text,
        detail: String::new(),
        open,
        quick: open.is_some(),
    }]
}

/// For sent mail that nobody answered. As above, the subject only if allowed.
pub fn unanswered(id: MessageId, subject: &str, details: bool) -> Announcement {
    let subject = short(subject);
    Announcement {
        title: t("No answer yet").into(),
        text: match details && !subject.is_empty() {
            true => subject,
            false => t("A mail that you sent has no answer.").into(),
        },
        detail: String::new(),
        open: Some(id),
        quick: false,
    }
}

/// One line, with nothing that turns it around.
fn short(text: &str) -> String {
    cut(text, LONGEST)
}

fn cut(text: &str, longest: usize) -> String {
    let text = text.chars().filter(|c| !is_bidi_control(*c));
    let text: String = text
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(longest)
        .collect();
    text.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::AccountId;

    fn rows(count: i64) -> Vec<Row> {
        (1..=count)
            .map(|id| Row {
                id: MessageId(id),
                account: AccountId(1),
                from: format!("Mia\u{202E}\n{id}"),
                address: "mia@example.com".into(),
                subject: "x".repeat(5000),
                preview: "secret\u{202E}\n".repeat(100),
                date: 0,
                unread: true,
                flagged: false,
                attachments: false,
                proven: false,
                muted: false,
                count: 1,
                others: Vec::new(),
                opens: MessageId(id),
                wakes: None,
                unanswered: false,
                draft: false,
                summarized: false,
            })
            .collect()
    }

    #[test]
    fn hidden_content_leaves_only_the_number() {
        let one = announcements(&rows(1), false);
        assert_eq!(one.len(), 1);
        assert_eq!(
            (one[0].title.as_str(), one[0].text.as_str()),
            ("Barre", "1 new message")
        );
        assert_eq!(one[0].detail, "");
        assert_eq!(one[0].open, Some(MessageId(1)));
        let three = announcements(&rows(3), false);
        assert_eq!((three.len(), three[0].text.as_str()), (1, "3 new messages"));
        assert_eq!(announcements(&[], true), []);
    }

    #[test]
    fn more_than_three_become_one() {
        let three = announcements(&rows(3), true);
        assert_eq!(three.len(), 3);
        assert_eq!(three[1].title, "Mia 2");
        assert_eq!(three[1].text.len(), LONGEST);
        assert!(three[1].detail.starts_with("secret secret"));
        assert!(three[1].detail.chars().count() <= LONGEST_DETAIL);
        let many = announcements(&rows(500), true);
        assert_eq!((many.len(), many[0].text.as_str()), (1, "500 new messages"));
        assert_eq!(many[0].open, None);
    }
}
