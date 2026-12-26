//! The music of the first start, written for its picture. Barre plays it itself
//! when it is wanted, so there is no file and nobody else's rights in it.
//!
//! E flat major: single notes over a held fifth, then the strings open on the
//! fourth step, come home, and go around from there until the user goes on.

use std::thread;

use crate::Piece;
use crate::synth::{Stage, curve};
use crate::voices::{Line, note};

/// When the piano strikes in the dark, in seconds. The picture uses these too.
pub const PLUCKS: [f32; 5] = [0.9, 1.75, 2.6, 3.1, 3.45];
/// The colors flood in.
pub const OPEN: f32 = 3.9;
/// The words stand, and the round begins.
pub const HOME: f32 = 6.7;

/// Each harmony after that lasts this long, in seconds.
const CHORD: f32 = 2.8;
/// Eight of them make a round, and rounds follow each other without end.
const ROUND: f32 = CHORD * 8.0;

/// The strings from low to high: when they come in, the note they wait on, two
/// notes while it opens, in A flat and B flat over D, eight for the round, and where
/// they sit. Every one moves as little as it can.
///
/// The round: E flat, C minor, A flat, B flat, E flat over G, C minor, F minor, B flat.
const STRINGS: [(f32, u8, [u8; 10], f32); 7] = [
    (0.0, 39, [32, 38, 39, 36, 32, 34, 43, 36, 41, 34], 0.0),
    (0.2, 46, [44, 46, 46, 43, 44, 46, 46, 43, 44, 46], -0.25),
    (1.6, 55, [55, 53, 55, 55, 56, 53, 55, 55, 53, 53], 0.3),
    (2.2, 58, [60, 58, 58, 58, 60, 58, 58, 60, 56, 58], -0.5),
    (2.6, 63, [63, 62, 63, 63, 63, 62, 63, 63, 63, 63], 0.55),
    (3.0, 65, [67, 65, 67, 67, 67, 65, 67, 67, 65, 65], -0.7),
    (3.3, 70, [72, 74, 75, 74, 72, 70, 75, 72, 72, 70], 0.7),
];
/// When the harmony changes for the second time.
pub const TURN: f32 = 5.3;

/// The theme: struck alone in the dark, and answered in the light.
const THEME: [u8; 5] = [70, 77, 75, 79, 82];
/// Seconds into a round, note and force.
const ANSWER: [(f32, u8, f32); 18] = [
    (0.85, 79, 0.5),
    (1.5, 82, 0.55),
    (2.15, 77, 0.45),
    (3.4, 75, 0.45),
    (4.05, 79, 0.45),
    (6.2, 72, 0.4),
    (6.85, 77, 0.4),
    (8.6, 74, 0.35),
    (9.9, 77, 0.35),
    (12.05, 82, 0.5),
    (12.7, 84, 0.45),
    (13.35, 79, 0.42),
    (14.6, 75, 0.42),
    (15.25, 74, 0.38),
    (17.4, 80, 0.42),
    (18.05, 79, 0.38),
    (19.6, 77, 0.36),
    (20.6, 82, 0.4),
];

/// The opening and two rounds. The second one, in which the first still rings, repeats
/// until the user goes on.
pub fn opening() -> Piece {
    let length = HOME + ROUND * 2.0;
    // The two halves take about as long, and the first note does not wait.
    let (mut stage, low) = thread::scope(|scope| {
        let keys = scope.spawn(|| keys(length));
        let mut low = Stage::new(length);
        strings(&mut low, length);
        // Without the keys there are still the strings.
        (keys.join().unwrap_or_else(|_| Stage::new(length)), low)
    });
    stage.join(&low);
    stage.finish(Some(HOME + ROUND))
}

fn keys(length: f32) -> Stage {
    let mut stage = Stage::new(length);
    for (at, (start, pitch)) in PLUCKS.into_iter().zip(THEME).enumerate() {
        let side = if at % 2 == 0 { -0.25 } else { 0.25 };
        let force = 0.5 + 0.08 * at as f32;
        stage.piano(note(pitch), start, side, force);
        // The same key an octave below gives it a body.
        stage.piano(note(pitch - 12), start, side, force * 0.6);
    }
    // A breath that draws in and lets go when the colors come.
    stage.air(2.2, OPEN - 2.2, 3.0, 0.05);
    stage.drum(OPEN, 0.55);
    for (pitch, side) in [(32, 0.0), (44, 0.0), (56, -0.2), (67, 0.2)] {
        stage.piano(note(pitch), OPEN, side, 0.75);
    }
    // It runs up while the colors spread.
    for (step, pitch) in [68, 72, 75, 79, 80, 84, 87, 91].into_iter().enumerate() {
        let side = if step % 2 == 0 { -0.6 } else { 0.6 };
        let part = step as f32;
        stage.piano(note(pitch), OPEN + 0.3 + part * 0.135, side, 0.3);
    }
    stage.drum(HOME, 0.32);
    for (pitch, side) in [(39, 0.0), (51, 0.0), (67, -0.3), (75, 0.3), (82, 0.1)] {
        stage.piano(note(pitch), HOME, side, 0.65);
    }
    for round in [HOME, HOME + ROUND] {
        for (after, pitch, force) in ANSWER {
            stage.piano(note(pitch), round + after, 0.15, force);
            stage.piano(note(pitch - 12), round + after, -0.15, force * 0.5);
        }
    }
    stage
}

/// Going on to the mail: the last chord once more, and the air moves.
pub fn away() -> Piece {
    let mut stage = Stage::new(3.2);
    stage.air(0.0, 0.28, 0.7, 0.045);
    roll(&mut stage);
    stage.finish(None)
}

/// For those who want less motion: one calm chord.
pub fn still() -> Piece {
    let mut stage = Stage::new(4.0);
    roll(&mut stage);
    stage.finish(None)
}

fn roll(stage: &mut Stage) {
    for (at, (pitch, side)) in [(39, 0.0), (58, -0.3), (67, 0.3), (77, -0.2), (82, 0.2)]
        .into_iter()
        .enumerate()
    {
        stage.piano(note(pitch), 0.03 + at as f32 * 0.07, side, 0.5);
    }
}

fn strings(stage: &mut Stage, length: f32) {
    let lines = STRINGS.map(|(start, waits, notes, side)| {
        let mut steps = vec![(0.0, waits)];
        steps.extend([OPEN, TURN].into_iter().zip(notes));
        let round = notes.into_iter().skip(2);
        let rounds = round.clone().chain(round);
        steps.extend((0_u8..).map(|at| HOME + CHORD * f32::from(at)).zip(rounds));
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
        (9.2, 0.72),
        (12.3, 0.58),
        (length, 0.58),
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
        (15.0, 1_250.0),
        (length, 1_250.0),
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
        for Piece { samples, again } in [opening(), away(), still()] {
            assert!(samples.iter().all(|sample| sample.abs() <= 0.9));
            assert!(samples.iter().any(|sample| sample.abs() > 0.1));
            assert!(samples.first().is_some_and(|sample| sample.abs() < 0.02));
            let end = samples.last().copied().unwrap_or_default();
            // What follows the end: the start of the round, or silence.
            let next = again.and_then(|at| samples.get(at * 2 + 1)).copied();
            assert!((next.unwrap_or(0.0) - end).abs() < 0.03);
        }
    }

    #[test]
    fn it_opens_with_the_picture_and_goes_on_as_loud() {
        let Piece { samples, again } = opening();
        let before = loudness(&samples, OPEN - 0.5, OPEN - 0.05);
        let after = loudness(&samples, OPEN + 0.05, OPEN + 0.5);
        assert!(after > before * 1.6, "{before} then {after}");
        assert!(loudness(&samples, 0.0, 0.5) < before);
        assert!(PLUCKS.is_sorted() && PLUCKS.iter().all(|pluck| *pluck < OPEN));
        assert_eq!(again, Some(((HOME + ROUND) * RATE as f32) as usize));
        let end = HOME + ROUND * 2.0;
        let last = loudness(&samples, end - 0.4, end);
        let first = loudness(&samples, HOME + ROUND, HOME + ROUND + 0.4);
        assert!((0.6..1.6).contains(&(last / first)), "{last} then {first}");
    }
}
