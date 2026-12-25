//! Springs as iOS gives them: a response in seconds and a damping ratio.

use std::f32::consts::TAU;

/// Response and damping.
pub type Timing = (f32, f32);

/// Solved exactly, so it moves the same at every frame rate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub value: f32,
    target: f32,
    velocity: f32,
    timing: Timing,
}

impl Spring {
    pub const fn new(value: f32, timing: Timing) -> Self {
        Self {
            value,
            target: value,
            velocity: 0.0,
            timing,
        }
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    /// Heads for another value and keeps its speed.
    pub fn to(&mut self, target: f32) {
        self.target = target;
    }

    pub fn to_in(&mut self, target: f32, timing: Timing) {
        self.push(target, timing, 0.0);
    }

    /// `impulse` throws it off a little harder.
    pub fn push(&mut self, target: f32, timing: Timing, impulse: f32) {
        self.timing = timing;
        self.velocity += (target - self.target) * (TAU / timing.0).powi(2) * impulse;
        self.target = target;
    }

    /// Is there at once.
    pub fn jump(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    /// Moves on, and says whether it still moves. Closer than `rest` counts as there.
    pub fn step(&mut self, seconds: f32, rest: f32) -> bool {
        let (response, damping) = self.timing;
        let w = TAU / response;
        let k = damping * w;
        let x = self.value - self.target;
        let b = self.velocity + k * x;
        let fall = (-k * seconds).exp();
        if damping < 1.0 {
            let d = w * (1.0 - damping * damping).sqrt();
            let (sin, cos) = (d * seconds).sin_cos();
            let at = x * cos + (b / d) * sin;
            self.value = self.target + fall * at;
            self.velocity = fall * (b * cos - d * x * sin - k * at);
        } else {
            let at = x + b * seconds;
            self.value = self.target + fall * at;
            self.velocity = fall * (b - k * at);
        }
        if (self.value - self.target).abs() > rest || self.velocity.abs() > rest * 10.0 {
            return true;
        }
        self.jump(self.target);
        false
    }
}

pub(crate) fn mix(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

/// How far something gives when it is pulled past its end, up to 12 times `pull`.
pub fn band(distance: f32, pull: f32) -> f32 {
    distance.signum() * 12.0 * pull * (1.0 - 1.0 / (0.55 * distance.abs() / 12.0 + 1.0))
}

/// Bends a value beyond its limits back towards them.
pub(crate) fn soft(value: f32, low: f32, high: f32) -> f32 {
    let give = (high - low) / 3.0;
    if value < low {
        low + give * (0.55 * (value - low) / give).tanh()
    } else if value > high {
        high + give * (0.55 * (value - high) / give).tanh()
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_to_rest_at_its_target() {
        for timing in [(0.4, 0.85), (0.3, 1.0), (0.27, 0.625)] {
            let mut spring = Spring::new(0.0, timing);
            spring.to(1.0);
            let steps = (0..600).take_while(|_| spring.step(1.0 / 120.0, 1e-3));
            assert!((5..300).contains(&steps.count()), "{timing:?}");
            assert_eq!(spring.value, 1.0);
        }
    }

    #[test]
    fn two_short_steps_are_one_long_step() {
        let mut one = Spring::new(0.0, (0.27, 0.625));
        one.push(1.0, (0.27, 0.625), 0.032);
        let mut two = one;
        one.step(0.02, 1e-3);
        two.step(0.01, 1e-3);
        two.step(0.01, 1e-3);
        assert!((one.value - two.value).abs() < 1e-4);
    }

    #[test]
    fn pulling_past_the_end_gives_less_and_less() {
        assert_eq!(band(0.0, 1.0), 0.0);
        assert!(band(10.0, 1.0) < 5.0);
        assert!(band(-1_000.0, 1.0) > -12.0);
    }
}
