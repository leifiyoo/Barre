//! Walks through cleaned HTML and collects blocks.

use html5ever::tokenizer::Tag;

use super::frames::{Frames, Kind};
use super::pieces::{self, Piece, attribute, is_block};
use super::shown::{self, Picture, Shown};
use super::style::Style;
use super::table::Table;
use super::{HtmlOptions, links, style};
use crate::text::{Line, cut_note};
use crate::{Block, ImageRef, Link, Span};

/// A link is repeated for each change of the look inside it. Links beyond this
/// many bytes stay text.
const MOST_LINKS: usize = 1024 * 1024;

/// How text looks at one place.
#[derive(Debug, Clone, Default)]
struct Look {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    code: bool,
    shown: Shown,
    preformatted: bool,
    /// Keeps the line breaks of the text.
    breaks: bool,
    heading: Option<u8>,
    link: Option<Link>,
}

struct Open {
    /// What to go back to at the end of the tag.
    look: Look,
    frame: bool,
    block: bool,
    /// The text for a link that has only a picture.
    instead: Option<String>,
    /// Goes behind a link in preformatted text, which has no links.
    address: Option<String>,
}

struct Builder<'a> {
    options: &'a HtmlOptions,
    look: Look,
    open: Vec<Open>,
    frames: Frames,
    line: Line,
    link_bytes: usize,
}

/// `cut` says that the end of the mail is already missing.
pub fn build(html: &str, cut: bool, options: &HtmlOptions) -> Vec<Block> {
    let mut builder = Builder {
        options,
        look: Look::default(),
        open: Vec::new(),
        frames: Frames::default(),
        line: Line::default(),
        link_bytes: 0,
    };
    let pieces = pieces::split(html);
    for (place, piece) in pieces.list.iter().enumerate() {
        match piece {
            Piece::Open(tag) => {
                let inside = pieces.list.get(place + 1..).unwrap_or_default();
                builder.start(tag, inside);
            }
            Piece::Close => builder.end(),
            Piece::Single(tag) => builder.single(tag),
            Piece::Text(text) => builder.text(text),
        }
    }
    while !builder.open.is_empty() {
        builder.end();
    }
    builder.flush();
    if cut || pieces.cut {
        builder.frames.push(cut_note());
    }
    builder.frames.finish()
}

impl Builder<'_> {
    fn start(&mut self, tag: &Tag, inside: &[Piece]) {
        let name = &*tag.name;
        let before = self.look.clone();
        let block = is_block(name);
        if block {
            self.flush();
        }
        let look = &mut self.look;
        match name {
            "b" | "strong" | "th" => look.bold = true,
            "i" | "em" | "cite" => look.italic = true,
            "u" | "ins" => look.underline = true,
            "s" | "strike" | "del" => look.strike = true,
            "code" | "kbd" | "samp" | "tt" => look.code = true,
            "pre" => look.preformatted = true,
            _ => {}
        }
        if let Some(level) = name.strip_prefix('h').and_then(|level| level.parse().ok()) {
            look.heading = Some(level);
        }
        if let Some(style) = attribute(tag, "style") {
            let style = style::read(style);
            look.shown.enter(tag, &style);
            look.breaks = style.breaks.unwrap_or(look.breaks);
            look.bold = style.bold.unwrap_or(look.bold);
            look.italic = style.italic.unwrap_or(look.italic);
            look.underline |= style.underline;
            look.strike |= style.strike;
        } else {
            look.shown.enter(tag, &Style::default());
        }
        let mut instead = None;
        let mut address = None;
        if name == "a" {
            let inside = shown::inside(inside, self.look.shown);
            let href = attribute(tag, "href").unwrap_or_default();
            self.look.link = links::link(href, &inside.words, self.options.strip_tracking);
            if let Some(link) = &self.look.link {
                if !inside.has_text {
                    let named = inside.picture.filter(|alt| !alt.is_empty());
                    instead = Some(named.unwrap_or_else(|| link.host.clone()));
                }
                let known = link.url.trim_start_matches("mailto:").trim_end_matches('/');
                let named = inside.words.contains(known);
                address = (self.look.preformatted && !named).then(|| format!(" <{}>", link.url));
            }
        }
        let kind = match name {
            "blockquote" => Some(Kind::Quote),
            "ul" | "ol" => Some(Kind::List {
                ordered: name == "ol",
                items: Vec::new(),
            }),
            "li" => Some(Kind::Item),
            "table" => Some(Kind::Table(Table {
                layout: attribute(tag, "role") == Some("presentation"),
                ..Table::default()
            })),
            "tr" => Some(Kind::Row(Vec::new())),
            "td" | "th" => Some(Kind::Cell {
                header: name == "th",
            }),
            _ => None,
        };
        let frame = kind.is_some_and(|kind| self.frames.open(kind));
        self.open.push(Open {
            look: before,
            frame,
            block,
            instead,
            address,
        });
    }

    fn end(&mut self) {
        let Some(tag) = self.open.pop() else {
            return;
        };
        if let Some(text) = tag.instead
            && self.look.shown.has_pictures()
        {
            self.flush();
            self.push_text(&text);
            self.flush();
        }
        if let Some(address) = tag.address
            && self.look.shown.has_text()
        {
            self.push_text(&address);
        }
        if tag.block {
            self.flush();
        }
        self.look = tag.look;
        if tag.frame {
            self.frames.close();
        }
    }

    fn single(&mut self, tag: &Tag) {
        match &*tag.name {
            _ if !self.look.shown.has_pictures() => {}
            "br" if self.look.preformatted => self.line.push_exact("\n", &Span::default()),
            "br" if self.line.ends_with_break() => self.flush(),
            "br" => self.line.push_break(),
            "hr" => {
                self.flush();
                self.frames.push(Block::Rule);
            }
            _ => self.picture(tag),
        }
    }

    fn picture(&mut self, tag: &Tag) {
        let alt = match shown::picture(tag) {
            Some(Picture::Icon(alt)) => return self.push_text(&alt),
            Some(Picture::Large { alt }) => alt,
            None => return,
        };
        // Also without a picture to show, because links are judged as if it ended
        // the line.
        self.flush();
        let source = attribute(tag, "src").unwrap_or_default();
        let scheme = source.split_once(':');
        let own = scheme.filter(|(scheme, _)| scheme.eq_ignore_ascii_case("cid"));
        let image = if let Some((_, id)) = own {
            let part = self.options.parts.get(&id.replace("%40", "@"));
            part.map(|part| ImageRef::Inline { part: *part })
        } else {
            links::link(source, "", false)
                .filter(|link| !link.url.starts_with("mailto:"))
                .map(|link| ImageRef::Remote { url: link.url, alt })
        };
        if let Some(image) = image {
            self.frames.push(Block::Image(image));
        }
    }

    fn text(&mut self, text: &str) {
        if self.look.shown.has_text() {
            self.push_text(text);
        }
    }

    fn push_text(&mut self, text: &str) {
        let look = &self.look;
        let link = look.link.clone().filter(|link| {
            self.link_bytes += link.url.len() + link.host.len();
            self.link_bytes <= MOST_LINKS
        });
        let span = Span {
            text: String::new(),
            bold: look.bold,
            italic: look.italic,
            underline: look.underline,
            strike: look.strike,
            code: look.code,
            link,
        };
        if look.preformatted || look.breaks {
            self.line.push_exact(text, &span);
        } else {
            self.line.push(text, &span);
        }
    }

    /// Ends the paragraph.
    fn flush(&mut self) {
        let line = std::mem::take(&mut self.line);
        if self.look.preformatted {
            let text = line.into_text();
            if !text.trim().is_empty() {
                self.frames
                    .push(Block::Code(text.trim_matches('\n').to_owned()));
            }
            return;
        }
        let spans = line.into_spans();
        if spans.is_empty() {
            return;
        }
        self.frames.push(match self.look.heading {
            Some(level) => Block::Heading(level, spans),
            None => Block::Paragraph(spans),
        });
    }
}
