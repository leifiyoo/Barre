//! A strip of a drawn mail. A page at twice the scale is tens of megabytes, so a strip
//! is kept packed and becomes a picture only while it is near the screen.

use std::cell::RefCell;
use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};

/// Marks a word that says one pixel follows, to be repeated. Else that many follow.
const RUN: u32 = 1 << 31;

pub struct Tile {
    width: u32,
    height: u32,
    /// Pixels as red, green, blue and alpha, runs of one color named once.
    packed: Box<[u32]>,
    shown: RefCell<Option<Arc<RenderImage>>>,
}

impl Tile {
    /// `None` if `rgba` is not `width` by `height` pixels.
    pub fn new(width: u32, height: u32, rgba: &[u8]) -> Option<Self> {
        let pixels = usize::try_from(width)
            .ok()?
            .checked_mul(usize::try_from(height).ok()?)?;
        if pixels == 0 || pixels.checked_mul(4)? != rgba.len() {
            return None;
        }
        Some(Self {
            width,
            height,
            packed: pack(rgba),
            shown: RefCell::default(),
        })
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// The picture to paint, kept until `rest`.
    pub fn picture(&self) -> Option<Arc<RenderImage>> {
        let mut shown = self.shown.borrow_mut();
        if shown.is_none() {
            let size = self.width as usize * self.height as usize * 4;
            let mut bytes = unpack(&self.packed, size);
            // GPUI wants blue first.
            for pixel in bytes.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
            let pixels = RgbaImage::from_raw(self.width, self.height, bytes)?;
            *shown = Some(Arc::new(RenderImage::new(vec![Frame::new(pixels)])));
        }
        shown.clone()
    }

    /// Gives up the picture. The caller takes it from the graphics card.
    pub fn rest(&self) -> Option<Arc<RenderImage>> {
        self.shown.borrow_mut().take()
    }
}

fn pack(rgba: &[u8]) -> Box<[u32]> {
    let pixels = rgba.as_chunks::<4>().0;
    let pixels: Vec<u32> = pixels.iter().copied().map(u32::from_le_bytes).collect();
    let mut packed = Vec::new();
    // Where the word of the pixels that are written as they are lies.
    let mut plain: Option<usize> = None;
    for run in pixels.chunk_by(|a, b| a == b) {
        // A page is far shorter than this.
        let length = u32::try_from(run.len()).unwrap_or(RUN - 1).min(RUN - 1);
        if length > 2 {
            packed.extend([RUN | length, run[0]]);
            plain = None;
            continue;
        }
        let head = *plain.get_or_insert_with(|| {
            packed.push(0);
            packed.len() - 1
        });
        packed[head] += length;
        packed.extend_from_slice(run);
    }
    packed.into_boxed_slice()
}

fn unpack(packed: &[u32], size: usize) -> Vec<u8> {
    // Exactly, so that growing leaves no room unused.
    let mut bytes = Vec::with_capacity(size);
    let mut words = packed.iter().copied();
    while let Some(head) = words.next() {
        let length = (head & !RUN) as usize;
        if head & RUN != 0 {
            let pixel = words.next().unwrap_or_default().to_le_bytes();
            bytes.extend(std::iter::repeat_n(pixel, length).flatten());
        } else {
            bytes.extend(words.by_ref().take(length).flat_map(u32::to_le_bytes));
        }
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels(colors: &[u8]) -> Vec<u8> {
        colors
            .iter()
            .flat_map(|&color| [color, 0, 0, 255])
            .collect()
    }

    #[test]
    fn what_is_packed_comes_back() {
        for colors in [
            &[1, 1, 1, 1][..],
            &[1, 2, 3, 4],
            &[1, 1, 2, 3, 3, 3, 4, 5, 5],
            &[7],
        ] {
            let size = colors.len() * 4;
            assert_eq!(
                unpack(&pack(&pixels(colors)), size),
                pixels(colors),
                "{colors:?}"
            );
        }
    }

    #[test]
    fn a_plain_page_takes_almost_nothing() {
        assert_eq!(pack(&pixels(&[9; 4_000])).len(), 2);
    }

    #[test]
    fn a_picture_is_made_when_asked_for_and_given_up_at_rest() {
        let tile = Tile::new(2, 1, &pixels(&[1, 2])).expect("fits");
        assert!(tile.rest().is_none());
        let picture = tile.picture().expect("a picture");
        assert_eq!(picture.as_bytes(0), Some(&[0, 0, 1, 255, 0, 0, 2, 255][..]));
        assert!(tile.rest().is_some() && tile.rest().is_none());
        assert!(Tile::new(2, 2, &pixels(&[1, 2])).is_none());
    }
}
