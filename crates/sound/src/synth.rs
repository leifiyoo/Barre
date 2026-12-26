//! The stage on which the voices play, and the hall around it.

use std::f32::consts::TAU;

use crate::voices::{Felt, Line, LowPass, Noise, Section, note};
use crate::{Piece, RATE};

/// Longest tail of a piano note, in seconds.
const RING: f32 = 5.0;

/// Leaves the loudest moment room below the ceiling.
const LOUD: f32 = 0.7;

/// Straight lines from point to point, each a time and a value.
pub fn curve(points: &[(f32, f32)]) -> impl Fn(f32) -> f32 + use<> {
    let points = points.to_vec();
    move |time| {
        let after = points.partition_point(|(at, _)| *at <= time);
        let before = after.checked_sub(1).and_then(|at| points.get(at));
        match (before, points.get(after)) {
            (Some((from, low)), Some((to, high))) => {
                low + (high - low) * (time - from) / (to - from)
            }
            (Some((_, value)), None) | (None, Some((_, value))) => *value,
            (None, None) => 0.0,
        }
    }
}

pub struct Stage {
    left: Vec<f32>,
    right: Vec<f32>,
}

impl Stage {
    pub fn new(seconds: f32) -> Self {
        let length = (seconds * RATE as f32) as usize;
        Self {
            left: vec![0.0; length],
            right: vec![0.0; length],
        }
    }

    /// Adds what `shape` answers for each moment after `start`, at a side from -1 to 1.
    fn add(&mut self, start: f32, length: f32, side: f32, mut shape: impl FnMut(f32) -> f32) {
        let first = (start * RATE as f32) as usize;
        let count = (length * RATE as f32) as usize;
        let angle = (side + 1.0) * TAU / 8.0;
        let (to_left, to_right) = (angle.cos(), angle.sin());
        let places = self.left.iter_mut().zip(&mut self.right);
        for (at, (left, right)) in places.skip(first).take(count).enumerate() {
            let value = shape(at as f32 / RATE as f32);
            *left += value * to_left;
            *right += value * to_right;
        }
    }

    pub fn piano(&mut self, pitch: f32, start: f32, side: f32, force: f32) {
        let mut noise = Noise::new(pitch as u32 * 31 + 7);
        let mut soft = LowPass::default();
        let mut key = Felt::new(pitch, force);
        self.add(start, RING, side, |time| {
            // The hammer itself, heard more than seen.
            let hammer = match time < 0.12 {
                true => soft.next(noise.next(), 420.0) * (-time * 45.0).exp() * 0.9,
                false => 0.0,
            };
            let end = ((RING - time) / 0.5).min(1.0);
            (key.next() * 0.17 + hammer) * (time / 0.003).min(1.0) * force * end
        });
    }

    /// A deep soft drum, felt more than heard.
    pub fn drum(&mut self, start: f32, gain: f32) {
        let mut noise = Noise::new(99);
        let mut soft = LowPass::default();
        // The phase of a tone that falls from 86 to 39 hertz.
        self.add(start, 2.6, 0.0, |time| {
            let turns = 38.9 * time + 47.0 / 16.0 * (1.0 - (-time * 16.0).exp());
            let skin = soft.next(noise.next(), 180.0) * (-time * 14.0).exp() * 1.6;
            let end = ((2.6 - time) / 0.4).min(1.0);
            ((TAU * turns).sin() * (-time * 2.1).exp() + skin)
                * (time / 0.006).min(1.0)
                * gain
                * end
        });
    }

    /// Air that swells for `rise` seconds and flows off for `fall`.
    pub fn air(&mut self, start: f32, rise: f32, fall: f32, gain: f32) {
        for (side, seed) in [(-0.8, 5), (0.8, 11)] {
            let mut noise = Noise::new(seed);
            let (mut wide, mut low) = (LowPass::default(), LowPass::default());
            self.add(start, rise + fall, side, |time| {
                let up = (time / rise).min(1.0);
                let down = ((time - rise) / fall).clamp(0.0, 1.0);
                let place = 700.0 + 4_800.0 * up * up * (1.0 - down).powi(2);
                let input = noise.next();
                let band = wide.next(input, place) - low.next(input, place * 0.35);
                band * up.powi(3) * (1.0 - down).powi(3) * gain * 4.0
            });
        }
    }

    /// All lines together, as loud and as bright as the two curves say.
    pub fn strings(
        &mut self,
        lines: &[Line],
        loud: impl Fn(f32) -> f32,
        bright: impl Fn(f32) -> f32,
    ) {
        let (mut left, mut right) = (LowPass::default(), LowPass::default());
        // They change slowly, so a look now and then is enough.
        let (mut gain, mut open) = (0.0, 0.0);
        let mut players: Vec<(Section, std::iter::Peekable<_>, f32)> = lines
            .iter()
            .enumerate()
            .map(|(at, line)| (Section::new(at), line.steps.iter().peekable(), 0.0))
            .collect();
        let places = self.left.iter_mut().zip(&mut self.right).enumerate();
        for (at, (to_left, to_right)) in places {
            let time = at as f32 / RATE as f32;
            let mut sum = (0.0, 0.0);
            for ((section, steps, pitch), line) in players.iter_mut().zip(lines) {
                while let Some((_, number)) = steps.next_if(|(from, _)| *from <= time) {
                    *pitch = note(*number);
                }
                if time < line.start {
                    continue;
                }
                let (one, two) = section.next(*pitch, time);
                let come = ((time - line.start) / 1.1).min(1.0);
                // Low ones carry, high ones only shine.
                let gain = come * (130.0 / pitch.max(60.0)).powf(0.42);
                sum.0 += one * gain * (1.0 - line.side * 0.6);
                sum.1 += two * gain * (1.0 + line.side * 0.6);
            }
            if at % 32 == 0 {
                (gain, open) = (loud(time) * 0.2, bright(time));
            }
            *to_left += left.next(sum.0, open) * gain;
            *to_right += right.next(sum.1, open) * gain;
        }
    }

    /// Both at once, into this one.
    pub fn join(&mut self, other: &Self) {
        let sides = [
            (&mut self.left, &other.left),
            (&mut self.right, &other.right),
        ];
        for (to, from) in sides {
            to.iter_mut().zip(from).for_each(|(to, from)| *to += from);
        }
    }

    /// Puts it into a hall and keeps it from clipping. It ends softly, or goes on at
    /// `again`, in seconds, for ever.
    pub fn finish(self, again: Option<f32>) -> Piece {
        let length = self.left.len();
        let mut hall = Hall::new();
        let tail = RATE as f32 * 0.9;
        let mut samples = Vec::with_capacity(length * 2);
        for (at, (left, right)) in self.left.iter().zip(&self.right).enumerate() {
            let (far_left, far_right) = hall.next(*left, *right);
            let fade = match again {
                Some(_) => 1.0,
                None => ((length - at) as f32 / tail).min(1.0),
            };
            samples.push(((left + far_left) * LOUD).tanh() * fade * 0.85);
            samples.push(((right + far_right) * LOUD).tanh() * fade * 0.85);
        }
        let again = again.map(|time| (time * RATE as f32) as usize);
        if let Some(again) = again {
            seam(&mut samples, again * 2);
        }
        Piece { samples, again }
    }
}

/// Blends the end into what comes before `again`, so that the jump back is not heard.
fn seam(samples: &mut [f32], again: usize) {
    let long = (RATE as usize).min(again);
    let before = samples
        .get(again - long..again)
        .unwrap_or_default()
        .to_vec();
    let end = samples.len().saturating_sub(long);
    let count = before.len().max(1) as f32;
    let places = samples.iter_mut().skip(end).zip(before).enumerate();
    for (at, (sample, before)) in places {
        let part = at as f32 / count;
        // Strings that are not in step need more than half of each in the middle.
        *sample = *sample * (1.0 - part).powf(0.7) + before * part.powf(0.7);
    }
}

/// Eight echoes that feed each other, as the walls of a hall do.
struct Hall {
    lines: [Vec<f32>; 8],
    held: [f32; 8],
    /// What is left of a sound after one way through each line.
    kept: [f32; 8],
    /// Takes the deep tones out, which would only rumble.
    low: [LowPass; 2],
    at: usize,
}

const WALLS: [usize; 8] = [1_427, 1_781, 2_063, 2_399, 2_707, 3_079, 3_467, 3_911];
/// Seconds until an echo is a thousand times softer.
const FADES: f32 = 3.0;

impl Hall {
    fn new() -> Self {
        Self {
            lines: WALLS.map(|length| vec![0.0; length]),
            held: [0.0; 8],
            kept: WALLS.map(|length| 10_f32.powf(-3.0 * length as f32 / (FADES * RATE as f32))),
            low: Default::default(),
            at: 0,
        }
    }

    fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let [low_left, low_right] = &mut self.low;
        let inputs = [
            left - low_left.next(left, 140.0),
            right - low_right.next(right, 140.0),
        ];
        let mut echoes = [0.0; 8];
        let walls = self.lines.iter().zip(&mut self.held).zip(self.kept);
        for (echo, ((line, held), kept)) in echoes.iter_mut().zip(walls) {
            let sound = line.get(self.at % line.len()).copied().unwrap_or(0.0);
            // Higher tones die first.
            *held += (sound - *held) * 0.42;
            *echo = *held * kept;
        }
        let shared = echoes.iter().sum::<f32>() * 0.25;
        let mut out = [0.0; 2];
        for (number, (line, echo)) in self.lines.iter_mut().zip(echoes).enumerate() {
            let length = line.len();
            let input = inputs.get(number % 2).copied().unwrap_or(0.0);
            if let Some(place) = line.get_mut(self.at % length) {
                *place = input + echo - shared;
            }
            if let Some(side) = out.get_mut(number % 2) {
                *side += if number % 4 < 2 { echo } else { -echo };
            }
        }
        self.at += 1;
        (out[0] * 0.3, out[1] * 0.3)
    }
}
