//! Reads raw mail into plain blocks and builds new mail.
//!
//! Everything here sees text and files from strangers. Only `barre-worker` runs
//! the reading part.

mod auth;
mod autolink;
mod body;
mod bounded;
mod build;
mod charset;
mod code;
mod content;
mod draft;
mod excerpt;
mod face;
mod fresh;
mod headers;
mod html;
mod ics;
mod image;
mod invite;
mod mailto;
mod name;
mod paper;
mod parse;
mod plain;
mod preview;
mod relay;
mod rich;
mod rsvp;
mod signature;
mod text;
mod unsubscribe;
mod webp;

pub use body::{
    Attachment, Bitmap, Block, ImageRef, Link, LinkWarning, MOST_PAGE_LETTERS, Message, Page,
    PageLetter, PageLine, PageLink, Place, Risk, Span, TableRow,
};
pub use build::{BuildError, build, build_with_logo, mailbox, redate};
pub use code::login_code;
pub use draft::{Draft, DraftFile};
pub use face::{FACE, decode_face, read_icon_addresses, site_icons};
pub use headers::{Address, AuthResults, Headers, Unsubscribe, Verdict};
pub use html::links::{link, page as page_link};
pub use html::page::is_pixel;
pub use html::{HtmlOptions, to_blocks};
pub use image::{ImageError, decode_image, picture_for_page};
pub use invite::{Invite, When};
pub use mailto::{Mailto, mailto};
pub use name::{is_bidi_control, name_risk, safe_file_name};
pub use paper::{ROOM, Slice, sheets};
pub use parse::{LARGEST_MAIL, ParseError, ParseOptions, attachment, parse};
pub use plain::from_blocks;
pub use preview::{Preview, Sheet, preview};
pub use relay::relayed_domain;
pub use rich::{FORWARDED, Look, shown, to_html};
pub use rsvp::{Answer, Rsvp, reply_file};
pub use signature::{
    LARGEST_LOGO, Logo, NARROWEST_LOGO, WIDEST_LOGO, logo, signature_text, signed_html,
};
pub use text::{is_invisible, one_line};
