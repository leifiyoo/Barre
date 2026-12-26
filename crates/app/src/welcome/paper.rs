//! What the envelope is made of. GPUI draws no such shapes, so each piece is drawn once, for
//! the pixels of this screen, and is only moved after that.

use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};

use super::clock::mix;
use super::envelope::{FLAP, HIGH, WIDE};
use crate::ui::glow::{Color, color};

/// Where the pocket is lowest, below the upper edge.
const NOTCH: f32 = 146.0;
/// The corners of the envelope. The flap begins beside them.
const ROUND: f32 = 16.0;
/// How soft the tips are.
const TIP: f32 = 46.0;
/// How far the shadow reaches around the envelope.
pub const SPREAD: f32 = 90.0;

/// The sides, from the top down.
const SIDE: u32 = 0xC9D9FF;
const SIDE_LOW: u32 = 0xE3ECFF;
/// The lower part, from its tip down.
const LOWER: u32 = 0xF6F9FF;
const LOWER_LOW: u32 = 0xDCE7FF;
/// The flap, from the fold to its tip.
const FLAP_TOP: u32 = 0xDDE8FF;
const FLAP_LOW: u32 = 0xFBFCFF;
const FLAP_TIP: u32 = 0xFFD3BF;
/// The open flap from inside, from its tip to the fold.
const LINING: u32 = 0x3B74FF;
const LINING_LOW: u32 = 0x1B46D8;
/// Deep in the envelope, and in every fold.
const INSIDE: u32 = 0x0C1A5E;
const WARM: u32 = 0xFFB08A;

pub type Piece = Arc<RenderImage>;

/// From back to front.
pub struct Paper {
    pub shadow: Piece,
    pub back: Piece,
    /// The open flap from inside, pointing up, and its shade while it turns.
    pub lining: Piece,
    pub lining_shade: Piece,
    pub pocket: Piece,
    /// The light from inside on the edge of the pocket.
    pub light: Piece,
    /// The shadow of the flap on the pocket.
    pub cast: Piece,
    pub flap: Piece,
    pub flap_shine: Piece,
}

impl Paper {
    /// `scale` is how many pixels of the screen one unit has. Takes a moment, so it does not
    /// belong on the thread of the window.
    pub fn new(scale: f32) -> Self {
        let whole = |shade: fn(f32, f32) -> (Color, f32)| piece((WIDE, HIGH), scale, 0.036, shade);
        let turned = |shade: fn(f32, f32) -> (Color, f32)| piece((WIDE, FLAP), scale, 0.036, shade);
        Self {
            shadow: piece(
                (WIDE + SPREAD * 2.0, HIGH + SPREAD * 2.0),
                scale,
                0.0,
                shadow,
            ),
            back: whole(back),
            lining: turned(lining),
            lining_shade: turned(|x, y| ([0.0; 3], cover(triangle(x, FLAP - y)))),
            pocket: whole(pocket),
            light: whole(light),
            cast: whole(cast),
            flap: turned(flap),
            flap_shine: turned(|x, y| ([255.0; 3], cover(triangle(x, y)))),
        }
    }
}

/// `shade` gets a place, `x` from the middle and `y` from above, and answers with a color
/// and how much of it covers what is below.
fn piece(
    (wide, high): (f32, f32),
    scale: f32,
    grain: f32,
    shade: fn(f32, f32) -> (Color, f32),
) -> Piece {
    let pixels = |length: f32| ((length * scale).round() as u32).clamp(1, 4_096);
    let (across, down) = (pixels(wide), pixels(high));
    let mut state = 0x9E37_79B9_u32;
    let picture = RgbaImage::from_fn(across, down, |x, y| {
        let part = |at: u32, all: u32| (at as f32 + 0.5) / all as f32;
        let (color, alpha) = shade((part(x, across) - 0.5) * wide, part(y, down) * high);
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let sum: f32 = state.to_le_bytes().into_iter().map(f32::from).sum();
        let grain = (sum - 510.0) / 148.0 * grain * 128.0;
        let [red, green, blue] = color.map(|value| (value + grain).round().clamp(0.0, 255.0) as u8);
        // GPUI reads blue first.
        image::Rgba([blue, green, red, (alpha * 255.0).round() as u8])
    });
    Arc::new(RenderImage::new(vec![Frame::new(picture)]))
}

fn blend(from: Color, to: Color, part: f32) -> Color {
    let [red, green, blue] = from;
    let [red_to, green_to, blue_to] = to;
    let part = part.clamp(0.0, 1.0);
    // Mixed as light, or blue would turn gray on its way to peach.
    let light = |from: f32, to: f32| mix(from.powf(2.2), to.powf(2.2), part).powf(1.0 / 2.2);
    [
        light(red, red_to),
        light(green, green_to),
        light(blue, blue_to),
    ]
}

/// 0 up to `from`, 1 after `to`, soft at both ends.
fn soft(value: f32, from: f32, to: f32) -> f32 {
    let part = ((value - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// How much of a pixel lies inside, for its distance to the edge.
fn cover(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

/// How far a place is outside of the envelope. Below 0 it is inside.
fn body(x: f32, y: f32) -> f32 {
    let (x, y) = (
        x.abs() - WIDE / 2.0 + ROUND,
        (y - HIGH / 2.0).abs() - HIGH / 2.0 + ROUND,
    );
    x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - ROUND
}

/// The same for a wedge that is `half` wide on each side at the top and points down to
/// `deep`, with a soft tip.
fn wedge(x: f32, y: f32, half: f32, deep: f32) -> f32 {
    let side = |x: f32| (x * deep + y * half - half * deep) / half.hypot(deep);
    let (one, other) = (side(x), side(-x));
    let near = (1.0 - (one - other).abs() / TIP).max(0.0);
    one.max(other) + near * near * TIP / 4.0
}

/// The flap. Its tip is softened, so it aims a little lower.
fn triangle(x: f32, y: f32) -> f32 {
    wedge(x, y, WIDE / 2.0 - ROUND, FLAP + 16.0)
}

fn notch(x: f32, y: f32) -> f32 {
    wedge(x, y, WIDE / 2.0 - ROUND, NOTCH + 14.0)
}

/// A thin bright line just inside of an edge, as cut paper has it.
fn rim(distance: f32) -> f32 {
    (-(distance + 1.0).powi(2) / 1.2).exp()
}

fn shadow(x: f32, y: f32) -> (Color, f32) {
    let y = y - SPREAD;
    let far = body(x, y - 22.0).max(-30.0);
    let near = body(x, y - 5.0).max(0.0);
    let wide = 1.0 - soft(far, -30.0, 66.0);
    ([0.0, 2.0, 14.0], 0.42 * wide + 0.22 * (-near / 7.0).exp())
}

fn back(x: f32, y: f32) -> (Color, f32) {
    let shade = blend(color(INSIDE), color(LINING_LOW), 0.35 * soft(y, 130.0, 0.0));
    (shade, cover(body(x, y)))
}

fn lining(x: f32, y: f32) -> (Color, f32) {
    let distance = triangle(x, FLAP - y);
    let shade = blend(color(LINING), color(LINING_LOW), y / FLAP);
    // It is a little darker in the fold.
    let shade = blend(shade, color(INSIDE), 0.5 * soft(y, FLAP - 40.0, FLAP));
    (
        blend(shade, color(FLAP_LOW), 0.6 * rim(distance)),
        cover(distance),
    )
}

fn pocket(x: f32, y: f32) -> (Color, f32) {
    // The sides are folded in first, the lower part lies over them.
    let fold = wedge(x, HIGH - y, WIDE / 2.0 - 6.0, HIGH - NOTCH + 26.0);
    let sides = blend(color(SIDE), color(SIDE_LOW), soft(y, 0.0, 190.0));
    let sides = blend(sides, color(INSIDE), 0.3 * (-fold.max(0.0) / 13.0).exp());
    let lower = blend(color(LOWER), color(LOWER_LOW), soft(y, NOTCH, HIGH));
    let lower = blend(lower, [255.0; 3], 0.22 * rim(fold));
    let open = notch(x, y);
    let shade = blend(sides, lower, cover(fold));
    let shade = blend(shade, [255.0; 3], 0.45 * rim(-open));
    (shade, cover(body(x, y).max(-open)))
}

fn light(x: f32, y: f32) -> (Color, f32) {
    let open = notch(x, y).max(0.0);
    let there = 0.8 * (-open / 5.0).exp() + 0.14 * (-open / 34.0).exp();
    (color(WARM), there.min(1.0) * pocket(x, y).1)
}

fn cast(x: f32, y: f32) -> (Color, f32) {
    let away = triangle(x, y - 5.0).max(-14.0);
    let there = (1.0 - soft(away, -14.0, 20.0)) * cover(body(x, y));
    // It is pushed down as the flap lifts, and must not end in a line at its top.
    let there = there * soft(y, 0.0, 46.0);
    ([3.0, 10.0, 60.0], there)
}

fn flap(x: f32, y: f32) -> (Color, f32) {
    let distance = triangle(x, y);
    let shade = blend(color(FLAP_TOP), color(FLAP_LOW), soft(y, 0.0, FLAP * 0.72));
    let shade = blend(shade, color(FLAP_TIP), soft(y, FLAP * 0.52, FLAP));
    (
        blend(shade, [255.0; 3], 0.7 * rim(distance)),
        cover(distance),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flap_closes_the_envelope() {
        for step in 0..=20_u8 {
            let x = (f32::from(step) / 10.0 - 1.0) * (WIDE / 2.0 - ROUND - 8.0);
            for y in (1..150_u8).map(f32::from) {
                let open = notch(x, y) < 0.0;
                assert!(!open || triangle(x, y) < 0.0, "{x} {y}");
            }
        }
        assert!(triangle(0.0, FLAP - 2.0) < 0.0 && triangle(0.0, FLAP + 2.0) > 0.0);
        assert!(notch(0.0, NOTCH - 2.0) < 0.0 && notch(0.0, NOTCH + 2.0) > 0.0);
    }

    #[test]
    fn pieces_have_the_pixels_of_the_screen() {
        let paper = Paper::new(0.5);
        let size = |piece: &Piece| {
            let size = piece.size(0);
            (size.width.0, size.height.0)
        };
        assert_eq!(size(&paper.pocket), (228, 150));
        assert_eq!(size(&paper.flap), (228, 94));
    }
}
