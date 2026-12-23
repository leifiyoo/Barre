//! Looks through a WebP file before it is unpacked.
//!
//! The decoder believes the size in the header of the file. The pictures inside
//! have sizes of their own, and it reserves memory for whatever they say.

use crate::ImageError;

/// Checks that every part ends inside the file, and that no picture in it has
/// more than `most` pixels.
pub fn check(file: &[u8], most: u64) -> Result<(), ImageError> {
    // "RIFF", the size and "WEBP".
    let chunks = file.get(12..).ok_or(ImageError::Damaged)?;
    check_chunks(chunks, most, true)
}

fn check_chunks(mut rest: &[u8], most: u64, outside: bool) -> Result<(), ImageError> {
    while let Some((head, after)) = rest.split_first_chunk::<8>() {
        let [name @ .., a, b, c, d] = head;
        let size = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
        let content = after.get(..size).ok_or(ImageError::Damaged)?;
        let pixels = match name {
            b"VP8 " => lossy(content),
            b"VP8L" => lossless(content),
            // One picture of a moving one: 16 bytes about it, then its chunks.
            b"ANMF" if outside => {
                let inner = content.get(16..).ok_or(ImageError::Damaged)?;
                check_chunks(inner, most, false)?;
                Some(0)
            }
            _ => Some(0),
        };
        if pixels.ok_or(ImageError::Damaged)? > most {
            return Err(ImageError::TooLarge);
        }
        // Chunks start at even places.
        rest = after.get(size + size % 2..).unwrap_or_default();
    }
    Ok(())
}

/// Three bytes about the frame, three fixed ones, then two sizes of 14 bits.
fn lossy(content: &[u8]) -> Option<u64> {
    let [a, b, c, d] = *content.get(6..)?.first_chunk()?;
    let side = |low, high| u64::from(u16::from_le_bytes([low, high]) & 0x3fff);
    Some(side(a, b) * side(c, d))
}

/// One fixed byte, then two sizes of 14 bits, each one less than it is.
fn lossless(content: &[u8]) -> Option<u64> {
    let bits = u32::from_le_bytes(*content.get(1..)?.first_chunk()?);
    let side = |bits: u32| u64::from(bits & 0x3fff) + 1;
    Some(side(bits) * side(bits >> 14))
}
