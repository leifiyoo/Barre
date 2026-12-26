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

/// A light of one color that fades out from its middle.
#[derive(Clone, Copy)]
pub struct Light {
    pub middle: (f32, f32),
    /// How far it reaches, across and down.
    pub reach: (f32, f32),
    pub color: Color,
    pub strength: f32,
}

impl Light {
    fn at(&self, x: f32, y: f32) -> f32 {
        let across = (x - self.middle.0) / self.reach.0.max(1e-3);
        let down = (y - self.middle.1) / self.reach.1.max(1e-3);
        (-(across * across + down * down) * 2.0).exp() * self.strength
    }
}

/// All lights at one place: their colors mixed by how strong they are there,
/// and how much they cover together.
pub fn shine(lights: &[Light], x: f32, y: f32) -> (Color, f32) {
    let mut mixed = [0.0; 3];
    let mut all = 0.0;
    let mut clear = 1.0;
    for light in lights {
        let here = light.at(x, y).clamp(0.0, 1.0);
        for (sum, part) in mixed.iter_mut().zip(light.color) {
            *sum += part * here;
        }
        all += here;
        clear *= 1.0 - here;
    }
    if all <= 0.0 {
        return ([0.0; 3], 0.0);
    }
    (mixed.map(|sum| sum / all), 1.0 - clear)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_is_brightest_in_its_middle_and_pixels_are_blue_first() {
        let light = Light {
            middle: (0.5, 0.5),
            reach: (0.3, 0.3),
            color: color(0x10_20_30),
            strength: 1.0,
        };
        let (_, middle) = shine(&[light], 0.5, 0.5);
        let (mixed, edge) = shine(&[light], 0.9, 0.5);
        assert!(middle > 0.99 && edge < middle && edge > 0.0);
        assert!((mixed[2] - 48.0).abs() < 0.01);
        assert_eq!(shine(&[], 0.0, 0.0).1, 0.0);
        let drawn = pixels(1, 1, |_, _| ([1.0, 2.0, 3.0], 1.0));
        assert_eq!(drawn.get_pixel(0, 0).0, [3, 2, 1, 255]);
    }
}
