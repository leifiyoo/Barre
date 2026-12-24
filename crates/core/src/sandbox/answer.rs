//! What the worker answers is checked again. A mail that took it over could say
//! anything.

use barre_mime::{Bitmap, Link, Message, Page, PageLink, Risk, name_risk, safe_file_name};

/// The worker judged the names and the links already. A mail that took it over could
/// claim that a program is a picture.
pub fn check(mut message: Message) -> Message {
    for file in &mut message.attachments {
        file.name = safe_file_name(&file.name);
        if name_risk(&file.name) == Risk::Executable {
            file.risk = Risk::Executable;
        }
    }
    message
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
}

#[cfg(test)]
mod tests {
    use barre_mime::{Attachment, Span};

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
}
