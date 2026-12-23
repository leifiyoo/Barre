use barre_mime::{Address, ParseError, ParseOptions, Unsubscribe, Verdict, parse};

fn options() -> ParseOptions {
    ParseOptions {
        trusted_authserv: vec!["mx.google.com".into()],
        strip_tracking: true,
    }
}

fn person(name: Option<&str>, email: &str) -> Address {
    Address {
        name: name.map(Into::into),
        email: email.into(),
    }
}

#[test]
fn the_headers_of_a_newsletter_are_read() {
    let headers = parse(include_bytes!("mails/list.eml"), &options())
        .unwrap()
        .headers;
    assert_eq!(
        headers.from,
        [person(Some("Fünf Gärten"), "hello@news.example")]
    );
    assert_eq!(headers.reply_to, [person(None, "answers@news.example")]);
    let to = [
        person(Some("Hale, Robin"), "robin@example.com"),
        person(None, "team@example.com"),
        person(None, "ada@example.com"),
        person(Some("Mia"), "mia@example.com"),
    ];
    assert_eq!(headers.to, to);
    assert!(headers.cc.is_empty() && headers.bcc.is_empty());
    // A line break that hides in an encoded word cannot become a header.
    assert_eq!(headers.subject, "Grüße from the garden Bcc: x@y.example");
    assert_eq!(headers.date, Some(1_798_012_800));
    assert_eq!(headers.message_id.as_deref(), Some("one@news.example"));
    assert_eq!(headers.in_reply_to.as_deref(), Some("zero@news.example"));
    assert_eq!(headers.references, ["a@news.example", "zero@news.example"]);
    let leave = "https://news.example/leave?id=7".to_owned();
    assert_eq!(headers.unsubscribe, Some(Unsubscribe::OneClick(leave)));
    assert_eq!(headers.auth.dmarc, Verdict::Pass);
    assert_eq!(headers.auth.dkim, Verdict::Pass);
}

#[test]
fn missing_and_broken_headers_are_no_error() {
    let headers = parse(b"Subject: Hi\r\nDate: yesterday\r\n\r\nx", &options())
        .unwrap()
        .headers;
    assert_eq!(headers.subject, "Hi");
    assert_eq!(headers.date, None);
    assert!(headers.from.is_empty() && headers.message_id.is_none());
    assert_eq!(headers.unsubscribe, None);
}

/// Some programs show the first sender and check the second.
#[test]
fn a_second_sender_is_not_hidden() {
    let mail = b"From: a@bank.example\r\nFrom: b@evil.example\r\n\r\nx";
    let from = parse(mail, &options()).unwrap().headers.from;
    assert_eq!(
        from,
        [
            person(None, "a@bank.example"),
            person(None, "b@evil.example")
        ]
    );
}

#[test]
fn what_is_no_mail_is_an_error() {
    assert_eq!(parse(b"", &options()), Err(ParseError::Damaged));
    let huge = vec![b'a'; barre_mime::LARGEST_MAIL + 1];
    assert_eq!(parse(&huge, &options()), Err(ParseError::TooLarge));
}
