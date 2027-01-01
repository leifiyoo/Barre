//! Pictures from strangers as plain pixels.

use std::io::Cursor;

use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{Bitmap, webp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum ImageError {
    #[error("This picture is too large to show.")]
    TooLarge,
    #[error("Barre cannot show this kind of picture.")]
    Unknown,
    #[error("This picture is damaged.")]
    Damaged,
}

/// The largest file. Photos of current phones have about 10 MB.
const MOST_BYTES: usize = 30 * 1024 * 1024;
/// The most pixels a file may have before it is scaled down.
const MOST_PIXELS: u64 = 40_000_000;
/// The largest picture the window gets, 64 MB at most.
const WIDEST: u32 = 2_000;
const TALLEST: u32 = 8_000;

/// Larger ones are scaled down before a page gets them.
const MOST_PIXELS_IN_PAGE: u64 = 4_000_000;

/// A picture that is safe to give to the renderer of pages, with its number of
/// pixels. It decodes files itself and knows none of the limits here.
pub fn picture_for_page(bytes: Vec<u8>) -> Result<(Vec<u8>, u64), ImageError> {
    let mut decoder = open(&bytes)?;
    let (width, height) = decoder.dimensions();
    let pixels = u64::from(width) * u64::from(height);
    let turn = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    if pixels <= MOST_PIXELS_IN_PAGE && turn == Orientation::NoTransforms {
        drop(decoder);
        return Ok((bytes, pixels));
    }
    let picture = oriented(decoder, turn)?;
    let (width, height) = page_dimensions(picture.width(), picture.height());
    let small = if (width, height) == (picture.width(), picture.height()) {
        picture
    } else {
        picture.thumbnail_exact(width, height)
    }
    .into_rgba8();
    let mut file = Vec::new();
    // Nobody stores it, so it does not have to be small.
    image::codecs::bmp::BmpEncoder::new(&mut Cursor::new(&mut file))
        .encode(
            small.as_raw(),
            small.width(),
            small.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|_| ImageError::Damaged)?;
    Ok((file, u64::from(width) * u64::from(height)))
}

/// Applies the per-picture budget to area, not only to side lengths.
fn page_dimensions(width: u32, height: u32) -> (u32, u32) {
    let area = u64::from(width) * u64::from(height);
    if area <= MOST_PIXELS_IN_PAGE {
        return (width, height);
    }
    let scale = (MOST_PIXELS_IN_PAGE as f64 / area as f64).sqrt();
    let side = |length| ((f64::from(length) * scale).floor() as u32).max(1);
    (side(width), side(height))
}

/// Reads PNG, JPEG, GIF, WebP and BMP. Of a moving picture only the first frame
/// is shown.
pub fn decode_image(bytes: &[u8]) -> Result<Bitmap, ImageError> {
    let mut decoder = open(bytes)?;
    // Phones store photos as the sensor saw them, with a note how to turn them.
    let turn = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let pixels = oriented(decoder, turn)?.into_rgba8();
    Ok(Bitmap {
        width: pixels.width(),
        height: pixels.height(),
        rgba: pixels.into_raw(),
    })
}

fn oriented(decoder: impl ImageDecoder, turn: Orientation) -> Result<DynamicImage, ImageError> {
    let picture = DynamicImage::from_decoder(decoder).map_err(|error| explain(&error))?;
    let mut picture = shrink(picture);
    picture.apply_orientation(turn);
    Ok(shrink(picture))
}

/// Looks at the size before anything is decoded.
fn open(bytes: &[u8]) -> Result<impl ImageDecoder + '_, ImageError> {
    if bytes.len() > MOST_BYTES {
        return Err(ImageError::TooLarge);
    }
    let format = image::guess_format(bytes).map_err(|_| ImageError::Unknown)?;
    if format == ImageFormat::WebP {
        webp::check(bytes, MOST_PIXELS)?;
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_alloc = Some(320 * 1024 * 1024);
    reader.limits(limits);
    let decoder = reader.into_decoder().map_err(|error| explain(&error))?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MOST_PIXELS {
        return Err(ImageError::TooLarge);
    }
    Ok(decoder)
}

fn shrink(picture: DynamicImage) -> DynamicImage {
    if picture.width() <= WIDEST && picture.height() <= TALLEST {
        return picture;
    }
    picture.thumbnail(WIDEST, TALLEST)
}

fn explain(error: &image::ImageError) -> ImageError {
    match error {
        image::ImageError::Unsupported(_) => ImageError::Unknown,
        image::ImageError::Limits(_) => ImageError::TooLarge,
        _ => ImageError::Damaged,
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};

    use super::*;

    fn picture(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
        let red = RgbImage::from_pixel(width, height, Rgb([250, 0, 0]));
        let mut file = Cursor::new(Vec::new());
        DynamicImage::from(red).write_to(&mut file, format).unwrap();
        file.into_inner()
    }

    #[test]
    fn common_pictures_are_read() {
        use ImageFormat::{Bmp, Gif, Jpeg, Png, WebP};
        for format in [Png, Jpeg, Gif, WebP, Bmp] {
            let bitmap = decode_image(&picture(4, 3, format)).unwrap();
            assert_eq!((bitmap.width, bitmap.height), (4, 3));
            assert_eq!(bitmap.rgba.len(), 4 * 3 * 4);
            assert!(bitmap.rgba[0] > 240 && bitmap.rgba[1] < 10 && bitmap.rgba[3] == 255);
        }
    }

    #[test]
    fn a_large_picture_is_scaled_down() {
        let bitmap = decode_image(&picture(4_000, 1_000, ImageFormat::Png)).unwrap();
        assert_eq!((bitmap.width, bitmap.height), (2_000, 500));
        let tall = decode_image(&picture(10, 20_000, ImageFormat::Png)).unwrap();
        assert_eq!((tall.width, tall.height), (4, 8_000));
    }

    #[test]
    fn inline_photos_respect_their_pixel_budget() {
        let photo = picture(1_600, 3_000, ImageFormat::Bmp);
        let (file, pixels) = picture_for_page(photo).unwrap();
        let image = open(&file).unwrap();
        let (width, height) = image.dimensions();
        assert_eq!(pixels, u64::from(width) * u64::from(height));
        assert!(pixels <= MOST_PIXELS_IN_PAGE);
        assert!(width < 1_600 && height < 3_000);
        assert_eq!(page_dimensions(200, 300), (200, 300));
    }

    /// The file is small, the picture it describes is not.
    #[test]
    fn a_picture_bomb_is_refused() {
        let mut bomb = picture(1, 1, ImageFormat::Bmp);
        bomb[18..22].copy_from_slice(&60_000_i32.to_le_bytes());
        bomb[22..26].copy_from_slice(&60_000_i32.to_le_bytes());
        assert_eq!(decode_image(&bomb).err(), Some(ImageError::TooLarge));
        let huge = vec![0; 31 * 1024 * 1024];
        assert_eq!(decode_image(&huge).err(), Some(ImageError::TooLarge));
    }

    fn chunk(name: &[u8; 4], size: u32, content: &[u8]) -> Vec<u8> {
        [name, &size.to_le_bytes()[..], content].concat()
    }

    /// A WebP file with a header for a picture of one pixel.
    fn webp(chunks: &[Vec<u8>]) -> Vec<u8> {
        let header = chunk(b"VP8X", 10, &[8, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let content = [b"WEBP".to_vec(), header, chunks.concat()].concat();
        chunk(b"RIFF", content.len() as u32, &content)
    }

    /// WebP names the size of a picture and of its parts more than once.
    #[test]
    fn a_webp_file_cannot_lie_about_its_size() {
        let mut frame = vec![0x10, 0, 0, 0x9d, 0x01, 0x2a, 0xff, 0x3f, 0xff, 0x3f];
        frame.resize(64, 0);
        let lossy = webp(&[chunk(b"VP8 ", 64, &frame)]);
        assert_eq!(decode_image(&lossy).err(), Some(ImageError::TooLarge));
        let lossless = chunk(b"VP8L", 6, &[0x2f, 0xff, 0xff, 0xff, 0x0f, 0]);
        let large = webp(std::slice::from_ref(&lossless));
        assert_eq!(decode_image(&large).err(), Some(ImageError::TooLarge));
        let moving = [vec![0; 16], lossless].concat();
        let moving = webp(&[chunk(b"ANMF", moving.len() as u32, &moving)]);
        assert_eq!(decode_image(&moving).err(), Some(ImageError::TooLarge));

        let whole = picture(1, 1, ImageFormat::WebP);
        let extra = chunk(b"EXIF", 600 * 1024 * 1024, b"x");
        let long = webp(&[whole[12..].to_vec(), extra]);
        assert_eq!(decode_image(&long).err(), Some(ImageError::Damaged));
    }

    #[test]
    fn what_is_no_picture_is_an_error() {
        assert_eq!(decode_image(b"").err(), Some(ImageError::Unknown));
        assert_eq!(decode_image(b"<svg/>").err(), Some(ImageError::Unknown));
        let whole = picture(40, 30, ImageFormat::Png);
        assert_eq!(decode_image(&whole[..60]).err(), Some(ImageError::Damaged));
    }
}
