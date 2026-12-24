use std::collections::HashMap;
use std::sync::Arc;

use gpui::{App, Global, IntoElement, Pixels, RenderImage, Styled, img};
use image::{Frame, RgbaImage};

/// Cells per side of the pattern.
const CELLS: usize = 8;
/// Pixels per cell, so the squares stay sharp when the picture is scaled.
const CELL: u32 = 12;
/// Enough for several screens of senders. After that the cache starts over.
const CACHED: usize = 256;

/// Two colors per pattern. They are close to each other, so that a list full of
/// them stays calm.
const PAIRS: [[u32; 2]; 12] = [
    [0x577787, 0x9CC1CF],
    [0x90674B, 0xDEB189],
    [0x6E8A62, 0xBED2A6],
    [0x79689A, 0xC1B2E0],
    [0xA86265, 0xEBB3AB],
    [0x538E87, 0xA6D7CB],
    [0x9D8B4A, 0xE6D595],
    [0x5E719F, 0xAEC0E9],
    [0x9C618B, 0xE3B1D2],
    [0x737980, 0xC1C8CE],
    [0xAC7D44, 0xF2CB98],
    [0x528567, 0x9CD1B1],
];

/// Order in which a cell flips from the first color to the second.
const DITHER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// The picture of a sender: two colors and which cells take the second one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Pattern {
    pub colors: [u32; 2],
    pub cells: [[bool; CELLS]; CELLS],
}

/// The same address always gives the same pattern. Case and spaces around it do
/// not count, because mail servers do not care about them either.
pub fn avatar_pattern(address: &str) -> Pattern {
    let hash = fnv(address.trim().to_lowercase().as_bytes());
    let pick = |shift: u32, choices: u64| (hash >> shift) % choices;
    let colors = PAIRS
        .get(pick(0, PAIRS.len() as u64) as usize)
        .copied()
        .unwrap_or([0, 0xFFFFFF]);
    // The gradient runs from one corner or side to the other.
    let (across, down) = [(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)]
        .get(pick(8, 5) as usize)
        .copied()
        .unwrap_or((1, 1));
    let (flip_x, flip_y) = (pick(16, 2) == 1, pick(17, 2) == 1);
    // Moves the middle of the gradient, and with it the balance of the colors.
    let offset = pick(24, 9) as i64 - 4;
    let (shift_x, shift_y) = (pick(32, 4) as usize, pick(40, 4) as usize);
    let longest = (across + down) * (CELLS as i64 - 1);

    let cells = std::array::from_fn(|y| {
        std::array::from_fn(|x| {
            let along = |place: usize, flip: bool| {
                let place = place as i64;
                if flip {
                    CELLS as i64 - 1 - place
                } else {
                    place
                }
            };
            let level = (along(x, flip_x) * across + along(y, flip_y) * down) * 16 / longest;
            let limit = DITHER[(y + shift_y) % 4][(x + shift_x) % 4];
            level + offset > i64::from(limit)
        })
    });
    Pattern { colors, cells }
}

/// FNV-1a. The hash only picks a look, so it does not have to resist anyone.
fn fnv(bytes: &[u8]) -> u64 {
    let hash = bytes.iter().fold(0xCBF2_9CE4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01B3)
    });
    // The low bits alone repeat for similar addresses.
    (hash ^ (hash >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ (hash >> 32)
}

impl Pattern {
    fn draw(&self) -> RgbaImage {
        let side = CELLS as u32 * CELL;
        RgbaImage::from_fn(side, side, |x, y| {
            let on = self.cells[(y / CELL) as usize % CELLS][(x / CELL) as usize % CELLS];
            let [_, red, green, blue] = self.colors[usize::from(on)].to_be_bytes();
            // GPUI wants blue first.
            image::Rgba([blue, green, red, 255])
        })
    }
}

#[derive(Default)]
struct Drawn(HashMap<Pattern, Arc<RenderImage>>);

impl Global for Drawn {}

/// A round picture for `address`, `size` wide.
pub fn avatar(address: &str, size: Pixels, cx: &mut App) -> impl IntoElement + use<> {
    let pattern = avatar_pattern(address);
    let drawn = cx.default_global::<Drawn>();
    let old = if drawn.0.len() >= CACHED && !drawn.0.contains_key(&pattern) {
        std::mem::take(&mut drawn.0)
    } else {
        HashMap::new()
    };
    let image = drawn
        .0
        .entry(pattern)
        .or_insert_with_key(|pattern| Arc::new(RenderImage::new(vec![Frame::new(pattern.draw())])))
        .clone();
    // The graphics memory is not freed with the last reference.
    for image in old.into_values() {
        cx.drop_image(image, None);
    }
    img(image).size(size).flex_none().rounded_full()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn an_address_keeps_its_pattern_whatever_the_case() {
        let pattern = avatar_pattern("mia@example.com");
        assert_eq!(avatar_pattern("mia@example.com"), pattern);
        assert_eq!(avatar_pattern("  Mia@Example.COM "), pattern);
    }

    #[test]
    fn different_addresses_differ() {
        let patterns: HashSet<_> = (0..200)
            .map(|number| avatar_pattern(&format!("person{number}@example.com")))
            .collect();
        assert!(patterns.len() > 180, "only {} of 200", patterns.len());
    }

    #[test]
    fn every_pattern_shows_both_colors() {
        for number in 0..500 {
            let pattern = avatar_pattern(&format!("p{number}@example.org"));
            let on = pattern.cells.iter().flatten().filter(|cell| **cell).count();
            assert!((8..=56).contains(&on), "{on} of 64 for {number}");
        }
    }

    #[test]
    fn odd_input_is_fine() {
        for address in ["", " ", "ליאור", "👩🏽‍🌾"] {
            avatar_pattern(address);
        }
    }
}
