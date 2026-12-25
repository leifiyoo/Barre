//! What a filter looks for in new mail, and what it does with it.

use serde::{Deserialize, Serialize};

use super::FolderId;

/// Every text that is not empty has to be there, whatever its case.
///
/// Anyone can write any sender, so a filter never deletes for good and never
/// sends.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filter {
    /// In the name or the address of the sender.
    pub from: String,
    /// In a recipient.
    pub to: String,
    pub subject: String,
    /// Where the mail goes.
    pub move_to: Destination,
    pub mark_read: bool,
    pub flag: bool,
    /// Older mail is left alone. In seconds since 1970.
    pub since: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Destination {
    /// It stays in the inbox.
    #[default]
    Stay,
    Archive,
    Trash,
    /// Only for mail of the account that the folder belongs to.
    Folder(FolderId),
}

impl Filter {
    /// One without any text would take all mail.
    pub fn looks_for_something(&self) -> bool {
        [&self.from, &self.to, &self.subject]
            .iter()
            .any(|text| !text.trim().is_empty())
    }

    pub fn matches(&self, from: &str, to: &str, subject: &str) -> bool {
        let has = |text: &str, wanted: &str| {
            let wanted = wanted.trim().to_lowercase();
            wanted.is_empty() || text.to_lowercase().contains(&wanted)
        };
        self.looks_for_something()
            && has(from, &self.from)
            && has(to, &self.to)
            && has(subject, &self.subject)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_filled_field_has_to_match() {
        let filter = Filter {
            from: " SHOP.example ".into(),
            subject: "rechnung".into(),
            ..Filter::default()
        };
        let from = "Büro news@shop.example";
        assert!(filter.matches(from, "me@example.com", "Ihre RECHNUNG 7"));
        assert!(!filter.matches(from, "me@example.com", "Angebot"));
        assert!(!filter.matches("mia@example.com", "", "Rechnung"));
        let to = Filter {
            to: "list@".into(),
            ..Filter::default()
        };
        assert!(to.matches("", "Me me@example.com list@example.org", ""));
        assert!(!to.matches("list@", "", ""));
    }

    #[test]
    fn a_filter_without_text_takes_nothing() {
        let filter = Filter {
            subject: "  ".into(),
            ..Filter::default()
        };
        assert!(!filter.matches("mia@example.com", "me@example.com", "Hello"));
    }
}
