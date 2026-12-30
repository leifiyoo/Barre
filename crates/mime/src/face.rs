//! The icon of a website as the round picture beside a sender.

use html5ever::tokenizer::Tag;
use image::imageops::{FilterType, crop_imm, overlay, resize};
use image::{Rgba, RgbaImage};

use crate::Bitmap;
use crate::html::pieces::{Piece, attribute, split};
use crate::image::{ImageError, decode_image};

/// Pixels per side. Enough for 40 units on a screen with 200 %.
pub const FACE: u32 = 96;
/// A smaller one would only be a blur.
const SMALLEST: u32 = 32;
/// Of a page. The icons are named at its start.
const MOST_READ: usize = 512 * 1024;
const MOST_ICONS: usize = 3;
const LONGEST_ADDRESS: usize = 2_000;

/// Reads the same number of addresses that `site_icons` can return.
pub fn read_icon_addresses<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<String>, D::Error> {
    let addresses = crate::bounded::at_most::<_, String, MOST_ICONS>(deserializer)?;
    if addresses.iter().any(|url| url.len() > LONGEST_ADDRESS) {
        return Err(serde::de::Error::custom("the icon address is too long"));
    }
    Ok(addresses)
}

/// Where a page says its icons are, best first. The addresses are as they stand
/// in the page.
pub fn site_icons(page: &[u8]) -> Vec<String> {
    let start = page.get(..MOST_READ).unwrap_or(page);
    let text = String::from_utf8_lossy(start);
    let mut found: Vec<_> = split(&text).list.iter().filter_map(icon).collect();
    // The sort keeps the order of the page between two that are as good.
    found.sort_by_key(|(worth, _)| std::cmp::Reverse(*worth));
    let found = found.into_iter().map(|(_, address)| address);
    found.take(MOST_ICONS).collect()
}

/// How good an icon is, and where.
fn icon(piece: &Piece) -> Option<((bool, u32), String)> {
    let (Piece::Open(tag) | Piece::Single(tag)) = piece else {
        return None;
    };
    if &*tag.name != "link" {
        return None;
    }
    let rel = attribute(tag, "rel")?.to_lowercase();
    let mut rel = rel.split_whitespace();
    // Made to be seen large and on any background.
    let touch = rel.clone().any(|one| one.starts_with("apple-touch-icon"));
    if !touch && !rel.any(|one| one == "icon") {
        return None;
    }
    let address = attribute(tag, "href")?.trim();
    let drawing = attribute(tag, "type").is_some_and(|kind| kind.contains("svg"))
        || address.to_lowercase().contains(".svg");
    let fits = !address.is_empty() && address.len() <= LONGEST_ADDRESS;
    (fits && !drawing).then(|| ((touch, size_of(tag)), address.to_owned()))
}

/// The largest of `sizes="32x32 180x180"`.
fn size_of(tag: &Tag) -> u32 {
    let sizes = attribute(tag, "sizes").unwrap_or_default().to_lowercase();
    let widths = sizes
        .split_whitespace()
        .filter_map(|one| one.split('x').next());
    let widths = widths.filter_map(|width| width.parse().ok());
    // More pixels than this only take longer to load.
    widths.filter(|width| *width <= 512).max().unwrap_or(0)
}

/// Reads an icon and makes it `FACE` pixels wide. One that is tiny or a wide
/// lettering is refused.
pub fn decode_face(bytes: &[u8]) -> Result<Bitmap, ImageError> {
    let Bitmap {
        width,
        height,
        rgba,
    } = decode_image(bytes)?;
    let side = width.min(height);
    if side < SMALLEST || width.max(height) > side + side / 3 {
        return Err(ImageError::Unknown);
    }
    let whole = RgbaImage::from_raw(width, height, rgba).ok_or(ImageError::Damaged)?;
    let square = crop_imm(&whole, (width - side) / 2, (height - side) / 2, side, side).to_image();
    let seen: u64 = square.pixels().map(|pixel| u64::from(pixel[3])).sum();
    if seen == 0 {
        return Err(ImageError::Damaged);
    }
    let full = seen >= u64::from(side) * u64::from(side) * 250;
    // A sign without a ground gets white around it, or the circle would cut it.
    let inside = if full { FACE } else { FACE * 5 / 8 };
    let small = resize(&square, inside, inside, FilterType::CatmullRom);
    let mut face = RgbaImage::from_pixel(FACE, FACE, Rgba([255; 4]));
    let edge = i64::from((FACE - inside) / 2);
    overlay(&mut face, &small, edge, edge);
    // Mixing rounds down, and nothing may shine through.
    face.pixels_mut().for_each(|pixel| pixel[3] = 255);
    Ok(Bitmap {
        width: FACE,
        height: FACE,
        rgba: face.into_raw(),
    })
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{DynamicImage, ImageFormat};

    use super::*;

    #[test]
    fn the_large_icon_for_phones_comes_first() {
        let page = br#"<html><head><link rel="icon" href="/small.png" sizes="32x32">
            <link rel="stylesheet" href="/a.css"><link rel="mask-icon" href="/mask.svg">
            <link rel="icon" type="image/svg+xml" href="/sign"><link rel="ICON" href="b.png" sizes="192x192">
            <link rel="apple-touch-icon" sizes="120x120" href="/120.png">
            <link rel="apple-touch-icon-precomposed" sizes="180x180" href="/180.png">"#;
        assert_eq!(site_icons(page), ["/180.png", "/120.png", "b.png"]);
        assert!(site_icons(b"").is_empty());
        assert!(site_icons(&[0xFF; 100]).is_empty());
    }

    fn file(width: u32, height: u32, color: [u8; 4], format: ImageFormat) -> Vec<u8> {
        let picture = RgbaImage::from_pixel(width, height, Rgba(color));
        let mut file = Cursor::new(Vec::new());
        let picture = DynamicImage::from(picture);
        picture.write_to(&mut file, format).unwrap();
        file.into_inner()
    }

    #[test]
    fn an_icon_becomes_a_square_without_holes() {
        for format in [ImageFormat::Png, ImageFormat::Ico] {
            let face = decode_face(&file(64, 64, [200, 0, 0, 255], format)).unwrap();
            assert_eq!((face.width, face.height), (FACE, FACE));
            assert_eq!(face.rgba.get(..4), Some([200, 0, 0, 255].as_slice()));
        }
        // Half of it can be seen through, so white is around and behind it.
        let face = decode_face(&file(64, 64, [200, 0, 0, 128], ImageFormat::Png)).unwrap();
        assert_eq!(face.rgba.get(..4), Some([255; 4].as_slice()));
        assert!(
            face.rgba
                .iter()
                .skip(3)
                .step_by(4)
                .all(|alpha| *alpha == 255)
        );
    }

    #[test]
    fn what_cannot_be_a_face_is_refused() {
        for (width, height, alpha) in [(16, 16, 255), (200, 60, 255), (64, 64, 0)] {
            let icon = file(width, height, [9, 9, 9, alpha], ImageFormat::Png);
            assert!(decode_face(&icon).is_err(), "{width}x{height}");
        }
        assert!(decode_face(b"<html>").is_err());
    }
}
