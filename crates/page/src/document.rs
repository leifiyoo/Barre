//! Draws a page of a PDF, or the start of a text file.

use std::collections::HashMap;

use barre_mime::{Bitmap, Sheet};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::{LoadPdfError, Pdf};
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::peniko::ImageAlphaType;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

use crate::{Look, NARROWEST, PageError, WIDEST, clamp, draw};

/// The mark may stand behind other bytes, and other readers look as far.
const MARK_WITHIN: usize = 1024;
/// Four such pages fit into the memory of the window for one 4K picture.
const MOST_PIXELS: f32 = 8_000_000.0;
/// No graphics card takes a longer picture.
const LONGEST_SIDE: f32 = 16_384.0;
/// Enough to see what a text file is. The rest is for an editor.
const MOST_LINES: usize = 200;
const MOST_TEXT: usize = 32 * 1024;

/// Page `number` of the file, counted from 0. The kind is told from the content,
/// because a stranger chose the name.
pub fn document(file: Vec<u8>, number: u32, look: Look) -> Result<Sheet, PageError> {
    let start = file.get(..MARK_WITHIN).unwrap_or(&file);
    if start.windows(5).any(|part| part == b"%PDF-") {
        return pdf(file, number, look);
    }
    let html = page_of_text(&file).ok_or(PageError::Unknown)?;
    if number != 0 {
        return Err(PageError::Empty);
    }
    let page = draw(&html, HashMap::new(), look)?;
    Ok(Sheet {
        bitmap: page.bitmap,
        pages: 1,
    })
}

fn pdf(file: Vec<u8>, number: u32, look: Look) -> Result<Sheet, PageError> {
    let pdf = Pdf::new(file).map_err(|error| match error {
        LoadPdfError::Decryption(_) => PageError::Locked,
        LoadPdfError::Invalid => PageError::Damaged,
    })?;
    let pages = pdf.pages();
    let count = u32::try_from(pages.len()).unwrap_or(u32::MAX);
    let page = pages.get(number as usize).ok_or(PageError::Empty)?;
    let (width, height) = page.render_dimensions();
    let is_size = |side: f32| side.is_finite() && side >= 1.0;
    if !is_size(width) || !is_size(height) {
        return Err(PageError::Empty);
    }
    let scale = scale(width, height, look).ok_or(PageError::TooLong)?;
    let settings = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        // Paper is white.
        bg_color: WHITE,
    };
    let drawn = render(
        page,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &settings,
    );
    let (width, height) = (u32::from(drawn.width()), u32::from(drawn.height()));
    Ok(Sheet {
        bitmap: Bitmap {
            width,
            height,
            rgba: drawn.take_rgba8(ImageAlphaType::Alpha),
        },
        pages: count,
    })
}

/// As wide as the window has room, and less sharp if the page is very long.
/// `None` if nothing would be left of its shorter side.
fn scale(width: f32, height: f32, look: Look) -> Option<f32> {
    let room = clamp(look.width, NARROWEST, WIDEST) * clamp(look.scale, 1.0, 4.0);
    let scale = (room / width).min((MOST_PIXELS / (width * height)).sqrt());
    let scale = scale.min(LONGEST_SIDE / width.max(height));
    (width.min(height) * scale >= 1.0).then_some(scale)
}

/// `None` if it is no text.
fn page_of_text(file: &[u8]) -> Option<String> {
    let start = file.get(..MOST_TEXT).unwrap_or(file);
    let text = decode(start)?;
    let mut lines: Vec<_> = text.lines().take(MOST_LINES + 1).collect();
    let more = lines.len() > MOST_LINES || start.len() < file.len();
    lines.truncate(MOST_LINES);
    let mut page = String::from(
        "<body style='margin:0;padding:24px'><pre style='margin:0;white-space:pre-wrap;\
         overflow-wrap:anywhere;font:13px/20px monospace;color:#171717'>",
    );
    for line in lines {
        for sign in line.chars() {
            match sign {
                '&' => page.push_str("&amp;"),
                '<' => page.push_str("&lt;"),
                '>' => page.push_str("&gt;"),
                sign => page.push(sign),
            }
        }
        page.push('\n');
    }
    if more {
        page.push('…');
    }
    page.push_str("</pre></body>");
    Some(page)
}

fn decode(bytes: &[u8]) -> Option<String> {
    let wide = |bytes: &[u8], read: fn([u8; 2]) -> u16| {
        let units: Vec<_> = bytes.as_chunks().0.iter().map(|two| read(*two)).collect();
        String::from_utf16_lossy(&units)
    };
    let text = match bytes {
        [0xFF, 0xFE, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        bytes => match std::str::from_utf8(bytes) {
            Ok(text) => text.to_owned(),
            // Cut in the middle of a letter.
            Err(error) if error.error_len().is_none() => {
                String::from_utf8_lossy(bytes.get(..error.valid_up_to())?).into_owned()
            }
            // Older programs on Windows. Letters of Western Europe come out right.
            Err(_) => bytes.iter().copied().map(char::from).collect(),
        },
    };
    let odd = |sign: char| sign.is_control() && !matches!(sign, '\n' | '\r' | '\t' | '\u{c}');
    (!text.trim().is_empty() && !text.contains(odd)).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_cannot_bring_its_own_html() {
        let page = page_of_text(b"a <img src=x> & b\nc").unwrap();
        assert!(page.contains("a &lt;img src=x&gt; &amp; b\nc\n"));
        assert!(!page.contains('…'));
    }

    #[test]
    fn a_long_text_is_cut() {
        let page = page_of_text("ü\n".repeat(30_000).as_bytes()).unwrap();
        assert_eq!(page.matches('ü').count(), MOST_LINES);
        assert!(page.contains('…'));
        // One line, cut in the middle of a letter.
        assert!(page_of_text(format!("a{}", "ü".repeat(MOST_TEXT)).as_bytes()).is_some());
    }

    #[test]
    fn old_and_wide_letters_are_read() {
        assert_eq!(decode(b"Gr\xFC\xDFe").as_deref(), Some("Grüße"));
        assert_eq!(decode(b"\xFF\xFEa\0b\0").as_deref(), Some("ab"));
        assert_eq!(decode(b"\xEF\xBB\xBFa").as_deref(), Some("a"));
    }

    #[test]
    fn a_file_with_other_bytes_is_no_text() {
        assert_eq!(decode(b"PK\x03\x04\0\0"), None);
        assert_eq!(decode(b" \n"), None);
    }

    #[test]
    fn a_page_of_any_shape_fits() {
        let look = Look {
            width: 632.0,
            scale: 2.0,
            strip_tracking: false,
        };
        assert_eq!(scale(632.0, 800.0, look), Some(2.0));
        let huge = scale(14_400.0, 14_400.0, look).unwrap();
        assert!(14_400.0 * huge <= 1_265.0);
        let long = scale(100.0, 1_000_000.0, look).unwrap();
        assert!(1_000_000.0 * long <= 16_385.0);
        assert_eq!(scale(1.0, 1e9, look), None);
    }
}
