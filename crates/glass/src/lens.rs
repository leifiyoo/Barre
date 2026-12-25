//! The lens: the thumb of a switch or the pill of a choice. At rest it is an ordinary
//! shape. Held or on its way, it lifts and turns into clear glass that bends the control
//! under it.

use crate::Material;
use crate::flex::Drift;
use crate::spring::{Spring, Timing, mix};

/// Once up, it stays up at least this long.
const HANG: f32 = 0.22;
const FADE: Timing = (0.4, 1.0);

#[derive(Debug, Clone, Copy)]
pub struct Lens {
    knob: bool,
    /// How far it is lifted, by its size, which may overshoot, and by its look.
    size: Spring,
    glass: Spring,
    drift: Drift,
    held: bool,
    up: f32,
}

/// Where it is: the center and the size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub center: [f32; 2],
    pub size: [f32; 2],
}

impl Lens {
    pub fn new(material: Material) -> Self {
        Self {
            knob: material == Material::Knob,
            size: Spring::new(0.0, (0.25, 1.0)),
            glass: Spring::new(0.0, (0.25, 1.0)),
            drift: Drift::default(),
            held: false,
            up: 0.0,
        }
    }

    /// A thumb springs up and down, a choice glides.
    fn timing(&self, up: bool) -> (Timing, f32) {
        match (self.knob, up) {
            (true, true) => ((0.27, 0.625), 0.032),
            (true, false) => ((0.5, 0.7), 0.016),
            (false, _) => ((0.25, 1.0), 0.0),
        }
    }

    pub fn lift(&mut self) {
        self.held = true;
        self.up = 0.0;
        let (timing, impulse) = self.timing(true);
        self.size.push(1.0, timing, impulse);
        self.glass.push(1.0, timing, impulse);
    }

    pub fn lower(&mut self) {
        self.held = false;
    }

    /// Down at once, for people who do not want motion.
    pub fn settle(&mut self) {
        *self = Self::new(if self.knob {
            Material::Knob
        } else {
            Material::Lens
        });
    }

    /// `at` is its center along the control. Says whether it still moves.
    pub fn step(&mut self, at: f32, rest: [f32; 2], lifted: [f32; 2], seconds: f32) -> bool {
        self.up += seconds;
        if !self.held && self.size.target() == 1.0 && self.up >= HANG {
            let (timing, impulse) = self.timing(false);
            self.size.push(0.0, timing, impulse);
            self.glass.to_in(0.0, FADE);
        }
        let was_up = self.glass.value > 0.0 || self.glass.target() > 0.0;
        let mut moving = self.size.step(seconds, 1e-3) | self.glass.step(seconds, 2e-3);
        if was_up {
            moving |= self.drift.step(seconds);
            let size = if self.size.target() == 1.0 {
                lifted
            } else {
                rest
            };
            self.drift
                .follow(at + self.drift.bend().shift[0], size, self.held, seconds);
        } else {
            self.drift = Drift::default();
        }
        moving || self.size.target() == 1.0
    }

    /// Its shape now, bent by its own speed.
    pub fn shape(&self, center: [f32; 2], rest: [f32; 2], lifted: [f32; 2]) -> Shape {
        let bend = self.drift.bend();
        let size = |axis: usize| mix(rest[axis], lifted[axis], self.size.value) * bend.scale[axis];
        Shape {
            center: [center[0] + bend.shift[0], center[1] + bend.shift[1]],
            size: [size(0), size(1)],
        }
    }

    /// How much of it is glass.
    pub fn glass(&self) -> f32 {
        self.glass.value.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REST: [f32; 2] = [37.0, 24.0];
    const LIFTED: [f32; 2] = [58.0, 38.0];

    #[test]
    fn a_tap_lifts_it_for_a_moment() {
        let mut lens = Lens::new(Material::Knob);
        lens.lift();
        lens.lower();
        let mut highest = 0.0_f32;
        let steps = (0..600)
            .take_while(|_| {
                highest = highest.max(lens.glass());
                lens.step(20.0, REST, LIFTED, 1.0 / 60.0)
            })
            .count();
        assert!(highest > 0.9);
        assert!((12..180).contains(&steps), "{steps}");
        let shape = lens.shape([20.0, 14.0], REST, LIFTED);
        assert_eq!((shape.center, shape.size), ([20.0, 14.0], REST));
    }

    #[test]
    fn it_stays_up_while_it_is_held() {
        let mut lens = Lens::new(Material::Lens);
        lens.lift();
        assert!((0..600).all(|_| lens.step(20.0, REST, LIFTED, 1.0 / 60.0)));
        assert_eq!(lens.glass(), 1.0);
    }
}
