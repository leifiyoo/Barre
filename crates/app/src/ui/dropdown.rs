//! A button that opens a menu. The menu grows out of the button and shrinks back into
//! it. That of the component library is there at once and gone at once.

use std::rc::Rc;
use std::time::Instant;

use barre_glass::{Bend, Spring};
use gpui::prelude::FluentBuilder;
use gpui::{
    Anchor, App, Bounds, Context, DismissEvent, DispatchPhase, Entity, Focusable,
    InteractiveElement, IntoElement, MouseDownEvent, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Subscription, Window, anchored, canvas, deferred, div, point, px,
};
use gpui_component::button::Button;
use gpui_component::menu::{PopupMenu, PopupMenuItem};

use super::bits::menu_icon;
use super::moving::{self, Still};
use crate::theme::{ActiveLook, IconName};

/// Between the button and the menu.
const GAP: f32 = 8.0;
/// The size that it grows from.
const SMALL: f32 = 0.4;
/// Above the page and below what the library opens by itself.
const PRIORITY: usize = 1;

type Build = dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu;

/// A menu below `button`, at its left or right side, or above its right side.
pub fn dropdown(
    id: impl Into<SharedString>,
    button: Button,
    side: Anchor,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> Dropdown {
    Dropdown {
        id: id.into(),
        button,
        side,
        build: Rc::new(build),
    }
}

/// One line of a menu, higher than those of the library and in the size of our text.
pub fn menu_item(name: impl Into<SharedString>, icon: Option<IconName>) -> PopupMenuItem {
    let name = name.into();
    let spoken = name.clone();
    let item = PopupMenuItem::element(move |_, cx| {
        let look = cx.look();
        div()
            .h(look.size(32.0))
            .flex()
            .items_center()
            .flex_1()
            .pr_4()
            .whitespace_nowrap()
            .text_size(look.text())
            .child(name.clone())
    })
    .accessibility_label(spoken);
    match icon {
        Some(icon) => item.icon(menu_icon(icon)),
        None => item,
    }
}

#[derive(IntoElement)]
pub struct Dropdown {
    id: SharedString,
    button: Button,
    side: Anchor,
    build: Rc<Build>,
}

struct Menu {
    /// Stays until it has shrunk.
    menu: Option<(Entity<PopupMenu>, Subscription)>,
    open: bool,
    /// The press on the button closed it already, so its click must not open it again.
    just_closed: bool,
    grown: Spring,
    last: Option<Instant>,
    button: Bounds<Pixels>,
}

impl Menu {
    fn open(&mut self, build: &Rc<Build>, window: &mut Window, cx: &mut Context<Self>) {
        let before = window.focused(cx);
        let build = build.clone();
        let menu = PopupMenu::build(window, cx, move |menu, window, cx| {
            // Where the letters are shortcuts, and where the focus goes back to.
            let menu = match before {
                Some(before) => menu.action_context(before),
                None => menu,
            };
            build(menu, window, cx)
        });
        let closed = cx.subscribe(&menu, |this, _, _: &DismissEvent, cx| {
            this.open = false;
            this.grown.to_in(0.0, (0.2, 1.0));
            cx.notify();
        });
        window.focus(&menu.focus_handle(cx), cx);
        self.menu = Some((menu, closed));
        self.open = true;
        self.last = None;
        self.grown.to_in(1.0, (0.36, 0.78));
        cx.notify();
    }

    fn step(&mut self, window: &mut Window, cx: &App) {
        if cx.reduce_motion() {
            self.grown.jump(self.grown.target());
        } else {
            let now = Instant::now();
            let seconds = self
                .last
                .map_or(1.0 / 60.0, |last| (now - last).as_secs_f32())
                .min(0.05);
            let moving = self.grown.step(seconds, 0.002);
            self.last = moving.then_some(now);
            if moving {
                window.request_animation_frame();
            }
        }
        if !self.open && self.grown.value <= 0.01 {
            self.menu = None;
        }
    }
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            button,
            side,
            build,
        } = self;
        let state =
            window.use_keyed_state(SharedString::from(format!("{id}-menu")), cx, |_, _| Menu {
                menu: None,
                open: false,
                just_closed: false,
                grown: Spring::new(0.0, (0.36, 0.78)),
                last: None,
                button: Bounds::default(),
            });
        state.update(cx, |state, cx| state.step(window, cx));
        let (open, grown, at) = {
            let state = state.read(cx);
            (state.open, state.grown.value, state.button)
        };
        let menu = state.read(cx).menu.as_ref().map(|(menu, _)| menu.clone());
        let clicked = state.clone();
        let button = button.aria_expanded(open).on_click(move |_, window, cx| {
            clicked.update(cx, |state, cx| {
                if !std::mem::take(&mut state.just_closed) && !state.open {
                    state.open(&build, window, cx);
                }
            });
        });
        let corner = match side {
            Anchor::TopRight => point(at.right(), at.bottom() + px(GAP)),
            // For a button at the foot of the window.
            Anchor::BottomRight => point(at.right(), at.top() - px(GAP)),
            _ => point(at.left(), at.bottom() + px(GAP)),
        };
        div()
            .debug_selector({
                let id = id.clone();
                move || format!("dropdown-{id}")
            })
            .relative()
            .flex_none()
            .child(button)
            .child(place(&state))
            .children(menu.map(|menu| {
                deferred(
                    anchored()
                        .position(corner)
                        .anchor(side)
                        .snap_to_window_with_margin(px(8.0))
                        .child(
                            div()
                                .debug_selector(move || format!("menu-{id}"))
                                .child(grow(menu, grown, open, at)),
                        ),
                )
                .with_priority(PRIORITY)
            }))
    }
}

/// `part` goes from 0 to 1 and a little beyond.
fn grow(
    menu: Entity<PopupMenu>,
    part: f32,
    open: bool,
    button: Bounds<Pixels>,
) -> impl IntoElement {
    let size = SMALL + (1.0 - SMALL) * part;
    let bend = Bend {
        scale: [size; 2],
        shift: [0.0; 2],
    };
    let [first, last] = moving::ends(bend, Still::Near(button.center()));
    div()
        .relative()
        .children(first)
        .child(
            div()
                .opacity((1.9 * part - 0.2).clamp(0.0, 1.0))
                .child(menu)
                // A second click must not choose again on its way out.
                .when(!open, |menu| {
                    menu.child(div().absolute().inset_0().occlude())
                }),
        )
        .children(last)
}

/// Remembers where the button is, and whether a press on it found the menu open. This is
/// painted before the menu, so it hears of the press first.
fn place(state: &Entity<Menu>) -> impl IntoElement {
    let state = state.clone();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            state.update(cx, |state, _| state.button = bounds);
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    let on_it = bounds.contains(&event.position);
                    state.update(cx, |state, _| state.just_closed = on_it && state.open);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use crate::demo::DemoState;
    use crate::reader::tests::{click, open_row};
    use crate::shell::tests::open;

    #[gpui::test]
    fn a_menu_opens_and_closes_with_its_button(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.update(|_, cx| cx.set_reduce_motion(true));
        open_row(&shell, cx, |row| row.subject == "Train tickets");
        let shown = |cx: &mut gpui::VisualTestContext| cx.debug_bounds("menu-more").is_some();
        assert!(!shown(cx));
        click("dropdown-more", cx);
        assert!(shown(cx));
        click("dropdown-more", cx);
        assert!(!shown(cx));
        click("dropdown-more", cx);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(!shown(cx));
        // The first line answers all.
        click("dropdown-more", cx);
        cx.simulate_keystrokes("down enter");
        cx.run_until_parked();
        assert!(!shown(cx));
        assert!(cx.debug_bounds("answer-card").is_some());
    }
}
