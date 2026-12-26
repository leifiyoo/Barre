//! What a new user sees first: a string of light in the dark that becomes the
//! horizon, and a morning with the name of Barre in it.

mod card;
mod clock;
mod intro;
mod land;
mod sky;
mod string;

#[cfg(test)]
pub(crate) use intro::GOING;
pub use intro::open_intro;
