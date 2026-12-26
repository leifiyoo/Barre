//! Sound of Barre: makes and plays the music of the first start.

mod play;
mod score;
mod synth;
mod voices;

use thiserror::Error;

pub use play::{Playing, play};
pub use score::{HOME, OPEN, PLUCKS, away, opening, still};

/// Samples per second in everything that is made here.
pub const RATE: u32 = 44_100;

#[derive(Debug, Error)]
pub enum SoundError {
    #[error("Sound could not be played.")]
    NoSpeaker,
}
