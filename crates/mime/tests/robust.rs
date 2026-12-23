//! Strangers write mail. Whatever arrives, reading it ends with a message or an
//! error, never with a panic.

use barre_mime::{HtmlOptions, ParseOptions, attachment, decode_image, parse, to_blocks};
use proptest::collection::vec;
use proptest::prelude::*;

/// Pieces that make a parser go somewhere. Random bytes alone rarely do.
const MAIL: [&str; 34] = [
    "\r\n",
    "\n",
    "\r\n\r\n",
    "--x",
    "--x--",
    "=",
    "=\r\n",
    "=?utf-8?B?",
    "=?x?Q?=ff?=",
    "\"",
    "<",
    ">",
    ",",
    ";",
    ":",
    "\0",
    "ä",
    "\u{202e}",
    "From: a@example.com",
    "To: ",
    "Subject: ",
    "Date: Mon, 99 Foo 0000",
    "Message-ID: ",
    "List-Unsubscribe: <mailto:",
    "Authentication-Results: x; dkim=pass header.d=",
    "Content-Type: multipart/mixed; boundary=x",
    "Content-Type: message/rfc822",
    "Content-Type: text/html; charset=utf-7",
    "Content-Type: text/plain; format=flowed; delsp=yes",
    "Content-Transfer-Encoding: base64",
    "Content-Transfer-Encoding: quoted-printable",
    "Content-Disposition: attachment; filename*=utf-8''%",
    "> > ",
    "https://example.com/",
];

const HTML: [&str; 36] = [
    "<",
    ">",
    "</",
    "/>",
    "<!--",
    "-->",
    "<![CDATA[",
    "<p>",
    "</p>",
    "<table><tr><td>",
    "</table>",
    "<ul><li>",
    "</ul>",
    "<blockquote>",
    "<pre>",
    "<a href=\"https://example.com/?utm_source=1\">",
    "<a href='//\u{430}pple.com'>",
    "</a>",
    "<img src=\"cid:a\" width=1>",
    "<img src=data:,x>",
    "<style>",
    "</style>",
    "<script>",
    "<svg><title>",
    "<math><mi>",
    "<template>",
    "<br>",
    "<hr>",
    " style=\"display:none;color:#fff\"",
    "&amp;",
    "&#0;",
    "&#xffffffff;",
    "\0",
    "ä",
    "\u{200b}",
    "example.com",
];

const PICTURES: [&[u8]; 7] = [
    b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR",
    b"\xff\xd8\xff",
    b"GIF89a",
    b"BM",
    b"RIFF\xff\0\0\0WEBPVP8X\x0a\0\0\0",
    b"RIFF\xff\0\0\0WEBPANMF",
    b"",
];

fn pieces(from: &'static [&'static str]) -> impl Strategy<Value = Vec<u8>> {
    let piece = prop_oneof![
        8 => proptest::sample::select(from).prop_map(|piece| piece.as_bytes().to_vec()),
        1 => vec(any::<u8>(), 0..12),
        1 => "[a-z0-9 .@-]{0,20}".prop_map(String::into_bytes),
    ];
    vec(piece, 0..80).prop_map(|pieces| pieces.concat())
}

fn read_all(raw: &[u8]) {
    let options = ParseOptions {
        trusted_authserv: vec!["x".into()],
        strip_tracking: true,
    };
    let Ok(message) = parse(raw, &options) else {
        return;
    };
    for file in &message.attachments {
        let _ = attachment(raw, file.part);
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        // Failures belong into a normal test, not into a file next to this one.
        failure_persistence: None,
        cases: 400,
        ..ProptestConfig::default()
    })]

    #[test]
    fn any_mail_can_be_read(raw in pieces(&MAIL)) {
        read_all(&raw);
    }

    #[test]
    fn any_change_to_a_real_mail_can_be_read(
        changes in vec((any::<prop::sample::Index>(), any::<u8>()), 1..30),
        end in any::<prop::sample::Index>(),
    ) {
        for mail in [&include_bytes!("mails/list.eml")[..], include_bytes!("mails/files.eml")] {
            let mut raw = mail.to_vec();
            for (place, byte) in &changes {
                *place.get_mut(&mut raw) = *byte;
            }
            read_all(&raw);
            raw.truncate(end.index(raw.len()));
            read_all(&raw);
        }
    }

    #[test]
    fn any_html_becomes_blocks(raw in pieces(&HTML)) {
        let options = HtmlOptions { strip_tracking: true, ..HtmlOptions::default() };
        to_blocks(&String::from_utf8_lossy(&raw), &options);
    }

    #[test]
    fn any_picture_is_read_or_refused(
        start in proptest::sample::select(&PICTURES[..]),
        rest in vec(any::<u8>(), 0..300),
    ) {
        let _ = decode_image(&[start, &rest].concat());
    }
}
