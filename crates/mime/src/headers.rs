use mail_parser::{AddressList, DateTime, TextList};
use serde::{Deserialize, Serialize};

use crate::bounded::few;
use crate::text::one_line;
use crate::{auth, unsubscribe};

/// A mail address with the name the sender chose. The name proves nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    pub name: Option<String>,
    pub email: String,
}

impl Address {
    /// The name if there is one, else the address.
    pub fn label(&self) -> &str {
        match &self.name {
            Some(name) if !name.trim().is_empty() => name,
            _ => &self.email,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Headers {
    pub message_id: Option<String>,
    pub in_reply_to: Option<String>,
    #[serde(deserialize_with = "few")]
    pub references: Vec<String>,
    #[serde(deserialize_with = "few")]
    pub from: Vec<Address>,
    #[serde(deserialize_with = "few")]
    pub to: Vec<Address>,
    #[serde(deserialize_with = "few")]
    pub cc: Vec<Address>,
    /// Only drafts have it. It is never sent.
    #[serde(deserialize_with = "few")]
    pub bcc: Vec<Address>,
    #[serde(deserialize_with = "few")]
    pub reply_to: Vec<Address>,
    pub subject: String,
    /// Seconds since 1970, if the header could be read.
    pub date: Option<i64>,
    pub unsubscribe: Option<Unsubscribe>,
    pub auth: AuthResults,
}

/// How to leave a mailing list, best way first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unsubscribe {
    /// One request without a page, after RFC 8058.
    OneClick(String),
    Mail {
        to: String,
        subject: String,
    },
    /// A web page that the user has to finish.
    Page(String),
}

/// What the receiving server said about the sender. Only the results of the
/// account's own provider count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthResults {
    pub spf: Verdict,
    pub dkim: Verdict,
    pub dmarc: Verdict,
}

impl AuthResults {
    /// True if the mail probably does not come from the address it shows.
    pub fn failed(self) -> bool {
        // DMARC sums up the other two. Without it, one failed check counts
        // unless the other passed: forwarding breaks SPF, and mailing lists
        // break DKIM.
        match self.dmarc {
            Verdict::Fail => true,
            Verdict::Pass => false,
            Verdict::Unknown => matches!(
                (self.spf, self.dkim),
                (Verdict::Fail, Verdict::Fail | Verdict::Unknown)
                    | (Verdict::Unknown, Verdict::Fail)
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Pass,
    Fail,
    #[default]
    Unknown,
}

pub(crate) fn read(headers: &mail_parser::Headers<'_>, trusted: &[String]) -> Headers {
    let raw = |name: &'static str| headers.all(name).map(|header| header.raw_value());
    let ids = |list: Option<TextList<'_>>| -> Vec<String> {
        let list = list.into_iter().flat_map(|list| list.iter());
        list.map(one_line).filter(|id| !id.is_empty()).collect()
    };
    // All of them: some servers check another sender than we would show.
    let from: Vec<_> = headers.all_from().flat_map(people).collect();
    let results = raw("Authentication-Results");
    Headers {
        message_id: headers.message_id().map(one_line),
        in_reply_to: ids(headers.in_reply_to()).into_iter().next(),
        references: ids(headers.references()),
        to: headers.all_to().flat_map(people).collect(),
        cc: headers.all_cc().flat_map(people).collect(),
        bcc: headers.all_bcc().flat_map(people).collect(),
        reply_to: headers.reply_to().into_iter().flat_map(people).collect(),
        subject: headers.subject().map(one_line).unwrap_or_default(),
        date: headers
            .date()
            .filter(DateTime::is_valid)
            .map(|date| date.to_timestamp()),
        unsubscribe: raw("List-Unsubscribe")
            .next()
            .and_then(|list| unsubscribe::read(list, raw("List-Unsubscribe-Post").next())),
        auth: auth::read(results, trusted, &from),
        from,
    }
}

fn people(list: AddressList<'_>) -> impl Iterator<Item = Address> {
    list.mailboxes().filter_map(|one| {
        let email = one_line(one.address()?);
        let name = one.name().map(one_line).filter(|name| !name.is_empty());
        (!email.is_empty()).then_some(Address { name, email })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_falls_back_to_the_address() {
        let mut address = Address {
            name: Some("Mia Berger".into()),
            email: "mia@example.com".into(),
        };
        assert_eq!(address.label(), "Mia Berger");
        for empty in [None, Some(" ".to_owned())] {
            address.name = empty;
            assert_eq!(address.label(), "mia@example.com");
        }
    }
}
