/// A mail address with the name the sender chose. The name proves nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Headers {
    pub message_id: Option<String>,
    pub in_reply_to: Option<String>,
    pub references: Vec<String>,
    pub from: Vec<Address>,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    /// Only drafts have it. It is never sent.
    pub bcc: Vec<Address>,
    pub reply_to: Vec<Address>,
    pub subject: String,
    /// Seconds since 1970, if the header could be read.
    pub date: Option<i64>,
    pub unsubscribe: Option<Unsubscribe>,
    pub auth: AuthResults,
}

/// How to leave a mailing list, best way first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unsubscribe {
    /// One request without a page, after RFC 8058.
    OneClick(String),
    Mail(Address),
    /// A web page that the user has to finish.
    Page(String),
}

/// What the receiving server said about the sender. Only the results of the
/// account's own provider count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AuthResults {
    pub spf: Verdict,
    pub dkim: Verdict,
    pub dmarc: Verdict,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
    #[default]
    Unknown,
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
