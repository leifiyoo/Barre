//! The card: colors, grain and large words.

use barre_i18n::{key, t};
use std::sync::Arc;

use gpui::{
    Bounds, BoxShadow, IntoElement, ParentElement, Pixels, RenderImage, SharedString, Styled,
    TextRun, Window, black, div, font, point, px, rgb,
};

use super::backdrop::{Backdrop, COLORS, surface};
use super::clock::{BUTTON, OPEN, TURN, ease, mix};
use super::envelope::Pose;
use super::field::grain;
use super::paper::Paper;
use super::scene::{Scene, filled, layer};
use crate::theme::fonts;

pub const PAPER: u32 = 0xFFFAF2;

/// The two lines that stay, and when they come.
const LAST: [(&str, f32); 2] = [
    (key("Your mail."), OPEN + 0.72),
    (key("Nobody else’s."), TURN),
];
/// The space between two words, for letters of size 1.
const GAP: f32 = 0.26;
/// How high a line is for its letters, with room for all that reaches below.
const LINE: f32 = 1.3;
/// The corners of the letter while it is small.
const LETTER_ROUND: f32 = 12.0;
/// From here on the envelope is far below the screen.
const GROWN: f32 = 0.995;
/// Room for the button beside the words.
const BESIDE: f32 = 210.0;

/// The pictures that are computed.
#[derive(Default)]
pub struct Pictures {
    backdrop: Backdrop,
    grain: Option<Arc<RenderImage>>,
    /// Until it is drawn there is no envelope.
    pub paper: Option<Paper>,
}

/// Where the card is and what time it is on it.
pub struct Moment {
    pub card: Bounds<Pixels>,
    pub pose: Pose,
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

    /// As large as the longer line allows. `widest` is its width for letters of
    /// size 1, which differs from language to language.
    fn letters(&self, widest: f32) -> f32 {
        let beside = if self.narrow() { 0.0 } else { BESIDE };
        let wide = self.card.size.width.as_f32() - self.edge() * 2.0 - beside;
        let high = self.card.size.height.as_f32();
        (wide / widest).min(high * 0.17).max(12.0)
    }
}

/// The width of the longer line for letters of size 1.
fn widest(window: &Window) -> f32 {
    const SIZE: f32 = 100.0;
    let width = |word: &str| {
        let run = TextRun {
            len: word.len(),
            font: font(fonts::LOUD),
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let word = SharedString::from(word.to_owned());
        let shaped = window
            .text_system()
            .shape_line(word, px(SIZE), &[run], None);
        shaped.width.as_f32() / SIZE
    };
    let lines = LAST.into_iter().map(|(text, _)| {
        let words = t(text).split(' ').map(width);
        words.map(|word| word + GAP).sum::<f32>() - GAP
    });
    lines.fold(1.0, f32::max)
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
        .gap(px(letters * GAP))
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
        let shape = wide / high.max(1.0);
        let colors = self.backdrop.draw(now.time, shape, now.lean, window);
        let scale = window.scale_factor();
        // Made once. While the card goes, the grain may stretch.
        let made = || grain((wide * scale) as u32, (high * scale) as u32);
        let grain = self.grain.get_or_insert_with(made).clone();
        let scene = self.paper.as_ref().filter(|_| now.pose.grown < GROWN);
        let scene = scene.map(|paper| Scene::new(paper, now.pose, window));
        let place = |at: Bounds<Pixels>| {
            div()
                .absolute()
                .left(at.left())
                .top(at.top())
                .w(at.size.width)
                .h(at.size.height)
        };
        // Before there is an envelope there is no letter.
        let letter = (scene.is_some() || now.pose.grown > 0.0).then(|| {
            let round = px(mix(
                LETTER_ROUND * now.pose.scale,
                now.round.as_f32(),
                now.pose.grown,
            ));
            let shade = now.pose.out * now.words;
            // Whoever goes on before the card is there sees the letter fade.
            place(now.pose.letter)
                .opacity(mix(now.words, 1.0, now.pose.grown))
                .rounded(round)
                .shadow(vec![shadow(shade)])
                .child(surface(colors, COLORS, round))
                .child(filled(grain).size_full().rounded(round))
        });
        let (behind, before) = scene
            .map(|scene| {
                let [behind, before] = [scene.behind(), scene.before()];
                (behind.opacity(now.words), before.opacity(now.words))
            })
            .unzip();
        layer()
            .children(behind)
            .children(letter)
            .children(before)
            .child(
                place(now.card)
                    .overflow_hidden()
                    .child(words(now, window))
                    .child(button),
            )
    }
}

/// What floats throws a shadow on the desktop.
fn shadow(part: f32) -> BoxShadow {
    BoxShadow {
        color: black().opacity(0.4 * part),
        offset: point(px(0.0), px(22.0)),
        blur_radius: px(56.0),
        spread_radius: px(-6.0),
        inset: false,
    }
}

fn words(now: &Moment, window: &Window) -> impl IntoElement + use<> {
    let (time, edge) = (now.time, now.edge());
    let letters = now.letters(widest(window));
    let last = LAST
        .into_iter()
        .zip([0.0, 1.0 - LINE])
        .map(|((text, from), close)| {
            div()
                .mt(px(close * letters))
                .child(line(t(text), letters, time, from))
        });
    // The letters stand on the edge, not their lines.
    let below = edge - letters * GAP + if now.narrow() { 72.0 } else { 0.0 };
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
