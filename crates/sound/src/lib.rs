//! Sound of Barre: listens for the voice mode, writes down what was said, and
//! plays the music of the first start. All of it happens on this computer.

mod mic;
mod music;
mod play;
mod resample;

use thiserror::Error;

pub use mic::{LONGEST, Recorder};
pub use music::{RATE as MUSIC_RATE, finish as finish_chime, intro as intro_music};
pub use play::{Playing, play};

/// What `Speech` hears: one channel at this rate.
pub const HEARD_RATE: u32 = 16_000;

#[derive(Debug, Error)]
pub enum SoundError {
    #[error("Barre found no microphone.")]
    NoMicrophone,
    #[error(
        "Windows did not let Barre use the microphone. Allow it in the privacy settings of Windows."
    )]
    Refused,
    #[error("Sound could not be played.")]
    NoSpeaker,
}
