//! What a new user sees first: an envelope whose letter grows into a card with large words.
//! Colors and music flow until the user goes on.

mod backdrop;
mod card;
mod clock;
mod envelope;
mod field;
mod intro;
mod open;
mod paper;
mod scene;

pub use backdrop::{Backdrop, surface};
pub use card::PAPER;
pub use field::NIGHT;
#[cfg(test)]
pub(crate) use intro::GOING;
pub use open::{open_intro, open_intro_first};
