use barre_mime::{Block, ImageRef, ParseError, ParseOptions, Risk, Span, attachment, parse};

fn text(text: &str) -> Block {
    Block::Paragraph(vec![Span::plain(text)])
}

fn options() -> ParseOptions {
    ParseOptions::default()
}

#[test]
fn a_mail_with_everything_is_read() {
    let raw = include_bytes!("mails/files.eml");
    let mail = parse(raw, &options()).unwrap();
    let logo = Block::Image(ImageRef::Inline { part: 5 });
    assert_eq!(mail.body, [text("Grüße"), logo]);
    assert_eq!(mail.text, "Plain Grüße");
    let files: Vec<_> = mail
        .attachments
        .iter()
        .map(|file| (file.name.as_str(), file.mime.as_str(), file.size, file.risk))
        .collect();
    let expected = [
        ("run.exe", "application/octet-stream", 2, Risk::Executable),
        ("invoice.pdf .exe", "application/pdf", 3, Risk::Executable),
        ("Übersicht.pdf", "application/pdf", 3, Risk::Normal),
        ("letter.pdf", "application/pdf", 3, Risk::Executable),
        ("attachment.eml", "message/rfc822", 24, Risk::Normal),
    ];
    assert_eq!(files, expected);
    let bytes = attachment(raw, mail.attachments[2].part).unwrap();
    assert_eq!(bytes, b"abc");
    let inner = attachment(raw, mail.attachments[4].part).unwrap();
    assert!(inner.starts_with(b"Subject: Inner"));
}

#[test]
fn a_part_that_is_no_file_is_an_error() {
    let raw = include_bytes!("mails/files.eml");
    for part in [0, 9_999, u32::MAX] {
        assert_eq!(attachment(raw, part), Err(ParseError::NoSuchPart));
    }
}

#[test]
fn a_mail_with_only_html_has_text_too() {
    let raw = b"Content-Type: text/html\r\n\r\n<p>One</p><p>Two</p>";
    let mail = parse(raw, &options()).unwrap();
    assert_eq!(mail.text, "One\n\nTwo");
    let flowed = b"Content-Type: text/plain; format=flowed; delsp=yes\r\n\r\nab \r\ncd";
    assert_eq!(parse(flowed, &options()).unwrap().body, [text("abcd")]);
}

#[test]
fn a_wrong_or_unknown_charset_still_shows_text() {
    let latin = b"Content-Type: text/plain; charset=iso-8859-1\r\n\r\nGr\xfc\xdfe";
    assert_eq!(parse(latin, &options()).unwrap().body, [text("Grüße")]);
    let japanese = b"Content-Type: text/plain; charset=shift_jis\r\n\r\n\x93\xfa\x96\x7b";
    assert_eq!(parse(japanese, &options()).unwrap().body, [text("日本")]);
    let wrong = b"Content-Type: text/plain; charset=nonsense\r\n\r\nHi \xff there";
    assert_eq!(parse(wrong, &options()).unwrap().body, [text("Hi ÿ there")]);
}

#[test]
fn a_picture_alone_is_shown_and_can_be_saved() {
    let raw = b"Content-Type: image/png\r\nContent-Transfer-Encoding: base64\r\n\r\nYWJj";
    let mail = parse(raw, &options()).unwrap();
    assert_eq!(mail.body, [Block::Image(ImageRef::Inline { part: 0 })]);
    assert_eq!(mail.attachments[0].name, "attachment.png");
}

#[test]
fn thousands_of_parts_end_with_a_note() {
    let mut raw = b"Content-Type: multipart/mixed; boundary=x\r\n\r\n".to_vec();
    for _ in 0..10_000 {
        raw.extend_from_slice(b"--x\r\n\r\nhi\r\n");
    }
    let mail = parse(&raw, &options()).unwrap();
    let note = text("The rest of this message is too long to show.");
    assert_eq!(mail.body.last(), Some(&note));
    assert!(mail.body.len() < 1_100);
}

/// Each part stays below its own limits, and each block has only one letter.
#[test]
fn many_small_blocks_end_with_a_note() {
    let mut raw = b"Content-Type: multipart/mixed; boundary=x\r\n\r\n".to_vec();
    for _ in 0..200 {
        raw.extend_from_slice(b"--x\r\n\r\n");
        raw.extend_from_slice(&b"> a\n\nb\n\n".repeat(1_000));
    }
    let mail = parse(&raw, &options()).unwrap();
    let note = text("The rest of this message is too long to show.");
    assert_eq!(mail.body.last(), Some(&note));
    assert!(mail.body.len() < 50_000, "{}", mail.body.len());
}

/// Some programs write the charset only into the HTML.
#[test]
fn html_can_name_its_charset_itself() {
    let read = |head: &str, body: &[u8]| {
        let raw = [b"Content-Type: text/html\r\n\r\n", head.as_bytes(), body].concat();
        parse(&raw, &options()).unwrap().body
    };
    let russian = b"\xcf\xf0\xe8\xe2\xe5\xf2";
    for head in [
        "<meta charset=windows-1251>",
        "<META http-equiv=Content-Type content='text/html; charset=windows-1251'>",
    ] {
        assert_eq!(read(head, russian), [text("Привет")], "{head}");
    }
    assert_eq!(read("", b"Gr\xfc\xdfe"), [text("Grüße")]);
    // What is UTF-8 stays UTF-8, whatever it says.
    let head = "<meta charset=windows-1251>";
    assert_eq!(read(head, "Grüße".as_bytes()), [text("Grüße")]);
}

#[test]
fn an_empty_html_part_does_not_hide_the_text() {
    let raw = b"Content-Type: multipart/alternative; boundary=x\r\n\r\n\
        --x\r\n\r\nYour code is 123\r\n\
        --x\r\nContent-Type: text/html\r\n\r\n<html><body></body></html>\r\n--x--";
    let mail = parse(raw, &options()).unwrap();
    assert_eq!(mail.body, [text("Your code is 123")]);
}

/// The worker may not send more parts than Barre accepts.
#[test]
fn a_text_full_of_addresses_stays_small() {
    let raw = format!("\r\n{}", "a@b.cd ".repeat(290_000));
    let mail = parse(raw.as_bytes(), &options()).unwrap();
    assert!(matches!(mail.body.as_slice(), [Block::Paragraph(spans)] if spans.len() < 50_000));
}
