//! The spell checker: the word lists of Hunspell on Linux, the one of the system
//! on macOS. Both run on this computer only.

#[cfg_attr(target_os = "macos", path = "spelling/mac.rs")]
#[cfg_attr(not(target_os = "macos"), path = "spelling/linux.rs")]
mod lists;

pub use lists::{Speller, spellers};

/// More would fill the menu that shows them.
const SUGGESTIONS: usize = 5;
