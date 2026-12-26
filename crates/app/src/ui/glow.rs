//! Soft colored light. GPUI draws no blur, so a small picture is computed and
//! stretched: bigger than it is, every edge in it is soft.

use std::sync::Arc;

use gpui::{RenderImage, Window};
use image::{Frame, RgbaImage};

/// A color as red, green and blue.
pub type Color = [f32; 3];

pub fn color(hex: u32) -> Color {
    let part = |shift: u32| f32::from(((hex >> shift) & 0xff) as u8);
    [part(16), part(8), part(0)]
}

/// Holds the picture on screen, to free it when the next one is drawn.
#[derive(Default)]
pub struct Glow(Option<Arc<RenderImage>>);

impl Glow {
    /// What was drawn last.
    pub fn kept(&self) -> Option<Arc<RenderImage>> {
        self.0.clone()
    }

    /// `shade` gets a place from 0 to 1 in both directions and answers with a
    /// color and how much of it covers what is below.
    pub fn draw(
        &mut self,
        (width, height): (u32, u32),
        shade: impl Fn(f32, f32) -> (Color, f32),
        window: &mut Window,
    ) -> Arc<RenderImage> {
        let picture = Arc::new(RenderImage::new(vec![Frame::new(pixels(
            width, height, shade,
        ))]));
        if let Some(old) = self.0.replace(picture.clone()) {
            // It fails only if the picture is not there any more.
            let _ = window.drop_image(old);
        }
        picture
    }
}

fn pixels(width: u32, height: u32, shade: impl Fn(f32, f32) -> (Color, f32)) -> RgbaImage {
    let part = |at: u32, all: u32| (at as f32 + 0.5) / all as f32;
    RgbaImage::from_fn(width.max(1), height.max(1), |x, y| {
        let ([red, green, blue], alpha) = shade(part(x, width), part(y, height));
        // GPUI reads blue first.
        image::Rgba([byte(blue), byte(green), byte(red), byte(alpha * 255.0)])
    })
}

fn byte(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_are_blue_first() {
        assert_eq!(color(0x10_20_30), [16.0, 32.0, 48.0]);
        let drawn = pixels(1, 1, |_, _| ([1.0, 2.0, 3.0], 1.0));
        assert_eq!(drawn.get_pixel(0, 0).0, [3, 2, 1, 255]);
    }
}
