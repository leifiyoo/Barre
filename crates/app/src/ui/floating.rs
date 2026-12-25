//! What gives under the pointer: a bar or a button of glass, and an icon on a bar. All
//! that is on it moves along.

use std::time::Instant;

use barre_glass::Flex;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, Bounds, DispatchPhase, ElementId, Entity, HitboxBehavior, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Refineable, RenderOnce, SharedString, StyleRefinement, Styled, Window, canvas, div,
};
use gpui_component::h_flex;

use super::moving::{self, Still};
use crate::theme::ActiveLook;

/// How much a button of glass lights up under the pointer.
const HOVERED: f32 = 0.45;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// One button, which is all of its glass.
    Button,
    /// Several of them on one glass.
    Bar,
    /// Something on a bar.
    Plain,
}

fn springy(id: impl Into<ElementId>, kind: Kind) -> Springy {
    Springy {
        id: id.into(),
        kind,
        style: StyleRefinement::default(),
        children: Vec::new(),
    }
}

/// A button that is a pane of glass. What is on it needs no background of its own.
pub fn floating(id: impl Into<ElementId>) -> Springy {
    springy(id, Kind::Button)
}

/// A pane of glass with several buttons, each in a [`pressable`].
pub fn floating_bar(id: impl Into<ElementId>) -> Springy {
    springy(id, Kind::Bar)
}

/// Grows while it is pressed and leans towards the pointer.
pub fn pressable(id: impl Into<ElementId>, child: impl IntoElement) -> Springy {
    springy(id, Kind::Plain).child(child)
}

#[derive(IntoElement)]
pub struct Springy {
    id: ElementId,
    kind: Kind,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Styled for Springy {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Springy {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children);
    }
}

struct Press {
    flex: Flex,
    last: Option<Instant>,
}

impl Press {
    fn step(&mut self, window: &mut Window, cx: &App) {
        if cx.reduce_motion() {
            self.flex.settle();
            return;
        }
        let now = Instant::now();
        let seconds = self
            .last
            .map_or(1.0 / 60.0, |last| (now - last).as_secs_f32())
            .min(0.05);
        let moving = self.flex.step(seconds);
        self.last = moving.then_some(now);
        if moving {
            window.request_animation_frame();
        }
    }
}

impl RenderOnce for Springy {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = *cx.look();
        let Self { id, kind, .. } = self;
        let group = SharedString::from(format!("{id}-glass"));
        let press = window.use_keyed_state(id, cx, |_, _| Press {
            flex: match kind {
                Kind::Bar => Flex::of_a_bar(),
                _ => Flex::default(),
            },
            last: None,
        });
        press.update(cx, |press, cx| press.step(window, cx));
        let flex = press.read(cx).flex;
        let [first, last] = moving::ends(flex.bend(), Still::Middle);
        let glass = (kind != Kind::Plain).then(|| {
            let glow = flex.glow();
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .border_1()
                .border_color(look.pane_edge())
                .bg(look.lit_pane(glow))
                .when(kind == Kind::Button, |glass| {
                    let lit = match look.glass {
                        Some(_) => look.lit_pane(glow.max(HOVERED)),
                        None => look.hover,
                    };
                    glass.group_hover(group.clone(), |glass| glass.bg(lit))
                })
        });
        let mut bar = h_flex()
            .relative()
            .flex_none()
            .when(kind != Kind::Plain, |bar| {
                // A click on it must not reach a link of the mail that scrolls below.
                bar.group(group).block_mouse_except_scroll()
            });
        bar.style().refine(&self.style);
        bar.children(first)
            .children(glass)
            .children(self.children)
            .children(last)
            .child(listen(press))
    }
}

/// Watches the pointer and takes nothing from what lies on the glass.
///
/// It listens all the time and not only from the frame after the press: a quick click is
/// over before that frame, and the glass would stay pressed.
fn listen(press: Entity<Press>) -> impl IntoElement {
    let within = |bounds: Bounds<Pixels>, at: Point<Pixels>| {
        let at = at - bounds.origin;
        [at.x.as_f32(), at.y.as_f32()]
    };
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            let size = [bounds.size.width.as_f32(), bounds.size.height.as_f32()];
            let (down, moved) = (press.clone(), press.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                // Before the buttons on it, which keep the press to themselves.
                let first = phase == DispatchPhase::Capture && event.button == MouseButton::Left;
                if !first || !hitbox.is_hovered(window) {
                    return;
                }
                down.update(cx, |press, cx| {
                    press.flex.press(within(bounds, event.position), size);
                    cx.notify();
                });
            });
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && moved.read(cx).flex.held() {
                    moved.update(cx, |press, cx| {
                        press.flex.pull(within(bounds, event.position));
                        cx.notify();
                    });
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && press.read(cx).flex.held() {
                    press.update(cx, |press, cx| {
                        press.flex.release();
                        cx.notify();
                    });
                }
            });
        },
    )
    .absolute()
    .inset_0()
}
