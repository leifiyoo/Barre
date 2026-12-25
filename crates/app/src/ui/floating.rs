//! A bar or a button that floats over what scrolls. It gives a little where it is
//! pressed, and light comes up in it.

use std::time::Instant;

use barre_glass::Flex;
use gpui::{
    AnyElement, App, Bounds, DispatchPhase, ElementId, Entity, HitboxBehavior, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Refineable, RenderOnce, StyleRefinement, Styled, Window, canvas, div, px,
};
use gpui_component::h_flex;

use crate::theme::ActiveLook;

pub fn floating(id: impl Into<ElementId>) -> Floating {
    Floating {
        id: id.into(),
        style: StyleRefinement::default(),
        children: Vec::new(),
    }
}

#[derive(IntoElement)]
pub struct Floating {
    id: ElementId,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Styled for Floating {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Floating {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children);
    }
}

#[derive(Default)]
struct Press {
    flex: Flex,
    size: [f32; 2],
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

impl RenderOnce for Floating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = *cx.look();
        let press = window.use_keyed_state(self.id, cx, |_, _| Press::default());
        press.update(cx, |press, cx| press.step(window, cx));
        let (bend, glow, [wide, high]) = {
            let press = press.read(cx);
            (press.flex.bend(), press.flex.glow(), press.size)
        };
        // Only the glass gives. What is written on it stays sharp and in place.
        let side = |size: f32, scale: f32, shift: f32| {
            let more = size * (scale - 1.0) / 2.0;
            (px(-more + shift), px(-more - shift))
        };
        let (left, right) = side(wide, bend.scale[0], bend.shift[0]);
        let (top, bottom) = side(high, bend.scale[1], bend.shift[1]);
        let glass = div()
            .absolute()
            .left(left)
            .right(right)
            .top(top)
            .bottom(bottom)
            .rounded_full()
            .border_1()
            .border_color(look.pane_edge())
            .bg(look.lit_pane(glow));
        // A click on it must not reach a link of the mail that scrolls below.
        let mut bar = h_flex().relative().flex_none().block_mouse_except_scroll();
        bar.style().refine(&self.style);
        bar.child(glass)
            .children(self.children)
            .child(listen(press))
    }
}

/// Watches the pointer and takes nothing from what lies on the glass.
fn listen(press: Entity<Press>) -> impl IntoElement {
    let within = |bounds: Bounds<Pixels>, at: Point<Pixels>| {
        let at = at - bounds.origin;
        [at.x.as_f32(), at.y.as_f32()]
    };
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, cx| {
            press.update(cx, |press, _| {
                press.size = [bounds.size.width.as_f32(), bounds.size.height.as_f32()];
            });
            let held = press.read(cx).flex.held();
            let down = press.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                // Before the buttons on it, which keep the press to themselves.
                let first = phase == DispatchPhase::Capture && event.button == MouseButton::Left;
                if !first || !hitbox.is_hovered(window) {
                    return;
                }
                down.update(cx, |press, cx| {
                    press.flex.press(within(bounds, event.position), press.size);
                    cx.notify();
                });
            });
            if !held {
                return;
            }
            let moved = press.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    moved.update(cx, |press, cx| {
                        press.flex.pull(within(bounds, event.position));
                        cx.notify();
                    });
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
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
