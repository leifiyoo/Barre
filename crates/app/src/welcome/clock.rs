//! When what happens in the opening. The music in `barre-sound` was written for
//! the same moments, so they are taken from there.

use gpui::{Bounds, Pixels, point, px, size};

pub use barre_sound::{HOME, OPEN, PLUCKS};

/// The name begins to rise behind the hills.
pub const NAME: f32 = OPEN + 0.9;
pub const LINE: f32 = HOME - 0.1;
pub const BUTTON: f32 = HOME + 0.25;
/// Nothing but the slow drift is left from here on.
pub const SETTLED: f32 = OPEN + 5.0;

/// Where the horizon is, from the top of the card.
pub const HORIZON: f32 = 0.6;

/// 0 before `from`, 1 after `from + length`, slowing down at the end.
pub fn ease(time: f32, from: f32, length: f32) -> f32 {
    let left = 1.0 - ((time - from) / length).clamp(0.0, 1.0);
    1.0 - left.powi(4)
}

/// The same with a soft beginning.
pub fn swell(time: f32, from: f32, length: f32) -> f32 {
    let part = ((time - from) / length).clamp(0.0, 1.0);
    part * part * part * (part * (part * 6.0 - 15.0) + 10.0)
}

pub fn mix(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * part
}

/// The whole card in the middle of a screen.
pub fn card(wide: f32, high: f32) -> Bounds<Pixels> {
    let width = 1120.0_f32.min(wide * 0.86);
    let height = 700.0_f32.min(high * 0.84);
    Bounds::new(
        point(px((wide - width) / 2.0), px((high - height) / 2.0)),
        size(px(width), px(height)),
    )
}

/// What is open of it: from the horizon up and down.
pub fn opened(card: Bounds<Pixels>, open: f32) -> Bounds<Pixels> {
    let height = card.size.height * open;
    let top = card.top() + (card.size.height - height) * HORIZON;
    Bounds::new(point(card.left(), top), size(card.size.width, height))
}

/// On the way from one place to the other.
pub fn between(from: Bounds<Pixels>, to: Bounds<Pixels>, part: f32) -> Bounds<Pixels> {
    let mix = |from: Pixels, to: Pixels| from + (to - from) * part;
    Bounds::new(
        point(mix(from.left(), to.left()), mix(from.top(), to.top())),
        size(
            mix(from.size.width, to.size.width),
            mix(from.size.height, to.size.height),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_opens_from_the_horizon() {
        for ease in [ease, swell] {
            assert_eq!(ease(0.0, 1.0, 2.0), 0.0);
            assert_eq!(ease(9.0, 1.0, 2.0), 1.0);
        }
        let whole = card(1600.0, 900.0);
        assert_eq!(opened(whole, 1.0), whole);
        let line = opened(whole, 0.0);
        assert_eq!(line.size.height, px(0.0));
        assert!((line.top() - whole.top() - whole.size.height * HORIZON).abs() < px(0.01));
        assert_eq!(between(line, whole, 1.0), whole);
    }
}
