//! The mark under the pointer leaves a short trail. A fast pointer jumps over rows
//! between two frames, and without it they would stay dark.

use std::time::{Duration, Instant};

use gpui::{Animation, AnimationExt, IntoElement, Styled, div, px};
use gpui_base::animation::cubic_bezier;

use crate::theme::Look;

/// How long a mark takes to fade.
const FADE: Duration = Duration::from_millis(180);
/// Between two rows that the same stroke of the pointer passes.
const STROKE: Duration = Duration::from_millis(120);
/// A jump over more rows than this is not a stroke.
const MOST: usize = 40;

#[derive(Default)]
pub struct Trail {
    /// The row that had the pointer last, and when.
    last: Option<(usize, Instant)>,
    /// The rows that fade: their place, a number for their animation, and since when.
    fading: Vec<(usize, u64, Instant)>,
    marks: u64,
}

impl Trail {
    /// The pointer came to the row at `place`, or left it.
    pub fn point(&mut self, place: usize, over: bool, now: Instant) {
        self.fading
            .retain(|(at, _, since)| *at != place && now.duration_since(*since) < FADE);
        if !over {
            self.mark(place, now);
        } else if let Some((from, at)) = self.last
            && now.duration_since(at) < STROKE
            && from.abs_diff(place) <= MOST
        {
            for passed in from.min(place)..=from.max(place) {
                if passed != place && !self.fading.iter().any(|(at, ..)| *at == passed) {
                    self.mark(passed, now);
                }
            }
        }
        self.last = Some((place, now));
    }

    fn mark(&mut self, place: usize, now: Instant) {
        self.marks += 1;
        self.fading.push((place, self.marks, now));
    }

    /// What lies behind the row at `place` while it fades.
    pub fn behind(&self, place: usize, look: &Look) -> Option<impl IntoElement + use<>> {
        let (_, number, since) = self.fading.iter().find(|(at, ..)| *at == place)?;
        if since.elapsed() >= FADE {
            return None;
        }
        let mark = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .right_0()
            .rounded(px(12.0))
            .bg(look.hover);
        let fade = Animation::new(FADE).with_easing(cubic_bezier(0.4, 0.0, 0.6, 1.0));
        Some(mark.with_animation(("trail", *number), fade, |mark, part| {
            mark.opacity(1.0 - part)
        }))
    }

    #[cfg(test)]
    fn places(&self) -> Vec<usize> {
        let mut places: Vec<_> = self.fading.iter().map(|(place, ..)| *place).collect();
        places.sort_unstable();
        places
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_that_were_jumped_over_fade_too() {
        let (mut trail, start) = (Trail::default(), Instant::now());
        trail.point(2, true, start);
        trail.point(2, false, start);
        trail.point(6, true, start + Duration::from_millis(16));
        assert_eq!(trail.places(), [2, 3, 4, 5]);
    }

    #[test]
    fn a_pointer_that_comes_back_later_leaves_no_line() {
        let (mut trail, start) = (Trail::default(), Instant::now());
        trail.point(2, false, start);
        trail.point(9, true, start + Duration::from_secs(1));
        assert!(trail.places().is_empty());
    }
}
