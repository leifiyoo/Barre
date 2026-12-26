//! What a new user sees: an opening on a dark screen, and after the first
//! account a short tour to try the main keys.

mod intro;
mod scene;
mod tour;
mod tour_scenes;

pub use intro::{IntroDone, open_intro};
#[cfg(test)]
pub(crate) use tour::REST;
pub use tour::{Tour, TourDone};
