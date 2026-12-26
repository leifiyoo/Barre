//! The icon of the app as the panel wants it, out of the Windows icon file.

const FILE: &[u8] = include_bytes!("../../../../app/assets/barre.ico");

/// The sizes panels draw.
const SIZES: [usize; 3] = [24, 32, 48];
const DOT: [u8; 4] = [255, 229, 72, 77];

/// Width, height, then alpha, red, green and blue per pixel.
pub fn pictures(unread: bool) -> Vec<(i32, i32, Vec<u8>)> {
    let made = SIZES.into_iter().filter_map(|size| {
        let mut pixels = read(size)?;
        if unread {
            dot(&mut pixels, size);
        }
        let side = i32::try_from(size).ok()?;
        Some((side, side, pixels))
    });
    made.collect()
}

/// The entry of this size. It is a bitmap: a header, then blue, green, red and
/// alpha, from the bottom row up.
fn read(size: usize) -> Option<Vec<u8>> {
    let count = u16::from_le_bytes(*FILE.get(4..)?.first_chunk()?);
    let entry = (0..usize::from(count))
        .filter_map(|at| FILE.get(6 + 16 * at..)?.first_chunk::<16>())
        .find(|entry| usize::from(entry[0]) == size)?;
    let [.., a, b, c, d] = *entry;
    let start = u32::from_le_bytes([a, b, c, d]) as usize;
    let rows = FILE.get(start.checked_add(40)?..)?.get(..size * size * 4)?;
    let rows = rows.chunks_exact(size * 4).rev();
    let pixels = rows.flat_map(|row| row.as_chunks::<4>().0);
    Some(
        pixels
            .flat_map(|&[blue, green, red, alpha]| [alpha, red, green, blue])
            .collect(),
    )
}

/// A red dot in the upper right corner.
fn dot(pixels: &mut [u8], size: usize) {
    let radius = size as f32 * 0.22;
    let (x, y) = (size as f32 - radius, radius);
    for (at, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let across = (at % size) as f32 + 0.5 - x;
        let down = (at / size) as f32 + 0.5 - y;
        if across * across + down * down <= radius * radius {
            *pixel = DOT;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_size_is_in_the_file_and_the_dot_changes_it() {
        let plain = pictures(false);
        assert_eq!(plain.len(), SIZES.len());
        for (width, height, pixels) in &plain {
            assert_eq!(pixels.len() as i32, width * height * 4);
            assert!(pixels.iter().any(|byte| *byte != 0));
        }
        assert_ne!(pictures(true), plain);
    }
}
