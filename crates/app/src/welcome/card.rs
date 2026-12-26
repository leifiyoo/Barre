//! The card: colors, grain and large words.

use std::sync::Arc;

use gpui::{
    Bounds, ImageSource, IntoElement, ObjectFit, ParentElement, Pixels, RenderImage, SharedString,
    Styled, StyledImage, Window, div, img, px, rgb,
};

use super::bars::{OPENED, bars};
use super::clock::{BUTTON, OPEN, TURN, ease};
use super::field::{NIGHT, Ramp, field, grain};
use crate::theme::fonts;
use crate::ui::glow::Glow;

pub const PAPER: u32 = 0xFFFAF2;

/// The two lines that stay, and when they come.
const LAST: [(&str, f32); 2] = [("Your mail.", OPEN + 0.4), ("Nobody else’s.", TURN)];
/// The wider one, for letters of size 1.
const WIDEST: f32 = 8.7;
/// How high a line is for its letters, with room for all that reaches below.
const LINE: f32 = 1.3;
/// Room for the button beside the words.
const BESIDE: f32 = 210.0;

/// The pictures that are computed.
#[derive(Default)]
pub struct Pictures {
    ramp: Ramp,
    colors: Glow,
    grain: Option<Arc<RenderImage>>,
}

/// Where the card is and what time it is on it.
pub struct Moment {
    pub card: Bounds<Pixels>,
    pub round: Pixels,
    pub time: f32,
    pub lean: f32,
    /// How much of the words is there while it goes.
    pub words: f32,
}

impl Moment {
    /// From the edge of the card to the words.
    pub fn edge(&self) -> f32 {
        (self.card.size.width.as_f32() * 0.05).clamp(28.0, 60.0)
    }

    /// In a narrow window the button is below the words.
    pub fn narrow(&self) -> bool {
        self.card.size.width < px(820.0)
    }

    fn letters(&self) -> f32 {
        let beside = if self.narrow() { 0.0 } else { BESIDE };
        let wide = self.card.size.width.as_f32() - self.edge() * 2.0 - beside;
        let high = self.card.size.height.as_f32();
        (wide / WIDEST).min(high * 0.17).max(12.0)
    }
}

fn filled(source: impl Into<ImageSource>) -> gpui::Img {
    img(source).absolute().object_fit(ObjectFit::Fill)
}

/// A line that rises word by word from behind its lower edge.
fn line(text: &'static str, letters: f32, time: f32, from: f32) -> impl IntoElement {
    let tall = letters * LINE;
    let words = text.split(' ').zip(0_u8..).map(move |(word, at)| {
        let late = f32::from(at) * 0.09;
        let up = 1.0 - ease(time, from + late, 0.75);
        div().h(px(tall)).overflow_hidden().child(
            div()
                .relative()
                .top(px(up * tall))
                .child(SharedString::new_static(word)),
        )
    });
    div()
        .h(px(tall))
        .flex()
        .gap(px(letters * 0.26))
        .line_height(px(tall))
        .whitespace_nowrap()
        .children(words)
}

impl Pictures {
    /// The button comes from outside, because it can be clicked.
    pub fn card<Button: IntoElement>(
        &mut self,
        now: &Moment,
        button: Button,
        window: &mut Window,
    ) -> impl IntoElement + use<Button> {
        let (wide, high) = (now.card.size.width.as_f32(), now.card.size.height.as_f32());
        let field = field(now.time, wide / high.max(1.0), now.lean);
        let ramp = &self.ramp;
        let colors = self
            .colors
            .draw((200, 125), |x, y| (ramp.at(field(x, y)), 1.0), window);
        let open =
            (now.time >= OPENED).then(|| filled(colors.clone()).size_full().rounded(now.round));
        let scale = window.scale_factor();
        // Made once. While the card goes, the grain may stretch.
        let made = || grain((wide * scale) as u32, (high * scale) as u32);
        let grain = self.grain.get_or_insert_with(made).clone();
        div()
            .absolute()
            .left(now.card.left())
            .top(now.card.top())
            .w(now.card.size.width)
            .h(now.card.size.height)
            .rounded(now.round)
            .overflow_hidden()
            // The outermost pixels of the colors fade out.
            .bg(rgb(NIGHT))
            .children(open)
            .children((now.time < OPENED).then(|| slits(now, &colors)))
            .child(filled(grain).size_full().rounded(now.round))
            .child(words(now))
            .child(button)
    }
}

/// The bars. Each shows its part of the one picture behind them all.
fn slits(now: &Moment, colors: &Arc<RenderImage>) -> impl IntoElement + use<> {
    let (wide, high) = (now.card.size.width.as_f32(), now.card.size.height.as_f32());
    let bars = bars(now.time).map(|bar| {
        let (left, top) = (bar.left * wide, bar.top * high);
        div()
            .absolute()
            .left(px(left))
            .top(px(top))
            // A little over the next one, or a line stays where they meet.
            .w(px(bar.width * wide + 0.5))
            .h(px(bar.height * high))
            .overflow_hidden()
            .child(
                filled(colors.clone())
                    .left(px(-left))
                    .top(px(-top))
                    .w(px(wide))
                    .h(px(high))
                    .rounded(now.round),
            )
            .child(
                div()
                    .absolute()
                    .size_full()
                    .bg(rgb(PAPER))
                    .opacity(bar.flash * 0.85),
            )
    });
    div().absolute().size_full().children(bars)
}

fn words(now: &Moment) -> impl IntoElement + use<> {
    let (time, letters, edge) = (now.time, now.letters(), now.edge());
    let last = LAST
        .into_iter()
        .zip([0.0, 1.0 - LINE])
        .map(|((text, from), close)| {
            div()
                .mt(px(close * letters))
                .child(line(text, letters, time, from))
        });
    // The letters stand on the edge, not their lines.
    let below = edge - letters * 0.26 + if now.narrow() { 72.0 } else { 0.0 };
    div()
        .absolute()
        .size_full()
        .text_color(rgb(PAPER))
        .opacity(now.words)
        .child(
            div()
                .absolute()
                .left(px(edge))
                .top(px(edge * 0.8))
                .text_size(px(20.0))
                .opacity(ease(time, BUTTON, 0.9))
                .child("Barre"),
        )
        .child(
            div()
                .absolute()
                .left(px(edge))
                .bottom(px(below))
                .font_family(fonts::LOUD)
                .text_size(px(letters))
                .child(div().flex().flex_col().children(last)),
        )
}
