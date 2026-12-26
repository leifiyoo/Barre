//! The card with the morning in it, layer by layer.

use std::sync::Arc;

use gpui::{
    Bounds, ImageSource, IntoElement, ObjectFit, ParentElement, Pixels, RenderImage, Styled,
    StyledImage, Window, canvas, div, img, linear_color_stop, linear_gradient, px, rgb, white,
};

use super::clock::{HORIZON, NAME, OPEN, SETTLED, ease, mix, swell};
use super::land::{View, hsla, paint_birds, paint_hills};
use super::sky::{at_height, grain, sky};
use super::string;
use crate::theme::fonts;
use crate::ui::glow::{Glow, color};

pub const PAPER: u32 = 0xFFF8EC;
pub const INK: u32 = 0x062630;
const ROUND: f32 = 28.0;

/// The pictures that are computed. The sky and the light behind the card stay
/// as they are once it is day.
#[derive(Default)]
pub struct Pictures {
    sky: Glow,
    spill: Glow,
    halo: Glow,
    grain: Option<Arc<RenderImage>>,
}

/// Where the card is and what time it is on it.
pub struct Moment {
    pub card: Bounds<Pixels>,
    pub open: Bounds<Pixels>,
    pub time: f32,
    pub lean: f32,
    /// How much of the words is there while it goes.
    pub words: f32,
}

impl Moment {
    pub fn day(&self) -> f32 {
        swell(self.time, OPEN - 0.2, 3.6)
    }

    /// The middle of the sun, from the top of the card.
    fn sun(&self) -> f32 {
        mix(0.84, 0.385, ease(self.time, OPEN + 0.1, 3.0))
    }

    fn round(&self) -> f32 {
        ROUND.min(self.open.size.height.as_f32() / 2.0)
    }
}

fn filled(source: impl Into<ImageSource>) -> gpui::Img {
    img(source).absolute().object_fit(ObjectFit::Fill)
}

impl Pictures {
    /// The string and its light. Gone once the horizon is open.
    pub fn string(&mut self, now: &Moment, window: &mut Window) -> impl IntoElement + use<> {
        let time = now.time;
        let width = now.card.size.width.as_f32() * string::length(time);
        let middle = (
            now.card.center().x.as_f32(),
            now.card.top().as_f32() + now.card.size.height.as_f32() * HORIZON,
        );
        let halo = match self.halo.kept() {
            Some(halo) => halo,
            None => self.halo.draw((96, 48), string::halo, window),
        };
        let shown = 1.0 - swell(time, OPEN + 0.05, 0.35);
        let tall = 230.0 * (0.55 + 0.45 * string::flare(time));
        div()
            .absolute()
            .size_full()
            .opacity(shown)
            .child(
                filled(halo)
                    .left(px(middle.0 - width * 0.6))
                    .top(px(middle.1 - tall / 2.0))
                    .w(px(width * 1.2))
                    .h(px(tall))
                    .opacity(string::flare(time) * 0.7),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        string::paint(middle, width, time, 1.0, window);
                    },
                )
                .absolute()
                .size_full(),
            )
    }

    /// Light that falls from the card onto the dark screen.
    pub fn spill(&mut self, now: &Moment, window: &mut Window) -> impl IntoElement + use<> {
        let spill = match self.spill.kept() {
            Some(spill) => spill,
            None => self.spill.draw(
                (64, 48),
                |x, y| {
                    let away = ((x * 2.0 - 1.0).powi(2) + (y * 2.0 - 1.0).powi(2)).sqrt();
                    (color(0xFF7A4A), (1.0 - away).max(0.0).powi(2))
                },
                window,
            ),
        };
        let (wide, high) = (now.open.size.width * 1.7, now.open.size.height * 1.9);
        filled(spill)
            .left(now.open.center().x - wide / 2.0)
            .top(now.open.center().y - high / 2.0)
            .w(wide)
            .h(high)
            .opacity(now.day() * 0.5)
    }

    /// Sky, sun, name, hills. The words below come from outside, because they
    /// can be clicked.
    pub fn card<Below: IntoElement>(
        &mut self,
        now: &Moment,
        below: Below,
        window: &mut Window,
    ) -> impl IntoElement + use<Below> {
        let (card, open) = (now.card, now.open);
        let (wide, high) = (card.size.width.as_f32(), card.size.height.as_f32());
        let over = (card.top() - open.top()).as_f32();
        let round = px(now.round());
        let day = now.day();
        let kept = self.sky.kept().filter(|_| now.time > SETTLED);
        let sky = match kept {
            Some(sky) => sky,
            None => {
                let from = -over / high;
                let part = open.size.height.as_f32() / high;
                let color = sky(day, now.sun(), wide / high);
                let shade = move |x: f32, y: f32| (color(x, from + y * part), 1.0);
                self.sky.draw((320, 120), shade, window)
            }
        };
        let radius = high * 0.265;
        let sun = div()
            .absolute()
            .left(px(wide / 2.0 - radius))
            .top(px(over + high * now.sun() - radius))
            .size(px(radius * 2.0))
            .rounded_full()
            .bg(linear_gradient(
                180.0,
                linear_color_stop(rgb(0xFF6A3A), 0.0),
                linear_color_stop(rgb(0xFF4A2B), 1.0),
            ));
        // As large as fits the sky. It rises from behind the hills.
        let letters = (wide * 0.182).min(high * 0.3);
        let rise = 1.0 - ease(now.time, NAME, 2.4);
        let name = div()
            .absolute()
            .left_0()
            .w(px(wide))
            .top(px(over + high * (0.505 + 0.36 * rise) - letters))
            .h(px(letters * 1.3))
            .line_height(px(letters * 1.3))
            .text_center()
            .font_family(fonts::NAME)
            .text_size(px(letters))
            .text_color(rgb(PAPER))
            .opacity(now.words * swell(now.time, NAME - 0.1, 0.4))
            .child("Barre");
        let layer = |paint: fn(&View, &mut Window)| {
            let view = View {
                card,
                open,
                round: now.round(),
                time: now.time,
                day,
                lean: now.lean,
            };
            canvas(|_, _, _| (), move |_, (), window, _| paint(&view, window))
                .absolute()
                .size_full()
        };
        let scale = window.scale_factor();
        // Made once. While the card goes, the grain may stretch.
        let grain = (now.time > OPEN + 1.0).then(|| {
            let made = || grain((wide * scale) as u32, (high * scale) as u32);
            self.grain.get_or_insert_with(made).clone()
        });
        div()
            .absolute()
            .left(open.left())
            .top(open.top())
            .w(open.size.width)
            .h(open.size.height)
            .rounded(round)
            .overflow_hidden()
            // Under the sky, whose outermost pixels fade out.
            .bg(linear_gradient(
                180.0,
                linear_color_stop(hsla(at_height(-over / high, day)), 0.0),
                linear_color_stop(hsla(color(INK)), 1.0),
            ))
            .child(filled(sky).size_full().rounded(round))
            .child(sun)
            .child(layer(paint_birds))
            .child(name)
            .child(layer(paint_hills))
            .children(grain.map(|grain| {
                filled(grain)
                    .size_full()
                    .rounded(round)
                    .opacity(ease(now.time, OPEN + 1.0, 1.5) * now.words)
            }))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .rounded(round)
                    .border_1()
                    .border_color(white().opacity(0.14)),
            )
            .child(below)
    }
}
