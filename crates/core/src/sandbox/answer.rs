//! What the worker answers is checked again. A mail that took it over could say
//! anything.

use barre_mime::{
    Bitmap, Block, Link, MOST_PAGE_LETTERS, Message, Page, PageLink, Risk, name_risk, one_line,
    safe_file_name,
};

/// The worker judged the names and the links already. A mail that took it over could
/// claim that a program is a picture.
pub fn check(mut message: Message) -> Message {
    for file in &mut message.attachments {
        file.name = safe_file_name(&file.name);
        if name_risk(&file.name) == Risk::Executable {
            file.risk = Risk::Executable;
        }
    }
    check_links(&mut message.body);
    message.excerpt = one_line(&message.excerpt);
    if let Some(invite) = &mut message.invite {
        for text in [&mut invite.title, &mut invite.location, &mut invite.zone] {
            *text = one_line(text);
        }
    }
    message
}

fn check_links(blocks: &mut [Block]) {
    for block in blocks {
        match block {
            Block::Paragraph(spans) | Block::Heading(_, spans) => {
                for span in spans {
                    span.link = span.link.take().and_then(judge_again);
                }
            }
            Block::List { items, .. } => items.iter_mut().for_each(|item| check_links(item)),
            Block::Quote(inner) => check_links(inner),
            Block::Table(rows) => {
                let cells = rows.iter_mut().flatten();
                cells.for_each(|cell| check_links(cell));
            }
            Block::Code(_) | Block::Image(_) | Block::Rule => {}
        }
    }
}

/// The checks of the address do not need the text, so they can run again. `None` if
/// nobody may open it.
fn judge_again(link: Link) -> Option<Link> {
    let again = barre_mime::link(&link.url, "", false)?;
    Some(Link {
        warning: link.warning.or(again.warning),
        host: again.host,
        ..link
    })
}

pub fn is_whole(bitmap: &Bitmap) -> bool {
    let pixels = u64::from(bitmap.width) * u64::from(bitmap.height);
    pixels > 0 && pixels.checked_mul(4) == Some(bitmap.rgba.len() as u64)
}

/// Whether the page is as high as its picture says, apart from rounding.
fn has_shape(page: &Page) -> bool {
    let [across, down] = [page.bitmap.width, page.bitmap.height].map(|side| side as f32);
    (page.height * across / page.width - down).abs() <= 2.0 + down * 0.01
}

/// More than the window could handle never comes from an honest page.
pub fn is_honest(page: &Page) -> bool {
    let is_size = |size: f32| size.is_finite() && (1.0..=200_000.0).contains(&size);
    let is_place = |place: f32| place.is_finite() && place.abs() <= 1_000_000.0;
    let is_link = |link: &PageLink| {
        let sizes = link.places.iter();
        let mut sizes = sizes.flat_map(|place| [place.x, place.y, place.width, place.height]);
        sizes.all(is_place)
            && link.text.len() <= 1_000
            && link.link.url.len() <= 32 * 1024
            && judge_again(link.link.clone()).is_some_and(|again| again == link.link)
    };
    is_whole(&page.bitmap)
        && is_size(page.width)
        && is_size(page.height)
        && has_shape(page)
        && page.links.len() <= 2_000
        && page
            .links
            .iter()
            .map(|link| link.places.len())
            .sum::<usize>()
            <= 2_000
        && page.links.iter().all(is_link)
        && page.missing.len() <= 200
        && page.missing.iter().all(|url| url.len() <= 32 * 1024)
        && has_honest_text(page, is_place)
}

/// Letters have to fill their line, so that none of them can cut a character apart.
fn has_honest_text(page: &Page, is_place: impl Fn(f32) -> bool) -> bool {
    let letters = page.lines.iter().map(|line| line.letters.len());
    letters.sum::<usize>() <= MOST_PAGE_LETTERS
        && page.lines.iter().all(|line| {
            let mut end = 0;
            let fits = line.letters.iter().all(|letter| {
                end += usize::from(letter.bytes);
                line.text.is_char_boundary(end) && is_place(letter.left) && is_place(letter.right)
            });
            fits && end == line.text.len()
                && !line.letters.is_empty()
                && is_place(line.top)
                && is_place(line.height)
        })
}

#[cfg(test)]
mod tests {
    use barre_mime::{Attachment, PageLetter, PageLine, Span};

    use super::*;

    #[test]
    fn names_from_the_worker_are_checked_again() {
        let file = |name: &str| Attachment {
            part: 1,
            name: name.into(),
            mime: "image/png".into(),
            size: 1,
            risk: Risk::Normal,
        };
        let message = check(Message {
            attachments: vec![file("..\\start\\run.exe"), file("photo.png")],
            ..Message::default()
        });
        let [bad, good] = message.attachments.as_slice() else {
            panic!("a file is missing");
        };
        assert_eq!((bad.name.as_str(), bad.risk), ("run.exe", Risk::Executable));
        assert_eq!((good.name.as_str(), good.risk), ("photo.png", Risk::Normal));
    }

    #[test]
    fn links_from_the_worker_are_checked_again() {
        let span = |url: &str| Span {
            link: Some(Link {
                url: url.into(),
                host: "paypal.com".into(),
                warning: None,
            }),
            ..Span::default()
        };
        let text = |url: &str| Block::Paragraph(vec![span(url)]);
        let hidden = Block::Table(vec![vec![vec![Block::Quote(vec![text("file:///C:/a")])]]]);
        let message = check(Message {
            body: vec![
                text("https://xn--pypal-4ve.com/"),
                Block::List {
                    ordered: false,
                    items: vec![vec![text("https://192.0.2.1/")]],
                },
                hidden,
            ],
            ..Message::default()
        });
        let shown = format!("{:?}", message.body);
        assert!(!shown.contains("\"paypal.com\""), "{shown}");
        assert!(shown.contains("LookAlike") && shown.contains("IpAddress"));
        assert!(!shown.contains("file:"), "{shown}");
    }

    #[test]
    fn a_page_has_the_shape_of_its_picture() {
        let page = |width: f32, height: f32| Page {
            bitmap: Bitmap {
                width: 1_200,
                height: 100,
                rgba: vec![0; 1_200 * 100 * 4],
            },
            width,
            height,
            links: Vec::new(),
            missing: Vec::new(),
            lines: Vec::new(),
        };
        assert!(is_honest(&page(600.0, 50.0)) && is_honest(&page(600.4, 50.4)));
        assert!(!is_honest(&page(600.0, 200_000.0)));
        assert!(!is_honest(&page(1.0, 50.0)));

        let with = |text: &str, bytes: &[u16]| {
            let letter = |bytes: &u16| PageLetter {
                bytes: *bytes,
                left: 0.0,
                right: 1.0,
            };
            let mut page = page(600.0, 50.0);
            page.lines.push(PageLine {
                text: text.into(),
                top: 0.0,
                height: 10.0,
                letters: bytes.iter().map(letter).collect(),
                goes_on: false,
            });
            page
        };
        assert!(is_honest(&with("aü", &[1, 2])));
        for bytes in [&[1, 1, 1][..], &[1], &[1, 2, 1], &[]] {
            assert!(!is_honest(&with("aü", bytes)), "{bytes:?}");
        }
    }
}
