//! How the envelope moves. Every stroke of the piano does one thing: it comes, its flap
//! comes loose, it opens, the letter rises, and it drops away. Then the letter grows into
//! the card.

use std::f32::consts::PI;

use gpui::{Bounds, Pixels, Size, point, px, size};

use super::clock::{OPEN, PLUCKS, between, glide, mix};

/// The envelope at its full size, and the letter in it.
pub const WIDE: f32 = 456.0;
pub const HIGH: f32 = 300.0;
const LETTER: (f32, f32) = (412.0, 260.0);
/// From the hinge to the tip of the flap.
pub const FLAP: f32 = 188.0;
/// How large it is for the card.
const PART: f32 = 0.39;
/// It sinks while the letter rises, so that the letter ends in the middle.
const SINK: f32 = 104.0;
const RISE: f32 = SINK + 8.0;
/// How far the flap turns when it comes loose.
const AJAR: f32 = 0.55;
/// How much larger the tip gets on its way through the air, as things that come closer do.
const NEAR: f32 = 0.12;
/// Room for the shadow above the envelope while it waits below the screen.
const BELOW: f32 = 30.0;

/// Where everything is at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub body: Bounds<Pixels>,
    pub letter: Bounds<Pixels>,
    /// How large everything is drawn.
    pub scale: f32,
    /// How far the flap is turned, from closed at 0 to open at pi.
    pub turn: f32,
    /// The warm light from inside, from 0 to 1.
    pub light: f32,
    /// How far the letter is out, from 0 to 1.
    pub out: f32,
    /// How far the letter is the card, from 0 to 1.
    pub grown: f32,
}

/// How large the envelope is for this card.
pub fn scale(card: Size<Pixels>) -> f32 {
    let (wide, high) = (card.width.as_f32() / WIDE, card.height.as_f32() / HIGH);
    (wide * PART).min(high * PART * 1.6).clamp(0.3, 1.25)
}

pub fn pose(time: f32, card: Bounds<Pixels>, screen: Size<Pixels>) -> Pose {
    let [comes, loosens, opens, rises, drops] = PLUCKS;
    let scale = scale(card.size);
    let there = glide(time, comes - 0.12, 1.05);
    let loose = glide(time, loosens, 0.7);
    let open = glide(time, opens, 1.0);
    let out = glide(time, rises - 0.05, 1.1);
    let gone = glide(time, drops - 0.05, 1.5);
    let grown = glide(time, OPEN - 0.03, 1.15);

    let middle = card.center();
    let rest = middle.y.as_f32() - HIGH / 2.0 * scale;
    let below = screen.height.as_f32() + BELOW * scale;
    let come = mix(below, rest, there) + SINK * scale * open;
    // Far enough that the open flap is gone too, while it is still fast.
    let away = (below + FLAP * scale - rest) * 1.3;
    let wide = px(WIDE * scale);
    let body = Bounds::new(
        point(middle.x - wide / 2.0, px(come + away * gone)),
        size(wide, px(HIGH * scale)),
    );
    let paper = size(px(LETTER.0 * scale), px(LETTER.1 * scale));
    let center = come + (HIGH / 2.0 + RISE - SINK - RISE * out) * scale;
    let folded = Bounds::new(
        point(
            middle.x - paper.width / 2.0,
            px(center) - paper.height / 2.0,
        ),
        paper,
    );
    Pose {
        body,
        letter: between(folded, card, grown),
        scale,
        turn: AJAR * loose + (PI - AJAR) * open,
        light: 0.4 * loose + 0.6 * open,
        out,
        grown,
    }
}

/// How long the turned flap looks: below 0 it points up.
pub fn flap(turn: f32) -> f32 {
    FLAP * turn.cos() / (1.0 - NEAR * turn.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poses() -> impl Iterator<Item = (f32, Pose)> {
        let screen = size(px(1600.0), px(900.0));
        let card = Bounds::new(point(px(210.0), px(60.0)), size(px(1180.0), px(744.0)));
        (0..900_u16).map(move |step| {
            let time = f32::from(step) / 100.0;
            (time, pose(time, card, screen))
        })
    }

    #[test]
    fn it_comes_from_below_and_leaves_the_card() {
        for (time, pose) in poses() {
            if time < 0.7 {
                assert!(pose.body.top() >= px(900.0) && pose.letter.top() >= px(900.0));
            }
            if time > OPEN + 1.0 {
                assert!(
                    pose.body.top() - px(FLAP * pose.scale) > px(900.0),
                    "{time}"
                );
            }
        }
        let (_, last) = poses().last().unwrap();
        assert!((last.letter.size.width - px(1180.0)).abs() < px(0.1));
        assert!((last.letter.top() - px(60.0)).abs() < px(0.1));
        assert!((last.turn - PI).abs() < 1e-3);
    }

    #[test]
    fn the_letter_never_cuts_through_the_envelope() {
        for (time, pose) in poses() {
            let inside = pose.letter.bottom() > pose.body.top();
            if inside && time < OPEN + 1.0 {
                assert!(pose.letter.size.width < pose.body.size.width, "{time}");
            }
            // Nor does it stick out before the flap is out of its way.
            if flap(pose.turn) > 0.0 {
                assert!(pose.letter.top() >= pose.body.top(), "{time}");
            }
        }
    }

    #[test]
    fn nothing_jumps() {
        for ((time, one), (_, next)) in poses().zip(poses().skip(1)) {
            let step = |one: Pixels, next: Pixels| (next - one).abs() < px(30.0);
            assert!(step(one.body.top(), next.body.top()), "{time}");
            assert!(step(one.letter.top(), next.letter.top()), "{time}");
            assert!(step(one.letter.left(), next.letter.left()), "{time}");
            assert!((flap(next.turn) - flap(one.turn)).abs() < 20.0, "{time}");
        }
    }
}
