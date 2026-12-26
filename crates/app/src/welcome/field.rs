//! The colors that flow behind the words, and the grain that lies over them.

use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};

use super::clock::{OPEN, PLUCKS, mix, swell};
use crate::ui::glow::{Color, color};

/// From the calm parts to the bright ones.
const RAMP: [(f32, u32); 7] = [
    (0.0, NIGHT),
    (0.2, 0x1027A8),
    (0.42, 0x2F6BFF),
    (0.6, 0x9CC4FF),
    (0.7, 0xFFD9C9),
    (0.84, 0xFF6B40),
    (1.0, 0xC71F0C),
];
pub const NIGHT: u32 = 0x070B1E;
const STEPS: u8 = u8::MAX;

/// Where each stroke of the piano lights up the dark, as parts of the card, and how
/// far.
const POOLS: [(f32, f32, f32); 5] = [
    (0.78, 0.3, 0.3),
    (0.4, 0.12, 0.34),
    (0.92, 0.72, 0.38),
    (0.62, 0.5, 0.42),
    (0.2, 0.3, 0.5),
];

/// The ramp, mixed once.
pub struct Ramp(Vec<Color>);

impl Default for Ramp {
    fn default() -> Self {
        let step = |step| shade(f32::from(step) / f32::from(STEPS));
        Self((0..=STEPS).map(step).collect())
    }
}

impl Ramp {
    pub fn at(&self, value: f32) -> Color {
        let place = value.clamp(0.0, 1.0) * f32::from(STEPS);
        let first = self.0.get(place as usize).copied().unwrap_or_default();
        let second = self.0.get(place as usize + 1).copied().unwrap_or(first);
        let part = place.fract();
        let [red, green, blue] = first;
        let [red_to, green_to, blue_to] = second;
        [
            mix(red, red_to, part),
            mix(green, green_to, part),
            mix(blue, blue_to, part),
        ]
    }
}

/// Mixed as light, or blue would turn gray on its way to orange.
fn shade(value: f32) -> Color {
    let mut last = (0.0, color(NIGHT));
    for (place, hex) in RAMP {
        let here = color(hex);
        if value <= place {
            let part = (value - last.0) / (place - last.0).max(1e-3);
            let [red, green, blue] = last.1;
            let [red_to, green_to, blue_to] = here;
            let light = |from: f32, to: f32| {
                mix(from.powf(2.2), to.powf(2.2), part.clamp(0.0, 1.0)).powf(1.0 / 2.2)
            };
            return [
                light(red, red_to),
                light(green, green_to),
                light(blue, blue_to),
            ];
        }
        last = (place, here);
    }
    last.1
}

/// How bright it is at a place, from 0 to 1. `x` and `y` are parts of the card, `shape`
/// is how wide it is for its height.
pub fn field(time: f32, shape: f32, lean: f32) -> impl Fn(f32, f32) -> f32 {
    let flood = swell(time, OPEN - 0.15, 1.5);
    let mut pools = POOLS.into_iter().zip(PLUCKS).map(|(pool, pluck)| {
        let since = time - pluck;
        // Struck, and then it fades and spreads like the note does.
        let force = swell(since, 0.0, 0.35) * mix(1.0, 0.45, swell(since, 0.3, 1.6));
        let (x, y, far) = pool;
        (x, y, far * (1.0 + 0.12 * since.max(0.0)), force)
    });
    let pools: [_; 5] = std::array::from_fn(|_| pools.next().unwrap_or_default());
    // The colors are the ones it has in the light, a little faster.
    let time = time * 1.15 + 35.0;
    move |across, down| {
        let light = match flood >= 1.0 {
            true => 1.0,
            false => {
                let dark = pools.iter().fold(1.0, |dark, (x, y, far, force)| {
                    let away = ((across - x) * shape).powi(2) + (down - y).powi(2);
                    dark * (1.0 - force * (-away / (far * far)).exp())
                });
                1.0 - dark * (1.0 - flood)
            }
        };
        let (x, y) = (across * shape + lean * 0.05, down);
        let one = x * 1.1
            + 0.35 * (y * 2.3 + time * 0.21 + 1.0).sin()
            + 0.18 * (x * 3.1 - time * 0.17 + y * 1.7).sin();
        let two = y * 1.2
            + 0.32 * (x * 1.9 - time * 0.19 + 2.0).sin()
            + 0.16 * (y * 3.7 + time * 0.23 + x * 1.3).sin();
        let first = 0.5 + 0.5 * (one * 2.1 + two * 1.3 + time * 0.13 + 0.4).sin();
        let second = 0.5 + 0.5 * (two * 2.6 - one * 1.1 + time * 0.11 + 2.2).sin();
        let value = 0.66 * first + 0.42 * second * (1.0 - y * 0.4);
        // Calm and dark behind the words, below and at the top left.
        // As dark at the upper line of the words as at the lower one.
        let words = (-((across - 0.32) / 0.85).powi(2) - ((down - 1.0) / 0.45).powi(4)).exp();
        let name = (-(across / 0.28).powi(2) - (down / 0.24).powi(2)).exp();
        let value = value * (1.0 - 0.78 * words) + 0.15 * words;
        (value * (1.0 - 0.75 * name) + 0.1 * name) * light
    }
}

/// Grain, a pixel of the screen each. It makes the colors look printed, and hides the
/// steps between them.
pub fn grain(width: u32, height: u32) -> Arc<RenderImage> {
    let mut state = 0x9E37_79B9_u32;
    let picture = RgbaImage::from_fn(width.clamp(1, 4_096), height.clamp(1, 4_096), |_, _| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        // Four throws together come close to how film grain spreads.
        let sum: f32 = state.to_le_bytes().into_iter().map(f32::from).sum();
        let value = (sum - 510.0) / 148.0;
        let shade = if value > 0.0 { 255 } else { 0 };
        image::Rgba([shade, shade, shade, (value.abs() * 22.0).min(90.0) as u8])
    });
    Arc::new(RenderImage::new(vec![Frame::new(picture)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_dark_until_it_opens_and_calm_behind_the_words() {
        let sum = |time| {
            let field = field(time, 1.6, 0.0);
            let places = (0..100_u8).map(|at| (f32::from(at % 10) / 9.0, f32::from(at / 10) / 9.0));
            places.map(|(x, y)| field(x, y)).sum::<f32>()
        };
        assert_eq!(sum(0.0), 0.0);
        assert!(sum(PLUCKS[0] + 0.4) > 0.5);
        assert!(sum(OPEN + 1.5) > sum(PLUCKS[2]) * 1.5);
        for time in (8..200_u8).map(f32::from) {
            let field = field(time, 1.6, 0.0);
            // White words stay readable on everything up to the bright blue.
            for (x, y) in [
                (0.05, 0.94),
                (0.4, 0.9),
                (0.7, 0.92),
                (0.3, 0.76),
                (0.05, 0.72),
            ] {
                assert!(field(x, y) < 0.5, "{time} {x} {y}");
            }
            assert!(field(0.05, 0.06) < 0.45, "{time}");
        }
    }

    #[test]
    fn the_ramp_has_no_steps() {
        let ramp = Ramp::default();
        assert_eq!(ramp.at(0.0).map(f32::round), color(NIGHT));
        assert_eq!(ramp.at(1.0).map(f32::round), color(0xC71F0C));
        let sum = |value| ramp.at(value).iter().sum::<f32>();
        for step in 0..200_u8 {
            let here = f32::from(step) / 200.0;
            assert!((sum(here) - sum(here + 0.005)).abs() < 30.0);
        }
    }
}
