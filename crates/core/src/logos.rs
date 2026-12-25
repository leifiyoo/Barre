//! Logos that come with Barre. Showing one asks nobody, so no site learns who
//! writes to the user.

use std::collections::HashMap;
use std::sync::LazyLock;

use barre_mime::{Bitmap, FACE};
use resvg::{tiny_skia, usvg};

/// Pixels per side of the sign inside the circle.
const SIGN: f32 = 56.0;

/// By domain: the ground color and the outline of the sign, 24 units wide.
static LOGOS: LazyLock<HashMap<&str, (&str, &str)>> = LazyLock::new(|| {
    let lines = include_str!("../data/brand-logos.tsv").lines();
    lines
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let (domains, color, path) = (parts.next()?, parts.next()?, parts.next()?);
            Some(
                domains
                    .split(' ')
                    .map(move |domain| (domain, (color, path))),
            )
        })
        .flatten()
        .collect()
});

/// The logo of a site, as `site_of` names it, if Barre has it.
pub fn brand(site: &str) -> Option<Bitmap> {
    let (color, path) = LOGOS.get(site)?;
    let ink = if is_light(color) { "111" } else { "fff" };
    let (side, offset) = (FACE as f32, (FACE as f32 - SIGN) / 2.0);
    let scale = SIGN / 24.0;
    let drawing = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{side}' height='{side}'>\
        <rect width='{side}' height='{side}' fill='#{color}'/>\
        <path transform='translate({offset} {offset}) scale({scale})' fill='#{ink}' d='{path}'/></svg>"
    );
    let tree = usvg::Tree::from_str(&drawing, &usvg::Options::default()).ok()?;
    let mut picture = tiny_skia::Pixmap::new(FACE, FACE)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut picture.as_mut(),
    );
    // The ground has no holes, so these are plain colors.
    Some(Bitmap {
        width: FACE,
        height: FACE,
        rgba: picture.take(),
    })
}

/// A white sign would not be seen on it.
fn is_light(color: &str) -> bool {
    let part = |at: usize| {
        let digits = color.get(at..at + 2);
        digits.and_then(|one| u8::from_str_radix(one, 16).ok())
    };
    match (part(0), part(2), part(4)) {
        (Some(red), Some(green), Some(blue)) => {
            let light = 299 * u32::from(red) + 587 * u32::from(green) + 114 * u32::from(blue);
            light > 170_000
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faces::site_of;

    #[test]
    fn every_logo_that_comes_along_can_be_drawn() {
        assert!(LOGOS.len() > 1_500);
        for (domain, (color, _)) in LOGOS.iter() {
            let logo = brand(domain).unwrap_or_else(|| panic!("{domain}"));
            assert_eq!(logo.rgba.len(), (FACE * FACE * 4) as usize);
            assert_eq!(color.len(), 6, "{domain}");
            assert!(
                logo.rgba
                    .iter()
                    .skip(3)
                    .step_by(4)
                    .all(|alpha| *alpha == 255)
            );
        }
    }

    #[test]
    fn everyday_senders_have_one() {
        for address in [
            "a@email.spotify.com",
            "a@paypal.de",
            "a@facebookmail.com",
            "a@redditmail.com",
            "a@dhl.de",
            "a@netflix.com",
        ] {
            let site = site_of(address).unwrap();
            assert!(brand(&site).is_some(), "{site}");
        }
        assert!(brand("shop.example").is_none() && brand("").is_none());
    }
}
