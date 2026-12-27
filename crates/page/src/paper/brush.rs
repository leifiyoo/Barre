//! Colors, gradients and pictures of the renderer as those of a PDF.

use std::sync::Arc;

use krilla::color::{Color, rgb};
use krilla::geom::Transform;
use krilla::image::Image;
use krilla::num::NormalizedF32;
use krilla::paint::{LinearGradient, Paint, RadialGradient, SpreadMethod, Stop};
use peniko::{Extend, Gradient, GradientKind, ImageAlphaType, ImageData, ImageFormat};

pub fn normal(value: f32) -> NormalizedF32 {
    NormalizedF32::new(value.clamp(0.0, 1.0)).unwrap_or(NormalizedF32::ONE)
}

/// The color and how much of it shows.
pub fn solid(color: peniko::Color) -> (Paint, f32) {
    let [red, green, blue, alpha] = color.to_rgba8().to_u8_array();
    (
        rgb::Color::new(red, green, blue).into(),
        f32::from(alpha) / 255.0,
    )
}

fn stops(gradient: &Gradient) -> Vec<Stop> {
    let stops = gradient.stops.iter();
    stops
        .map(|stop| {
            let color = stop.color.to_alpha_color::<peniko::color::Srgb>();
            let [red, green, blue, alpha] = color.to_rgba8().to_u8_array();
            Stop {
                offset: normal(stop.offset),
                color: Color::from(rgb::Color::new(red, green, blue)),
                opacity: normal(f32::from(alpha) / 255.0),
            }
        })
        .collect()
}

/// A sweep, which mails do not use, becomes its first color.
pub fn gradient(gradient: &Gradient, transform: Transform) -> (Paint, f32) {
    let spread_method = match gradient.extend {
        Extend::Pad => SpreadMethod::Pad,
        Extend::Repeat => SpreadMethod::Repeat,
        Extend::Reflect => SpreadMethod::Reflect,
    };
    let paint = match gradient.kind {
        GradientKind::Linear(line) => LinearGradient {
            x1: line.start.x as f32,
            y1: line.start.y as f32,
            x2: line.end.x as f32,
            y2: line.end.y as f32,
            transform,
            spread_method,
            stops: stops(gradient),
            anti_alias: true,
        }
        .into(),
        GradientKind::Radial(circle) => RadialGradient {
            fx: circle.start_center.x as f32,
            fy: circle.start_center.y as f32,
            fr: circle.start_radius,
            cx: circle.end_center.x as f32,
            cy: circle.end_center.y as f32,
            cr: circle.end_radius,
            transform,
            spread_method,
            stops: stops(gradient),
            anti_alias: true,
        }
        .into(),
        GradientKind::Sweep(_) => {
            let first = gradient.stops.first();
            return solid(first.map_or(peniko::Color::TRANSPARENT, |stop| {
                stop.color.to_alpha_color()
            }));
        }
    };
    (paint, 1.0)
}

/// `None` if the bytes do not fill the picture.
pub fn image(data: &ImageData) -> Option<Image> {
    let bytes = data.data.data();
    let needed = (data.width as usize)
        .checked_mul(data.height as usize)?
        .checked_mul(4)?;
    let mut rgba = bytes.get(..needed)?.to_vec();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        if matches!(data.format, ImageFormat::Bgra8) {
            pixel.swap(0, 2);
        }
        if matches!(data.alpha_type, ImageAlphaType::AlphaPremultiplied) {
            let alpha = u32::from(pixel[3].max(1));
            for color in pixel.iter_mut().take(3) {
                *color = (u32::from(*color) * 255 / alpha).min(255) as u8;
            }
        }
    }
    (data.width > 0 && data.height > 0).then(|| Image::from_rgba8(rgba, data.width, data.height))
}

/// The bytes of a font or a picture, which the renderer shares.
pub fn shared(blob: &peniko::Blob<u8>) -> krilla::Data {
    let (data, _) = blob.clone().into_raw_parts();
    let data: Arc<dyn AsRef<[u8]> + Send + Sync> = data;
    data.into()
}
