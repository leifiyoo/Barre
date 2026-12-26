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

/// The corners of the card.
pub const ROUND: f32 = 20.0;
/// How much of the screen the card takes at most.
const PART: (f32, f32) = (0.66, 0.72);
/// How wide it is for its height.
const SHAPE: f32 = 1.6;
/// Below this the words get hard to read, above it the card only gets coarse.
const WIDE: (f32, f32) = (600.0, 1600.0);

/// Where the card is until it becomes the window of Barre: in the middle, and as large as
/// the screen asks for.
pub fn stage(screen: Size<Pixels>) -> Bounds<Pixels> {
    let (across, down) = (screen.width.as_f32(), screen.height.as_f32());
    let wide = (across * PART.0).min(down * PART.1 * SHAPE);
    // A small screen gives it all but a margin.
    let room = (across * 0.94).min(down * 0.9 * SHAPE);
    let wide = wide.clamp(WIDE.0, WIDE.1).min(room);
    centered(size(px(wide), px(wide / SHAPE)), screen)
}

pub fn centered(size: Size<Pixels>, screen: Size<Pixels>) -> Bounds<Pixels> {
    Bounds::centered_at(Bounds::new(Point::default(), screen).center(), size)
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
    fn curves_begin_and_end() {
        for ease in [ease, swell] {
            assert_eq!(ease(0.0, 1.0, 2.0), 0.0);
            assert_eq!(ease(9.0, 1.0, 2.0), 1.0);
        }
    }

    #[test]
    fn the_card_fits_every_screen() {
        // Small windows, MacBooks, Full HD, 4K, very wide and upright ones.
        let screens = [
            (800.0, 600.0),
            (1280.0, 800.0),
            (1470.0, 956.0),
            (1920.0, 1080.0),
            (3840.0, 2160.0),
            (3440.0, 1440.0),
            (1080.0, 1920.0),
        ];
        for (across, down) in screens {
            let card = stage(size(px(across), px(down)));
            let (wide, high) = (card.size.width.as_f32(), card.size.height.as_f32());
            assert!(wide <= across * 0.94 && high <= down * 0.9, "{across}");
            assert!(wide >= 600.0, "{across}");
            assert!((card.center().x.as_f32() - across / 2.0).abs() < 0.1);
            assert!((card.center().y.as_f32() - down / 2.0).abs() < 0.1);
        }
    }
}
