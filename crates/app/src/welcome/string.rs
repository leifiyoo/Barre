//! The string of light. It swings where the music strikes it and is as long as
//! the horizon when that opens.

use std::f32::consts::{PI, TAU};

use gpui::{Hsla, PathBuilder, Pixels, Window, point, px};

use super::clock::{OPEN, PLUCKS, ease, swell};
use crate::ui::glow::{Color, color};

/// How much of its length is there after each stroke.
const LENGTHS: [f32; 5] = [0.16, 0.3, 0.46, 0.6, 0.74];
const LIGHT: u32 = 0xFFF1DC;
const EMBER: u32 = 0xFF6A3D;

/// From 0 to 1, the whole horizon.
pub fn length(time: f32) -> f32 {
    let mut all = 0.0;
    let mut before = 0.0;
    for (pluck, length) in PLUCKS.into_iter().zip(LENGTHS) {
        all += (length - before) * ease(time, pluck, 0.9);
        before = length;
    }
    all + (1.0 - before) * swell(time, OPEN - 0.35, 0.45)
}

/// How far it is from rest at a place from 0 to 1, in parts of its swing.
pub fn swing(time: f32, place: f32) -> f32 {
    let mut all = 0.0;
    for (at, pluck) in (1_u8..).zip(PLUCKS) {
        let since = time - pluck;
        if since <= 0.0 {
            continue;
        }
        // Each stroke adds a shape with one more knot, up to three.
        let knots = f32::from((at - 1) % 3 + 1);
        let beat = (TAU * (3.1 + 0.9 * knots) * since).sin();
        let fall = (-since * 2.6).exp() * (since / 0.03).min(1.0);
        all += (PI * knots * place).sin() * beat * fall / knots.sqrt();
    }
    all
}

/// How bright its light is: it flares with every stroke.
pub fn flare(time: f32) -> f32 {
    let strokes = PLUCKS.into_iter().filter(|pluck| *pluck <= time);
    let last = strokes.map(|pluck| (-(time - pluck) * 3.0).exp());
    ease(time, PLUCKS.first().copied().unwrap_or(0.0), 0.3)
        * (0.45 + 0.55 * last.fold(0.0, f32::max))
}

/// The soft light around it, in a picture as wide as the string.
pub fn halo(x: f32, y: f32) -> (Color, f32) {
    let along = (1.0 - (x * 2.0 - 1.0).powi(2)).max(0.0);
    let away = (y * 2.0 - 1.0).abs();
    // Nothing may reach the edge of the picture.
    let edge = (1.0 - away).clamp(0.0, 1.0);
    let light = (-away * 7.0).exp() * along * edge;
    (color(EMBER), light)
}

/// Draws the string itself: thin, and thinner to its ends.
pub fn paint(middle: (f32, f32), width: f32, time: f32, shown: f32, window: &mut Window) {
    let swing_by = (width * 0.05).min(34.0) * (1.0 - swell(time, OPEN - 0.3, 0.3));
    let at = |place: f32, side: f32| {
        let thick = 1.5 * (PI * place).sin().max(0.0).sqrt() + 0.15;
        point(
            px(middle.0 + (place - 0.5) * width),
            px(middle.1 + swing(time, place) * swing_by + thick * side),
        )
    };
    ribbon(at, gpui::rgb(LIGHT).into(), shown, window);
}

const STEPS: u16 = 120;

fn ribbon(
    at: impl Fn(f32, f32) -> gpui::Point<Pixels>,
    light: Hsla,
    shown: f32,
    window: &mut Window,
) {
    let part = |step: u16| f32::from(step) / f32::from(STEPS);
    let mut path = PathBuilder::fill();
    path.move_to(at(0.0, -1.0));
    (1..=STEPS).for_each(|step| path.line_to(at(part(step), -1.0)));
    (0..=STEPS)
        .rev()
        .for_each(|step| path.line_to(at(part(step), 1.0)));
    path.close();
    // A path that cannot be built is a string too short to see.
    if let Ok(path) = path.build() {
        window.paint_path(path, light.opacity(shown));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_grows_to_the_horizon_and_its_ends_stay() {
        assert_eq!(length(0.0), 0.0);
        assert!((length(OPEN + 1.0) - 1.0).abs() < 1e-4);
        assert!(length(1.5) < length(2.4) && length(2.4) < length(3.6));
        for time in [1.0, 2.0, 3.5] {
            assert!(swing(time, 0.0).abs() < 1e-4 && swing(time, 1.0).abs() < 1e-4);
        }
        assert_eq!(swing(0.5, 0.5), 0.0);
        assert_eq!(flare(0.0), 0.0);
        assert_eq!(halo(0.5, 0.0).1, 0.0);
    }
}
