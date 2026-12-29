//! The flowing colors of the card, and how a small picture of them is stretched.

use std::sync::Arc;

use gpui::{Bounds, IntoElement, Pixels, RenderImage, Styled, Window, canvas, point, size};

use super::field::{Ramp, field};
use crate::ui::glow::Glow;

/// How many pixels the colors are computed in, before they are stretched.
pub const COLORS: (u32, u32) = (200, 125);

#[derive(Default)]
pub struct Backdrop {
    ramp: Ramp,
    colors: Glow,
}

impl Backdrop {
    /// The colors as they are at `time`. `shape` is how wide the place is for its height.
    pub fn draw(
        &mut self,
        time: f32,
        shape: f32,
        lean: f32,
        window: &mut Window,
    ) -> Arc<RenderImage> {
        let field = field(time, shape, lean);
        let ramp = &self.ramp;
        let (across, down) = COLORS;
        self.colors.draw(
            (across + 2, down + 2),
            |x, y| (ramp.at(field(inner(x, across), inner(y, down))), 1.0),
            window,
        )
    }
}

/// The colors reach one pixel over the place on each side. Without that, stretching would mix
/// what lies beside them in memory into their edges, and they would fade out there.
pub fn surface(
    colors: Arc<RenderImage>,
    (across, down): (u32, u32),
    round: Pixels,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |card, (), window, _| {
            let over = size(
                card.size.width / across as f32,
                card.size.height / down as f32,
            );
            let picture = Bounds::new(
                point(card.left() - over.width, card.top() - over.height),
                size(
                    card.size.width + over.width * 2.0,
                    card.size.height + over.height * 2.0,
                ),
            );
            // Fails only when the graphics card is gone, and then nothing is drawn at all.
            let _ = window.paint_image(card, picture, round.into(), colors, 0, false);
        },
    )
    .absolute()
    .size_full()
}

/// Where a place in the picture with its edge lies in the picture without.
fn inner(part: f32, pixels: u32) -> f32 {
    let pixels = pixels as f32;
    (part * (pixels + 2.0) - 1.0) / pixels
}
