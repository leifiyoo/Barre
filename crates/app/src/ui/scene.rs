//! Small pictures for places without mail. They are layers in the colors of the
//! theme, and one of them moves into place once. Nothing moves after that.

use gpui::{
    AnimationExt, App, Div, Hsla, IntoElement, ParentElement, Pixels, Styled, div, px, svg,
};

use crate::motion;
use crate::theme::{ActiveLook, Look};

const WIDTH: f32 = 120.0;
const HEIGHT: f32 = 96.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    /// Everything is read: the letter is out of its envelope.
    Done,
    /// Nothing is written yet.
    Letter,
    Flag,
    /// A search without results.
    Nothing,
    /// A letter whose address is covered.
    Hidden,
}

pub fn scene(scene: Scene, cx: &App) -> impl IntoElement + use<> {
    let look = *cx.look();
    let place = div()
        .relative()
        .flex_none()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .overflow_hidden();
    let id = ("scene", scene as usize);
    match scene {
        Scene::Done => place
            .child(layer("envelope-back", tint(&look, 0.2)))
            .child(rises(sheet(56.0, 3, &look).left(px(32.0)), id, 34.0, 16.0))
            .child(layer("envelope-front", tint(&look, 0.1))),
        Scene::Letter => place
            .child(
                sheet(64.0, 2, &look)
                    .left(px(20.0))
                    .top(px(18.0))
                    .opacity(0.6),
            )
            .child(rises(sheet(64.0, 4, &look).left(px(36.0)), id, 24.0, 8.0)),
        Scene::Flag => place
            .child(rises(
                part("flag", 72.0, 48.0, tint(&look, 0.2)).left(px(34.0)),
                id,
                36.0,
                10.0,
            ))
            .child(
                div()
                    .absolute()
                    .left(px(30.0))
                    .top(px(8.0))
                    .bottom_0()
                    .w(px(5.0))
                    .rounded_full()
                    .bg(tint(&look, 0.45)),
            ),
        Scene::Hidden => place
            .child(
                div()
                    .absolute()
                    .left(px(8.0))
                    .top(px(16.0))
                    .w(px(104.0))
                    .h(px(70.0))
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(tint(&look, 0.14))
                    .bg(look.canvas)
                    .child(
                        // The stamp.
                        div()
                            .absolute()
                            .right(px(10.0))
                            .top(px(10.0))
                            .w(px(14.0))
                            .h(px(18.0))
                            .rounded(px(3.0))
                            .bg(tint(&look, 0.2)),
                    ),
            )
            .child(rises(
                div()
                    .absolute()
                    .left(px(24.0))
                    .w(px(64.0))
                    .h(px(14.0))
                    .rounded_full()
                    .bg(tint(&look, 0.55)),
                id,
                30.0,
                52.0,
            )),
        Scene::Nothing => place
            .child(sheet(64.0, 4, &look).left(px(20.0)).top(px(6.0)))
            .child(rises(
                div()
                    .absolute()
                    .left(px(52.0))
                    .w(px(56.0))
                    .h(px(56.0))
                    .child(part("lens-glass", 56.0, 56.0, look.canvas).opacity(0.85))
                    .child(part("lens", 56.0, 56.0, tint(&look, 0.5))),
                id,
                52.0,
                34.0,
            )),
    }
}

/// From one height to another while it fades in.
fn rises(element: Div, id: (&'static str, usize), from: f32, to: f32) -> impl IntoElement {
    element.with_animation(id, motion::scene_in(), move |element, part| {
        let top: Pixels = motion::between(px(from), px(to), part);
        element.top(top).opacity(part)
    })
}

/// Never see-through, because the layers lie over each other.
fn tint(look: &Look, part: f32) -> Hsla {
    look.canvas.blend(look.ink.opacity(part))
}

fn layer(name: &str, color: Hsla) -> impl IntoElement + use<> {
    part(name, WIDTH, HEIGHT, color)
}

fn part(name: &str, width: f32, height: f32, color: Hsla) -> Div {
    div().absolute().w(px(width)).h(px(height)).child(
        svg()
            .path(format!("scene/{name}.svg"))
            .size_full()
            .text_color(color),
    )
}

/// A page with gray lines for words.
fn sheet(width: f32, lines: usize, look: &Look) -> Div {
    let line = |place: usize| {
        div()
            .h(px(4.0))
            .w(gpui::relative([0.5, 1.0, 0.85, 0.65][place % 4]))
            .rounded_full()
            .bg(tint(look, 0.18))
    };
    div()
        .absolute()
        .w(px(width))
        .h(px(74.0))
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(7.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(tint(look, 0.14))
        .bg(look.canvas)
        .children((0..lines).map(line))
}
