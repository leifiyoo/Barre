//! The opening: the screen grows dark, a light gathers and opens into a card.
//! It is a window of its own over the whole screen.

use std::time::{Duration, Instant};

use gpui::{
    AnyWindowHandle, App, AppContext, Context, Entity, EventEmitter, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, ObjectFit, ParentElement, Render, Role,
    StatefulInteractiveElement, Styled, StyledImage, Task, Window, WindowBackgroundAppearance,
    WindowBounds, WindowKind, WindowOptions, black, div, img, px, white,
};
use gpui_component::{Icon, h_flex, v_flex};

use super::scene::{self, BLOOM, BUTTON, CARD, MARK, NAME, ease};
use crate::theme::{IconName, fonts};
use crate::ui::glow::Glow;

const FADE_OUT: f32 = 0.45;
const DARK: f32 = 0.86;

pub struct IntroDone;

pub struct Intro {
    started: Instant,
    /// When it began to leave.
    leaving: Option<Instant>,
    focus: FocusHandle,
    card: Glow,
    blob: Glow,
    /// Ends with the window.
    music: Option<barre_sound::Playing>,
    closing: Option<Task<()>>,
}

impl EventEmitter<IntroDone> for Intro {}

/// Opens over the screen that `over` is on. `None` if Windows does not give a
/// window, and then Barre goes on without it.
pub fn open_intro(over: &Window, cx: &mut App) -> Task<Option<Entity<Intro>>> {
    let Some(display) = over.display(cx) else {
        return Task::ready(None);
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(display.bounds())),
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
    let opening = cx.open_window(options, move |window, cx| {
        window.activate_window();
        cx.new(|cx| Intro::new(back, window, cx))
    });
    cx.spawn(async move |cx| {
        let window = opening.await.ok()?;
        cx.update(|cx| window.entity(cx).ok())
    })
}

impl Intro {
    fn new(back: AnyWindowHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        // Barre comes to the front again when this window goes.
        cx.on_release(move |_, cx| {
            // Fails only if Barre was closed meanwhile.
            let _ = back.update(cx, |_, window, _| window.activate_window());
        })
        .detach();
        // With less motion there is nothing to swell with, only two bells.
        let music = (!cfg!(test)).then(|| {
            let piece = match cx.reduce_motion() {
                true => barre_sound::finish_chime(),
                false => barre_sound::intro_music(),
            };
            barre_sound::play(piece, barre_sound::MUSIC_RATE)
        });
        Self {
            started: Instant::now(),
            leaving: None,
            focus,
            card: Glow::default(),
            blob: Glow::default(),
            music,
            closing: None,
        }
    }

    pub(super) fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.leaving.is_some() {
            return;
        }
        self.leaving = Some(Instant::now());
        self.music = None;
        cx.emit(IntroDone);
        let handle = window.window_handle();
        self.closing = Some(cx.spawn(async move |_, cx| {
            let fade = Duration::from_secs_f32(FADE_OUT);
            cx.background_executor().timer(fade).await;
            // Fails only if it is gone already.
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        }));
        cx.notify();
    }
}

impl Render for Intro {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let still = cx.reduce_motion();
        let passed = self.started.elapsed().as_secs_f32();
        // With less motion it is all there at once, and nothing moves.
        let time = if still { BUTTON + 2.0 } else { passed };
        let gone = self
            .leaving
            .map_or(0.0, |left| left.elapsed().as_secs_f32() / FADE_OUT);
        let shown = 1.0 - gone.clamp(0.0, 1.0);
        if !cfg!(test) && (!still || self.leaving.is_some() || passed < 0.5) {
            window.request_animation_frame();
        }
        let dark = ease(if still { passed * 3.0 } else { time }, 0.0, 1.4) * DARK;
        let screen = window.viewport_size();
        let (wide, high) = (screen.width.as_f32(), screen.height.as_f32());
        let drift = if still { 1.0 } else { passed };

        let open = ease(time, BLOOM, CARD);
        let spot = (open < 1.0).then(|| {
            let grown = ease(time, 0.6, BLOOM - 0.6);
            // It breathes while it grows.
            let side = 120.0 + 380.0 * grown + 14.0 * (time * 4.0).sin() * grown;
            let picture = self.blob.draw((64, 64), scene::blob(drift), window);
            img(picture)
                .absolute()
                .left(px((wide - side) / 2.0))
                .top(px((high - side) / 2.0))
                .size(px(side))
                .object_fit(ObjectFit::Fill)
                .opacity(ease(time, 0.6, 0.8) * (1.0 - open))
        });
        let card = (open > 0.0).then(|| {
            let full = (880.0_f32.min(wide * 0.86), 550.0_f32.min(high * 0.82));
            let size = |full: f32| 240.0 + (full - 240.0) * open;
            let (width, height) = (size(full.0), size(full.1));
            let round = 24.0 + (height / 2.0 - 24.0) * (1.0 - open);
            let picture = self.card.draw((96, 60), scene::surface(drift), window);
            div()
                .absolute()
                .left(px((wide - width) / 2.0))
                .top(px((high - height) / 2.0))
                .w(px(width))
                .h(px(height))
                .rounded(px(round))
                .overflow_hidden()
                // Under the picture, whose outermost pixels fade out.
                .bg(gpui::rgb(0x2250D6))
                .opacity(ease(time, BLOOM, 0.35))
                .child(
                    img(picture)
                        .absolute()
                        .size_full()
                        .rounded(px(round))
                        .object_fit(ObjectFit::Fill),
                )
                .child(self.words(time, cx))
        });
        let skip = (time < BUTTON && self.leaving.is_none()).then(|| {
            div()
                .absolute()
                .bottom(px(40.0))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .opacity(ease(time, 0.8, 0.6) * 0.6)
                .text_color(white())
                .text_size(px(14.0))
                .child(
                    div()
                        .id("skip")
                        .debug_selector(|| "skip-intro".into())
                        .role(Role::Button)
                        .cursor_pointer()
                        .px_4()
                        .py_2()
                        .child("Skip (Esc)")
                        .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx))),
                )
        });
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
            .font_family(fonts::FAMILY)
            .opacity(shown)
            .bg(black().opacity(dark))
            .children(spot)
            .children(card)
            .children(skip)
    }
}

impl Intro {
    /// The mark, then the name, then the way in.
    fn words(&self, time: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mark = ease(time, MARK, 0.7);
        let name = ease(time, NAME, 0.7);
        let button = ease(time, BUTTON, 0.6);
        let white = white();
        v_flex()
            .absolute()
            .size_full()
            .items_center()
            .justify_center()
            .gap_3()
            .text_color(white)
            .child(
                Icon::new(IconName::Mark)
                    .size(px(56.0 + 16.0 * mark))
                    .text_color(white.opacity(mark)),
            )
            .child(
                div()
                    .relative()
                    .top(px(12.0 * (1.0 - name)))
                    .opacity(name)
                    .font_family(fonts::DISPLAY)
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_size(px(44.0))
                    .child("Barre"),
            )
            .child(
                div()
                    .relative()
                    .top(px(12.0 * (1.0 - name)))
                    .opacity(name * 0.85)
                    .text_size(px(17.0))
                    .child("Your mail, on your computer."),
            )
            .child(
                h_flex().pt_4().opacity(button).child(
                    h_flex()
                        .id("get-started")
                        .debug_selector(|| "get-started".into())
                        .role(Role::Button)
                        .cursor_pointer()
                        .h(px(44.0))
                        .px_6()
                        .rounded_full()
                        .bg(white)
                        .hover(|button| button.opacity(0.9))
                        .text_color(gpui::rgb(0x1D4FD8))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_size(px(15.0))
                        .child("Get started")
                        .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx))),
                ),
            )
    }
}
