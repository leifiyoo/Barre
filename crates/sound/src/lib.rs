//! Sound of Barre: makes and plays the music of the first start.

mod music;
mod play;

use thiserror::Error;

pub use music::{RATE as MUSIC_RATE, finish as finish_chime, intro as intro_music};
pub use play::{Playing, play};

#[derive(Debug, Error)]
pub enum SoundError {
    #[error("Sound could not be played.")]
    NoSpeaker,
}
