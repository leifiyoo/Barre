//! The menu at the pointer: what a right click offers, also in a text field. One per
//! window, so it looks and moves the same everywhere.

use std::rc::Rc;

use gpui::{
    Anchor, App, AppContext, Entity, Global, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, Pixels, Point, StatefulInteractiveElement, Window,
};
use gpui_component::menu::{PopupMenu, ShowContextMenu};

use super::popup::{Build, Popup};

#[derive(Default)]
struct Pointer {
    popup: Popup,
    at: Point<Pixels>,
}

fn its_popup(pointer: &mut Pointer) -> &mut Popup {
    &mut pointer.popup
}

struct Held(Entity<Pointer>);

impl Global for Held {}

fn pointer(cx: &mut App) -> Entity<Pointer> {
    if let Some(held) = cx.try_global::<Held>() {
        return held.0.clone();
    }
    let pointer = cx.new(|_| Pointer::default());
    cx.set_global(Held(pointer.clone()));
    pointer
}

/// Opens at `at` in the next frame. The press that asked for it has reached everything
/// else by then, and the selection is still there to be read.
pub fn open_at(at: Point<Pixels>, build: Rc<Build>, window: &mut Window, cx: &mut App) {
    window.defer(cx, move |window, cx| {
        pointer(cx).update(cx, |pointer, cx| {
            pointer.at = at;
            Popup::show(&mut pointer.popup, &build, its_popup, window, cx);
        });
        window.refresh();
    });
}

/// For when the window locks: what the menu says may be of the mail.
pub fn close_menu(cx: &mut App) {
    if let Some(held) = cx.try_global::<Held>() {
        let held = held.0.clone();
        held.update(cx, |pointer, cx| {
            pointer.popup.drop_menu();
            cx.notify();
        });
    }
}

/// Drawn once, above everything of the window.
pub fn pointer_menu(window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
    let pointer = pointer(cx);
    pointer.update(cx, |pointer, cx| pointer.popup.step(window, cx));
    // Whoever changes it paints the window again.
    let pointer = pointer.read(cx);
    let at = pointer.at;
    let name = "menu-pointer".to_owned();
    pointer.popup.layer(name, at, Anchor::TopLeft, at, cx)
}

/// A right click on this opens `build`, and so does the key for it while it has the
/// focus.
pub trait RightClick: StatefulInteractiveElement + InteractiveElement + Sized {
    fn right_click(
        self,
        build: impl Fn(PopupMenu, &mut Window, &mut gpui::Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Self {
        let build: Rc<Build> = Rc::new(build);
        let pressed = build.clone();
        self.on_mouse_down(
            MouseButton::Right,
            move |event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                open_at(event.position, pressed.clone(), window, cx);
            },
        )
        .on_action(move |_: &ShowContextMenu, window, cx| {
            open_at(window.mouse_position(), build.clone(), window, cx);
        })
    }
}

impl<E: StatefulInteractiveElement + InteractiveElement> RightClick for E {}
