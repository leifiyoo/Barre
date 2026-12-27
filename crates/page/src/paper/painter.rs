//! Takes what the renderer paints and writes it into one page of a PDF.

use std::collections::HashMap;
use std::sync::Arc;

use anyrender::{
    AntiAliasing, BoxShadowKind, Filter, Glyph, GlyphPixelSnap, MaskMode, NonUniformRoundedRect,
    NormalizedCoord, Paint, PaintRef, PaintScene, RenderContext,
};
use krilla::geom::{Path, PathBuilder, Size, Transform};
use krilla::image::Image;
use krilla::paint::{
    Fill as PdfFill, FillRule, LineCap, LineJoin, Stroke as PdfStroke, StrokeDash,
};
use krilla::surface::Surface;
use krilla::text::Font;
use kurbo::{Affine, Cap, Join, PathEl, Rect, Shape, Stroke, Vec2};
use peniko::{BlendMode, Color, Extend, Fill, FontData, ImageBrushRef, StyleRef};

use super::brush;
use super::words::{Key, Word};

/// A small picture repeated over a long mail is not drawn more often than this.
const MOST_TILES: i64 = 400;

/// Fonts and pictures that more than one page uses.
#[derive(Default)]
pub struct Store {
    pub(super) fonts: HashMap<(u64, u32, Vec<i16>), Option<Font>>,
    images: HashMap<u64, Option<Image>>,
}

enum Layer {
    /// So many things were pushed onto the surface.
    Pushed(usize),
    /// A mask. What it holds is not painted.
    Muted,
}

pub struct Painter<'a, 's> {
    pub(super) surface: &'a mut Surface<'s>,
    pub(super) store: &'a mut Store,
    pub(super) words: &'a HashMap<Key, Word>,
    /// What this page shows, in the units of the renderer.
    pub(super) shown: Rect,
    layers: Vec<Layer>,
    pub(super) muted: usize,
    /// How much the layers around let through.
    pub(super) opacity: Vec<f32>,
}

pub(super) fn transform(of: Affine) -> Transform {
    let [a, b, c, d, e, f] = of.as_coeffs();
    Transform::from_row(a as f32, b as f32, c as f32, d as f32, e as f32, f as f32)
}

fn path(shape: &impl Shape) -> Option<Path> {
    let mut path = PathBuilder::new();
    for element in shape.path_elements(0.1) {
        let at = |point: kurbo::Point| (point.x as f32, point.y as f32);
        match element {
            PathEl::MoveTo(to) => path.move_to(at(to).0, at(to).1),
            PathEl::LineTo(to) => path.line_to(at(to).0, at(to).1),
            PathEl::QuadTo(one, to) => path.quad_to(at(one).0, at(one).1, at(to).0, at(to).1),
            PathEl::CurveTo(one, two, to) => {
                path.cubic_to(
                    at(one).0,
                    at(one).1,
                    at(two).0,
                    at(two).1,
                    at(to).0,
                    at(to).1,
                );
            }
            PathEl::ClosePath => path.close(),
        }
    }
    path.finish()
}

fn rule(fill: Fill) -> FillRule {
    match fill {
        Fill::NonZero => FillRule::NonZero,
        Fill::EvenOdd => FillRule::EvenOdd,
    }
}

impl<'a, 's> Painter<'a, 's> {
    pub fn new(
        surface: &'a mut Surface<'s>,
        store: &'a mut Store,
        words: &'a HashMap<Key, Word>,
        shown: Rect,
    ) -> Self {
        Self {
            surface,
            store,
            words,
            shown,
            layers: Vec::new(),
            muted: 0,
            opacity: Vec::new(),
        }
    }

    /// Closes what a broken page left open.
    pub fn finish(mut self) {
        while !self.layers.is_empty() {
            self.pop_layer();
        }
    }

    fn is_off(&self, at: Affine, shape: &impl Shape, more: f64) -> bool {
        let area = at.transform_rect_bbox(shape.bounding_box().inflate(more, more));
        let across = area.x1.min(self.shown.x1) - area.x0.max(self.shown.x0);
        let down = area.y1.min(self.shown.y1) - area.y0.max(self.shown.y0);
        self.muted > 0 || across < 0.0 || down < 0.0
    }

    /// The paint of a color or a gradient, and how much of it shows.
    pub(super) fn brush(
        brush: &PaintRef<'_>,
        brush_transform: Option<Affine>,
    ) -> Option<(krilla::paint::Paint, f32)> {
        let inner = transform(brush_transform.unwrap_or(Affine::IDENTITY));
        match brush {
            Paint::Solid(color) => Some(brush::solid(*color)),
            Paint::Gradient(gradient) => Some(brush::gradient(gradient, inner)),
            _ => None,
        }
    }

    fn picture(
        &mut self,
        fill: Fill,
        at: Affine,
        image: ImageBrushRef<'_>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
    ) {
        let inner = brush_transform.unwrap_or(Affine::IDENTITY);
        let data = image.image;
        let made = self.store.images.entry(data.data.id());
        let Some(made) = made.or_insert_with(|| brush::image(data)).clone() else {
            return;
        };
        let (Some(cut), Some(size)) = (
            path(shape),
            Size::from_wh(data.width as f32, data.height as f32),
        ) else {
            return;
        };
        self.surface.push_transform(&transform(at));
        self.surface.push_clip_path(&cut, &rule(fill));
        self.surface
            .push_opacity(brush::normal(image.sampler.alpha));
        self.surface.push_transform(&transform(inner));
        // Where in the picture the shape begins and ends, for those that repeat.
        let area = inner.inverse().transform_rect_bbox(shape.bounding_box());
        let tiles = |from: f64, to: f64, side: u32, extend: Extend| match extend {
            Extend::Pad => (0, 1),
            _ => {
                let side = f64::from(side.max(1));
                let first = (from / side).floor() as i64;
                (first, ((to / side).ceil() as i64).max(first + 1))
            }
        };
        let (left, right) = tiles(area.x0, area.x1, data.width, image.sampler.x_extend);
        let (top, bottom) = tiles(area.y0, area.y1, data.height, image.sampler.y_extend);
        let count = (right - left).saturating_mul(bottom - top);
        if count <= MOST_TILES {
            for row in top..bottom {
                for column in left..right {
                    let x = column as f32 * data.width as f32;
                    let y = row as f32 * data.height as f32;
                    self.surface
                        .push_transform(&Transform::from_translate(x, y));
                    self.surface.draw_image(made.clone(), size);
                    self.surface.pop();
                }
            }
        }
        for _ in 0..4 {
            self.surface.pop();
        }
    }
}

impl RenderContext for Painter<'_, '_> {}

impl PaintScene for Painter<'_, '_> {
    fn reset(&mut self) {}

    fn push_layer(
        &mut self,
        fill: Fill,
        _: impl Into<BlendMode>,
        alpha: f32,
        transform_of: Affine,
        clip: &impl Shape,
        _: Option<Arc<Filter>>,
        _: Option<Arc<Filter>>,
    ) {
        if self.muted > 0 {
            self.layers.push(Layer::Pushed(0));
            return;
        }
        self.push_clip_layer(fill, transform_of, clip);
        self.surface.push_opacity(brush::normal(alpha));
        if let Some(Layer::Pushed(count)) = self.layers.last_mut() {
            *count += 1;
        }
        self.opacity.push(alpha);
    }

    fn push_clip_layer(&mut self, fill: Fill, transform_of: Affine, clip: &impl Shape) {
        if self.muted > 0 {
            self.layers.push(Layer::Pushed(0));
            return;
        }
        // The path is turned here, because the turn must not stay for what follows.
        let turned = path(clip).and_then(|path| path.transform(transform(transform_of)));
        // Nothing is left of a layer that is cut to nothing.
        let Some(turned) = turned else {
            self.layers.push(Layer::Muted);
            self.muted += 1;
            return;
        };
        self.surface.push_clip_path(&turned, &rule(fill));
        self.layers.push(Layer::Pushed(1));
    }

    fn push_mask_layer(&mut self, _: Fill, _: MaskMode, _: Affine, _: &impl Shape) {
        self.layers.push(Layer::Muted);
        self.muted += 1;
    }

    fn pop_layer(&mut self) {
        match self.layers.pop() {
            Some(Layer::Pushed(count)) => {
                // An opacity was pushed together with its clip.
                if count == 2 {
                    self.opacity.pop();
                }
                for _ in 0..count {
                    self.surface.pop();
                }
            }
            Some(Layer::Muted) => self.muted = self.muted.saturating_sub(1),
            None => {}
        }
    }

    fn stroke<'b>(
        &mut self,
        style: &Stroke,
        at: Affine,
        brush: impl Into<PaintRef<'b>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
        _: AntiAliasing,
    ) {
        if self.is_off(at, shape, style.width) {
            return;
        }
        let brush = Self::brush(&brush.into(), brush_transform);
        let (Some((paint, opacity)), Some(path)) = (brush, path(shape)) else {
            return;
        };
        let line_cap = match style.start_cap {
            Cap::Butt => LineCap::Butt,
            Cap::Round => LineCap::Round,
            Cap::Square => LineCap::Square,
        };
        let line_join = match style.join {
            Join::Miter => LineJoin::Miter,
            Join::Round => LineJoin::Round,
            Join::Bevel => LineJoin::Bevel,
        };
        let dash = (!style.dash_pattern.is_empty()).then(|| StrokeDash {
            array: style.dash_pattern.iter().map(|&one| one as f32).collect(),
            offset: style.dash_offset as f32,
        });
        self.surface.push_transform(&transform(at));
        self.surface.set_fill(None);
        self.surface.set_stroke(Some(PdfStroke {
            paint,
            width: style.width as f32,
            miter_limit: style.miter_limit as f32,
            line_cap,
            line_join,
            opacity: brush::normal(opacity),
            dash,
        }));
        self.surface.draw_path(&path);
        self.surface.pop();
    }

    fn fill<'b>(
        &mut self,
        style: Fill,
        at: Affine,
        brush: impl Into<PaintRef<'b>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
        _: AntiAliasing,
    ) {
        if self.is_off(at, shape, 0.0) {
            return;
        }
        let brush = brush.into();
        if let Paint::Image(image) = brush {
            return self.picture(style, at, image, brush_transform, shape);
        }
        let Some((paint, opacity)) = Self::brush(&brush, brush_transform) else {
            return;
        };
        let Some(path) = path(shape) else {
            return;
        };
        self.surface.push_transform(&transform(at));
        self.surface.set_stroke(None);
        self.surface.set_fill(Some(PdfFill {
            paint,
            opacity: brush::normal(opacity),
            rule: rule(style),
        }));
        self.surface.draw_path(&path);
        self.surface.pop();
    }

    fn draw_glyphs<'b, 's2: 'b>(
        &'s2 mut self,
        font: &'b FontData,
        font_size: f32,
        _: GlyphPixelSnap,
        coords: &'b [NormalizedCoord],
        _: Vec2,
        _: impl Into<StyleRef<'b>>,
        brush: impl Into<PaintRef<'b>>,
        brush_alpha: f32,
        at: Affine,
        glyph_transform: Option<Affine>,
        glyphs: impl Iterator<Item = Glyph> + Clone,
        _: AntiAliasing,
    ) {
        self.text(
            font,
            font_size,
            coords,
            brush.into(),
            brush_alpha,
            at,
            glyph_transform,
            glyphs,
        );
    }

    /// Shadows are left out on paper.
    fn draw_box_shadow(
        &mut self,
        _: Affine,
        _: &NonUniformRoundedRect,
        _: Vec2,
        _: f64,
        _: f64,
        _: Color,
        _: BoxShadowKind,
    ) {
    }
}
