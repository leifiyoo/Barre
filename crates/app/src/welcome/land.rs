//! The hills before the sun, and the birds. Everything is drawn as paths, so it
//! is sharp on every screen.

use std::f32::consts::TAU;

use gpui::{
    Bounds, Hsla, PathBuilder, Pixels, Window, linear_color_stop, linear_gradient, point, px,
};

use super::clock::{OPEN, ease};
use super::sky::blend;
use crate::ui::glow::{Color, color};

struct Hill {
    /// Its middle height and how far it reaches up from there, from the top.
    base: f32,
    reach: f32,
    shape: f32,
    /// How near it is, from 0 to 1: near ones move more.
    near: f32,
    /// At its edge and in the mist below, in the morning.
    colors: (u32, u32),
}

const HILLS: [Hill; 5] = [
    hill(0.600, 0.09, 1.3, 0.08, (0xE8A78C, 0xF6CBAA)),
    hill(0.665, 0.10, 4.1, 0.2, (0x8FA39A, 0xD9B9A0)),
    hill(0.715, 0.09, 7.7, 0.42, (0x3F757A, 0x7DA09B)),
    hill(0.765, 0.05, 2.2, 0.7, (0x124650, 0x1D565F)),
    hill(0.945, 0.07, 9.1, 1.0, (0x062630, 0x0A2F39)),
];
const NIGHT: (u32, u32) = (0x020C11, 0x06191F);

const fn hill(base: f32, reach: f32, shape: f32, near: f32, colors: (u32, u32)) -> Hill {
    Hill {
        base,
        reach,
        shape,
        near,
        colors,
    }
}

/// The outline of a hill at a place, in parts of the height of the card.
fn edge(hill: &Hill, place: f32) -> f32 {
    let waves = [(1.3, 1.0), (2.9, 0.5), (6.1, 0.22), (13.0, 0.1)];
    let mut sum = 0.0;
    for (at, (often, much)) in (0_u8..).zip(waves) {
        let turn = place * often * 2.2 + hill.shape * (f32::from(at) + 1.7) * 2.4 + f32::from(at);
        sum += much * (1.0 - turn.sin().abs());
    }
    hill.base - hill.reach * (sum - 0.9)
}

/// What the picture is seen through, and from where.
pub struct View {
    /// The whole card, and the part of it that is open.
    pub card: Bounds<Pixels>,
    pub open: Bounds<Pixels>,
    pub round: f32,
    pub time: f32,
    pub day: f32,
    /// Where the pointer is, from -1 to 1.
    pub lean: f32,
}

impl View {
    /// The lowest place that may be painted there: the corners are round.
    fn floor(&self, x: f32) -> f32 {
        let (left, right) = (self.open.left().as_f32(), self.open.right().as_f32());
        let into = self.round - (x - left).min(right - x).max(0.0);
        let bottom = self.open.bottom().as_f32();
        match into > 0.0 {
            true => bottom - self.round + (self.round * self.round - into * into).max(0.0).sqrt(),
            false => bottom,
        }
    }
}

/// About as far apart as the corners of the outline are, in pixels.
const STEP: f32 = 5.0;

pub fn paint_hills(view: &View, window: &mut Window) {
    let (left, wide) = (view.card.left().as_f32(), view.card.size.width.as_f32());
    let (top, high) = (view.card.top().as_f32(), view.card.size.height.as_f32());
    let steps = (wide / STEP).ceil().max(2.0) as u16;
    for hill in &HILLS {
        // They come up one after the other, the near ones from further below.
        let up = 1.0 - ease(view.time, OPEN + 0.1 * hill.near, 2.6);
        let sunk = up * (0.03 + 0.2 * hill.near);
        let shift = (view.time * 0.0035 + view.lean * 0.012) * hill.near;
        let place = |step: u16| {
            let part = f32::from(step) / f32::from(steps);
            let x = left + wide * part;
            let floor = view.floor(x);
            let y = top + high * (edge(hill, part + shift) + sunk);
            (x, y.min(floor), floor)
        };
        let mut path = PathBuilder::fill();
        let (x, y, _) = place(0);
        path.move_to(point(px(x), px(y)));
        for step in 1..=steps {
            let (x, y, _) = place(step);
            path.line_to(point(px(x), px(y)));
        }
        // The floor is only bent in the corners.
        for step in (0..=steps).rev() {
            let (x, _, floor) = place(step);
            path.line_to(point(px(x), px(floor)));
        }
        path.close();
        let Ok(path) = path.build() else { continue };
        let (at_edge, below) = hill.colors;
        let shade = |night: u32, day: u32| hsla(blend(color(night), color(day), view.day));
        let mist = (0.17 / (1.0 - hill.base + hill.reach)).min(1.0);
        window.paint_path(
            path,
            linear_gradient(
                180.0,
                linear_color_stop(shade(NIGHT.0, at_edge), 0.0),
                linear_color_stop(shade(NIGHT.1, below), mist),
            ),
        );
    }
}

/// From left to right: how far behind the first, how much higher, how big.
const FLOCK: [(f32, f32, f32); 6] = [
    (0.0, 0.0, 1.0),
    (0.03, 0.022, 0.8),
    (0.038, -0.024, 0.85),
    (0.066, 0.043, 0.7),
    (0.075, -0.045, 0.75),
    (0.11, 0.012, 0.6),
];
/// Seconds from one side to the other.
const FLIGHT: f32 = 15.0;

/// They cross the sun, each a bent stroke like the flap of an envelope.
pub fn paint_birds(view: &View, window: &mut Window) {
    let since = view.time - (OPEN + 0.6);
    if since <= 0.0 {
        return;
    }
    let part = (since / FLIGHT).rem_euclid(1.6);
    let (wide, high) = (
        view.card.size.width.as_f32(),
        view.card.size.height.as_f32(),
    );
    for (at, (behind, over, big)) in (0_u8..).zip(FLOCK) {
        let along = part * 1.25 - 0.08 - behind;
        if !(-0.02..=1.02).contains(&along) {
            continue;
        }
        let x = view.card.left().as_f32() + wide * along;
        let rise = 0.33 - 0.17 * along + 0.012 * (since * 0.9 + f32::from(at)).sin();
        let y = view.card.top().as_f32() + high * (rise + over);
        let beat = (TAU * 1.5 * since + f32::from(at) * 1.3).sin();
        let span = wide * 0.0085 * big;
        let tip = span * (0.35 + 0.55 * beat);
        let mut path = PathBuilder::stroke(px(1.9 * big));
        path.move_to(point(px(x - span), px(y - tip)));
        path.curve_to(
            point(px(x), px(y)),
            point(px(x - span * 0.4), px(y - tip * 0.9 - span * 0.12)),
        );
        path.curve_to(
            point(px(x + span), px(y - tip)),
            point(px(x + span * 0.4), px(y - tip * 0.9 - span * 0.12)),
        );
        // A stroke that cannot be built is a bird too small to see.
        if let Ok(path) = path.build() {
            window.paint_path(path, hsla(color(0x062630)).opacity(0.85));
        }
    }
}

pub fn hsla([red, green, blue]: Color) -> Hsla {
    gpui::Rgba {
        r: red / 255.0,
        g: green / 255.0,
        b: blue / 255.0,
        a: 1.0,
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::welcome::clock::{card, opened};

    #[test]
    fn hills_stay_in_the_card_and_the_near_ones_are_lower() {
        let card = card(1600.0, 900.0);
        let view = View {
            card,
            open: opened(card, 1.0),
            round: 28.0,
            time: 9.0,
            day: 1.0,
            lean: 0.0,
        };
        let (left, middle) = (card.left().as_f32(), card.center().x.as_f32());
        assert_eq!(view.floor(middle), card.bottom().as_f32());
        assert_eq!(view.floor(left), card.bottom().as_f32() - 28.0);
        let mean = |hill: &Hill| {
            (0..50_u8)
                .map(|at| edge(hill, f32::from(at) / 50.0))
                .sum::<f32>()
        };
        let heights = HILLS.map(|hill| mean(&hill));
        assert!(heights.is_sorted());
    }
}
