//! The clock of the opening, and the light in it. The music in `barre-sound`
//! opens into its chord when the card does.

use crate::ui::glow::{Color, Light, color, shine};

/// When the card starts to open, in seconds.
pub const BLOOM: f32 = 3.2;
pub const CARD: f32 = 0.8;
pub const MARK: f32 = BLOOM + 0.6;
pub const NAME: f32 = BLOOM + 1.6;
pub const BUTTON: f32 = BLOOM + 2.4;

/// 0 before `from`, 1 after `from + length`, slowing down at the end.
pub fn ease(time: f32, from: f32, length: f32) -> f32 {
    let left = 1.0 - ((time - from) / length).clamp(0.0, 1.0);
    1.0 - left * left * left
}

const BLUE: u32 = 0x1D4FD8;
const SPOTS: [(u32, f32, f32); 4] = [
    (0x3B9BFF, 0.45, 0.0),
    (0x1226A8, 0.31, 2.1),
    (0x6D5BFA, 0.38, 3.9),
    (0x22C3E6, 0.27, 5.2),
];

/// Lights that drift slowly around the middle, at `spread` from it.
fn drift(time: f32, spread: f32, reach: f32) -> Vec<Light> {
    SPOTS
        .iter()
        .map(|(hex, speed, phase)| {
            let angle = time * speed * 1.6 + phase;
            Light {
                middle: (
                    0.5 + spread * angle.cos(),
                    0.5 + spread * (angle * 1.3).sin(),
                ),
                reach: (reach, reach),
                color: color(*hex),
                strength: 0.95,
            }
        })
        .collect()
}

/// The color of the card at a place from 0 to 1.
pub fn surface(time: f32) -> impl Fn(f32, f32) -> (Color, f32) {
    let lights = drift(time, 0.34, 0.55);
    move |x, y| {
        let (mixed, cover) = shine(&lights, x, y);
        let base = color(BLUE);
        let blend = |at: usize| {
            let (under, over) = (base.get(at), mixed.get(at));
            let (under, over) = (under.copied().unwrap_or(0.0), over.copied().unwrap_or(0.0));
            under + (over - under) * cover * 0.9
        };
        ([blend(0), blend(1), blend(2)], 1.0)
    }
}

/// The unsharp spot of light that gathers before the card opens. The picture is
/// a square around it.
pub fn blob(time: f32) -> impl Fn(f32, f32) -> (Color, f32) {
    let lights = drift(time * 1.7, 0.09, 0.3);
    move |x, y| {
        let (mixed, cover) = shine(&lights, x, y);
        // Nothing may reach the edge of the square.
        let from_middle = ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt() * 2.0;
        let inside = ((1.0 - from_middle) / 0.45).clamp(0.0, 1.0);
        (mixed, cover * inside)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_ends_in_place_and_the_blob_stays_inside() {
        assert_eq!(ease(0.0, 1.0, 2.0), 0.0);
        assert_eq!(ease(9.0, 1.0, 2.0), 1.0);
        for time in [0.0, 1.0, 2.5] {
            let blob = blob(time);
            assert_eq!(blob(0.0, 0.5).1, 0.0);
            assert_eq!(blob(1.0, 1.0).1, 0.0);
            assert!(blob(0.5, 0.5).1 > 0.5);
            assert_eq!(surface(time)(0.3, 0.3).1, 1.0);
        }
    }
}
