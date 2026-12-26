//! What single instruments sound like.

use std::f32::consts::TAU;

use crate::RATE;

pub fn note(number: u8) -> f32 {
    440.0 * ((f32::from(number) - 69.0) / 12.0).exp2()
}

/// One player of the strings: which note from when on.
pub struct Line {
    pub start: f32,
    pub steps: Vec<(f32, u8)>,
    /// From -1, left, to 1, right.
    pub side: f32,
}

/// Noise that is the same every time.
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed | 1)
    }

    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Lets low tones through, more or less steeply damped twice.
#[derive(Default)]
pub struct LowPass(f32, f32);

impl LowPass {
    pub fn next(&mut self, input: f32, hertz: f32) -> f32 {
        let part = 1.0 - (-TAU * hertz / RATE as f32).exp();
        self.0 += (input - self.0) * part;
        self.1 += (self.0 - self.1) * part;
        self.1
    }
}

/// Four players who are never quite together.
pub struct Section {
    phases: [f32; 4],
    /// The pitch glides, as a finger does on a string.
    pitch: f32,
    /// How far each one moves per sample, renewed now and then.
    steps: [f32; 4],
    count: u32,
}

const DETUNE: [f32; 4] = [-0.0042, -0.0013, 0.0016, 0.0039];

impl Section {
    pub fn new(seed: usize) -> Self {
        let phase = |at: usize| ((seed * 7 + at * 3) as f32 * 0.618).fract();
        Self {
            phases: [phase(0), phase(1), phase(2), phase(3)],
            pitch: 0.0,
            steps: [0.0; 4],
            count: 0,
        }
    }

    /// Left and right.
    pub fn next(&mut self, pitch: f32, time: f32) -> (f32, f32) {
        if self.pitch == 0.0 {
            self.pitch = pitch;
        }
        self.pitch += (pitch - self.pitch) * (18.0 / RATE as f32);
        if self.count.is_multiple_of(64) {
            for (at, (step, detune)) in self.steps.iter_mut().zip(DETUNE).enumerate() {
                let sway = (TAU * (4.7 + 0.35 * at as f32) * time + at as f32 * 1.9).sin();
                *step = self.pitch * (1.0 + detune + sway * 0.0022) / RATE as f32;
            }
        }
        self.count = self.count.wrapping_add(1);
        let mut sides = [0.0; 2];
        for (at, (phase, step)) in self.phases.iter_mut().zip(self.steps).enumerate() {
            *phase += step;
            if *phase >= 1.0 {
                *phase -= 1.0;
            }
            if let Some(side) = sides.get_mut(at % 2) {
                *side += saw(*phase, step);
            }
        }
        (
            sides[0] * 0.38 + sides[1] * 0.12,
            sides[1] * 0.38 + sides[0] * 0.12,
        )
    }
}

/// A saw tooth whose jump is rounded, so that it does not hiss.
fn saw(phase: f32, step: f32) -> f32 {
    let round = if phase < step {
        let near = phase / step;
        2.0 * near - near * near - 1.0
    } else if phase > 1.0 - step {
        let near = (phase - 1.0) / step;
        near * near + 2.0 * near + 1.0
    } else {
        0.0
    };
    2.0 * phase - 1.0 - round
}

/// A piano with felt before its strings.
pub struct Felt(Vec<Partial>);

/// A tone that dies away. It turns a pointer a little further for each sample,
/// which costs far less than a sine.
struct Partial {
    at: (f32, f32),
    turn: (f32, f32),
}

impl Felt {
    pub fn new(pitch: f32, force: f32) -> Self {
        // Low strings ring longer.
        let ring = (220.0 / pitch).powf(0.45);
        let mut partials = Vec::new();
        for number in (1..=7_u8).map(f32::from) {
            // The stiffness of a string stretches its overtones.
            let place = pitch * number * (1.0 + 0.0004 * number * number).sqrt();
            // The harder it is struck, the brighter it is.
            let part = number.powf(force - 2.6);
            let fall = (-(0.9 + 0.75 * number) / ring / RATE as f32).exp();
            // Two strings for each key, which beat against each other.
            for (tune, gain) in [(1.0, 1.0), (1.0011, 0.6)] {
                if place < 9_000.0 {
                    let angle = TAU * place * tune / RATE as f32;
                    partials.push(Partial {
                        at: (part * gain, 0.0),
                        turn: (angle.cos() * fall, angle.sin() * fall),
                    });
                }
            }
        }
        Self(partials)
    }

    pub fn next(&mut self) -> f32 {
        let mut sum = 0.0;
        for Partial { at, turn } in &mut self.0 {
            sum += at.1;
            *at = (at.0 * turn.0 - at.1 * turn.1, at.0 * turn.1 + at.1 * turn.0);
        }
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_and_saws_are_right() {
        assert!((note(69) - 440.0).abs() < 0.01);
        assert!((note(57) - 220.0).abs() < 0.01);
        assert!((0..100).all(|at| saw(at as f32 / 100.0, 0.01).abs() <= 1.01));
        let mut key = Felt::new(440.0, 0.5);
        let sounds: Vec<f32> = (0..RATE * 6).map(|_| key.next()).collect();
        assert!(sounds.iter().take(2_000).any(|sample| *sample > 0.5));
        assert!(
            sounds
                .iter()
                .rev()
                .take(2_000)
                .all(|sample| sample.abs() < 0.01)
        );
    }
}
