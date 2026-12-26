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
    /// A new mail that starts as a copy of a sent one.
    Again,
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
                renamed: Vec::new(),
                replaces: None,
                writing: None,
                at: None,
                remind: None,
            };
        }
        Kind::Edit | Kind::Again => {
            // A copy is a mail of its own: the sent one stays, and nobody
            // answers anything.
            let edit = kind == Kind::Edit;
            // It was the user who chose this one. If it is gone, nobody else can.
            let from = |own: &&Address| headers.from.iter().any(|one| same(own, one));
            draft.from = me.all.iter().find(from).cloned().unwrap_or_default();
            draft.to = headers.to.clone();
            draft.cc = headers.cc.clone();
            draft.bcc = headers.bcc.clone();
            draft.subject = headers.subject.clone();
            if edit {
                draft.in_reply_to = headers.in_reply_to.clone();
                draft.references = headers.references.clone();
            }
            draft.text = text.clone();
            return Outgoing {
                draft,
                parts,
                renamed: Vec::new(),
                replaces: edit.then_some(id),
                writing: None,
                at: None,
                remind: None,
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

pub fn same(one: &Address, other: &Address) -> bool {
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
pub fn answer_to(headers: &Headers, own: &[Address]) -> Vec<Address> {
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
#[path = "start_tests.rs"]
mod tests;
