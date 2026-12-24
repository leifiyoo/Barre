//! The picture of someone without one: two colors that melt into each other.

use image::{Rgba, RgbaImage};

/// Pixels per side. The colors change slowly, so it can be small.
const SIDE: u32 = 64;

/// Dark and light. They are close to each other, so that a list full of them
/// stays calm.
const PAIRS: [[u32; 2]; 12] = [
    [0x5A8AA6, 0xB5DBE6],
    [0xB0714A, 0xF2C79A],
    [0x6F9A5C, 0xD0E3AE],
    [0x7D66B3, 0xCDBBF0],
    [0xC2656C, 0xF6BDB0],
    [0x4B9A90, 0xB0E4D4],
    [0xB3994A, 0xF1E0A0],
    [0x5C78B8, 0xB9CCF5],
    [0xAC639A, 0xEFBDDD],
    [0x717A87, 0xCAD2DA],
    [0xC98A45, 0xF8D6A2],
    [0x4D9468, 0xA9DFBE],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Gradient {
    colors: [u32; 2],
    /// Where the light comes from, in 16 steps around.
    from: u8,
    /// How far the light reaches, in 4 steps.
    reach: u8,
}

/// The same address always gives the same gradient. Case and spaces around it do
/// not count, because mail servers do not care about them either.
pub fn gradient(address: &str) -> Gradient {
    let hash = fnv(address.trim().to_lowercase().as_bytes());
    let pick = |shift: u32, choices: u64| (hash >> shift) % choices;
    let colors = PAIRS.get(pick(0, PAIRS.len() as u64) as usize);
    Gradient {
        colors: colors.copied().unwrap_or([0x808080, 0xC0C0C0]),
        from: pick(16, 16) as u8,
        reach: pick(32, 4) as u8,
    }
}

/// FNV-1a. The hash only picks a look, so it does not have to resist anyone.
fn fnv(bytes: &[u8]) -> u64 {
    let hash = bytes.iter().fold(0xCBF2_9CE4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01B3)
    });
    // The low bits alone repeat for similar addresses.
    (hash ^ (hash >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ (hash >> 32)
}

impl Gradient {
    /// With blue first, as GPUI wants it.
    pub fn draw(self) -> RgbaImage {
        let [dark, light] = self.colors.map(u32::to_be_bytes);
        let angle = f32::from(self.from) * std::f32::consts::TAU / 16.0;
        let (light_x, light_y) = (0.5 + angle.cos() * 0.42, 0.5 + angle.sin() * 0.42);
        let reach = 0.85 + f32::from(self.reach) * 0.1;
        RgbaImage::from_fn(SIDE, SIDE, |x, y| {
            let place = |at: u32| (at as f32 + 0.5) / SIDE as f32;
            let away = (place(x) - light_x).hypot(place(y) - light_y) / reach;
            let near = (1.0 - away).clamp(0.0, 1.0);
            // Without edges at both ends.
            let near = near * near * (3.0 - 2.0 * near);
            let mix = |dark: u8, light: u8| {
                (f32::from(dark) + (f32::from(light) - f32::from(dark)) * near).round() as u8
            };
            let ([_, r, g, b], [_, r2, g2, b2]) = (dark, light);
            Rgba([mix(b, b2), mix(g, g2), mix(r, r2), 255])
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn an_address_keeps_its_gradient_whatever_the_case() {
        let mia = gradient("mia@example.com");
        assert_eq!(gradient("  Mia@Example.COM "), mia);
        for address in ["", " ", "ליאור", "👩🏽‍🌾"] {
            gradient(address);
        }
    }

    #[test]
    fn different_addresses_differ() {
        let all = (0..60).map(|number| gradient(&format!("person{number}@example.com")));
        let all: HashSet<_> = all.collect();
        assert!(all.len() > 50, "only {} of 60", all.len());
    }

    #[test]
    fn no_step_in_a_gradient_can_be_seen() {
        for number in 0..40 {
            let drawn = gradient(&format!("p{number}@example.org")).draw();
            for (x, y, pixel) in drawn.enumerate_pixels().filter(|(x, ..)| *x > 0) {
                let before = drawn.get_pixel(x - 1, y);
                let step = (0..3).map(|one| pixel[one].abs_diff(before[one])).max();
                assert!(step < Some(8), "{step:?} at {x} {y} for {number}");
            }
        }
    }
}
