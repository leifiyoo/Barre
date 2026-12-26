//! The bars that the piano strikes over the dark desktop. They are openings onto the
//! colors behind, and in the end they are so wide that nothing is left between them:
//! that is the card.

use super::clock::{OPEN, PLUCKS, ease, mix, swell};

pub const COUNT: f32 = PLUCKS.len() as f32;
/// How high each one stands, as part of the stage. A higher note is a higher bar.
const HEIGHTS: [f32; 5] = [0.46, 0.7, 0.58, 0.8, 0.92];
/// How much of its column a bar takes while it stands alone.
const WIDTH: f32 = 0.27;
/// They draw together before they open.
const GATHER: f32 = OPEN - 0.42;
/// From here on the whole card is open.
pub const OPENED: f32 = OPEN + 1.3;

/// How far they are on their way from all over the screen to the card, from 0 to 1.
pub fn gathered(time: f32) -> f32 {
    swell(time, GATHER, 0.42)
}

/// All as parts of the stage, which is the card in the end.
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    /// The light of the stroke, from 1 down to 0.
    pub flash: f32,
}

/// The bars that are there, from left to right.
pub fn bars(time: f32) -> impl Iterator<Item = Bar> {
    let columns = PLUCKS.into_iter().zip(HEIGHTS).zip(0_u8..);
    columns.filter_map(move |((pluck, rest), at)| {
        let since = time - pluck;
        (since > 0.0).then(|| bar(time, since, rest, f32::from(at)))
    })
}

fn bar(time: f32, since: f32, rest: f32, at: f32) -> Bar {
    // It shoots up too far and swings back, as a string does.
    let swing = 1.0 - (-6.5 * since).exp() * (10.0 * since).cos();
    // The strokes after it make it tremble.
    let shaken: f32 = PLUCKS
        .into_iter()
        .map(|pluck| time - pluck)
        .filter(|passed| (0.0..since).contains(passed))
        .map(|passed| (-5.0 * passed).exp() * (16.0 * passed).sin() * 0.13)
        .sum();
    let sway = 0.06 * (time * 2.4 + at * 1.7).sin();
    let gather = gathered(time);
    let alone = mix(rest * (swing + shaken + sway), 0.34, gather);
    let thin = WIDTH * (1.0 + 0.9 * (-6.0 * since).exp()) * mix(1.0, 0.24, gather);
    // From the middle outwards.
    let late = (at - (COUNT - 1.0) / 2.0).abs() * 0.07;
    let height = mix(alone, 1.0, ease(time, OPEN - 0.04 + late, 0.95));
    let width = mix(thin, 1.0, ease(time, OPEN + 0.08 + late, 1.05));
    let height = height.clamp(0.0, 1.0);
    Bar {
        left: (at + (1.0 - width) / 2.0) / COUNT,
        top: (1.0 - height) / 2.0,
        width: width / COUNT,
        height,
        flash: (-5.0 * since).exp(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_comes_with_each_stroke_and_they_close_up() {
        assert_eq!(bars(0.5).count(), 0);
        for (pluck, count) in PLUCKS.into_iter().zip(1..) {
            assert_eq!(bars(pluck + 0.01).count(), count);
        }
        for step in 0..600_u16 {
            for bar in bars(f32::from(step) / 100.0) {
                assert!(bar.left >= -1e-3 && bar.left + bar.width <= 1.001);
                assert!((0.0..=1.0).contains(&bar.height));
            }
        }
        for bar in bars(OPENED) {
            assert!((bar.width - 0.2).abs() < 1e-4 && bar.height > 0.9999);
        }
    }
}
