//! What a mail looks like after parsing. Reading and writing mail comes in
//! milestone 3.

mod body;
mod draft;
mod headers;

pub use body::{
    Attachment, Bitmap, Block, ImageRef, Link, LinkWarning, Message, Risk, Span, TableRow,
};
pub use draft::{Draft, DraftFile};
pub use headers::{Address, AuthResults, Headers, Unsubscribe, Verdict};
