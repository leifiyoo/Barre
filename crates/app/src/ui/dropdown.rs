//! A button that opens a menu. The menu grows out of the button and shrinks back into
//! it. That of the component library is there at once and gone at once.

use std::rc::Rc;

use gpui::{
    Anchor, App, Bounds, Context, DispatchPhase, Entity, InteractiveElement, IntoElement,
    MouseDownEvent, ParentElement, Pixels, RenderOnce, SharedString, Styled, Window, canvas, div,
    point, px, rems,
};
use gpui_component::button::Button;
use gpui_component::menu::{PopupMenu, PopupMenuItem};

use super::aim::in_submenu;
use super::bits::menu_icon;
use super::popup::{Build, Popup};
use crate::theme::{ActiveLook, IconName};

/// Between the button and the menu.
const GAP: f32 = 8.0;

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

/// One line of a menu in the size of our text. As high as the lines that the library
/// draws itself, such as that of a submenu.
pub fn menu_item(name: impl Into<SharedString>, icon: Option<IconName>) -> PopupMenuItem {
    let item = line(name.into(), false);
    match icon {
        Some(icon) => item.icon(menu_icon(icon)),
        None => item,
    }
}

/// A line of a submenu, which stays open on the way to it.
pub fn submenu_item(name: impl Into<SharedString>) -> PopupMenuItem {
    line(name.into(), true)
}

fn line(name: SharedString, below: bool) -> PopupMenuItem {
    let spoken = name.clone();
    PopupMenuItem::element(move |_, cx| {
        let look = cx.look();
        div()
            .relative()
            .h(rems(1.625))
            .flex()
            .items_center()
            .flex_1()
            .pr_4()
            .whitespace_nowrap()
            .cursor_default()
            .text_size(look.text())
            .children(below.then(in_submenu))
            .child(name.clone())
    })
    .accessibility_label(spoken)
}

fn its_popup(menu: &mut Menu) -> &mut Popup {
    &mut menu.popup
}

#[derive(IntoElement)]
pub struct Dropdown {
    id: SharedString,
    button: Button,
    side: Anchor,
    build: Rc<Build>,
}

struct Menu {
    popup: Popup,
    /// The press on the button closed it already, so its click must not open it again.
    just_closed: bool,
    button: Bounds<Pixels>,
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
                popup: Popup::default(),
                just_closed: false,
                button: Bounds::default(),
            });
        state.update(cx, |state, cx| state.popup.step(window, cx));
        let (open, at) = {
            let state = state.read(cx);
            (state.popup.open, state.button)
        };
        let clicked = state.clone();
        let button = button.aria_expanded(open).on_click(move |_, window, cx| {
            clicked.update(cx, |state, cx| {
                if !std::mem::take(&mut state.just_closed) && !state.popup.open {
                    Popup::show(&mut state.popup, &build, its_popup, window, cx);
                }
            });
        });
        let corner = match side {
            Anchor::TopRight => point(at.right(), at.bottom() + px(GAP)),
            // For a button at the foot of the window.
            Anchor::BottomRight => point(at.right(), at.top() - px(GAP)),
            _ => point(at.left(), at.bottom() + px(GAP)),
        };
        let name = format!("menu-{id}");
        let menu = state
            .read(cx)
            .popup
            .layer(name, corner, side, at.center(), cx);
        div()
            .debug_selector(move || format!("dropdown-{id}"))
            .relative()
            .flex_none()
            .child(button)
            .child(place(&state))
            .children(menu)
    }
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
                    state.update(cx, |state, _| state.just_closed = on_it && state.popup.open);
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
