//! The signature under a new mail. It is written as text with the marks of the
//! composer, or as HTML code. The mail carries its HTML form and the logo.

use std::io::Cursor;

use ammonia::{Builder, UrlRelative};
use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder, ImageFormat, ImageReader};

use crate::DraftFile;
use crate::rich::{self, FORWARDED};

/// A logo goes out with every mail, so it has to stay small.
pub const LARGEST_LOGO: usize = 200 * 1024;
/// The name under which the HTML finds the logo.
pub(crate) const LOGO_ID: &str = "logo";
/// The room the logo gets under a mail, in pixels.
const WIDEST: u32 = 240;
const TALLEST: u32 = 80;
/// The widths a user may choose for the logo, in pixels. Never wider than the
/// picture itself, which would blur it.
pub const NARROWEST_LOGO: u32 = 24;
pub const WIDEST_LOGO: u32 = 480;
/// Stands for a signature without words, so that there is something to delete.
const BARE: &str = "--";

/// A picture for the signature.
pub struct Logo {
    pub file: DraftFile,
    /// How wide it is shown, unless the user chose otherwise.
    pub width: u32,
    /// The size of the picture itself, in pixels.
    pub natural: (u32, u32),
}

impl Logo {
    /// The narrowest and the widest the user may show it.
    pub fn widths(&self) -> (u32, u32) {
        let most = self.natural.0.clamp(1, WIDEST_LOGO);
        (NARROWEST_LOGO.min(most), most)
    }

    /// Whether all frames together have at most `most` pixels. A small GIF can
    /// hold so many that drawing it takes all the memory.
    pub fn draws_within(&self, most: u64) -> bool {
        let pixels = u64::from(self.natural.0) * u64::from(self.natural.1);
        if pixels > most {
            return false;
        }
        if self.file.mime != "image/gif" {
            return true;
        }
        let Ok(gif) = GifDecoder::new(Cursor::new(&self.file.bytes)) else {
            return false;
        };
        // One frame after the other, and no more than would be too many.
        let enough = usize::try_from(most / pixels.max(1)).unwrap_or(usize::MAX);
        let frames = gif.into_frames().take(enough.saturating_add(1)).count();
        frames <= enough
    }

    /// `chosen` kept within [`Self::widths`], or else the usual width. The
    /// height always follows, so the picture keeps its shape.
    pub fn width_for(&self, chosen: Option<u32>) -> u32 {
        let (least, most) = self.widths();
        chosen.map_or(self.width, |width| width.clamp(least, most))
    }
}

/// `None` if `bytes` are no PNG, JPEG or GIF of at most [`LARGEST_LOGO`].
pub fn logo(bytes: &[u8]) -> Option<Logo> {
    if bytes.len() > LARGEST_LOGO {
        return None;
    }
    let format = image::guess_format(bytes).ok()?;
    let (name, mime) = match format {
        ImageFormat::Png => ("logo.png", "image/png"),
        ImageFormat::Jpeg => ("logo.jpg", "image/jpeg"),
        ImageFormat::Gif => ("logo.gif", "image/gif"),
        _ => return None,
    };
    let reader = ImageReader::with_format(Cursor::new(bytes), format);
    let natural = reader.into_dimensions().ok()?;
    let (width, height) = natural;
    if width == 0 || height == 0 {
        return None;
    }
    let fits_height = u64::from(width) * u64::from(TALLEST) / u64::from(height);
    let width = width
        .min(WIDEST)
        .min(u32::try_from(fits_height).unwrap_or(WIDEST));
    Some(Logo {
        file: DraftFile {
            name: name.into(),
            mime: mime.into(),
            bytes: bytes.to_vec(),
        },
        width: width.max(1),
        natural,
    })
}

fn is_html(written: &str) -> bool {
    let tag = written.trim_start().strip_prefix('<');
    tag.is_some_and(|tag| tag.starts_with(|c: char| c.is_ascii_alphabetic() || c == '!'))
        && written.contains('>')
}

/// What the composer puts under a new mail.
pub fn signature_text(written: &str, has_logo: bool) -> String {
    let text = match is_html(written) {
        true => readable(&clean(written)),
        false => written.trim().to_owned(),
    };
    match text.is_empty() && has_logo {
        true => BARE.into(),
        false => text,
    }
}

/// The HTML form of a mail with its signature. `None` if the signature is no
/// longer in the text as it was, or if it has nothing that needs HTML.
///
/// `logo` is the width the logo is shown with, if there is one.
pub fn signed_html(text: &str, written: &str, logo: Option<u32>) -> Option<String> {
    let signature = signature_text(written, logo.is_some());
    let block: Vec<&str> = signature.lines().collect();
    let lines: Vec<&str> = text.lines().collect();
    let start = place(&lines, &block)?;
    let before = lines.get(..start)?.join("\n");
    let after = lines.get(start + block.len()..)?.join("\n");

    let mut html = String::new();
    let mut marked = rich::render(&before, &mut html);
    if is_html(written) {
        html.push_str("<div>");
        html.push_str(&clean(written));
        html.push_str("</div>");
        marked = true;
    } else {
        marked |= rich::render(&signature, &mut html);
    }
    if let Some(width) = logo {
        html.push_str(&format!(
            "<div><img src=\"cid:{LOGO_ID}\" alt=\"\" width=\"{width}\" \
             style=\"max-width:100%;height:auto\"></div>"
        ));
        marked = true;
    }
    marked |= rich::render(&after, &mut html);
    marked.then_some(html)
}

/// The line where the signature starts in the part that the user wrote. Quoted
/// and forwarded text does not count.
fn place(lines: &[&str], block: &[&str]) -> Option<usize> {
    if block.is_empty() {
        return None;
    }
    let own = lines
        .iter()
        .position(|line| line.starts_with('>') || line.trim() == FORWARDED);
    let own = lines.get(..own.unwrap_or(lines.len()))?;
    own.windows(block.len()).rposition(|found| {
        let mut pairs = found.iter().zip(block);
        pairs.all(|(one, other)| one.trim_end() == other.trim_end())
    })
}

/// Signatures are copied from web pages and other programs. Only what belongs
/// in a mail goes out.
fn clean(html: &str) -> String {
    Builder::default()
        .add_tags(["font"])
        .add_generic_attributes([
            "align",
            "bgcolor",
            "border",
            "cellpadding",
            "cellspacing",
            "color",
            "face",
            "height",
            "size",
            "style",
            "valign",
            "width",
        ])
        .url_schemes(["http", "https", "mailto", "tel"].into())
        .url_relative(UrlRelative::Deny)
        .clean(html)
        .to_string()
}

/// The words of cleaned HTML, one line for each block.
fn readable(html: &str) -> String {
    let mut text = String::new();
    let mut rest = html;
    while let Some((before, tagged)) = rest.split_once('<') {
        push_words(before, &mut text);
        let (tag, after) = tag_end(tagged);
        let name = tag.trim_start_matches('/');
        let name = name.split(|c: char| !c.is_ascii_alphanumeric()).next();
        let closing = tag.starts_with('/');
        match name.unwrap_or_default() {
            "br" => text.push('\n'),
            "div" | "p" | "tr" | "li" | "table" | "ul" | "ol" | "blockquote" | "h1" | "h2"
            | "h3" | "h4" | "h5" | "h6"
                if closing || !text.ends_with('\n') =>
            {
                text.push('\n');
            }
            "hr" => text.push_str("\n\n"),
            "td" | "th" if closing => text.push(' '),
            _ => {}
        }
        rest = after;
    }
    push_words(rest, &mut text);
    let mut lines: Vec<&str> = text.lines().map(str::trim).collect();
    lines.dedup_by(|one, other| one.is_empty() && other.is_empty());
    lines.join("\n").trim().to_owned()
}

/// Splits a tag from what follows it. A `>` in quotes does not end it.
fn tag_end(tagged: &str) -> (&str, &str) {
    let mut quoted = false;
    for (place, c) in tagged.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '>' if !quoted => {
                let after = tagged.get(place + 1..).unwrap_or_default();
                return (tagged.get(..place).unwrap_or_default(), after);
            }
            _ => {}
        }
    }
    (tagged, "")
}

/// Line breaks in the source are only spaces. The cleaner writes just these
/// entities.
fn push_words(source: &str, text: &mut String) {
    for c in source.chars() {
        let c = if c.is_ascii_whitespace() { ' ' } else { c };
        if c != ' ' || !text.ends_with([' ', '\n']) && !text.is_empty() {
            text.push(c);
        }
    }
    if source.contains('&') {
        *text = text
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&nbsp;", " ")
            .replace("&amp;", "&");
    }
}

#[cfg(test)]
#[path = "signature_tests.rs"]
mod tests;
