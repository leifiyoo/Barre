//! Sound of Barre: listens for the voice mode, writes down what was said, and
//! plays the music of the first start. All of it happens on this computer.

mod mel;
mod mic;
mod music;
mod play;
mod resample;
mod whisper;
mod words;

use thiserror::Error;

pub use mic::{LONGEST, Recorder};
pub use music::{RATE as MUSIC_RATE, finish as finish_chime, intro as intro_music};
pub use play::{Playing, play};
pub use whisper::Speech;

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
    #[error("The speech model could not be read. Download it again in the voice window.")]
    BadModel,
    #[error("The recording could not be turned into text.")]
    NotUnderstood,
}
