//! Writes a run of glyphs as text of a PDF, with the letters they stand for.

use anyrender::{Glyph, NormalizedCoord, PaintRef};
use krilla::geom::Point;
use krilla::paint::{Fill as PdfFill, FillRule};
use krilla::text::{Font, GlyphId, KrillaGlyph, Tag};
use kurbo::{Affine, Vec2};
use peniko::FontData;
use skrifa::MetadataProvider;

use super::brush;
use super::painter::{Painter, transform};

/// Less of a color than this cannot be seen.
const FAINT: f32 = 0.05;

impl Painter<'_, '_> {
    fn font(&mut self, font: &FontData, coords: &[NormalizedCoord]) -> Option<Font> {
        let key = (font.data.id(), font.index, coords.to_vec());
        let made = self.store.fonts.entry(key).or_insert_with(|| {
            let data = brush::shared(&font.data);
            let face = skrifa::FontRef::from_index(font.data.data(), font.index).ok()?;
            // Variable fonts want the values of their axes back.
            let axes: Vec<_> = face
                .axes()
                .iter()
                .zip(coords)
                .map(|(axis, &coord)| {
                    let part = f32::from(coord) / 16384.0;
                    let base = axis.default_value();
                    let end = match part > 0.0 {
                        true => axis.max_value() - base,
                        false => base - axis.min_value(),
                    };
                    (Tag::new(&axis.tag().to_be_bytes()), base + part * end)
                })
                .collect();
            Font::new_variable(data, font.index, &axes)
        });
        made.clone()
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn text(
        &mut self,
        font: &FontData,
        font_size: f32,
        coords: &[NormalizedCoord],
        brush: PaintRef<'_>,
        brush_alpha: f32,
        at: Affine,
        glyph_transform: Option<Affine>,
        glyphs: impl Iterator<Item = Glyph>,
    ) {
        let through: f32 = self.opacity.iter().product();
        let brush = Self::brush(&brush, None);
        let Some((paint, opacity)) = brush.filter(|(_, opacity)| {
            self.muted == 0 && opacity * brush_alpha * through >= FAINT && font_size > 0.0
        }) else {
            return;
        };
        // Only the glyphs whose middle is on this page, so that none is in the PDF
        // twice.
        let on_page: Vec<Glyph> = glyphs
            .filter(|glyph| {
                let middle = f64::from(glyph.y - font_size * 0.3);
                let place = at * kurbo::Point::new(f64::from(glyph.x), middle);
                (self.shown.y0..self.shown.y1).contains(&place.y)
            })
            .collect();
        let Some(&first) = on_page.first() else {
            return;
        };
        let Some(face) = self.font(font, coords) else {
            return;
        };
        let mut text = String::new();
        let mut list: Vec<KrillaGlyph> = Vec::with_capacity(on_page.len());
        for (index, glyph) in on_page.iter().enumerate() {
            let word = self.words.get(&(font.data.id(), font.index, glyph.id));
            let range = match (word, list.last()) {
                (Some(word), Some(before)) if word.follows => before.text_range.clone(),
                _ => {
                    let start = text.len();
                    text.push_str(word.map_or("", |word| word.text.as_str()));
                    start..text.len()
                }
            };
            let next = on_page.get(index + 1);
            let advance = next.map_or(0.0, |next| (next.x - glyph.x) / font_size);
            // Up is positive in a PDF.
            let rise = (first.y - glyph.y) / font_size;
            list.push(KrillaGlyph::new(
                GlyphId::new(glyph.id),
                advance,
                0.0,
                rise,
                0.0,
                range,
                None,
            ));
        }
        self.surface.push_transform(&transform(at));
        // Slanted letters of a font that has none, about the line they stand on.
        let slant = glyph_transform.map(|slant| {
            let line = Vec2::new(0.0, f64::from(first.y));
            Affine::translate(line) * slant * Affine::translate(-line)
        });
        if let Some(slant) = slant {
            self.surface.push_transform(&transform(slant));
        }
        self.surface.set_stroke(None);
        self.surface.set_fill(Some(PdfFill {
            paint,
            opacity: brush::normal(opacity * brush_alpha),
            rule: FillRule::NonZero,
        }));
        let start = Point::from_xy(first.x, first.y);
        self.surface
            .draw_glyphs(start, &list, face, &text, font_size, false);
        if slant.is_some() {
            self.surface.pop();
        }
        self.surface.pop();
    }
}
