use std::rc::Rc;

use barre_glass::{Material, Spring};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, MouseButton, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    linear_color_stop, linear_gradient, px, white,
};

use super::by_keyboard;
use super::lens::{Sizes, Thumb, follow_pointer, thumb};
use crate::theme::ActiveLook;

/// The size that iOS draws it in. Everything below counts in it.
const WIDTH: f32 = 63.0;
const HIGH: f32 = 28.0;
/// The center of the thumb.
const OFF: f32 = 20.5;
const ON: f32 = 42.5;
/// How far it is pulled before the switch turns.
const TURN: f32 = 11.0;
/// Its height here. A finger needs more than a mouse.
const HEIGHT: f32 = 24.0;
/// The color fades in from the left over many times the width.
const STRIP: f32 = 567.0;

type Set = dyn Fn(bool, &mut Window, &mut App);

/// On or off. It turns on a click, and its thumb can be pulled.
pub fn switch(
    title: impl Into<SharedString>,
    on: bool,
    set: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    Switch {
        title: title.into(),
        on,
        set: Rc::new(set),
    }
    .into_any_element()
}

#[derive(IntoElement)]
struct Switch {
    title: SharedString,
    on: bool,
    set: Rc<Set>,
}

/// Whether the switch is on where it is held now.
fn is_on(thumb: &Thumb, on: bool, zoom: f32) -> bool {
    let rest = if on { ON } else { OFF };
    match thumb.wanted().map(|wanted| wanted / zoom - rest) {
        Some(pulled) if on => pulled > -TURN,
        Some(pulled) => pulled > TURN,
        None => on,
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = *cx.look();
        let Self { title, on, set } = self;
        let height = look.size(HEIGHT).as_f32();
        let zoom = height / HIGH;
        let at = |on: bool| if on { ON } else { OFF } * zoom;
        let sizes = Sizes {
            rest: [37.0, 24.0].map(|side| side * zoom),
            lifted: [58.0, 38.33].map(|side| side * zoom),
        };
        let thumb = thumb(title.clone(), window, cx, || {
            Thumb::new(Material::Knob, Spring::new(at(on), (0.3, 1.0)), 0.0)
        });
        let strip = window.use_keyed_state(SharedString::from(format!("{title}-color")), cx, {
            let far = if on { 0.0 } else { -STRIP };
            move |_, _| Spring::new(far, (0.68, 1.0))
        });
        let shown = is_on(thumb.read(cx), on, zoom);
        thumb.update(cx, |thumb, cx| {
            match thumb.wanted() {
                Some(wanted) => {
                    thumb.dragged |= shown != on;
                    thumb.pull(wanted, at(false), at(true));
                }
                None => {
                    if thumb.x.target() != at(on) && !thumb.dragged {
                        thumb.hop();
                    }
                    thumb.x.to(at(on));
                }
            }
            thumb.step(sizes, window, cx);
        });
        let far = if shown { 0.0 } else { -STRIP };
        let slid = strip.update(cx, |strip, cx| {
            if strip.target() != far {
                strip.to_in(far, if shown { (0.68, 1.0) } else { (0.4, 1.0) });
            }
            match cx.reduce_motion() {
                true => strip.jump(far),
                false if strip.step(1.0 / 60.0, 0.5) => window.request_animation_frame(),
                false => {}
            }
            strip.value
        });
        // The part of the strip that the track shows.
        let color = |x: f32| {
            let along = (x - slid) / (HIGH * 22.5);
            look.on.opacity((1.0 - (along - 0.1) / 0.8).clamp(0.0, 1.0))
        };
        let track = div()
            .size_full()
            .rounded_full()
            .when(look.edge().a > 0.0, |track| {
                track.border_1().border_color(look.edge())
            })
            .bg(look.track())
            .child(div().size_full().rounded_full().bg(linear_gradient(
                90.0,
                linear_color_stop(color(0.0), 0.0),
                linear_color_stop(color(WIDTH), 1.0),
            )));
        let middle = height / 2.0;
        let (pill, glass) = {
            let thumb = thumb.read(cx);
            (
                thumb.pill(middle, sizes, white()),
                thumb.glass(middle, sizes, cx),
            )
        };
        let (pressed, clicked) = (thumb.clone(), thumb.clone());
        let (dropped, set_dropped) = (thumb.clone(), set.clone());
        by_keyboard(div().id(title.clone()), &look)
            .role(Role::Switch)
            .aria_label(title.clone())
            .aria_toggled(on.into())
            .debug_selector(move || format!("switch-{title}"))
            .relative()
            .flex_none()
            .w(px(WIDTH * zoom))
            .h(px(height))
            .rounded_full()
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                pressed.update(cx, |thumb, cx| thumb.press(event.position.x, cx));
            })
            .on_click(move |event, window, cx| {
                let by_key = matches!(event, ClickEvent::Keyboard(_));
                if by_key || !clicked.read(cx).dragged {
                    set(!on, window, cx);
                }
            })
            .child(track)
            .child(pill)
            .when_some(glass, |switch, glass| switch.child(glass))
            .child(follow_pointer(&thumb, move |window, cx| {
                if dropped.read(cx).dragged && shown != on {
                    set_dropped(shown, window, cx);
                }
            }))
    }
}
