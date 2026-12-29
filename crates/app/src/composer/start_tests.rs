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
        designed: false,
        message: Message {
            page: None,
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
            excerpt: String::new(),
            attachments: vec![Attachment {
                part: 4,
                name: "a.pdf".into(),
                mime: "application/pdf".into(),
                size: 1,
                risk: Risk::Normal,
            }],
            invite: None,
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
    message.message.headers.from[0].name = Some("*Mia*\n[your bank](https://evil.example)".into());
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

#[test]
fn a_copy_of_a_sent_mail_is_a_mail_of_its_own() {
    let mut sent = opened();
    sent.message.headers.from = vec![person("me@me.com")];
    sent.message.headers.in_reply_to = Some("<before@x>".into());
    let mail = begin(Kind::Again, &sent);
    assert_eq!(mail.draft.from, person("me@me.com"));
    assert_eq!(mail.draft.to, sent.message.headers.to);
    assert_eq!(mail.draft.subject, sent.message.headers.subject);
    assert_eq!(mail.draft.text, sent.message.text);
    assert_eq!(mail.draft.in_reply_to, None);
    assert_eq!(mail.replaces, None);
}
