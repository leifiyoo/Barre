//! The music of the first start, written for its picture. Barre plays it itself
//! when it is wanted, so there is no file and nobody else's rights in it.
//!
//! E flat major: single notes over a held fifth, then the strings open on the
//! fourth step and come home when the name stands in the sky.

use crate::synth::{Stage, curve};
use crate::voices::{Line, note};

/// When the string of light is struck, in seconds. The picture uses these too.
pub const PLUCKS: [f32; 5] = [0.9, 1.75, 2.6, 3.1, 3.45];
/// The horizon opens.
pub const OPEN: f32 = 3.9;
/// The sun is up and the name in its place.
pub const HOME: f32 = 6.7;

const LENGTH: f32 = 22.0;
/// When the harmony changes: A flat, B flat over D, E flat, C minor, A flat, E flat.
const CHANGES: [f32; 6] = [OPEN, 5.3, HOME, 9.5, 12.3, 15.1];

/// The strings from low to high: the note they wait on, when they come in, and
/// their note in each harmony. Every one moves as little as it can.
const STRINGS: [(f32, u8, [u8; 6], f32); 7] = [
    (0.0, 39, [32, 38, 39, 36, 32, 39], 0.0),
    (0.2, 46, [44, 46, 46, 43, 44, 46], -0.25),
    (1.6, 55, [55, 53, 55, 55, 56, 55], 0.3),
    (2.2, 58, [60, 58, 58, 58, 60, 58], -0.5),
    (2.6, 63, [63, 62, 63, 63, 63, 65], 0.55),
    (3.0, 65, [67, 65, 67, 67, 67, 67], -0.7),
    (3.3, 70, [72, 74, 75, 74, 72, 70], 0.7),
];

/// The theme: struck alone in the dark, and answered in the light.
const THEME: [u8; 5] = [70, 77, 75, 79, 82];
const ANSWER: [(f32, u8, f32); 9] = [
    (7.55, 79, 0.5),
    (8.2, 82, 0.55),
    (8.85, 77, 0.45),
    (10.1, 75, 0.45),
    (10.75, 79, 0.45),
    (12.9, 72, 0.4),
    (13.55, 77, 0.4),
    (15.3, 75, 0.4),
    (16.4, 82, 0.28),
];

/// The whole piece, left and right in turn.
pub fn opening() -> Vec<f32> {
    let mut stage = Stage::new(LENGTH);
    strings(&mut stage);
    for (at, (start, pitch)) in PLUCKS.into_iter().zip(THEME).enumerate() {
        let side = if at % 2 == 0 { -0.25 } else { 0.25 };
        let force = 0.5 + 0.08 * at as f32;
        stage.piano(note(pitch), start, side, force);
        // The same key an octave below gives it a body.
        stage.piano(note(pitch - 12), start, side, force * 0.6);
    }
    // A breath that draws in and lets go when the horizon opens.
    stage.air(2.2, OPEN - 2.2, 3.0, 0.05);
    stage.drum(OPEN, 0.55);
    for (pitch, side) in [(32, 0.0), (44, 0.0), (56, -0.2), (67, 0.2)] {
        stage.piano(note(pitch), OPEN, side, 0.75);
    }
    // It runs up while the sun does.
    for (step, pitch) in [68, 72, 75, 79, 80, 84, 87, 91].into_iter().enumerate() {
        let side = if step % 2 == 0 { -0.6 } else { 0.6 };
        let part = step as f32;
        stage.piano(note(pitch), OPEN + 0.3 + part * 0.135, side, 0.3);
    }
    stage.drum(HOME, 0.32);
    for (pitch, side) in [(39, 0.0), (51, 0.0), (67, -0.3), (75, 0.3), (82, 0.1)] {
        stage.piano(note(pitch), HOME, side, 0.65);
    }
    for (start, pitch, force) in ANSWER {
        stage.piano(note(pitch), start, 0.15, force);
        stage.piano(note(pitch - 12), start, -0.15, force * 0.5);
    }
    stage.finish()
}

/// Going on to the mail: the last chord once more, and the air moves.
pub fn away() -> Vec<f32> {
    let mut stage = Stage::new(3.2);
    stage.air(0.0, 0.28, 0.7, 0.045);
    roll(&mut stage);
    stage.finish()
}

/// For those who want less motion: one calm chord.
pub fn still() -> Vec<f32> {
    let mut stage = Stage::new(4.0);
    roll(&mut stage);
    stage.finish()
}

fn roll(stage: &mut Stage) {
    for (at, (pitch, side)) in [(39, 0.0), (58, -0.3), (67, 0.3), (77, -0.2), (82, 0.2)]
        .into_iter()
        .enumerate()
    {
        stage.piano(note(pitch), 0.03 + at as f32 * 0.07, side, 0.5);
    }
}

fn strings(stage: &mut Stage) {
    let lines = STRINGS.map(|(start, waits, notes, side)| {
        let mut steps = vec![(0.0, waits)];
        steps.extend(CHANGES.into_iter().zip(notes));
        Line { start, steps, side }
    });
    // It leans back for a moment before it opens.
    let loud = curve(&[
        (0.0, 0.0),
        (1.5, 0.16),
        (2.6, 0.22),
        (3.7, 0.55),
        (OPEN - 0.05, 0.36),
        (OPEN + 0.22, 1.0),
        (5.6, 0.84),
        (HOME + 0.15, 0.98),
        (9.2, 0.7),
        (12.3, 0.52),
        (15.1, 0.42),
        (18.0, 0.22),
        (21.5, 0.0),
    ]);
    // How far the sound is open, in hertz.
    let bright = curve(&[
        (0.0, 260.0),
        (2.6, 480.0),
        (3.75, 1_500.0),
        (OPEN, 1_100.0),
        (OPEN + 0.3, 3_400.0),
        (HOME, 2_500.0),
        (9.5, 1_500.0),
        (15.0, 900.0),
        (LENGTH, 500.0),
    ]);
    stage.strings(&lines, loud, bright);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;

    fn loudness(piece: &[f32], from: f32, to: f32) -> f32 {
        let place = |time: f32| (time * RATE as f32) as usize * 2;
        let part = piece.get(place(from)..place(to)).unwrap_or_default();
        (part.iter().map(|sample| sample * sample).sum::<f32>() / part.len() as f32).sqrt()
    }

    #[test]
    fn nothing_clips_or_clicks() {
        for piece in [opening(), away(), still()] {
            assert!(piece.iter().all(|sample| sample.abs() <= 0.9));
            assert!(piece.iter().any(|sample| sample.abs() > 0.1));
            assert!(piece.first().is_some_and(|sample| sample.abs() < 0.02));
            assert!(piece.last().is_some_and(|sample| sample.abs() < 0.02));
        }
    }

    #[test]
    fn it_opens_with_the_picture() {
        let piece = opening();
        let before = loudness(&piece, OPEN - 0.5, OPEN - 0.05);
        let after = loudness(&piece, OPEN + 0.05, OPEN + 0.5);
        assert!(after > before * 1.6, "{before} then {after}");
        assert!(loudness(&piece, 0.0, 0.5) < before);
        assert!(PLUCKS.is_sorted() && PLUCKS.iter().all(|pluck| *pluck < OPEN));
    }
}
