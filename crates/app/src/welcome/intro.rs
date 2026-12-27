//! The window of the opening. It lies over the whole screen, and in the end the
//! card becomes the window of Barre.

use barre_i18n::t;
use std::time::{Duration, Instant};

use gpui::{
    App, AppContext, Context, FocusHandle, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Task, Window, black, div, px,
    rgb,
};

use super::card::{Moment, PAPER, Pictures};
use super::clock::{BUTTON, OPEN, ROUND, SETTLED, between, centered, ease, mix, stage, swell};
use super::envelope::{self, pose};
use super::field::NIGHT;
use super::open::Home;
use super::paper::Paper;
use crate::theme::{ActiveLook, fonts};

/// How long it takes to become the window of Barre, in seconds.
pub const GOING: f32 = 0.85;
/// How dark the screen gets around the card. What lies there stays visible.
const DARK: f32 = 0.5;
/// When the card has become the window, and that window has to be there.
const ARRIVED: f32 = 0.5;
/// The corners of a window.
const CORNERS: f32 = if cfg!(target_os = "macos") { 12.0 } else { 8.0 };

pub struct Intro {
    started: Instant,
    /// When it began to go, and what time it was in the picture.
    leaving: Option<(Instant, f32)>,
    focus: FocusHandle,
    pictures: Pictures,
    home: Home,
    /// The color in the window of Barre.
    canvas: Hsla,
    /// The size the envelope is drawn for, and the drawing of it.
    drawn: Option<(f32, Task<()>)>,
    /// Follows the pointer softly.
    lean: f32,
    /// Goes on until this window goes.
    music: Option<barre_sound::Playing>,
    closing: Option<Task<()>>,
}

impl Intro {
    pub fn new(home: Home, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        // Barre comes to the front again when this window goes.
        cx.on_release(|this, cx| {
            this.reveal();
            if let Home::Waits(back, ..) = this.home {
                // Fails only if Barre was closed meanwhile.
                let _ = back.update(cx, |_, window, _| window.activate_window());
            }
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
            drawn: None,
            lean: 0.0,
            music,
            closing: None,
        }
    }

    /// Draws the envelope for this screen. Only the system knows how large the window
    /// became, so this waits for the first picture.
    fn prepare(&mut self, size: f32, cx: &mut Context<Self>) {
        if self.drawn.as_ref().is_some_and(|(drawn, _)| *drawn == size) {
            return;
        }
        let drawing = cx.background_spawn(async move { Paper::new(size) });
        let task = cx.spawn(async move |this, cx| {
            let paper = drawing.await;
            // Fails only if the opening is gone already.
            let _ = this.update(cx, |this, _| this.pictures.paper = Some(paper));
        });
        self.drawn = Some((size, task));
    }

    fn reveal(&mut self) {
        if let Home::Waits(_, _, curtain) = &mut self.home {
            *curtain = None;
        }
    }

    /// With less motion it is all there at once, and nothing moves.
    fn time(&self, cx: &App) -> f32 {
        match (self.leaving, cx.reduce_motion()) {
            (Some((_, time)), _) => time,
            (None, true) => SETTLED,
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
        let opens = match &mut self.home {
            Home::Later(_, opens) => opens.take(),
            Home::Waits(..) => None,
        };
        self.closing = Some(cx.spawn(async move |this, cx| {
            let clock = cx.background_executor().clone();
            let wait = |seconds| clock.timer(Duration::from_secs_f32(seconds));
            wait(ARRIVED).await;
            // The card lies over all of it now. Fails only if this window is gone already.
            let _ = this.update(cx, |this, _| this.reveal());
            if let Some(opens) = opens {
                // Barre ends with its last window, so the next one has to be there first.
                cx.update(opens).await;
            }
            wait(GOING - ARRIVED).await;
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
        if !still {
            let pointer = window.mouse_position().x / screen.width.max(px(1.0));
            self.lean += ((pointer * 2.0 - 1.0).clamp(-1.0, 1.0) - self.lean) * 0.05;
        }
        let card = stage(screen);
        if !still {
            self.prepare(envelope::scale(card.size) * window.scale_factor(), cx);
        }
        let home = match self.home {
            Home::Waits(_, place, _) => place,
            Home::Later(size, _) => centered(size, screen),
        };
        // The card becomes the window of Barre and takes on its color.
        let part = if still {
            0.0
        } else {
            swell(gone, 0.0, ARRIVED)
        };
        let card = between(card, home, part);
        let now = Moment {
            card,
            pose: pose(time, card, screen),
            round: px(mix(ROUND, CORNERS, part)),
            time,
            lean: self.lean,
            words: 1.0 - ease(gone, 0.0, 0.22),
        };
        let dark = swell(passed, 0.05, 0.95) * (1.0 - swell(gone, 0.05, 0.5));
        // Without a card there is nothing to turn into the window: the letter just fades.
        let cover = swell(gone, 0.05, 0.4) * now.pose.grown;
        let shown = 1.0 - swell(gone, 0.55, GOING - 0.6);
        // Below its cover it is not drawn, or it would shine through as both fade.
        let picture = (cover < 1.0).then(|| {
            let button = self.button(&now, cx);
            div()
                .absolute()
                .size_full()
                .opacity(ease(passed, 0.0, 0.5))
                .child(self.pictures.card(&now, button, window))
        });
        let covered = (cover > 0.0).then(|| {
            div()
                .absolute()
                .left(now.card.left())
                .top(now.card.top())
                .w(now.card.size.width)
                .h(now.card.size.height)
                .rounded(now.round)
                .bg(self.canvas)
                .opacity(cover)
        });
        div()
            .id("intro")
            .role(Role::Dialog)
            .aria_label(t("Welcome to Barre"))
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
            .bg(black().opacity(dark * DARK))
            .children(picture)
            .children(covered)
    }
}

impl Intro {
    /// The way in.
    fn button(&self, now: &Moment, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let there = ease(now.time, BUTTON, 0.9);
        let place = div()
            .absolute()
            .bottom(px(now.edge()))
            .opacity(now.words * there);
        let place = match now.narrow() {
            true => place.left(px(now.edge())),
            false => place.right(px(now.edge())),
        };
        place.child(
            div()
                .id("get-started")
                .debug_selector(|| "get-started".into())
                .role(Role::Button)
                .relative()
                .top(px(16.0 * (1.0 - there)))
                .cursor_pointer()
                .flex()
                .items_center()
                .h(px(52.0))
                .px(px(28.0))
                .rounded_full()
                .bg(rgb(PAPER))
                .hover(|button| button.bg(rgb(0xFFFFFF)))
                .active(|button| button.bg(rgb(0xDCE6FF)))
                .text_color(rgb(NIGHT))
                .text_size(px(18.0))
                .child(t("Get started"))
                .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx))),
        )
    }
}
