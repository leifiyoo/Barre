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
    let mut after_alpha = false;
    while let Some((head, after)) = rest.split_first_chunk::<8>() {
        let [name @ .., a, b, c, d] = head;
        let size = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
        let content = after.get(..size).ok_or(ImageError::Damaged)?;
        let pixels = match name {
            b"VP8 " => lossy(content),
            // After the transparency the decoder reads `VP8 `, whatever the name is.
            _ if after_alpha => None,
            b"VP8L" => lossless(content),
            // One picture of a moving one: 16 bytes about it, then its chunks.
            b"ANMF" if outside => {
                let inner = content.get(16..).ok_or(ImageError::Damaged)?;
                check_chunks(inner, most, false)?;
                Some(0)
            }
            _ if outside => Some(0),
            b"ALPH" => {
                after_alpha = true;
                Some(0)
            }
            _ => None,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// After the transparency the decoder expects a picture and does not look at
    /// the name of the chunk.
    #[test]
    fn a_picture_under_another_name_is_refused() {
        for name in [b"XXXX", b"VP8L", b"ALPH"] {
            // As `VP8 ` it is 16383 pixels wide and high, as `VP8L` one.
            let picture = [0x2f, 0, 0, 0, 0, 0, 0xff, 0x3f, 0xff, 0x3f];
            let mut frame = vec![0; 16];
            frame.extend(b"ALPH\x02\0\0\0xx");
            frame.extend(name);
            frame.extend(10_u32.to_le_bytes());
            frame.extend(picture);
            let mut file = b"RIFF\0\0\0\0WEBPANMF".to_vec();
            file.extend((frame.len() as u32).to_le_bytes());
            file.extend(frame);
            assert_eq!(check(&file, 1_000), Err(ImageError::Damaged), "{name:?}");
        }
    }
}
