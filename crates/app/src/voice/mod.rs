//! A mail that is spoken: Barre listens, writes the words down on this computer,
//! and the AI makes a mail of them. It opens in the composer and is never sent
//! by itself.

mod ears;
mod pane;
mod people;
mod view;

use barre_core::mime::Address;

pub use ears::{Ears, InventedEars, RealEars};
pub use pane::{VoiceEvent, VoicePane};

/// The mail that was made of what was said.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    /// The open mail is answered.
    pub reply: bool,
    pub to: Vec<Address>,
    pub subject: String,
    pub text: String,
    /// What the user has to look at, such as a name that nobody has.
    pub note: Option<String>,
}
