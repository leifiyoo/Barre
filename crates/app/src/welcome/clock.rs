//! When what happens in the opening. The music in `barre-sound` was written for
//! the same moments, so they are taken from there.

use gpui::{Bounds, Pixels, Point, Size, point, px, size};

pub use barre_sound::{HOME, OPEN, PLUCKS, TURN};

/// The name and the button.
pub const BUTTON: f32 = HOME - 0.1;
/// All words stand from here on. Only the colors go on.
pub const SETTLED: f32 = HOME + 1.5;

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

/// The same as a spring that never swings over: it starts from rest and settles softly.
/// All that has weight moves like this. After `length` less than a hundredth is left.
pub fn glide(time: f32, from: f32, length: f32) -> f32 {
    let part = (time - from).max(0.0) * 7.0 / length;
    1.0 - (1.0 + part) * (-part).exp()
}

pub fn mix(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * part
}

/// The title bar of Windows, which GPUI leaves out of the bounds.
const BAR: f32 = if cfg!(windows) { 32.0 } else { 0.0 };
/// How far the card reaches over the window of Barre, to hide it with its round
/// corners.
const OVER: f32 = 12.0;
pub const ROUND: f32 = 20.0;

/// The card in front of the window of Barre, no larger than the screen.
pub fn card(home: Bounds<Pixels>, screen: Size<Pixels>) -> Bounds<Pixels> {
    let mut card = home.dilate(px(OVER));
    card.origin.y -= px(BAR);
    card.size.height += px(BAR);
    card.intersect(&Bounds::new(Point::default(), screen))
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
    fn the_card_hides_the_window() {
        for ease in [ease, swell] {
            assert_eq!(ease(0.0, 1.0, 2.0), 0.0);
            assert_eq!(ease(9.0, 1.0, 2.0), 1.0);
        }
        let screen = size(px(1600.0), px(900.0));
        let home = Bounds::new(point(px(200.0), px(100.0)), size(px(1100.0), px(700.0)));
        let over = card(home, screen);
        assert!(over.contains(&home.origin) && over.contains(&home.bottom_right()));
        assert_eq!(between(over, home, 1.0), home);
        let all = Bounds::new(Point::default(), screen);
        assert_eq!(card(all, screen), all);
    }
}
