//! Soft edges of what scrolls, as on a Mac: below, and above once it has moved,
//! the content runs out into what is behind it.

use gpui::{
    App, Bounds, Corners, Hsla, Pixels, ScrollHandle, Window, fill, linear_color_stop,
    linear_gradient, point, px, size,
};

use crate::theme::ActiveLook;

/// How high an edge is, unless something floats over it.
const HIGH: f32 = 32.0;
/// An edge comes over this much scrolling, so that it never jumps into sight.
const COMES: f32 = 24.0;
/// The part of a floating bar that is covered fully, so that the edge starts
/// behind it. What passes there must not compete with the name and the buttons.
const SOLID: f32 = 0.8;

/// What scrolls and what is behind it.
#[derive(Debug, Clone, Copy)]
pub struct Fade {
    /// The color behind.
    under: Hsla,
    /// Of the area, where it ends in a round corner.
    corners: Corners<Pixels>,
    /// The height of a bar that floats over the top.
    bar: Option<Pixels>,
}

impl Fade {
    pub fn into_color(under: Hsla) -> Self {
        Self {
            under: under.alpha(1.0),
            corners: Corners::default(),
            bar: None,
        }
    }

    pub fn corners(self, corners: Corners<Pixels>) -> Self {
        Self { corners, ..self }
    }

    /// A bar floats over the top: the content is covered behind it and comes
    /// out below.
    pub fn under_bar(self, bar: Pixels) -> Self {
        Self {
            bar: Some(bar),
            ..self
        }
    }

    /// Paints over the area, after the content.
    pub fn paint(self, area: Bounds<Pixels>, handle: &ScrollHandle, window: &mut Window, cx: &App) {
        let high = cx.look().size(HIGH);
        let end = handle.max_offset().y.as_f32();
        let above = -handle.offset().y.as_f32();
        let [top, bottom] = strength(above, end);
        let edge = |from: f32, strong: f32| {
            linear_gradient(
                from,
                linear_color_stop(self.under.opacity(strong), 0.0),
                linear_color_stop(self.under.opacity(0.0), 1.0),
            )
        };
        if top > 0.0 {
            let corners = Corners {
                bottom_left: px(0.0),
                bottom_right: px(0.0),
                ..self.corners
            };
            let (covered, fades) = match self.bar {
                Some(bar) => (bar * SOLID, bar * (1.0 - SOLID) + high * 0.75),
                None => (px(0.0), high),
            };
            let mut from = area.origin;
            let mut corners_left = corners;
            if covered > px(0.0) {
                let part = Bounds::new(from, size(area.size.width, covered));
                let color = self.under.opacity(top);
                window.paint_quad(fill(part, color).corner_radii(corners));
                from.y += covered;
                corners_left = Corners::default();
            }
            let part = Bounds::new(from, size(area.size.width, fades));
            window.paint_quad(fill(part, edge(180.0, top)).corner_radii(corners_left));
        }
        if bottom > 0.0 {
            let high = high.min(area.size.height);
            let down = point(px(0.0), area.size.height - high);
            let part = Bounds::new(area.origin + down, size(area.size.width, high));
            let corners = Corners {
                top_left: px(0.0),
                top_right: px(0.0),
                ..self.corners
            };
            window.paint_quad(fill(part, edge(0.0, bottom)).corner_radii(corners));
        }
    }
}

/// How strong the upper and the lower edge are, from 0 to 1. `above` is how far
/// it was scrolled and `end` how far it can be.
fn strength(above: f32, end: f32) -> [f32; 2] {
    [above, end - above].map(|hidden| (hidden / COMES).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edge_shows_only_where_something_is_hidden() {
        // All of it fits.
        assert_eq!(strength(0.0, 0.0), [0.0, 0.0]);
        // At the start only what is below, at the end only what is above.
        assert_eq!(strength(0.0, 500.0), [0.0, 1.0]);
        assert_eq!(strength(500.0, 500.0), [1.0, 0.0]);
        assert_eq!(strength(12.0, 500.0), [0.5, 1.0]);
    }
}
