//! The light of the website behind the words: slow threads of color that stand on the
//! lower edge. The same sum as `website/src/silk.js`, computed small and stretched.

use std::sync::{Arc, OnceLock};
use std::time::Instant;

use gpui::{App, IntoElement, ParentElement, Pixels, RenderImage, Size, Styled, Window, div, px};

use crate::ui::glow::{Color, Glow, color};
use crate::ui::grain::{grain, surface};

/// Above the light.
pub const NIGHT: u32 = 0x04060F;
const COLORS: [u32; 5] = [0x03050F, 0x0B1C5C, 0x2F6BFF, 0xFFB08A, 0xFFF1E2];
/// How much of the window the light takes, from below. The same on every page that
/// shows it, so that it does not change from one to the next.
const SHARE: f32 = 0.55;
/// Wider than high, because the threads change from side to side.
const PIXELS: (u32, u32) = (420, 150);
/// The light moves so slowly that more pictures would look the same.
const PICTURES_A_SECOND: f32 = 20.0;

#[derive(Default)]
pub struct Silk {
    light: Glow,
    last: Option<(i64, Arc<RenderImage>)>,
    /// Grain makes it look printed, and hides the steps between the colors.
    grain: Option<((u32, u32), Arc<RenderImage>)>,
}

impl Silk {
    pub fn draw(
        &mut self,
        screen: Size<Pixels>,
        window: &mut Window,
        cx: &App,
    ) -> impl IntoElement + use<> {
        // One clock for all pages: the light goes on where it was.
        static SINCE: OnceLock<Instant> = OnceLock::new();
        let still = cx.reduce_motion();
        let time = match still {
            true => 0.0,
            false => SINCE.get_or_init(Instant::now).elapsed().as_secs_f32(),
        };
        if !still && !cfg!(test) {
            window.request_animation_frame();
        }
        let (wide, high) = (screen.width, screen.height * SHARE);
        let step = (time * PICTURES_A_SECOND) as i64;
        let light = match &self.last {
            Some((last, light)) if *last == step => light.clone(),
            _ => {
                let across = wide.as_f32().max(1.0);
                let down = high.as_f32().max(1.0);
                let shade = threads(step as f32 / PICTURES_A_SECOND, across, down);
                let light = self.light.draw(PIXELS, shade, window);
                self.last = Some((step, light.clone()));
                light
            }
        };
        // Over the whole window, so that it has no edge of its own.
        let size = (screen.width.as_f32() as u32, screen.height.as_f32() as u32);
        let dots = match &self.grain {
            Some((made, dots)) if *made == size => dots.clone(),
            _ => {
                let dots = grain(size.0, size.1);
                if let Some((_, old)) = self.grain.replace((size, dots.clone())) {
                    // It fails only if the picture is not there any more.
                    let _ = window.drop_image(old);
                }
                dots
            }
        };
        let light = div()
            .absolute()
            .left_0()
            .bottom_0()
            .w(wide)
            .h(high)
            .child(surface(light, PIXELS, px(0.0)));
        // Placed by hand, or the padding of the page would push it down.
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(light)
            .child(gpui::img(dots).absolute().size_full().opacity(0.5))
    }
}

/// The color at a place of the light, `x` and `y` from 0 to 1 downwards. It comes out of
/// the night towards the lower edge.
fn threads(time: f32, wide: f32, high: f32) -> impl Fn(f32, f32) -> (Color, f32) {
    let colors = COLORS.map(color);
    let night = color(NIGHT);
    let least = wide.min(high * 1.6);
    let t = time * 0.045;
    move |x, y| {
        let up = 1.0 - y;
        let (from_x, from_y) = ((x - 0.5) * wide / least, (up - 0.5) * high / least);
        let (mut px, py) = (0.8 * from_x - 0.6 * from_y, 0.6 * from_x + 0.8 * from_y);
        px += 0.34 * (py * 1.7 + t).sin() + 0.16 * (py * 3.1 - t * 1.4 + 1.0).sin();
        px += 0.18 * noise(px * 1.4 + t * 0.5, py * 1.4 + t * 0.5);
        // Four sets of threads, each finer and fainter than the one before.
        let value = noise(px * 2.2 + 3.0, py * 0.35 + 3.0) * 0.5
            + noise(px * 7.0 + 9.0, py * 0.5 + time * 0.03 + 9.0) * 0.27
            + noise(px * 24.0 + 21.0, py * 0.7 + 21.0) * 0.17
            + noise(px * 70.0 + 40.0, py * 1.1 + 40.0) * 0.09;
        let low = smooth(0.12, 0.95, up + 0.2 * (x - 0.5).abs());
        let value = smooth(0.22, 0.8, value) * (1.12 + (0.1 - 1.12) * low);
        let light = ramp(&colors, value);
        // Soft at the upper edge, so that nobody sees where the light ends.
        let there = smooth(0.0, 0.55, y) * 0.92;
        let mixed = [0, 1, 2].map(|part| mix(night, light, part, there));
        (mixed, 1.0)
    }
}

fn mix(from: Color, to: Color, part: usize, by: f32) -> f32 {
    let from = from.get(part).copied().unwrap_or_default();
    let to = to.get(part).copied().unwrap_or_default();
    from + (to - from) * by
}

fn ramp(colors: &[Color; 5], value: f32) -> Color {
    let value = value.clamp(0.0, 1.0) * 4.0;
    let [mut now, rest @ ..] = *colors;
    let mut from = 0.0;
    for next in rest {
        let by = smooth(from, from + 1.0, value);
        now = [0, 1, 2].map(|part| mix(now, next, part, by));
        from += 1.0;
    }
    now
}

fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let part = ((value - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

fn hash(x: f32, y: f32) -> f32 {
    let fract = |value: f32| value - value.floor();
    let (mut x, mut y) = (fract(x * 123.34), fract(y * 456.21));
    let add = x * (x + 45.32) + y * (y + 45.32);
    x += add;
    y += add;
    fract(x * y)
}

/// Smooth noise from 0 to 1.
fn noise(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let ease = |part: f32| part * part * part * (part * (part * 6.0 - 15.0) + 10.0);
    let (right_by, down_by) = (ease(x - left), ease(y - top));
    let line = |y: f32| {
        let (from, to) = (hash(left, y), hash(left + 1.0, y));
        from + (to - from) * right_by
    };
    let (first, second) = (line(top), line(top + 1.0));
    first + (second - first) * down_by
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_night_above_and_light_below() {
        let shade = threads(3.0, 1440.0, 560.0);
        assert_eq!(shade(0.5, 0.0).0.map(f32::round), color(NIGHT));
        let brightest = (0..100_u8)
            .map(|x| shade(f32::from(x) / 100.0, 0.97).0.iter().sum::<f32>())
            .fold(0.0, f32::max);
        assert!(brightest > 300.0);
    }
}
