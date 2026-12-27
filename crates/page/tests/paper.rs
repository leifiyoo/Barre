//! What "Save PDF" writes, from mails that a stranger could send.

use std::collections::HashMap;

use barre_mime::{ROOM, sheets};
use barre_page::{Look, PageError, Part, draw, pdf};
use hayro::hayro_syntax::Pdf;

const LOOK: Look = Look {
    width: 720.0,
    scale: 2.5,
    strip_tracking: true,
};

/// The PDF of one page, cut as the preview cuts it, and how many sheets that was.
fn made(html: &str) -> Result<(Vec<u8>, usize), PageError> {
    let page = draw(html, HashMap::new(), LOOK)?;
    let pictures = [page.bitmap];
    let across = pictures[0].width;
    let down = (u64::from(across) * u64::from(ROOM.1) / u64::from(ROOM.0)) as u32;
    let cut = sheets(&pictures, across, down);
    let part = Part {
        html: html.into(),
        pictures: HashMap::new(),
    };
    Ok((pdf(vec![part], LOOK, across, &cut)?, cut.len()))
}

#[test]
fn a_long_mail_has_the_pages_of_its_preview_and_keeps_its_letters() {
    let lines: String = (0..120).map(|line| format!("<p>Line {line}</p>")).collect();
    let (file, sheets) = made(&format!("<body>{lines}</body>")).unwrap();
    let read = Pdf::new(file.clone()).unwrap();
    assert!(sheets > 1);
    assert_eq!(read.pages().len(), sheets);
    // Letters are drawn with a font, not as a picture of them.
    let has = |word: &[u8]| file.windows(word.len()).any(|part| part == word);
    assert!(has(b"/Font"));
    assert!(!has(b"/Subtype /Image"));
}

#[test]
fn strange_styles_do_not_break_it() {
    let (file, _) = made(
        "<body><div style='opacity:0.5;overflow:hidden;width:0;height:0'>x</div>\
         <div style='background:conic-gradient(red,blue);border:3px dashed red;\
         border-radius:9px;transform:rotate(45deg) scale(0);width:200px;height:50px'>y</div>\
         <p style='font-style:oblique;font-weight:900;text-decoration:underline wavy'>z</p></body>",
    )
    .unwrap();
    assert!(Pdf::new(file).is_ok());
}

#[test]
fn no_sheets_is_an_error() {
    assert_eq!(pdf(Vec::new(), LOOK, 100, &[]), Err(PageError::Empty));
    let slice = barre_mime::Slice {
        picture: 7,
        from: 0,
        rows: 10,
        top: 0,
        height: 10,
    };
    assert_eq!(
        pdf(Vec::new(), LOOK, 100, &[vec![slice]]),
        Err(PageError::Empty)
    );
}
