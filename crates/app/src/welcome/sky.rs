//! The sky from night to morning, and the grain that lies over the picture.

use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};

use super::clock::{mix, swell};
use crate::ui::glow::{Color, color};

/// Colors from the top down, each with its height, at night and in the morning.
const SKY: [(f32, u32, u32); 5] = [
    (0.0, 0x01080C, 0x06202B),
    (0.3, 0x04161D, 0x0E4A55),
    (0.5, 0x0A2A33, 0x5E9A94),
    (0.62, 0x7A3A2C, 0xF6CFA8),
    (1.0, 0x7A3A2C, 0xFFE4C4),
];
const WARM: u32 = 0xFFB48A;
const EARTH: u32 = 0x062630;

pub fn blend(from: Color, to: Color, part: f32) -> Color {
    let [red, green, blue] = from;
    let [red_to, green_to, blue_to] = to;
    [
        mix(red, red_to, part),
        mix(green, green_to, part),
        mix(blue, blue_to, part),
    ]
}

/// The color at a height from 0 to 1.
pub fn at_height(height: f32, day: f32) -> Color {
    let shade = |night: u32, morning: u32| blend(color(night), color(morning), day);
    let mut last = (0.0, shade(0x01080C, 0x06202B));
    for (place, night, morning) in SKY {
        let here = shade(night, morning);
        if height <= place {
            let part = (height - last.0) / (place - last.0).max(1e-3);
            // Eased, so that no band has an edge.
            let part = part.clamp(0.0, 1.0);
            return blend(last.1, here, part * part * (3.0 - 2.0 * part));
        }
        last = (place, here);
    }
    last.1
}

/// The sky with the light around the sun. Places are parts of the whole card,
/// `shape` is how wide it is for its height.
pub fn sky(day: f32, sun: f32, shape: f32) -> impl Fn(f32, f32) -> Color {
    move |x, y| {
        let across = (x - 0.5) * shape;
        let away = (across * across + (y - sun).powi(2)) / (0.42 * 0.42);
        let lit = blend(at_height(y, day), color(WARM), (-away).exp() * 0.45 * day);
        // Dark behind the hills, or it would shine through at the round corners.
        blend(lit, color(EARTH), swell(y, 0.78, 0.12))
    }
}

/// Fine grain, a pixel of the screen each. It makes the flat colors look
/// printed, and hides the steps between them.
pub fn grain(width: u32, height: u32) -> Arc<RenderImage> {
    let mut state = 0x9E37_79B9_u32;
    let picture = RgbaImage::from_fn(width.clamp(1, 4_096), height.clamp(1, 4_096), |_, _| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let [value, second, ..] = state.to_le_bytes();
        let shade = if value > 127 { 255 } else { 0 };
        image::Rgba([shade, shade, shade, second / 14])
    });
    Arc::new(RenderImage::new(vec![Frame::new(picture)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sky_gets_light_and_has_no_steps() {
        let sum = |height, day| at_height(height, day).iter().sum::<f32>();
        assert!(sum(0.3, 1.0) > sum(0.3, 0.0));
        for step in 0..200_u8 {
            let here = f32::from(step) / 200.0;
            assert!((sum(here, 1.0) - sum(here + 0.005, 1.0)).abs() < 40.0);
        }
    }
}
