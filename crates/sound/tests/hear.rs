//! Writes down a real recording. The model is too large for the repository, so
//! this runs only on request: `BARRE_SPEECH` names a folder with the three files
//! of the model and `jfk-16.wav`, made from `tests/jfk.flac` of openai/whisper
//! as one channel of 16 kHz and 16 bits.

use std::path::PathBuf;

#[test]
#[ignore = "needs the speech model"]
fn a_recording_is_written_down() {
    let folder = PathBuf::from(std::env::var_os("BARRE_SPEECH").unwrap());
    let wav = std::fs::read(folder.join("jfk-16.wav")).unwrap();
    let (pairs, _) = wav[44..].as_chunks::<2>();
    let samples: Vec<f32> = pairs
        .iter()
        .map(|two| f32::from(i16::from_le_bytes(*two)) / 32_768.0)
        .collect();
    let mut speech = barre_sound::Speech::load(&folder).unwrap();
    let text = speech.text(&samples).unwrap();
    assert!(
        text.contains("ask what you can do for your country"),
        "{text}"
    );
}
