//! The music of the first start. Barre makes it from sine waves when it is
//! wanted, so there is no file and nobody else's rights in it.

use std::f32::consts::TAU;

pub const RATE: u32 = 44_100;

/// Where the card opens, in seconds. The picture follows the same clock.
const BLOOM: f32 = 3.2;

/// Swells while the screen grows dark, climbs while the light gathers, and opens
/// into a wide chord. Left and right in turn.
pub fn intro() -> Vec<f32> {
    let mut piece = Piece::new(9.0);
    // A low fifth that rises out of nothing.
    for (pitch, side) in [(36, -0.3), (43, 0.3), (48, 0.0)] {
        piece.pad(note(pitch), 0.0, BLOOM + 0.4, 2.6, side, 0.11);
    }
    // Bells that climb faster and faster into the chord.
    let climb = [67, 71, 74, 76, 79, 83, 86];
    for (at, pitch) in climb.iter().enumerate() {
        let part = at as f32 / climb.len() as f32;
        let start = 0.9 + 2.2 * part.powf(0.8);
        let side = if at % 2 == 0 { -0.5 } else { 0.5 };
        piece.bell(note(*pitch), start, side, 0.05 + 0.05 * part);
    }
    // The chord: C with a ninth, from deep to high.
    piece.thump(BLOOM, 0.5);
    for (pitch, side) in [
        (36, 0.0),
        (48, -0.2),
        (55, 0.2),
        (64, -0.6),
        (71, 0.6),
        (74, -0.4),
        (79, 0.4),
    ] {
        piece.pad(note(pitch), BLOOM, 4.6, 0.12, side, 0.085);
    }
    for (at, pitch) in [(0.0, 84), (0.12, 88), (0.26, 91), (0.55, 95)] {
        piece.bell(
            note(pitch),
            BLOOM + at,
            if at > 0.2 { 0.6 } else { -0.6 },
            0.07,
        );
    }
    piece.finish()
}

/// Two soft bells for "all set".
pub fn finish() -> Vec<f32> {
    let mut piece = Piece::new(2.4);
    piece.bell(note(79), 0.0, -0.3, 0.18);
    piece.bell(note(86), 0.14, 0.3, 0.16);
    piece.pad(note(55), 0.0, 1.4, 0.3, 0.0, 0.06);
    piece.finish()
}

fn note(number: u8) -> f32 {
    440.0 * ((f32::from(number) - 69.0) / 12.0).exp2()
}

struct Piece {
    left: Vec<f32>,
    right: Vec<f32>,
}

impl Piece {
    fn new(seconds: f32) -> Self {
        let length = (seconds * RATE as f32) as usize;
        Self {
            left: vec![0.0; length],
            right: vec![0.0; length],
        }
    }

    /// Adds a sound that `shape` draws over time, at a side from -1 to 1.
    fn add(&mut self, start: f32, length: f32, side: f32, shape: impl Fn(f32) -> f32) {
        let first = (start * RATE as f32) as usize;
        let count = (length * RATE as f32) as usize;
        let (to_left, to_right) = ((1.0 - side).min(1.0), (1.0 + side).min(1.0));
        let places = self.left.iter_mut().zip(&mut self.right);
        for (at, (left, right)) in places.skip(first).take(count).enumerate() {
            let value = shape(at as f32 / RATE as f32);
            *left += value * to_left;
            *right += value * to_right;
        }
    }

    /// A warm held note: two slightly detuned voices with a few overtones.
    fn pad(&mut self, pitch: f32, start: f32, length: f32, rise: f32, side: f32, gain: f32) {
        let fall = (length * 0.55).max(0.5);
        self.add(start, length, side, |time| {
            let loud = (time / rise).min(1.0).powi(2) * ((length - time) / fall).clamp(0.0, 1.0);
            let voice = |pitch: f32| {
                let angle = TAU * pitch * time;
                angle.sin() + 0.35 * (2.0 * angle).sin() + 0.12 * (3.0 * angle).sin()
            };
            (voice(pitch * 0.997) + voice(pitch * 1.003)) * 0.5 * loud * gain
        });
    }

    fn bell(&mut self, pitch: f32, start: f32, side: f32, gain: f32) {
        self.add(start, 2.0, side, |time| {
            let angle = TAU * pitch * time;
            let loud = (time / 0.004).min(1.0) * (-time * 3.2).exp();
            (angle.sin() + 0.4 * (2.76 * angle).sin() * (-time * 6.0).exp()) * loud * gain
        });
    }

    /// A deep soft beat that marks the moment.
    fn thump(&mut self, start: f32, gain: f32) {
        self.add(start, 1.2, 0.0, |time| {
            let pitch = 46.0 + 50.0 * (-time * 18.0).exp();
            (TAU * pitch * time).sin() * (-time * 4.0).exp() * (time / 0.005).min(1.0) * gain
        });
    }

    /// A room around it, a ceiling that keeps it from clipping, and a soft end.
    fn finish(mut self) -> Vec<f32> {
        room(&mut self.left, [1_557, 1_617, 1_491, 1_422]);
        room(&mut self.right, [1_580, 1_640, 1_514, 1_445]);
        let length = self.left.len();
        let tail = RATE as f32 * 0.8;
        let mut all = Vec::with_capacity(length * 2);
        for (at, (left, right)) in self.left.iter().zip(&self.right).enumerate() {
            let fade = ((length - at) as f32 / tail).min(1.0);
            all.push(left.tanh() * fade * 0.8);
            all.push(right.tanh() * fade * 0.8);
        }
        all
    }
}

/// Four echoes that feed back, as in a hall.
fn room(samples: &mut [f32], delays: [usize; 4]) {
    let dry = samples.to_vec();
    for delay in delays {
        let mut line = vec![0.0_f32; delay];
        let mut held = 0.0;
        for (at, (out, input)) in samples.iter_mut().zip(&dry).enumerate() {
            let Some(place) = line.get_mut(at % delay) else {
                break;
            };
            let echo = *place;
            // Higher tones die first.
            held = echo * 0.6 + held * 0.4;
            *place = input + held * 0.82;
            *out += echo * 0.09;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_music_neither_clips_nor_clicks() {
        for piece in [intro(), finish()] {
            assert!(piece.iter().all(|sample| sample.abs() <= 0.81));
            assert!(piece.iter().any(|sample| sample.abs() > 0.1));
            assert!(piece.first().is_some_and(|sample| sample.abs() < 0.02));
            assert!(piece.last().is_some_and(|sample| sample.abs() < 0.02));
        }
    }
}
