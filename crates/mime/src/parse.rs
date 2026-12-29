use mail_parser::MessageParser;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{Message, content, excerpt, headers, invite};

/// Providers accept at most 50 MB. With its frame it still fits into 64 MiB.
pub const LARGEST_MAIL: usize = 60 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseOptions {
    /// The names under which the account's own provider writes
    /// `Authentication-Results`.
    pub trusted_authserv: Vec<String>,
    /// Remove what marketing tools add to links to recognize the reader.
    pub strip_tracking: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum ParseError {
    #[error("This message is too large to show.")]
    TooLarge,
    #[error("This message is damaged.")]
    Damaged,
    #[error("This file is not in the message.")]
    NoSuchPart,
}

pub fn parse(raw: &[u8], options: &ParseOptions) -> Result<Message, ParseError> {
    let mail = read(raw)?;
    let content = content::read(&mail, options);
    let excerpt = excerpt::excerpt(&content.body, &content.text);
    Ok(Message {
        headers: headers::read(&mail.headers(), &options.trusted_authserv),
        body: content.body,
        excerpt,
        text: content.text,
        page: content.page,
        attachments: content.attachments,
        invite: invite::find(&mail),
    })
}

/// Splits the mail into its parts. The limits are far above any honest mail and
/// keep a hostile one from filling the memory.
fn read(raw: &[u8]) -> Result<mail_parser::Message<'_>, ParseError> {
    if raw.len() > LARGEST_MAIL {
        return Err(ParseError::TooLarge);
    }
    let parser = MessageParser::new()
        .max_depth(32)
        .max_parts(1_000)
        .max_headers(10_000)
        .max_header_size(512 * 1024)
        .max_header_values(20_000);
    parser.parse(raw).ok_or(ParseError::Damaged)
}

/// The bytes of one attachment. Part numbers stay the same for the same mail.
pub fn attachment(raw: &[u8], part: u32) -> Result<Vec<u8>, ParseError> {
    let mail = read(raw)?;
    match mail.part(part) {
        Some(part) if !part.is_multipart() => Ok(part.decoded().into_owned()),
        _ => Err(ParseError::NoSuchPart),
    }
}
