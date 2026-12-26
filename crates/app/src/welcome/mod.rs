//! What a new user sees first: large words on colors that flow, with music, until
//! the user goes on.

mod card;
mod clock;
mod field;
mod intro;

#[cfg(test)]
pub(crate) use intro::GOING;
pub use intro::open_intro;
