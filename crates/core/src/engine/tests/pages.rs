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
