//! Makes a page glide: the notches of a mouse wheel run into each other, and a press on the
//! wheel lets the page follow the pointer.

use std::time::Instant;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, CursorStyle, DispatchPhase, Div, ElementId, Entity, Hitbox, HitboxBehavior,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, RenderOnce, ScrollEvent, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, Window, anchored, canvas, deferred, div, point, px,
};
use gpui_component::{Icon, v_flex};

use super::Fade;
use crate::theme::{ActiveLook, IconName};

/// After this many seconds, about a third of the way is left.
const EASE: f32 = 0.07;
/// Closer than this is there.
const NEAR: f32 = 0.5;
/// Around the place where the wheel was pressed, the page rests.
const REST: f32 = 12.0;
/// The size of the mark at that place.
const MARK: f32 = 32.0;

/// Lies over a page that scrolls with `handle`, as its sibling in a relative parent. It
/// takes the wheel before the page does and lets everything else through.
#[derive(IntoElement)]
pub struct Glide {
    id: ElementId,
    handle: ScrollHandle,
    fade: Option<Fade>,
}

impl Glide {
    /// Gives what scrolls soft edges.
    pub fn fade(self, fade: Fade) -> Self {
        Self {
            fade: Some(fade),
            ..self
        }
    }
}

pub fn glide(id: impl Into<ElementId>, handle: &ScrollHandle) -> Glide {
    Glide {
        id: id.into(),
        handle: handle.clone(),
        fade: None,
    }
}

/// A small area that scrolls by itself, such as a long text in a panel.
#[derive(IntoElement)]
pub struct Gliding {
    id: ElementId,
    area: Stateful<Div>,
}

pub fn gliding(id: impl Into<ElementId>, area: Stateful<Div>) -> Gliding {
    Gliding {
        id: id.into(),
        area,
    }
}

impl RenderOnce for Gliding {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = window.use_keyed_state(self.id, cx, |_, _| ScrollHandle::new());
        let handle = handle.read(cx).clone();
        div()
            .relative()
            .w_full()
            .child(self.area.overflow_y_scroll().track_scroll(&handle))
            .child(glide("glide", &handle))
    }
}

/// The wheel was pressed here, and the pointer is there now.
#[derive(Clone, Copy)]
struct Pull {
    from: Point<Pixels>,
    to: Point<Pixels>,
}

impl Pull {
    /// Pixels in a second. Slow close to the start, so that one can read along.
    fn speed(self) -> f32 {
        let far = (self.to.y - self.from.y).as_f32();
        let beyond = (far.abs() - REST).max(0.0);
        far.signum() * (beyond / 10.0).powf(1.5) * 60.0
    }
}

#[derive(Default)]
struct Way {
    /// Where the page is going.
    goal: Option<f32>,
    pull: Option<Pull>,
    /// Where this put the page. If it is elsewhere, something else moved it.
    put: f32,
    last: Option<Instant>,
}

impl Way {
    fn step(&mut self, handle: &ScrollHandle, window: &mut Window) {
        if !window.is_window_active() {
            self.pull = None;
        }
        let now = Instant::now();
        let seconds = self
            .last
            .map_or(1.0 / 60.0, |last| (now - last).as_secs_f32())
            .min(0.05);
        let at = handle.offset();
        let end = handle.max_offset().y.as_f32();
        let next = self.next(at.y.as_f32(), end, seconds);
        self.last = next.map(|_| now);
        if let Some(next) = next {
            self.put = next;
            handle.set_offset(point(at.x, px(next)));
            window.request_animation_frame();
        }
    }

    /// The place for the next frame. `None` if the page rests.
    fn next(&mut self, at: f32, end: f32, seconds: f32) -> Option<f32> {
        if let Some(pull) = self.pull {
            self.goal = None;
            let next = (at - pull.speed() * seconds).clamp(-end, 0.0);
            return (next != at).then_some(next);
        }
        // Such as the keyboard, which chose another row.
        if self.last.is_some() && (at - self.put).abs() > NEAR {
            self.goal = None;
        }
        // The page can have become shorter.
        let goal = self.goal?.clamp(-end, 0.0);
        let left = goal - at;
        if left.abs() < NEAR {
            self.goal = None;
            return (left != 0.0).then_some(goal);
        }
        Some(at + left * (1.0 - (-seconds / EASE).exp()))
    }

    /// True if the page can go there.
    fn push(&mut self, by: f32, at: f32, end: f32) -> bool {
        self.pull = None;
        let goal = (self.goal.unwrap_or(at) + by).clamp(-end, 0.0);
        self.goal = (goal != at).then_some(goal);
        end > 0.0
    }
}

impl RenderOnce for Glide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = *cx.look();
        let Self { id, handle, fade } = self;
        let way = window.use_keyed_state(id, cx, |_, _| Way::default());
        way.update(cx, |way, _| way.step(&handle, window));
        let pull = way.read(cx).pull;
        let listen = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                if let Some(fade) = fade {
                    fade.paint(bounds, &handle, window, cx);
                }
                if pull.is_some() {
                    window.set_cursor_style(CursorStyle::ResizeUpDown, &hitbox);
                }
                hear_wheel(&way, &handle, &hitbox, window);
                hear_pull(&way, &handle, &hitbox, window);
            },
        );
        div()
            .absolute()
            .inset_0()
            .child(listen.size_full())
            .when_some(pull, |over, pull| {
                let arrow = |icon| Icon::new(icon).size(px(12.0)).text_color(look.ink);
                let mark = v_flex()
                    .debug_selector(|| "pull".into())
                    .size(px(MARK))
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .border_1()
                    .border_color(look.pane_edge())
                    .bg(look.frame)
                    .child(arrow(IconName::CaretUp))
                    .child(arrow(IconName::CaretDown));
                let corner = pull.from - point(px(MARK / 2.0), px(MARK / 2.0));
                over.child(deferred(anchored().position(corner).child(mark)))
            })
    }
}

/// Only whole notches. A touchpad is smooth by itself.
fn hear_wheel(way: &Entity<Way>, handle: &ScrollHandle, hitbox: &Hitbox, window: &mut Window) {
    let (way, handle, hitbox) = (way.clone(), handle.clone(), hitbox.clone());
    let line = window.line_height();
    let view = window.current_view();
    window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
        if phase != DispatchPhase::Capture || !hitbox.should_handle_scroll(window) {
            return;
        }
        let by = event.delta.pixel_delta(line).y.as_f32();
        if event.delta.precise() || by == 0.0 || cx.reduce_motion() {
            return way.update(cx, |way, _| (way.goal, way.pull) = (None, None));
        }
        let (at, end) = (handle.offset().y.as_f32(), handle.max_offset().y.as_f32());
        if way.update(cx, |way, _| way.push(by, at, end)) {
            cx.stop_propagation();
            cx.notify(view);
        }
    });
}

/// As in a browser: a click on the wheel starts it and the next click ends it. Whoever holds
/// the wheel while moving ends it by letting go.
fn hear_pull(way: &Entity<Way>, handle: &ScrollHandle, hitbox: &Hitbox, window: &mut Window) {
    let view = window.current_view();
    let (state, handle, hitbox) = (way.clone(), handle.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase != DispatchPhase::Capture {
            return;
        }
        let pull = if state.read(cx).pull.is_some() {
            None
        } else if event.button == MouseButton::Middle
            && hitbox.is_hovered(window)
            && handle.max_offset().y > px(0.0)
        {
            Some(Pull {
                from: event.position,
                to: event.position,
            })
        } else {
            return;
        };
        state.update(cx, |way, _| (way.goal, way.pull) = (None, pull));
        // The click that ends it does not also open what is below it.
        cx.stop_propagation();
        cx.notify(view);
    });
    let state = way.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Capture {
            return;
        }
        let Some(pull) = state.read(cx).pull else {
            return;
        };
        let to = event.position;
        state.update(cx, |way, _| way.pull = Some(Pull { to, ..pull }));
        cx.notify(view);
    });
    let state = way.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        let held = |pull: Pull| pull.speed() != 0.0;
        if phase == DispatchPhase::Capture
            && event.button == MouseButton::Middle
            && state.read(cx).pull.is_some_and(held)
        {
            state.update(cx, |way, _| way.pull = None);
            cx.notify(view);
        }
    });
}

#[cfg(test)]
#[path = "glide_tests.rs"]
mod tests;
