//! Draws a designed mail or a page of a document into a picture.
//!
//! Both come from a stranger, so only `barre-worker` runs this. The renderer
//! has no scripts, and `Pictures` is the only thing that it can ask for files.

mod bare;
mod document;
mod flow;
mod fonts;
mod letters;
mod links;
mod missing;
mod paper;
mod pictures;
mod room;
mod seen;
mod shown;
mod tables;

use std::collections::HashMap;
use std::sync::Arc;

use anyrender::ImageRenderer;
use anyrender_vello_cpu::VelloCpuImageRenderer;
use barre_mime::{Bitmap, Page};
use blitz_dom::{
    BaseDocument, DocumentConfig, NodeId, QualName, UserAgentStylesheet, local_name, ns,
};
use blitz_html::HtmlDocument;
use blitz_traits::shell::{ColorScheme, Viewport};
use parley::FontContext;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use document::document;
pub use paper::{Part, pdf};
use pictures::Pictures;

/// How a page is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Look {
    /// The space for the page, in its own units.
    pub width: f32,
    /// Pixels for one unit.
    pub scale: f32,
    /// Remove what marketing tools add to links to recognize the reader.
    pub strip_tracking: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum PageError {
    #[error("This message is too long to draw.")]
    TooLong,
    #[error("This message has nothing to draw.")]
    Empty,
    #[error("The parts of this message lie on top of each other.")]
    Tangled,
    #[error("This document has a password.")]
    Locked,
    #[error("This document is damaged.")]
    Damaged,
    #[error("Barre cannot show this kind of file.")]
    Unknown,
}

/// 60 MB, which fits through the pipe.
const MOST_PIXELS: f32 = 15_000_000.0;
/// The renderer counts in 16 bits.
const LONGEST_SIDE: f32 = 58_000.0;
/// Below this nobody can read the text.
const LEAST_SCALE: f32 = 0.5;
const NARROWEST: f32 = 280.0;
const WIDEST: f32 = 1_600.0;
/// The height of the screen that a page is told.
const SCREEN: f32 = 800.0;

/// A style that an element gets, because the renderer would show it wrong.
type Fix = (NodeId, &'static str, String);

/// A page that is laid out and ready to be painted.
struct Ready {
    document: HtmlDocument,
    size: Size,
    height: f32,
    /// Pictures on servers that the page wants and did not get.
    missing: Vec<String>,
}

fn ready(html: &str, pictures: HashMap<String, Vec<u8>>, look: Look) -> Result<Ready, PageError> {
    let source = Source {
        html,
        pictures: Arc::new(Pictures::new(pictures)),
        fonts: fonts::for_text(html),
    };
    let room = clamp(look.width, NARROWEST, WIDEST);
    let mut size = Size {
        width: room,
        scale: clamp(look.scale, 1.0, 4.0),
    };
    let mut document = source.lay_out(size)?;
    let wanted = room::wanted(&document);
    if wanted > room + 1.0 {
        // Such a mail has a fixed width. All of it gets smaller, like on a phone.
        let width = wanted.min(WIDEST);
        size = Size {
            width,
            scale: size.scale * room / width,
        };
        document = source.lay_out(size)?;
    }
    let fits = scale(size, height(&document)?)?;
    if fits < size.scale {
        // A page can ask how sharp the screen is, so what is checked and what is drawn
        // have to be the same.
        size.scale = fits;
        document = source.lay_out(size)?;
    }
    let missing = missing::pictures(&document, &source.pictures);
    let mut wanted = source.pictures.refused_urls();
    let mut urls = shown::backgrounds(&document, &mut wanted);
    for (_, url) in &missing {
        if let Some(url) = wanted.take(url) {
            urls.push(url);
        }
    }
    if missing::show_frames(&mut document, &missing) {
        document.resolve_at_time_origin();
    }
    let height = height(&document)?;
    check_length(size, height)?;
    Ok(Ready {
        document,
        size,
        height,
        missing: urls,
    })
}

/// `pictures` are files by their address in the page.
pub fn draw(html: &str, pictures: HashMap<String, Vec<u8>>, look: Look) -> Result<Page, PageError> {
    let Ready {
        mut document,
        size,
        height,
        missing,
    } = ready(html, pictures, look)?;
    let bitmap = paint(&mut document, size, height, Letters::Drawn);
    let bare = paint(&mut document, size, height, Letters::LeftOut);
    Ok(Page {
        width: size.width,
        height,
        links: links::all(&document, look.strip_tracking).ok_or(PageError::Tangled)?,
        missing,
        lines: letters::lines(&document, &bitmap, &bare, size.scale),
        bitmap,
    })
}

/// The size in pixels of what `paint` draws.
fn pixels(size: Size, height: f32) -> (u32, u32) {
    let pixels = |side: f32| ((side * size.scale).floor() as u32).max(1);
    (pixels(size.width), pixels(height))
}

struct Source<'a> {
    html: &'a str,
    pictures: Arc<Pictures>,
    fonts: FontContext,
}

#[derive(Clone, Copy)]
struct Size {
    width: f32,
    scale: f32,
}

/// Not a number becomes the least.
fn clamp(value: f32, least: f32, most: f32) -> f32 {
    if value.is_nan() {
        least
    } else {
        value.clamp(least, most)
    }
}

impl Source<'_> {
    fn lay_out(&self, size: Size) -> Result<HtmlDocument, PageError> {
        let document = self.build(size, &[]);
        let mut fixes = tables::stack(&document);
        fixes.extend(flow::straighten(&document));
        if fixes.is_empty() {
            return Ok(document);
        }
        // Only styles from the start reach every box, so it begins again. The same
        // page gets the same nodes.
        let document = self.build(size, &fixes);
        match flow::straighten(&document).is_empty() {
            true => Ok(document),
            false => Err(PageError::Tangled),
        }
    }

    fn build(&self, size: Size, fixes: &[Fix]) -> HtmlDocument {
        let side = |units: f32| (units * size.scale).round() as u32;
        let viewport = Viewport::new(
            side(size.width),
            side(SCREEN),
            size.scale,
            ColorScheme::Light,
        );
        let config = DocumentConfig {
            viewport: Some(viewport),
            ua_stylesheets: vec![
                UserAgentStylesheet::default_sheet(),
                UserAgentStylesheet::parse(flow::RULES),
            ],
            net_provider: Some(self.pictures.clone()),
            font_ctx: Some(self.fonts.clone()),
            ..DocumentConfig::default()
        };
        let mut document = HtmlDocument::from_html(self.html, config);
        let shares = tables::share_width(&document);
        apply(&mut document, shares.iter().chain(fixes));
        document.resolve_at_time_origin();
        document
    }
}

/// Written behind the style of the element itself, where nothing in the mail wins
/// over it.
fn apply<'a>(document: &mut HtmlDocument, fixes: impl Iterator<Item = &'a Fix>) {
    let mut styles: HashMap<NodeId, String> = HashMap::new();
    for (id, name, value) in fixes {
        let style = styles.entry(*id).or_insert_with(|| {
            let style = attribute(document, *id, "style").unwrap_or_default();
            // A comment or a bracket that stays open would swallow what follows.
            let open = style.contains("/*") || style.contains(['(', '[', '{', '"', '\'', '\\']);
            if open {
                String::new()
            } else {
                style.to_owned()
            }
        });
        style.push_str(&format!(";{name}:{value} !important"));
    }
    let mut change = document.mutate();
    for (id, style) in styles {
        let name = QualName::new(None, ns!(), local_name!("style"));
        change.set_attribute(id, name, &style);
    }
}

fn attribute<'a>(document: &'a BaseDocument, id: NodeId, name: &str) -> Option<&'a str> {
    let element = document.get_node(id)?.element_data()?;
    let mut all = element.attrs().iter();
    all.find(|one| &*one.name.local == name)
        .map(|one| &*one.value)
}

fn height(document: &HtmlDocument) -> Result<f32, PageError> {
    let height = document.root_element().final_layout().size.height.ceil();
    if height < 1.0 {
        Err(PageError::Empty)
    } else {
        Ok(height)
    }
}

/// Longer pages are drawn less sharp, so that they still fit through the pipe.
fn scale(size: Size, height: f32) -> Result<f32, PageError> {
    let fits = (MOST_PIXELS / (size.width * height)).sqrt();
    let scale = size
        .scale
        .min(fits)
        .min(LONGEST_SIDE / height.max(size.width));
    match scale >= LEAST_SCALE.min(size.scale) {
        true => Ok(scale),
        false => Err(PageError::TooLong),
    }
}

/// Gray boxes can make it a little longer than it was.
fn check_length(size: Size, height: f32) -> Result<(), PageError> {
    match scale(size, height * 0.9)? < size.scale {
        true => Err(PageError::TooLong),
        false => Ok(()),
    }
}

#[derive(Clone, Copy)]
enum Letters {
    Drawn,
    /// All else as it is, to tell what the letters change.
    LeftOut,
}

fn paint(document: &mut HtmlDocument, size: Size, height: f32, letters: Letters) -> Bitmap {
    let (across, down) = pixels(size, height);
    let mut renderer = VelloCpuImageRenderer::new(across, down);
    let mut rgba = Vec::new();
    renderer.render_to_vec(
        |scene| match letters {
            Letters::Drawn => blitz_paint::paint_scene(scene, document, 1.0, across, down, 0, 0),
            Letters::LeftOut => {
                let scene = &mut bare::Bare(scene);
                blitz_paint::paint_scene(scene, document, 1.0, across, down, 0, 0);
            }
        },
        &mut rgba,
    );
    // Only what the mail leaves open, and paper is white.
    for [red, green, blue, alpha] in rgba.as_chunks_mut().0 {
        if *alpha < 255 {
            let clear = 255 - *alpha;
            *red = red.saturating_add(clear);
            *green = green.saturating_add(clear);
            *blue = blue.saturating_add(clear);
            *alpha = 255;
        }
    }
    Bitmap {
        width: across,
        height: down,
        rgba,
    }
}
