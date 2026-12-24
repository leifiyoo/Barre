//! Draws a designed mail into a picture.
//!
//! The page comes from a stranger, so only `barre-worker` runs this. The renderer
//! has no scripts, and `Pictures` is the only thing that it can ask for files.

mod flow;
mod fonts;
mod links;
mod pictures;
mod shown;
mod tables;

use std::collections::HashMap;
use std::sync::Arc;

use anyrender::ImageRenderer;
use anyrender_vello_cpu::VelloCpuImageRenderer;
use barre_mime::{Bitmap, Page};
use blitz_dom::{DocumentConfig, NodeId, UserAgentStylesheet};
use blitz_html::HtmlDocument;
use blitz_traits::shell::{ColorScheme, Viewport};
use parley::FontContext;
use serde::{Deserialize, Serialize};
use thiserror::Error;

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
}

/// 60 MB, which fits through the pipe.
const MOST_PIXELS: f32 = 15_000_000.0;
/// The renderer counts in 16 bits.
const LONGEST_SIDE: f32 = 65_000.0;
/// Below this nobody can read the text.
const LEAST_SCALE: f32 = 0.5;
const NARROWEST: f32 = 280.0;
const WIDEST: f32 = 1_600.0;

/// A style that an element gets, because the renderer would show it wrong.
type Fix = (NodeId, &'static str, String);

/// `pictures` are files by their address in the page.
pub fn draw(html: &str, pictures: HashMap<String, Vec<u8>>, look: Look) -> Result<Page, PageError> {
    let pictures = Arc::new(Pictures::new(pictures));
    let room = clamp(look.width, NARROWEST, WIDEST);
    let fonts = fonts::for_text(html);
    let mut document = lay_out(html, room, &pictures, &fonts);
    let wanted = content_width(&document);
    // Such a mail has a fixed width. All of it gets smaller, like on a phone.
    let width = if wanted > room + 1.0 {
        let width = wanted.min(WIDEST);
        document = lay_out(html, width, &pictures, &fonts);
        width
    } else {
        room
    };
    let missing = missing(&document, &pictures);
    let mut urls = pictures.refused_among(shown::backgrounds(&document));
    for (_, url) in &missing {
        if !urls.contains(url) {
            urls.push(url.clone());
        }
    }
    if show_frames(&mut document, &missing) {
        document.resolve_at_time_origin();
    }
    let height = document.root_element().final_layout().size.height.ceil();
    if height < 1.0 {
        return Err(PageError::Empty);
    }
    let scale = scale(width, height, clamp(look.scale, 1.0, 4.0) * room / width)?;
    let bitmap = paint(&mut document, width, height, scale);
    Ok(Page {
        bitmap,
        width,
        height,
        links: links::all(&document, look.strip_tracking),
        missing: urls,
    })
}

/// Not a number becomes the least.
fn clamp(value: f32, least: f32, most: f32) -> f32 {
    if value.is_nan() {
        least
    } else {
        value.clamp(least, most)
    }
}

fn lay_out(html: &str, width: f32, pictures: &Arc<Pictures>, fonts: &FontContext) -> HtmlDocument {
    let build = |fixes: &[Fix]| {
        let viewport = Viewport::new(width.round() as u32, 800, 1.0, ColorScheme::Light);
        let config = DocumentConfig {
            viewport: Some(viewport),
            ua_stylesheets: vec![
                UserAgentStylesheet::default_sheet(),
                UserAgentStylesheet::parse(flow::RULES),
            ],
            net_provider: Some(pictures.clone()),
            font_ctx: Some(fonts.clone()),
            ..DocumentConfig::default()
        };
        let mut document = HtmlDocument::from_html(html, config);
        tables::share_width(&mut document);
        for (id, name, value) in fixes {
            document.set_style_property(*id, name, value);
        }
        document.resolve_at_time_origin();
        document
    };
    let document = build(&[]);
    let mut fixes = tables::stack(&document);
    fixes.extend(flow::straighten(&document));
    // Only styles from the start reach every box, so it begins again. The same page
    // gets the same nodes.
    match fixes.is_empty() {
        true => document,
        false => build(&fixes),
    }
}

fn content_width(document: &HtmlDocument) -> f32 {
    let layout = document.root_element().final_layout();
    let body = document.query_selector("body").ok().flatten();
    let body = body.and_then(|id| document.get_node(id));
    let inner = body.map_or(0.0, |body| {
        let layout = body.final_layout();
        layout.location.x
            + layout
                .scrollable_overflow_rect
                .right()
                .max(layout.size.width)
    });
    inner.max(layout.scrollable_overflow_rect.right()).ceil()
}

/// Pictures that somebody would see, but that are not here.
fn missing(document: &HtmlDocument, pictures: &Pictures) -> Vec<(NodeId, String)> {
    let images = document.query_selector_all("img[src]").unwrap_or_default();
    let images = images.into_iter().filter_map(|id| {
        let node = document.get_node(id)?;
        let element = node.element_data()?;
        let attribute = |name: &str| {
            let mut all = element.attrs().iter();
            all.find(|one| &*one.name.local == name)
                .map(|one| &*one.value)
        };
        let url = pictures.refused(attribute("src")?)?;
        let seen = shown::is_shown(document, id)
            && !shown::is_pixel(document, id)
            && !barre_mime::is_pixel(attribute);
        seen.then_some((id, url))
    });
    images.collect()
}

/// A missing picture is a gray box of its size, so that the mail keeps its shape.
fn show_frames(document: &mut HtmlDocument, missing: &[(NodeId, String)]) -> bool {
    for (id, _) in missing {
        let Some(place) = document.get_client_bounding_rect(*id) else {
            continue;
        };
        let asked = |name: &str| {
            let element = document.get_node(*id)?.element_data()?;
            let mut all = element.attrs().iter();
            let value = &*all.find(|one| &*one.name.local == name)?.value;
            value.trim().trim_end_matches("px").parse::<f64>().ok()
        };
        let (width, height) = (asked("width"), asked("height"));
        let shrunk = width
            .filter(|&width| width > 0.0)
            .map_or(1.0, |width| place.width / width);
        let height = height.map(|height| height * shrunk.min(1.0));
        document.set_style_property(*id, "background-color", "#EDEDED");
        if place.height < 1.0 {
            // Wide ones are usually banners.
            let height = height.unwrap_or((place.width * 0.4).clamp(0.0, 240.0));
            document.set_style_property(*id, "height", &format!("{height}px"));
        }
    }
    !missing.is_empty()
}

/// Longer pages are drawn less sharp, so that they still fit through the pipe.
fn scale(width: f32, height: f32, wanted: f32) -> Result<f32, PageError> {
    let fits = (MOST_PIXELS / (width * height)).sqrt();
    let scale = wanted.min(fits).min(LONGEST_SIDE / height.max(width));
    match scale >= LEAST_SCALE.min(wanted) {
        true => Ok(scale),
        false => Err(PageError::TooLong),
    }
}

fn paint(document: &mut HtmlDocument, width: f32, height: f32, scale: f32) -> Bitmap {
    let size = |side: f32| ((side * scale).floor() as u32).max(1);
    let (across, down) = (size(width), size(height));
    let mut renderer = VelloCpuImageRenderer::new(across, down);
    let mut rgba = Vec::new();
    let viewport = Viewport::new(across, down, scale, ColorScheme::Light);
    document.set_viewport(viewport);
    document.resolve_at_time_origin();
    renderer.render_to_vec(
        |scene| blitz_paint::paint_scene(scene, document, 1.0, across, down, 0, 0),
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
