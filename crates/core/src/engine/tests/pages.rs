//! Mails that are drawn the way their sender made them.

use std::sync::Arc;

use barre_mime::Page;

use super::*;
use crate::protocol::PageSize;

const PICTURE: &str = "https://img.example/a.bmp";
const BEHIND: &str = "https://img.example/b.bmp";

fn mail(inner: &str) -> Vec<u8> {
    format!(
        "From: News <news@example.com>\r\nSubject: sale\r\nContent-Type: text/html\r\n\r\n\
         <body bgcolor=\"#123456\">{inner}</body>"
    )
    .into_bytes()
}

fn shop() -> Vec<u8> {
    let behind = format!("<div style=\"height:40px;background:url({BEHIND})\">Sale</div>");
    mail(&format!(
        "{behind}<img src=\"{PICTURE}\" width=\"100\" height=\"50\">"
    ))
}

impl Running {
    fn drawn(&self) -> Option<Arc<Page>> {
        self.wait("a page", |event| match event {
            Event::Page(_, page) => Some(page),
            Event::Notice(Notice::Error(error)) => panic!("{error}"),
            _ => None,
        })
    }
}

#[test]
fn a_page_is_drawn_at_once_and_its_pictures_wait_for_a_click() {
    let setup = Setup::with_mail(&[shop()]);
    let picture = setup.to.web.lock().unwrap().pictures[PICTURE].clone();
    let mut web = setup.to.web.lock().unwrap();
    web.pictures.insert(BEHIND.into(), picture);
    drop(web);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    let opened = run.opened(id);
    assert!(opened.designed && opened.message.page.is_none());
    let page = run.drawn().unwrap();
    assert_eq!(page.missing, [BEHIND, PICTURE]);
    run.settle();
    assert!(setup.to.web.lock().unwrap().asked.is_empty());
    run.engine.send(Command::LoadImages(id));
    while !run.drawn().unwrap().missing.is_empty() {}
    assert_eq!(setup.to.web.lock().unwrap().asked.len(), 2);
}

#[test]
fn a_page_follows_the_size_of_the_window() {
    let setup = Setup::with_mail(&[mail("Hello")]);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    let size = |width, scale| Command::PageSize(PageSize { width, scale });
    run.engine.send(size(500.0, 1.0));
    run.opened(id);
    assert_eq!(run.drawn().unwrap().bitmap.width, 500);
    run.engine.send(size(700.0, 2.0));
    assert_eq!(run.drawn().unwrap().bitmap.width, 1_400);
}

#[test]
fn what_cannot_be_drawn_is_left_as_text() {
    let setup = Setup::with_mail(&[mail("<div style=\"height:9000000px\">Hello</div>")]);
    let run = setup.start();
    let opened = run.opened(run.rows(1)[0].id);
    assert!(opened.message.text.contains("Hello"));
    assert!(run.drawn().is_none());
}

#[test]
fn a_plain_letter_is_no_page() {
    let setup = Setup::new(1);
    let run = setup.start();
    assert!(!run.opened(run.rows(1)[0].id).designed);
}

/// A file of a few kilobytes can be a picture of 64 MB.
#[test]
fn the_pictures_of_one_mail_share_their_room() {
    let picture = |name: &str, side: u32| {
        // One color with a palette of one entry and one bit for each pixel.
        let row = side.div_ceil(32) * 4;
        let mut file = b"BM\0\0\0\0\0\0\0\0\x3e\0\0\0\x28\0\0\0".to_vec();
        for number in [side, side] {
            file.extend(number.to_le_bytes());
        }
        file.extend(b"\x01\0\x01\0");
        file.extend([0; 24]);
        file.extend([9, 9, 9, 0, 9, 9, 9, 0]);
        file.resize(62 + (row * side) as usize, 0);
        let hex: String = file.iter().map(|byte| format!("={byte:02X}")).collect();
        let lines: Vec<_> = hex
            .as_bytes()
            .chunks(72)
            .map(String::from_utf8_lossy)
            .collect();
        format!(
            "--b\r\nContent-Type: image/bmp\r\nContent-Transfer-Encoding: quoted-printable\r\n\
             Content-Disposition: attachment; filename={name}\r\n\r\n{}\r\n",
            lines.join("=\r\n")
        )
    };
    let files = [
        picture("a.bmp", 1_200),
        picture("b.bmp", 1_200),
        picture("c.bmp", 40),
    ]
    .concat();
    let mail = format!(
        "From: a@example.com\r\nSubject: x\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n\
         --b\r\nContent-Type: text/plain\r\n\r\nHi\r\n{files}--b--\r\n"
    );
    let setup = Setup::with_mail(&[mail.into_bytes()]);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    let next = || {
        run.wait("a picture", |event| match event {
            Event::Image(_, _, picture) => Some(picture.width),
            _ => None,
        })
    };
    run.opened(id);
    // The second one does not fit any more, the small one still does.
    assert_eq!([next(), next()], [1_200, 40]);
    // Each opening starts anew.
    run.opened(id);
    assert_eq!([next(), next()], [1_200, 40]);
}
