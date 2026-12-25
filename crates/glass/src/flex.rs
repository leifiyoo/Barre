//! How glass gives: under a finger, and from its own speed.

use crate::spring::{Spring, Timing, mix, soft};

/// How much of the give of iOS a mouse gets. It goes further than a finger, and hides
/// nothing of what it presses.
pub const MOUSE: f32 = 0.7;

/// A size and a shift around where something rests.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bend {
    pub scale: [f32; 2],
    pub shift: [f32; 2],
}

impl Bend {
    pub const NONE: Self = Self {
        scale: [1.0; 2],
        shift: [0.0; 2],
    };
}

#[derive(Debug, Clone, Copy)]
struct Bending {
    scale: [Spring; 2],
    shift: [Spring; 2],
}

impl Default for Bending {
    fn default() -> Self {
        Self {
            scale: [Spring::new(1.0, (0.3, 1.0)); 2],
            shift: [Spring::new(0.0, (0.3, 1.0)); 2],
        }
    }
}

impl Bending {
    fn to(&mut self, bend: Bend, timing: Timing) {
        for axis in 0..2 {
            self.scale[axis].to_in(bend.scale[axis], timing);
            self.shift[axis].to_in(bend.shift[axis], timing);
        }
    }

    fn step(&mut self, seconds: f32) -> bool {
        let mut moving = false;
        for axis in 0..2 {
            moving |= self.scale[axis].step(seconds, 1e-4);
            moving |= self.shift[axis].step(seconds, 0.01);
        }
        moving
    }

    fn now(&self) -> Bend {
        Bend {
            scale: self.scale.map(|spring| spring.value),
            shift: self.shift.map(|spring| spring.value),
        }
    }
}

/// Glass under a finger. Pressed, it grows a little and lights up. Pulled, it leans
/// towards the finger, and it swings back when let go.
#[derive(Debug, Clone, Copy)]
pub struct Flex {
    bending: Bending,
    glow: Spring,
    size: [f32; 2],
    from: Option<[f32; 2]>,
    swells: bool,
}

impl Default for Flex {
    fn default() -> Self {
        Self {
            bending: Bending::default(),
            glow: Spring::new(0.0, (0.1, 1.0)),
            size: [44.0; 2],
            from: None,
            swells: true,
        }
    }
}

impl Flex {
    /// Leans and lights up, but does not grow. For a bar whose buttons grow themselves.
    pub fn of_a_bar() -> Self {
        Self {
            swells: false,
            ..Self::default()
        }
    }

    /// `at` counts from the corner of the glass.
    pub fn press(&mut self, at: [f32; 2], size: [f32; 2]) {
        self.size = size;
        self.from = Some(at);
        self.glow.to_in(1.0, (0.1, 1.0));
        self.pull(at);
    }

    pub fn pull(&mut self, at: [f32; 2]) {
        let Some(from) = self.from else { return };
        let [wide, high] = self.size;
        let (short, long) = (wide.min(high), wide.max(high));
        let large = ((short - 44.0) / 116.0).clamp(0.0, 1.0);
        let small = long < 120.0;
        let lift = if small { 16.0 } else { mix(16.0, 4.0, large) };
        let stiffness = if small {
            2_000.0
        } else {
            mix(6_000.0, 24_000.0, large)
        };
        // iOS lets glass of 44 grow. What is smaller for a mouse grows less in step.
        let swell = if self.swells { lift * MOUSE } else { 0.0 };
        let grown = 1.0 + swell * (short / 44.0).min(1.0) / long;
        // Moving within it counts a quarter of pulling past its edge.
        let pull = |axis: usize| {
            let total = at[axis] - from[axis];
            let within = at[axis].clamp(0.0, self.size[axis]) - from[axis];
            let pull = MOUSE * (total.abs() - 0.75 * within.abs()) / stiffness;
            (pull, self.size[axis] * total.signum() * pull)
        };
        let ((x, lean_x), (y, lean_y)) = (pull(0), pull(1));
        let u = ((long - 44.0) / 116.0).clamp(0.0, 1.0);
        self.bending.to(
            Bend {
                scale: [grown + x - y, grown + y - x],
                shift: [lean_x, lean_y],
            },
            (mix(0.262, 0.314, u), 0.625),
        );
    }

    pub fn release(&mut self) {
        self.from = None;
        let u = ((self.size[0].max(self.size[1]) - 44.0) / 116.0).clamp(0.0, 1.0);
        self.bending
            .to(Bend::NONE, (mix(0.4, 0.36, u), mix(0.375, 0.6, u)));
        self.glow.to_in(0.0, (0.5, 1.0));
    }

    pub fn held(&self) -> bool {
        self.from.is_some()
    }

    pub fn step(&mut self, seconds: f32) -> bool {
        self.glow.step(seconds, 2e-3) | self.bending.step(seconds)
    }

    /// Without motion only the light is left.
    pub fn settle(&mut self) {
        self.bending = Bending::default();
        self.glow.jump(self.glow.target());
    }

    pub fn bend(&self) -> Bend {
        self.bending.now()
    }

    pub fn glow(&self) -> f32 {
        self.glow.value.clamp(0.0, 1.0)
    }
}

/// A lens stretches while it speeds up and is squashed while it brakes.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Drift {
    bending: Bending,
    at: Option<f32>,
    velocity: Option<f32>,
    speeding: f32,
}

impl Drift {
    /// Follows its center on the way along the control. `size` is the one it is getting.
    pub fn follow(&mut self, at: f32, size: [f32; 2], held: bool, seconds: f32) {
        // Between two events of the same frame there is no speed to measure.
        if seconds < 0.0033 {
            return;
        }
        self.sample(at, seconds);
        let large = ((size[0].min(size[1]) - 37.0) / 33.0).clamp(0.0, 1.0);
        let strength = mix(2_000.0, 2_500.0, large);
        let movement = mix(10.0, 100.0, large);
        let (least, most) = (mix(0.9, 0.75, large), mix(1.1, 1.15, large));
        let limits = |size: f32| {
            (
                (1.0 - movement / size).max(least),
                (1.0 + movement / size).min(most),
            )
        };
        let ((low_x, high_x), (low_y, high_y)) = (limits(size[0]), limits(size[1]));
        let push = self.speeding / strength;
        let long = soft(1.0 + push * (high_x - 1.0), low_x, high_x);
        let thin = soft(1.0 + push * (low_y - 1.0), low_y, high_y);
        let way = if self.velocity.unwrap_or(0.0) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let damping = if held { 0.9 } else { 1.0 };
        self.bending.to(
            Bend {
                scale: [long, thin],
                shift: [(1.0 - long) * size[0] * way / 2.0, 0.0],
            },
            (mix(0.444, 0.5, large), mix(0.56, damping, large)),
        );
    }

    /// Smooths the place, the speed and the change of speed, each by three tenths.
    fn sample(&mut self, at: f32, seconds: f32) {
        let Some(last) = self.at.filter(|_| seconds <= 0.05) else {
            self.at = Some(at);
            self.velocity = None;
            self.speeding = 0.0;
            return;
        };
        let now = mix(last, at, 0.3);
        self.at = Some(now);
        let raw = (now - last) / seconds;
        let before = self.velocity;
        let velocity = before.map_or(raw, |before| mix(before, raw, 0.3));
        self.velocity = Some(velocity);
        let speeding = (velocity.abs() - before.unwrap_or(0.0).abs()) / seconds;
        self.speeding = match before {
            Some(_) => mix(self.speeding, speeding, 0.3),
            None => speeding,
        };
    }

    pub fn step(&mut self, seconds: f32) -> bool {
        self.bending.step(seconds)
    }

    pub fn bend(&self) -> Bend {
        self.bending.now()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressed_glass_grows_lights_up_and_goes_back() {
        let mut flex = Flex::default();
        flex.press([20.0, 16.0], [100.0, 32.0]);
        (0..120).for_each(|_| _ = flex.step(1.0 / 60.0));
        assert!(flex.bend().scale[0] > 1.03);
        assert_eq!(flex.glow(), 1.0);
        flex.release();
        (0..300).for_each(|_| _ = flex.step(1.0 / 60.0));
        assert_eq!(flex.bend(), Bend::NONE);
        assert_eq!(flex.glow(), 0.0);
    }

    #[test]
    fn a_bar_leans_and_keeps_its_size() {
        let mut flex = Flex::of_a_bar();
        flex.press([20.0, 16.0], [200.0, 40.0]);
        (0..120).for_each(|_| _ = flex.step(1.0 / 60.0));
        assert_eq!(flex.bend(), Bend::NONE);
        flex.pull([260.0, 16.0]);
        (0..120).for_each(|_| _ = flex.step(1.0 / 60.0));
        assert!(flex.bend().shift[0] > 0.5);
    }

    #[test]
    fn a_lens_that_speeds_up_gets_longer_and_thinner() {
        let mut drift = Drift::default();
        for frame in 0..8_u8 {
            let time = f32::from(frame) / 60.0;
            drift.follow(3_000.0 * time * time, [100.0, 44.0], true, 1.0 / 60.0);
            drift.step(1.0 / 60.0);
        }
        let [wide, high] = drift.bend().scale;
        assert!(wide > 1.0 && high < 1.0, "{wide} {high}");
    }
}
