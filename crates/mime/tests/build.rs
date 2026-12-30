// The helpers are only used by tests, where a panic is the right answer.
#![allow(clippy::unwrap_used)]

use barre_mime::{
    Address, Block, BuildError, Draft, DraftFile, ParseOptions, Span, attachment, build, parse,
};

fn person(name: &str, email: &str) -> Address {
    Address {
        name: Some(name.to_owned()).filter(|name| !name.is_empty()),
        email: email.into(),
    }
}

fn draft() -> Draft {
    Draft {
        from: person("Robin Hale", "robin@example.com"),
        to: vec![person("Mia, \"M\" Grüße", "mia@example.com")],
        subject: "Hello".into(),
        text: "Hi".into(),
        ..Draft::default()
    }
}

fn written(draft: &Draft) -> String {
    String::from_utf8(build(draft).unwrap()).unwrap()
}

/// The header lines, with folded lines joined.
fn header_names(mail: &str) -> Vec<&str> {
    let head = mail.split("\r\n\r\n").next().unwrap();
    let lines = head
        .split("\r\n")
        .filter(|line| !line.starts_with([' ', '\t']));
    lines.map(|line| line.split(':').next().unwrap()).collect()
}

#[test]
fn a_mail_comes_back_as_it_was_written() {
    let long = "Ein sehr langer Betreff mit Umlauten: äöü ".repeat(10);
    let sent = Draft {
        cc: vec![
            person("", "ada@example.com"),
            person("日本", "j@example.com"),
        ],
        subject: long.clone(),
        text: "Grüße\r\n\r\n.\r\nFrom me\n> quote".into(),
        in_reply_to: Some("one@example.com".into()),
        references: vec!["zero@example.com".into(), "one@example.com".into()],
        files: vec![
            DraftFile {
                name: "Übersicht für Mia.pdf".into(),
                mime: "application/pdf".into(),
                bytes: vec![0, 255, 13, 10, 13],
            },
            DraftFile {
                name: "note.txt".into(),
                mime: "text/plain".into(),
                bytes: b"a\nb \n".to_vec(),
            },
        ],
        ..draft()
    };
    let raw = build(&sent).unwrap();
    let mail = parse(&raw, &ParseOptions::default()).unwrap();
    assert_eq!(mail.headers.from, std::slice::from_ref(&sent.from));
    assert_eq!(mail.headers.to, sent.to);
    assert_eq!(mail.headers.cc, sent.cc);
    assert_eq!(mail.headers.subject, long.trim());
    assert_eq!(mail.headers.in_reply_to, sent.in_reply_to);
    assert_eq!(mail.headers.references, sent.references);
    assert!(mail.headers.date.is_some());
    let quote = Block::Quote(vec![Block::Paragraph(vec![Span::plain("quote")])]);
    let body = [
        Block::Paragraph(vec![Span::plain("Grüße")]),
        Block::Paragraph(vec![Span::plain(".\nFrom me")]),
        quote,
    ];
    assert_eq!(mail.body, body);
    for (file, sent) in mail.attachments.iter().zip(&sent.files) {
        assert_eq!((&file.name, &file.mime), (&sent.name, &sent.mime));
        assert_eq!(attachment(&raw, file.part).unwrap(), sent.bytes);
    }
    assert_eq!(mail.attachments.len(), 2);
}

#[test]
fn hidden_recipients_stay_hidden() {
    let sent = Draft {
        bcc: vec![person("Secret", "secret@example.com")],
        ..draft()
    };
    let mail = written(&sent).to_lowercase();
    // The random name of the mail can have "bcc" in it.
    assert!(!mail.contains("bcc:") && !mail.contains("secret"));
}

/// Text can come from a mail that is answered, and so from a stranger.
#[test]
fn no_text_can_add_a_header() {
    let evil = "x\r\nBcc: a@evil.example\r\n\r\nbody\nBcc: b\rBcc: c";
    let sent = Draft {
        from: person(evil, "robin@example.com"),
        to: vec![person(evil, "mia@example.com")],
        subject: evil.into(),
        in_reply_to: Some(evil.into()),
        references: vec![evil.into(), "a@b> <c@d".into(), "ok@example.com".into()],
        files: vec![DraftFile {
            name: evil.into(),
            mime: evil.into(),
            bytes: Vec::new(),
        }],
        ..draft()
    };
    let raw = written(&sent);
    let expected = header_names(&written(&Draft {
        references: vec!["ok@example.com".into()],
        files: draft_file(),
        ..draft()
    }))
    .join(" ");
    assert_eq!(header_names(&raw).join(" "), expected);
    assert!(!raw.contains("\nBcc") && !raw.contains("\rBcc"));
    // Every line ends as mail servers want it.
    assert_eq!(raw.matches('\n').count(), raw.matches("\r\n").count());
    assert_eq!(raw.matches('\r').count(), raw.matches("\r\n").count());
}

fn draft_file() -> Vec<DraftFile> {
    vec![DraftFile {
        name: "a.txt".into(),
        mime: "text/plain".into(),
        bytes: Vec::new(),
    }]
}

#[test]
fn an_unfinished_address_is_an_error() {
    for bad in [
        "",
        "mia",
        "mia@",
        "@example.com",
        "mia@example.com>",
        "mia@example.com, b@example.com",
        "mia@example.com\r\nBcc: x@y.example",
        "mi a@example.com",
        ".mia@example.com",
        "mia.@example.com",
        "mia..b@example.com",
        "mia@exa mple.com",
        "mia@@example.com",
        "müller@example.com",
    ] {
        let sent = Draft {
            to: vec![person("", bad)],
            ..draft()
        };
        assert_eq!(
            build(&sent),
            Err(BuildError::BadAddress(bad.into())),
            "{bad:?}"
        );
    }
    let umlaut = Draft {
        to: vec![person("", "mia@bücher.example")],
        ..draft()
    };
    assert!(written(&umlaut).contains("<mia@xn--bcher-kva.example>"));
}

#[test]
fn a_mail_says_nothing_about_this_computer() {
    let raw = written(&draft());
    let id = parse(raw.as_bytes(), &ParseOptions::default())
        .unwrap()
        .headers
        .message_id;
    assert!(id.is_some_and(|id| id.len() > 40 && id.ends_with("@example.com")));
    assert_eq!(
        header_names(&raw).join(" "),
        "From To Subject Date Message-ID MIME-Version Content-Type Content-Transfer-Encoding"
    );
    assert!(
        raw.contains("+0000"),
        "the time zone tells where the sender is"
    );
    let name = std::env::var("COMPUTERNAME").unwrap_or("no name".into());
    assert!(!raw.contains(&name));
}

#[test]
fn html_comes_with_its_text() {
    let sent = Draft {
        html: Some("<p>Hi</p>".into()),
        ..draft()
    };
    let raw = build(&sent).unwrap();
    let mail = parse(&raw, &ParseOptions::default()).unwrap();
    assert_eq!(mail.body, [Block::Paragraph(vec![Span::plain("Hi")])]);
    assert_eq!(mail.text, "Hi");
    assert!(written(&sent).contains("multipart/alternative"));
}

/// A draft is opened again from its text, so the marks have to be in it.
#[test]
fn marks_are_read_back_from_a_formatted_mail() {
    let text = "**Ten** o'clock\n- *one*\n- [map](https://x.example)\n\n> old";
    let mut draft = draft();
    draft.text = text.into();
    draft.html = barre_mime::to_html(text);
    let raw = build(&draft).unwrap();
    assert!(String::from_utf8_lossy(&raw).contains("<strong>Ten"));
    let read = barre_mime::parse(&raw, &barre_mime::ParseOptions::default()).unwrap();
    assert_eq!(read.text.trim_end(), text);
}

#[test]
fn a_new_date_changes_the_header_and_nothing_else() {
    let raw = b"From: a@b.de\r\nDate: Thu, 1 Jan 1970 00:00:00 +0000\r\nSubject: x\r\n\r\nDate: 5 May\r\n";
    let dated = barre_mime::redate(raw, 86_400);
    let dated = String::from_utf8(dated).unwrap();
    assert!(
        dated.contains("\r\nDate: Fri, 2 Jan 1970 00:00:00 +0000\r\nSubject"),
        "{dated}"
    );
    assert!(dated.ends_with("\r\n\r\nDate: 5 May\r\n"), "{dated}");
}

#[test]
fn attachments_cannot_choose_a_container_type_in_mixed_case() {
    for mime in ["Message/RFC822", "Multipart/Alternative"] {
        let mail = Draft {
            files: vec![DraftFile {
                name: "notes.txt".into(),
                mime: mime.into(),
                bytes: b"Meeting notes".to_vec(),
            }],
            ..draft()
        };
        let raw = written(&mail);
        assert!(raw.contains("application/octet-stream"));
        assert!(!raw.contains(mime));
    }
}
