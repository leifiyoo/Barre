//! Decides what a reader would see. Links are judged by the same rules, so that a
//! mail cannot show one thing and have another one judged.

use html5ever::tokenizer::Tag;

use super::pieces::{Piece, attribute, is_block};
use super::style::{self, Style};
use crate::text::one_line;

/// Smaller pictures with a description are emoji and icons.
const ICON: f32 = 32.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct Shown {
    hidden: bool,
    invisible: bool,
    tiny: bool,
}

impl Shown {
    pub fn enter(&mut self, tag: &Tag, style: &Style) {
        self.hidden |= style.hidden || attribute(tag, "hidden").is_some();
        self.invisible = style.invisible.unwrap_or(self.invisible);
        self.tiny = style.tiny.unwrap_or(self.tiny);
    }

    pub fn has_text(self) -> bool {
        self.has_pictures() && !self.tiny
    }

    /// The size of text means nothing to a picture.
    pub fn has_pictures(self) -> bool {
        !self.hidden && !self.invisible
    }
}

pub enum Picture {
    /// Shown as its description, inside the text.
    Icon(String),
    Large {
        alt: String,
    },
}

/// The width and height that the mail asks for.
fn size<'a>(
    attribute: &impl Fn(&str) -> Option<&'a str>,
    style: &Style,
) -> (Option<f32>, Option<f32>) {
    let of = |name| attribute(name).and_then(style::pixels);
    (style.width.or(of("width")), style.height.or(of("height")))
}

/// Nobody can see a picture of one or two pixels.
pub fn is_pixel<'a>(attribute: &impl Fn(&str) -> Option<&'a str>) -> bool {
    let style = style::read(attribute("style").unwrap_or_default());
    let (width, height) = size(attribute, &style);
    [width, height]
        .into_iter()
        .flatten()
        .any(|size| size <= 2.0)
}

/// Nothing if nobody can see it. Then it is there to report that the mail was
/// opened.
pub fn picture(tag: &Tag) -> Option<Picture> {
    let of_tag = |name: &str| attribute(tag, name);
    let style = style::read(of_tag("style").unwrap_or_default());
    let (width, height) = size(&of_tag, &style);
    let mut shown = Shown::default();
    shown.enter(tag, &style);
    if is_pixel(&of_tag) || !shown.has_pictures() {
        return None;
    }
    let alt = one_line(attribute(tag, "alt").unwrap_or_default());
    let icon = width.or(height).is_some_and(|size| size <= ICON);
    Some(match icon && !alt.is_empty() {
        true => Picture::Icon(alt),
        false => Picture::Large { alt },
    })
}

#[derive(Default)]
pub struct Inside {
    /// Everything that names the target: texts and descriptions of pictures.
    pub words: String,
    pub has_text: bool,
    /// The description of the first picture.
    pub picture: Option<String>,
}

/// What a link shows, up to its end.
pub fn inside(pieces: &[Piece], mut shown: Shown) -> Inside {
    let mut found = Inside::default();
    let mut outer = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Close => match outer.pop() {
                Some((before, block)) => {
                    shown = before;
                    if block {
                        found.words.push('\n');
                    }
                }
                None => break,
            },
            Piece::Open(tag) => {
                let block = is_block(&tag.name);
                outer.push((shown, block));
                let style = attribute(tag, "style").unwrap_or_default();
                shown.enter(tag, &style::read(style));
                if block {
                    found.words.push('\n');
                }
            }
            Piece::Text(text) if shown.has_text() => {
                found.has_text |= !text.trim().is_empty();
                found.words.push_str(text);
            }
            Piece::Single(_) if !shown.has_pictures() => {}
            Piece::Single(tag) if &*tag.name != "img" => found.words.push('\n'),
            Piece::Single(tag) => match picture(tag) {
                Some(Picture::Icon(alt)) => {
                    found.has_text = true;
                    found.words.push_str(&alt);
                }
                Some(Picture::Large { alt }) => {
                    found.words.push_str(&format!("\n{alt}\n"));
                    found.picture = found.picture.or(Some(alt));
                }
                None => {}
            },
            _ => {}
        }
    }
    found
}
