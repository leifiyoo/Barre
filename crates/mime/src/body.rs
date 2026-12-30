use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::bounded::{self, few, few_lists, few_tables};
use crate::{Headers, Invite};

/// A parsed mail. The body is plain blocks.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Message {
    pub headers: Headers,
    #[serde(deserialize_with = "few")]
    pub body: Vec<Block>,
    /// The body as plain text, for search and replies.
    pub text: String,
    /// How it starts, for the list and notifications.
    pub excerpt: String,
    /// Cleaned HTML, if somebody designed this mail. Only `barre-page` may read it,
    /// inside the sandbox.
    pub page: Option<String>,
    #[serde(deserialize_with = "few")]
    pub attachments: Vec<Attachment>,
    /// The appointment of an attached calendar file.
    pub invite: Option<Invite>,
}

impl Serialize for Message {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // The derived function. Because of `remote` it is no trait method.
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for Message {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        bounded::start();
        Self::deserialize(deserializer)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub enum Block {
    Paragraph(#[serde(deserialize_with = "few")] Vec<Span>),
    /// Level 1 to 6.
    Heading(u8, #[serde(deserialize_with = "few")] Vec<Span>),
    List {
        ordered: bool,
        #[serde(deserialize_with = "few_lists")]
        items: Vec<Vec<Block>>,
    },
    Quote(#[serde(deserialize_with = "few")] Vec<Block>),
    Code(String),
    Image(ImageRef),
    Table(#[serde(deserialize_with = "few_tables")] Vec<TableRow>),
    Rule,
}

impl Serialize for Block {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for Block {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let _level = bounded::go_deeper()?;
        Self::deserialize(deserializer)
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

/// A mail the way its sender designed it.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub bitmap: Bitmap,
    /// The size in the units of the page. The bitmap is sharper than that.
    pub width: f32,
    pub height: f32,
    #[serde(deserialize_with = "bounded::at_most::<_, _, 2_000>")]
    pub links: Vec<PageLink>,
    /// Pictures on servers that the page wants and did not get.
    #[serde(deserialize_with = "bounded::at_most::<_, _, 200>")]
    pub missing: Vec<String>,
    /// What can be marked and copied, in the order in which it is read.
    #[serde(deserialize_with = "bounded::at_most::<_, _, MOST_PAGE_LETTERS>")]
    pub lines: Vec<PageLine>,
}

/// More text than this is not offered for copying. It would be a book.
pub const MOST_PAGE_LETTERS: usize = 200_000;

/// A line of text on a page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageLine {
    pub text: String,
    pub top: f32,
    pub height: f32,
    /// As they follow each other in the text. On the page a part of them can run from
    /// right to left.
    #[serde(deserialize_with = "bounded::at_most::<_, _, MOST_PAGE_LETTERS>")]
    pub letters: Vec<PageLetter>,
    /// The sentence goes on in the next line.
    pub goes_on: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PageLetter {
    /// How much of the text it is.
    pub bytes: u16,
    pub left: f32,
    pub right: f32,
}

/// A part of a page, in its units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageLink {
    /// One for each line or box.
    #[serde(deserialize_with = "bounded::at_most::<_, _, 2_000>")]
    pub places: Vec<Place>,
    /// What stands there, for screen readers.
    pub text: String,
    pub link: Link,
}
