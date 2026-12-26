//! The short tour after the first account: four keys to try, on pretend mail.
//! No key pressed here touches real mail.

use std::time::{Duration, Instant};

use gpui::{
    Context, EventEmitter, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Task, Window, black, div, px,
};
use gpui_component::{h_flex, v_flex};

use crate::keys;
use crate::theme::{ActiveLook, concentric};
use crate::ui::glow::Glow;
use crate::ui::{plain_button, primary_button, quiet_button, title};

/// How long the result of a key stays before the next step comes.
pub(crate) const REST: Duration = Duration::from_millis(1100);
const WIDTH: f32 = 440.0;
const ROUND: f32 = 24.0;
const PADDING: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Archive,
    Write,
    Find,
    Speak,
    Ready,
}

impl Step {
    pub const TRIES: [Self; 4] = [Self::Archive, Self::Write, Self::Find, Self::Speak];

    fn after(self) -> Self {
        match self {
            Self::Archive => Self::Write,
            Self::Write => Self::Find,
            Self::Find => Self::Speak,
            Self::Speak | Self::Ready => Self::Ready,
        }
    }

    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Archive => ("Press E to archive", "Done mail leaves the inbox."),
            Self::Write => ("Press C to write", "A new mail opens."),
            Self::Find => ("Press Ctrl K to find", "Mail, people and actions."),
            Self::Speak => ("Press V to speak a mail", "Say what it is about."),
            Self::Ready => ("You're all set", "Your mail is ready."),
        }
    }
}

pub struct TourDone;

pub struct Tour {
    pub(super) step: Step,
    /// The key of this step was pressed.
    pub(super) tried: bool,
    /// Since when this step is on screen, or was tried.
    pub(super) since: Instant,
    pub(super) focus: FocusHandle,
    /// Goes to the next step after a moment.
    resting: Option<Task<()>>,
    pub(super) glow: Glow,
    /// Ends with the tour.
    chime: Option<barre_sound::Playing>,
}

impl EventEmitter<TourDone> for Tour {}

impl Tour {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            step: Step::Archive,
            tried: false,
            since: Instant::now(),
            focus,
            resting: None,
            glow: Glow::default(),
            chime: None,
        }
    }

    #[cfg(test)]
    pub fn is_done(&self) -> bool {
        self.step == Step::Ready
    }

    pub(super) fn try_step(&mut self, step: Step, cx: &mut Context<Self>) {
        if self.step != step || self.tried {
            return;
        }
        self.tried = true;
        self.since = Instant::now();
        self.resting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            // Fails only if the tour is closed already.
            let _ = this.update(cx, Self::next);
        }));
        cx.notify();
    }

    pub(super) fn next(&mut self, cx: &mut Context<Self>) {
        if self.step == Step::Ready {
            cx.emit(TourDone);
            return;
        }
        self.step = self.step.after();
        self.tried = false;
        self.resting = None;
        self.since = Instant::now();
        if self.step == Step::Ready && !cfg!(test) {
            let piece = barre_sound::finish_chime();
            self.chime = Some(barre_sound::play(piece, barre_sound::MUSIC_RATE));
        }
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let pressed = &event.keystroke;
        if pressed.modifiers.control || pressed.modifiers.alt {
            return;
        }
        match pressed.key.as_str() {
            "e" => self.try_step(Step::Archive, cx),
            "c" => self.try_step(Step::Write, cx),
            "v" => self.try_step(Step::Speak, cx),
            "enter" => self.next(cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for Tour {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let (head, line) = self.step.words();
        let ready = self.step == Step::Ready;
        let dots = h_flex().gap_1p5().children(Step::TRIES.map(|step| {
            let here = step == self.step;
            div()
                .h(px(6.0))
                .w(px(if here { 16.0 } else { 6.0 }))
                .rounded_full()
                .bg(match here {
                    true => look.accent,
                    false => look.ink_secondary.opacity(0.35),
                })
        }));
        let onward = match ready {
            true => primary_button("tour-open", "Open inbox"),
            false => plain_button("tour-next", "Next"),
        };
        let skip = (!ready).then(|| {
            quiet_button("tour-skip", "Skip")
                .debug_selector(|| "tour-skip".into())
                .on_click(cx.listener(|_, _, _, cx| cx.emit(TourDone)))
        });
        let foot = h_flex()
            .justify_between()
            .items_center()
            .child(match ready {
                true => div(),
                false => div().child(dots),
            })
            .child(
                h_flex().gap_2().children(skip).child(
                    onward
                        .debug_selector(|| "tour-next".into())
                        .on_click(cx.listener(|this, _, _, cx| this.next(cx))),
                ),
            );
        let card = v_flex()
            .w(cx.look().size(WIDTH))
            .max_w_full()
            .p(px(PADDING))
            .gap_3()
            .rounded(px(ROUND))
            .bg(look.pane())
            .shadow_lg()
            .child(
                div()
                    .h(cx.look().size(180.0))
                    .rounded(concentric(ROUND, PADDING))
                    .overflow_hidden()
                    .relative()
                    .bg(look.canvas)
                    .border_1()
                    .border_color(look.fill())
                    .child(self.stage(window, cx)),
            )
            .child(
                v_flex()
                    .items_center()
                    .py_1()
                    .child(title(head, cx.look().size(20.0)))
                    .child(div().text_color(look.ink_secondary).child(line)),
            )
            .child(foot);
        div()
            .id("tour")
            .debug_selector(|| "tour".into())
            .key_context("Tour")
            .role(Role::Dialog)
            .aria_label(head)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_action(cx.listener(|this, _: &keys::SearchAll, _, cx| {
                this.try_step(Step::Find, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::Write, _, cx| {
                this.try_step(Step::Write, cx);
            }))
            .on_action(cx.listener(|_, _: &keys::Close, _, cx| cx.emit(TourDone)))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .bg(black().opacity(0.45))
            .text_size(look.text())
            .text_color(look.ink)
            .child(card)
    }
}
