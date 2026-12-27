//! Makes a PDF of a message. Its text stays text, so that it is sharp at any size
//! and can be marked, copied and searched.

mod brush;
mod glyphs;
mod painter;
mod words;

use std::collections::HashMap;

use barre_mime::Slice;
use krilla::Document;
use krilla::geom::{PathBuilder, Rect, Transform};
use krilla::page::PageSettings;
use krilla::paint::FillRule;

use crate::{Look, PageError, pixels, ready};
use painter::{Painter, Store};

/// A4 and the margin around the mail, in points: 15 mm.
const PAGE: (f32, f32) = (595.28, 841.89);
const MARGIN: f32 = 42.52;

/// One picture of the preview, such as the header or the mail.
pub struct Part {
    pub html: String,
    pub pictures: HashMap<String, Vec<u8>>,
}

/// One page for each sheet, cut where the preview cut its pictures. `width` is the
/// width of a sheet in the units of the slices.
pub fn pdf(
    parts: Vec<Part>,
    look: Look,
    width: u32,
    sheets: &[Vec<Slice>],
) -> Result<Vec<u8>, PageError> {
    if sheets.is_empty() || width == 0 {
        return Err(PageError::Empty);
    }
    let mut ready_parts = Vec::with_capacity(parts.len());
    for part in parts {
        ready_parts.push(ready(&part.html, part.pictures, look)?);
    }
    let words: Vec<_> = ready_parts
        .iter()
        .map(|part| words::of(&part.document))
        .collect();
    let mut store = Store::default();
    let mut document = Document::new();
    let settings = PageSettings::from_wh(PAGE.0, PAGE.1).ok_or(PageError::Damaged)?;
    let unit = (PAGE.0 - 2.0 * MARGIN) / width as f32;
    for sheet in sheets {
        let mut page = document.start_page_with(settings.clone());
        let mut surface = page.surface();
        for slice in sheet {
            let part = ready_parts.get_mut(slice.picture).ok_or(PageError::Empty)?;
            let words = words.get(slice.picture).ok_or(PageError::Empty)?;
            let (across, down) = pixels(part.size, part.height);
            let zoom = (PAGE.0 - 2.0 * MARGIN) / across as f32;
            let top = MARGIN + slice.top as f32 * unit;
            let height = slice.height as f32 * unit;
            let mut cut = PathBuilder::new();
            let area = Rect::from_xywh(MARGIN, top, PAGE.0 - 2.0 * MARGIN, height);
            cut.push_rect(area.ok_or(PageError::Damaged)?);
            let cut = cut.finish().ok_or(PageError::Damaged)?;
            surface.push_clip_path(&cut, &FillRule::NonZero);
            let from = slice.from as f32;
            surface.push_transform(&Transform::from_row(
                zoom,
                0.0,
                0.0,
                zoom,
                MARGIN,
                top - from * zoom,
            ));
            let shown = kurbo::Rect::new(
                0.0,
                f64::from(from),
                f64::from(across),
                f64::from(from) + f64::from(slice.rows),
            );
            let mut painter = Painter::new(&mut surface, &mut store, words, shown);
            blitz_paint::paint_scene(&mut painter, &mut part.document, 1.0, across, down, 0, 0);
            painter.finish();
            surface.pop();
            surface.pop();
        }
        surface.finish();
        page.finish();
    }
    document.finish().map_err(|_| PageError::Damaged)
}
