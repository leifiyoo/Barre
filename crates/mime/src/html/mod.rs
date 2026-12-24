//! HTML mail as plain blocks, and as a cleaned page if somebody designed it.

mod blocks;
mod frames;
mod hosts;
pub mod links;
pub mod page;
pub mod pieces;
mod sanitize;
mod shown;
mod style;
mod table;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::Block;

#[derive(Debug, Clone, Default)]
pub struct HtmlOptions {
    /// Remove what marketing tools add to links to recognize the reader.
    pub strip_tracking: bool,
    /// The pictures inside the mail: `Content-ID` to part number.
    pub parts: HashMap<String, u32>,
}

/// Turns an HTML mail into blocks. Never fails: what it does not know is left
/// out, and text always stays.
pub fn to_blocks(html: &str, options: &HtmlOptions) -> Vec<Block> {
    let (html, cut) = sanitize::clean(html);
    blocks::build(&html, cut, options)
}
