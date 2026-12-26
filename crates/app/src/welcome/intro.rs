//! The window of the opening. It lies over the whole screen, and in the end the
//! card becomes the window of Barre.

use std::time::{Duration, Instant};

use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, Context, FocusHandle, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Pixels, Render, Role, StatefulInteractiveElement,
    Styled, Task, Window, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions,
    black, div, px, rgb,
};

use super::card::{INK, Moment, PAPER, Pictures};
use super::clock::{BUTTON, LINE, OPEN, between, card, ease, opened, swell};
use crate::theme::{ActiveLook, fonts};

/// How long it takes to become the window of Barre, in seconds.
pub const GOING: f32 = 0.85;

pub struct Intro {
    started: Instant,
    /// When it began to go, and what time it was in the picture.
    leaving: Option<(Instant, f32)>,
    focus: FocusHandle,
    pictures: Pictures,
    /// The window of Barre, on this screen, and the color in it.
    home: Bounds<Pixels>,
    canvas: Hsla,
    /// Follows the pointer softly.
    lean: f32,
    /// Ends with the window.
    music: Option<barre_sound::Playing>,
    closing: Option<Task<()>>,
}

/// Opens over the screen that `over` is on. Without a window from the system
/// Barre goes on without it.
pub fn open_intro(over: &Window, cx: &mut App) -> Task<()> {
    let Some(display) = over.display(cx) else {
        return Task::ready(());
    };
    let screen = display.bounds();
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(screen)),
        display_id: Some(display.id()),
        titlebar: None,
        kind: WindowKind::PopUp,
        window_background: WindowBackgroundAppearance::Transparent,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        focus: true,
        show: true,
        ..WindowOptions::default()
    };
    let back = over.window_handle();
    let mut home = over.bounds();
    home.origin -= screen.origin;
    let opening = cx.open_window(options, move |window, cx| {
        window.activate_window();
        cx.new(|cx| Intro::new(back, home, window, cx))
    });
    cx.spawn(async move |_| {
        // Fails only if there is no window to be had.
        let _ = opening.await;
    })
}

impl Intro {
    fn new(
        back: AnyWindowHandle,
        home: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        // Barre comes to the front again when this window goes.
        cx.on_release(move |_, cx| {
            // Fails only if Barre was closed meanwhile.
            let _ = back.update(cx, |_, window, _| window.activate_window());
        })
        .detach();
        let music = (!cfg!(test)).then(|| {
            barre_sound::play(match cx.reduce_motion() {
                true => barre_sound::still,
                false => barre_sound::opening,
            })
        });
        Self {
            started: Instant::now(),
            leaving: None,
            focus,
            pictures: Pictures::default(),
            home,
            canvas: cx.look().canvas,
            lean: 0.0,
            music,
            closing: None,
        }
    }

    /// With less motion it is all there at once, and nothing moves.
    fn time(&self, cx: &App) -> f32 {
        match (self.leaving, cx.reduce_motion()) {
            (Some((_, time)), _) => time,
            (None, true) => BUTTON + 4.0,
            (None, false) => self.started.elapsed().as_secs_f32(),
        }
    }

    pub(super) fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.leaving.is_some() {
            return;
        }
        let time = self.time(cx);
        self.leaving = Some((Instant::now(), time));
        // The music fades below the last chord, which outlives this window.
        if self.music.take().is_some() && time > OPEN && !cx.reduce_motion() {
            barre_sound::play(barre_sound::away).play_out();
        }
        let handle = window.window_handle();
        self.closing = Some(cx.spawn(async move |_, cx| {
            let going = Duration::from_secs_f32(GOING);
            cx.background_executor().timer(going).await;
            // Fails only if it is gone already.
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        }));
        cx.notify();
    }
}

impl Render for Intro {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let still = cx.reduce_motion();
        let time = self.time(cx);
        let passed = self.started.elapsed().as_secs_f32();
        let gone = self
            .leaving
            .map_or(0.0, |(left, _)| left.elapsed().as_secs_f32());
        if !cfg!(test) && (!still || self.leaving.is_some() || passed < 0.8) {
            window.request_animation_frame();
        }
        let screen = window.viewport_size();
        let (wide, high) = (screen.width.as_f32(), screen.height.as_f32());
        if !still {
            let pointer = window.mouse_position().x.as_f32() / wide.max(1.0);
            self.lean += ((pointer * 2.0 - 1.0).clamp(-1.0, 1.0) - self.lean) * 0.05;
        }
        // The card grows into the window of Barre and takes on its color.
        let open = ease(time, OPEN, 1.5);
        let whole = card(wide, high);
        let part = if still { 0.0 } else { swell(gone, 0.0, 0.5) };
        let now = Moment {
            card: between(whole, self.home, part),
            open: between(opened(whole, open), self.home, part),
            time,
            lean: self.lean,
            words: 1.0 - ease(gone, 0.0, 0.22),
        };
        // Quite black, or a light window of Barre would show through.
        let dark = swell(passed, 0.0, 0.85) * (1.0 - swell(gone, 0.05, 0.5));
        let cover = swell(gone, 0.05, 0.4);
        // Before the horizon is open there is no card that could become a window.
        let shown = match open > 0.0 {
            true => 1.0 - swell(gone, 0.55, GOING - 0.6),
            false => 1.0 - swell(gone, 0.0, 0.5),
        };
        // Below its cover it is not drawn, or it would shine through as both fade.
        let picture = (open > 0.0 && cover < 1.0).then(|| {
            let below = self.below(&now, cx);
            let spill = self.pictures.spill(&now, window);
            let picture = self.pictures.card(&now, below, window);
            let layer = || div().absolute().size_full();
            layer()
                .opacity(if still { ease(passed, 0.2, 0.6) } else { 1.0 })
                .child(layer().opacity(1.0 - cover).child(spill))
                .child(picture)
        });
        let covered = (open > 0.0 && cover > 0.0).then(|| {
            div()
                .absolute()
                .left(now.open.left())
                .top(now.open.top())
                .w(now.open.size.width)
                .h(now.open.size.height)
                .rounded(px(28.0 - 20.0 * part))
                .bg(self.canvas)
                .opacity(cover)
        });
        let string = (time < OPEN + 0.5).then(|| self.pictures.string(&now, window));
        div()
            .id("intro")
            .role(Role::Dialog)
            .aria_label("Welcome to Barre")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "escape" | "enter" | "space") {
                    this.leave(window, cx);
                }
            }))
            .size_full()
            .relative()
            // This window has no root that would set it.
            .font_family(fonts::OPENING)
            .opacity(shown)
            .bg(black().opacity(dark))
            .children(picture)
            .children(covered)
            .children(string)
            .children((time < BUTTON && self.leaving.is_none()).then(|| skip(time, cx)))
    }
}

impl Intro {
    /// What Barre is, and the way in.
    fn below(&self, now: &Moment, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let line = ease(now.time, LINE, 1.0);
        let button = ease(now.time, BUTTON, 0.9);
        let bottom = now.card.size.height * 0.06;
        div()
            .absolute()
            .bottom(bottom)
            .left_0()
            .right_0()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .opacity(now.words)
            .child(
                div()
                    .relative()
                    .top(px(16.0 * (1.0 - line)))
                    .opacity(line)
                    .text_color(rgb(PAPER))
                    .text_size(px(21.0))
                    .child("Your mail, on your computer."),
            )
            .child(
                div()
                    .id("get-started")
                    .debug_selector(|| "get-started".into())
                    .role(Role::Button)
                    .relative()
                    .top(px(16.0 * (1.0 - button)))
                    .opacity(button)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .h(px(50.0))
                    .px(px(30.0))
                    .rounded_full()
                    .bg(rgb(PAPER))
                    .hover(|button| button.bg(rgb(0xFFFFFF)))
                    .active(|button| button.bg(rgb(0xFFE4C4)))
                    .text_color(rgb(INK))
                    .text_size(px(18.0))
                    .child("Get started")
                    .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx))),
            )
    }
}

fn skip(time: f32, cx: &mut Context<Intro>) -> impl IntoElement + use<> {
    let shown = ease(time, 1.2, 0.8) * (1.0 - ease(time, LINE, 0.3));
    div()
        .absolute()
        .bottom(px(28.0))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .opacity(shown * 0.55)
        .text_color(rgb(PAPER))
        .text_size(px(15.0))
        .child(
            div()
                .id("skip")
                .debug_selector(|| "skip-intro".into())
                .role(Role::Button)
                .cursor_pointer()
                .px_4()
                .py_2()
                .child("Skip")
                .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx))),
        )
}
