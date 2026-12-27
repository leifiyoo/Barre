use std::io::{self, Read, Write};

use std::collections::HashMap;

use barre_mime::{Bitmap, ImageError, Message, Page, ParseError, ParseOptions, Sheet, Slice};
use barre_page::{Look, PageError};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use thiserror::Error;

/// The largest mail, file or picture that fits through the pipe.
pub const LARGEST_FRAME: usize = 64 * 1024 * 1024;
/// A mail that was read has no files in it any more, so it is much smaller.
pub const LARGEST_MESSAGE: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Request {
    Parse {
        #[serde(with = "serde_bytes")]
        raw: Vec<u8>,
        options: ParseOptions,
    },
    Attachment {
        #[serde(with = "serde_bytes")]
        raw: Vec<u8>,
        part: u32,
    },
    Image(#[serde(with = "serde_bytes")] Vec<u8>),
    /// The start page of a site. Answered by the addresses of its icons.
    Icons(#[serde(with = "serde_bytes")] Vec<u8>),
    /// Such an icon.
    Face(#[serde(with = "serde_bytes")] Vec<u8>),
    Draw {
        /// The page of a `Message`.
        html: String,
        /// Files by their address in the page.
        pictures: HashMap<String, ByteBuf>,
        look: Look,
    },
    /// The PDF of a message, of pages as `Draw` gets them. Answered by `File`.
    Pdf {
        parts: Vec<(String, HashMap<String, ByteBuf>)>,
        look: Look,
        /// Of a sheet, in the units of the slices.
        width: u32,
        sheets: Vec<Vec<Slice>>,
    },
    /// One page of a PDF or a text.
    Document {
        #[serde(with = "serde_bytes")]
        file: Vec<u8>,
        number: u32,
        look: Look,
    },
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum Response {
    Message(Box<Message>),
    File(#[serde(with = "serde_bytes")] Vec<u8>),
    Bitmap(Bitmap),
    ParseFailed(ParseError),
    ImageFailed(ImageError),
    Page(Box<Page>),
    PageFailed(PageError),
    Sheet(Sheet),
    Icons(Vec<String>),
}

#[derive(Debug, Error)]
pub enum FrameError {
    #[error("the frame is larger than allowed")]
    TooLarge,
    #[error("the frame does not hold what it should")]
    Damaged,
    #[error("the pipe is broken")]
    Pipe(#[from] io::Error),
}

/// Writes the length and then the value.
pub fn write(output: &mut impl Write, value: &impl Serialize) -> Result<(), FrameError> {
    write_up_to(output, value, LARGEST_FRAME)
}

/// Writes nothing at all if the value is larger than `most` bytes.
pub(crate) fn write_up_to(
    output: &mut impl Write,
    value: &impl Serialize,
    most: usize,
) -> Result<(), FrameError> {
    let bytes = postcard::to_stdvec(value).map_err(|_| FrameError::Damaged)?;
    if bytes.len() > most {
        return Err(FrameError::TooLarge);
    }
    let length = u32::try_from(bytes.len()).map_err(|_| FrameError::TooLarge)?;
    output.write_all(&length.to_le_bytes())?;
    output.write_all(&bytes)?;
    Ok(output.flush()?)
}

/// Reads one value of at most `most` bytes. `None` if the other side is gone.
pub fn read<T: DeserializeOwned>(
    input: &mut impl Read,
    most: usize,
) -> Result<Option<T>, FrameError> {
    let mut length = Vec::new();
    input.by_ref().take(4).read_to_end(&mut length)?;
    if length.is_empty() {
        return Ok(None);
    }
    let length = length.try_into().map_err(|_| FrameError::Damaged)?;
    let length = u32::from_le_bytes(length) as usize;
    if length > most {
        return Err(FrameError::TooLarge);
    }
    // Grows with what really arrives, not with what was announced.
    let mut bytes = Vec::new();
    input.by_ref().take(length as u64).read_to_end(&mut bytes)?;
    if bytes.len() < length {
        return Err(FrameError::Damaged);
    }
    match postcard::take_from_bytes(&bytes) {
        Ok((value, [])) => Ok(Some(value)),
        _ => Err(FrameError::Damaged),
    }
}
