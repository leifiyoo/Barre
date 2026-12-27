//! The locked in worker of Linux and macOS still reads and draws mail. Every
//! system call that the sandbox forbids and drawing needs would show up here.
#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use barre_core::mime::{ParseOptions, Slice};
use barre_core::sandbox::{Look, Worker};

fn worker() -> Worker {
    Worker::new(PathBuf::from(env!("CARGO_BIN_EXE_barre-worker")))
}

#[test]
fn a_mail_is_read_in_the_sandbox() {
    let raw = b"Subject: Lunch\r\nContent-Type: text/plain\r\n\r\nAt noon?\r\n".to_vec();
    let options = ParseOptions {
        trusted_authserv: Vec::new(),
        strip_tracking: true,
    };
    let message = worker().parse(raw, options).unwrap();
    assert_eq!(message.headers.subject, "Lunch");
}

#[test]
fn a_page_with_many_scripts_is_drawn_in_the_sandbox() {
    let html = "<p style=\"font-family: Helvetica\">Hello <b>bold</b></p>\
                <p style=\"font-family: serif\">漢字 かな 한글 ไทย हिन्दी → ★ 😀</p>";
    let look = Look {
        width: 600.0,
        scale: 2.0,
        strip_tracking: true,
    };
    let page = worker()
        .draw(html.into(), Default::default(), look)
        .unwrap();
    // Without a font nothing would be dark.
    let dark = page.bitmap.rgba.chunks(4).filter(|pixel| pixel[0] < 100);
    assert!(dark.count() > 500);
    assert!(!page.lines.is_empty());
}

#[test]
fn a_pdf_is_made_in_the_sandbox() {
    let html = "<p>Hello <b>bold</b></p><p>漢字 한글 हिन्दी 😀</p>";
    let look = Look {
        width: 600.0,
        scale: 2.0,
        strip_tracking: true,
    };
    let whole = Slice {
        picture: 0,
        from: 0,
        rows: 400,
        top: 0,
        height: 400,
    };
    let parts = vec![(html.to_owned(), Default::default())];
    let file = worker().pdf(parts, look, 600, vec![vec![whole]]).unwrap();
    assert!(file.starts_with(b"%PDF-"));
}
