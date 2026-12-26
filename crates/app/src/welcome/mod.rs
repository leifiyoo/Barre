//! What a new user sees first: bars of color, struck one by one, that open into a card
//! with large words. Colors and music flow until the user goes on.

mod bars;
mod card;
mod clock;
mod field;
mod intro;

#[cfg(test)]
pub(crate) use intro::GOING;
pub use intro::open_intro;
