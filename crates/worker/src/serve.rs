use std::io::{Read, Write};

use barre_mime::{ParseError, attachment, decode_face, decode_image, parse, site_icons};

use barre_page::{Part, document, draw, pdf};

use crate::protocol::{read, write_up_to};
use crate::{FrameError, LARGEST_FRAME, LARGEST_ICONS, LARGEST_MESSAGE, Request, Response};

/// Answers requests until Barre closes the pipe.
///
/// Nothing is kept between two requests, and a panic ends the process. Barre
/// starts a new one then.
pub fn serve(mut input: impl Read, mut output: impl Write) -> Result<(), FrameError> {
    while let Some(request) = read(&mut input, LARGEST_FRAME)? {
        let response = answer(request);
        let most = match response {
            Response::Message(_) => LARGEST_MESSAGE,
            Response::Icons(_) => LARGEST_ICONS,
            _ => LARGEST_FRAME,
        };
        match write_up_to(&mut output, &response, most) {
            Err(FrameError::TooLarge) => {
                let refused = Response::ParseFailed(ParseError::TooLarge);
                write_up_to(&mut output, &refused, most)?;
            }
            written => written?,
        }
    }
    Ok(())
}

fn answer(request: Request) -> Response {
    match request {
        Request::Parse { raw, options } => match parse(&raw, &options) {
            Ok(message) => Response::Message(Box::new(message)),
            Err(error) => Response::ParseFailed(error),
        },
        Request::Attachment { raw, part } => match attachment(&raw, part) {
            Ok(bytes) => Response::File(bytes),
            Err(error) => Response::ParseFailed(error),
        },
        Request::Image(bytes) => match decode_image(&bytes) {
            Ok(bitmap) => Response::Bitmap(bitmap),
            Err(error) => Response::ImageFailed(error),
        },
        Request::Icons(page) => Response::Icons(site_icons(&page)),
        Request::Face(bytes) => match decode_face(&bytes) {
            Ok(bitmap) => Response::Bitmap(bitmap),
            Err(error) => Response::ImageFailed(error),
        },
        Request::Draw {
            html,
            pictures,
            look,
        } => {
            let pictures = pictures.into_iter();
            let pictures = pictures.map(|(url, file)| (url, file.into_vec())).collect();
            match draw(&html, pictures, look) {
                Ok(page) => Response::Page(Box::new(page)),
                Err(error) => Response::PageFailed(error),
            }
        }
        Request::Pdf {
            parts,
            look,
            width,
            sheets,
        } => {
            let parts = parts.into_iter().map(|(html, pictures)| Part {
                html,
                pictures: pictures
                    .into_iter()
                    .map(|(url, file)| (url, file.into_vec()))
                    .collect(),
            });
            match pdf(parts.collect(), look, width, &sheets) {
                Ok(bytes) => Response::File(bytes),
                Err(error) => Response::PageFailed(error),
            }
        }
        Request::Document { file, number, look } => match document(file, number, look) {
            Ok(sheet) => Response::Sheet(sheet),
            Err(error) => Response::PageFailed(error),
        },
    }
}
