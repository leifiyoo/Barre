use barre_core::mime::{Address, Draft, Headers, is_bidi_control};
use barre_core::protocol::{MessageId, Opened, Outgoing};

use crate::list::one_line;

/// How a new mail relates to the open one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Reply,
    ReplyAll,
    Forward,
    /// Goes on with a saved draft.
    Edit,
}

/// The user's own addresses.
pub struct Me {
    /// Of the account that has the message, the main one first.
    pub account: Vec<Address>,
    /// Of all accounts.
    pub all: Vec<Address>,
}

/// The start of a mail that answers, forwards or continues `opened`. `date` is
/// that of the message.
pub fn start(kind: Kind, id: MessageId, opened: &Opened, me: &Me, date: &str) -> Outgoing {
    let own = &me.all;
    let headers = &opened.message.headers;
    let text = &opened.message.text;
    let mut draft = Draft {
        from: own_address(headers, &me.account),
        ..Draft::default()
    };
    let all_files = || opened.message.attachments.iter();
    let parts = all_files().map(|file| (id, file.part)).collect();
    match kind {
        Kind::Reply | Kind::ReplyAll => {
            let author = unmarked(headers.from.first().map_or("", Address::label));
            draft.to = answer_to(headers, own);
            if kind == Kind::ReplyAll {
                let others = headers.to.iter().chain(&headers.cc);
                for person in others.filter(|person| !is_own(person, own)) {
                    if !draft
                        .to
                        .iter()
                        .chain(&draft.cc)
                        .any(|one| same(one, person))
                    {
                        draft.cc.push(person.clone());
                    }
                }
            }
            draft.subject = prefixed("Re:", &headers.subject);
            draft.in_reply_to = headers.message_id.clone();
            draft.references = headers.references.clone();
            draft.references.extend(headers.message_id.clone());
            draft.text = format!("\n\nOn {date}, {author} wrote:\n{}", quote(text));
        }
        Kind::Forward => {
            let from = super::format_recipients(&headers.from);
            let to = super::format_recipients(&headers.to);
            draft.subject = prefixed("Fwd:", &headers.subject);
            draft.text = format!(
                "\n\nForwarded message\nFrom: {from}\nDate: {date}\nSubject: {}\nTo: {to}\n\n{text}",
                headers.subject
            );
            return Outgoing {
                draft,
                parts,
                replaces: None,
                writing: None,
            };
        }
        Kind::Edit => {
            // It was the user who chose this one. If it is gone, nobody else can.
            let from = |own: &&Address| headers.from.iter().any(|one| same(own, one));
            draft.from = me.all.iter().find(from).cloned().unwrap_or_default();
            draft.to = headers.to.clone();
            draft.cc = headers.cc.clone();
            draft.bcc = headers.bcc.clone();
            draft.subject = headers.subject.clone();
            draft.in_reply_to = headers.in_reply_to.clone();
            draft.references = headers.references.clone();
            draft.text = text.clone();
            return Outgoing {
                draft,
                parts,
                replaces: Some(id),
                writing: None,
            };
        }
    }
    Outgoing {
        draft,
        ..Outgoing::default()
    }
}

/// A subject is one line. Line breaks could start a new header.
pub fn clean_subject(subject: &str) -> String {
    let clean: String = subject
        .chars()
        .filter(|c| !is_bidi_control(*c))
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    clean.trim().to_owned()
}

fn same(one: &Address, other: &Address) -> bool {
    one.email.eq_ignore_ascii_case(&other.email)
}

fn is_own(person: &Address, own: &[Address]) -> bool {
    own.iter().any(|address| same(address, person))
}

/// Answers from the address that the message was sent to. Never from another
/// account: the sender may not know that both belong to one person.
fn own_address(headers: &Headers, account: &[Address]) -> Address {
    let mut involved = headers.from.iter().chain(&headers.to).chain(&headers.cc);
    involved
        .find_map(|person| account.iter().find(|address| same(address, person)))
        .or(account.first())
        .cloned()
        .unwrap_or_default()
}

/// Who gets the answer. Answering a mail of one's own goes to its recipients
/// again.
fn answer_to(headers: &Headers, own: &[Address]) -> Vec<Address> {
    if !headers.reply_to.is_empty() {
        headers.reply_to.clone()
    } else if headers.from.iter().any(|person| is_own(person, own)) {
        headers.to.clone()
    } else {
        headers.from.clone()
    }
}

fn prefixed(prefix: &str, subject: &str) -> String {
    let subject = clean_subject(subject);
    let has_it = subject
        .get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix));
    if has_it {
        subject
    } else {
        format!("{prefix} {subject}")
    }
}

/// A stranger chose this name, and it stands in a line that is not quoted. No
/// part of it may become a link or a line of its own.
fn unmarked(name: &str) -> String {
    one_line(name).replace(['*', '[', ']'], "")
}

fn quote(text: &str) -> String {
    // A lone return ends a line for some programs, and then the rest of it
    // would not be quoted.
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<_> = text
        .lines()
        .map(|line| match line {
            "" => ">".to_owned(),
            line if line.starts_with('>') => format!(">{line}"),
            line => format!("> {line}"),
        })
        .collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use barre_core::mime::{Attachment, Message, Risk};
    use barre_core::protocol::AccountId;

    fn person(email: &str) -> Address {
        Address {
            name: None,
            email: email.into(),
        }
    }

    fn opened() -> Opened {
        Opened {
            account: AccountId(1),
            message: Message {
                headers: Headers {
                    message_id: Some("2@x".into()),
                    references: vec!["1@x".into()],
                    from: vec![person("mia@x.com")],
                    to: vec![person("Alias@me.com"), person("jonas@x.com")],
                    cc: vec![person("ada@x.com"), person("MIA@x.com")],
                    subject: "Visit".into(),
                    ..Headers::default()
                },
                body: Vec::new(),
                text: "One\n\n> Two".into(),
                attachments: vec![Attachment {
                    part: 4,
                    name: "a.pdf".into(),
                    mime: "application/pdf".into(),
                    size: 1,
                    risk: Risk::Normal,
                }],
            },
            draft: false,
            known_sender: true,
            images_allowed: false,
        }
    }

    fn begin(kind: Kind, opened: &Opened) -> Outgoing {
        let me = Me {
            account: vec![person("me@me.com"), person("alias@me.com")],
            all: vec![
                person("private@me.com"),
                person("me@me.com"),
                person("alias@me.com"),
            ],
        };
        start(kind, MessageId(7), opened, &me, "Wed, 9:12")
    }

    fn emails(people: &[Address]) -> Vec<&str> {
        people.iter().map(|person| person.email.as_str()).collect()
    }

    #[test]
    fn a_reply_goes_back_from_the_address_that_was_written_to() {
        let mail = begin(Kind::Reply, &opened());
        assert_eq!(mail.draft.from.email, "alias@me.com");
        assert_eq!(emails(&mail.draft.to), ["mia@x.com"]);
        assert!(mail.draft.cc.is_empty() && mail.parts.is_empty());
        assert_eq!(mail.draft.subject, "Re: Visit");
        assert_eq!(mail.draft.in_reply_to.as_deref(), Some("2@x"));
        assert_eq!(mail.draft.references, ["1@x", "2@x"]);
        assert!(
            mail.draft
                .text
                .ends_with("mia@x.com wrote:\n> One\n>\n>> Two")
        );
    }

    /// The line above the quote is not quoted itself, and marks in it would
    /// become formatting.
    #[test]
    fn a_sender_cannot_hide_a_link_in_the_answer() {
        let mut message = opened();
        message.message.headers.from[0].name =
            Some("*Mia*\n[your bank](https://evil.example)".into());
        message.message.text = "One\r[here](https://evil.example)".into();
        for kind in [Kind::Reply, Kind::Forward] {
            let text = begin(kind, &message).draft.text.replace('\r', "\n");
            assert_eq!(barre_core::mime::to_html(&text), None, "{text}");
        }
    }

    #[test]
    fn an_answer_never_shows_the_address_of_another_account() {
        // A blind copy names nobody, and a list may name another account.
        for to in [vec![], vec![person("private@me.com")]] {
            let mut message = opened();
            message.message.headers.to = to;
            let mail = begin(Kind::Reply, &message);
            assert_eq!(mail.draft.from.email, "me@me.com");
        }
    }

    #[test]
    fn a_draft_keeps_the_sender_it_was_written_with() {
        let mut message = opened();
        message.message.headers.from = vec![person("private@me.com")];
        let mail = begin(Kind::Edit, &message);
        assert_eq!(mail.draft.from.email, "private@me.com");
    }

    /// The user chooses then. Another account must not step in unnoticed.
    #[test]
    fn a_draft_of_an_unknown_sender_gets_none() {
        for from in [vec![], vec![person("old@me.com")]] {
            let mut message = opened();
            message.message.headers.from = from;
            assert_eq!(begin(Kind::Edit, &message).draft.from, Address::default());
        }
    }

    #[test]
    fn reply_all_leaves_out_oneself_and_doubles() {
        let mail = begin(Kind::ReplyAll, &opened());
        assert_eq!(emails(&mail.draft.to), ["mia@x.com"]);
        assert_eq!(emails(&mail.draft.cc), ["jonas@x.com", "ada@x.com"]);
    }

    #[test]
    fn the_wish_of_the_sender_and_own_mail_change_who_is_answered() {
        let mut message = opened();
        message.message.headers.from = vec![person("me@me.com")];
        let to = begin(Kind::Reply, &message).draft.to;
        assert_eq!(emails(&to), ["Alias@me.com", "jonas@x.com"]);
        message.message.headers.reply_to = vec![person("list@x.com")];
        assert_eq!(
            emails(&begin(Kind::Reply, &message).draft.to),
            ["list@x.com"]
        );
    }

    #[test]
    fn a_subject_gets_its_prefix_once_and_stays_one_line() {
        let mut message = opened();
        message.message.headers.subject = "RE: Visit\r\nBcc: x@x.com".into();
        let subject = begin(Kind::Reply, &message).draft.subject;
        assert_eq!(subject, "RE: Visit  Bcc: x@x.com");
        assert_eq!(prefixed("Re:", "日本"), "Re: 日本");
        assert_eq!(prefixed("Fwd:", "Re: a"), "Fwd: Re: a");
    }

    #[test]
    fn forwarding_and_editing_keep_the_files() {
        let mail = begin(Kind::Forward, &opened());
        assert_eq!(mail.parts, [(MessageId(7), 4)]);
        assert!(mail.draft.to.is_empty() && mail.replaces.is_none());
        assert!(mail.draft.in_reply_to.is_none());
        let mail = begin(Kind::Edit, &opened());
        assert_eq!(mail.parts, [(MessageId(7), 4)]);
        assert_eq!(mail.replaces, Some(MessageId(7)));
        assert_eq!(mail.draft.text, "One\n\n> Two");
    }
}
