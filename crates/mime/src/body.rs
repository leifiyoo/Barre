use std::cell::Cell;

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Headers;

/// A parsed mail. The body is plain blocks: no HTML gets past the parser.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub headers: Headers,
    pub body: Vec<Block>,
    /// The body as plain text, for search and replies.
    pub text: String,
    pub attachments: Vec<Attachment>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub enum Block {
    Paragraph(Vec<Span>),
    /// Level 1 to 6.
    Heading(u8, Vec<Span>),
    List {
        ordered: bool,
        items: Vec<Vec<Block>>,
    },
    Quote(Vec<Block>),
    Code(String),
    Image(ImageRef),
    Table(Vec<TableRow>),
    Rule,
}

impl Serialize for Block {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // The derived function. Because of `remote` it is no trait method.
        Self::serialize(self, serializer)
    }
}

/// Counts how deep blocks are nested while they are read. Blocks come from the
/// worker, and one that was taken over could send a million levels to overflow
/// the stack.
impl<'de> Deserialize<'de> for Block {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let level = Level::enter();
        if level.0 > DEEPEST {
            return Err(D::Error::custom("blocks are nested too deep"));
        }
        Self::deserialize(deserializer)
    }
}

/// `to_blocks` stays below this.
const DEEPEST: usize = 32;

thread_local! {
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

struct Level(usize);

impl Level {
    fn enter() -> Self {
        DEPTH.set(DEPTH.get() + 1);
        Self(DEPTH.get())
    }
}

impl Drop for Level {
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get().saturating_sub(1));
    }
}

/// The cells of one table row.
pub type TableRow = Vec<Vec<Block>>;

/// A run of text with one look.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    pub link: Option<Link>,
}

impl Span {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub url: String,
    /// The host the link really leads to.
    pub host: String,
    pub warning: Option<LinkWarning>,
}

/// Why a link needs a second look before it is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkWarning {
    /// The text shows another host than the link opens.
    TextNamesOtherHost,
    /// The host mixes alphabets to look like another one.
    LookAlike,
    /// The link leads to a bare IP address.
    IpAddress,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageRef {
    /// Part of the mail itself.
    Inline { part: u32 },
    /// On a server. Loading it tells the sender that the mail was opened.
    Remote { url: String, alt: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub part: u32,
    pub name: String,
    pub mime: String,
    pub size: u64,
    pub risk: Risk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Risk {
    Normal,
    /// Windows would run it.
    Executable,
}

/// A decoded picture, four bytes per pixel.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    #[serde(with = "serde_bytes")]
    pub rgba: Vec<u8>,
}
