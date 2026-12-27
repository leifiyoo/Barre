//! macOS has no title bar of its own above Barre, so bare room at the top moves the
//! window in its place.

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{Div, InteractiveElement, MouseButton, Stateful, StatefulInteractiveElement, div};

/// The button went down on bare room and the pointer has not moved yet.
static HELD: AtomicBool = AtomicBool::new(false);

/// An empty element that moves the window. Elsewhere the system's title bar does.
pub fn drag_area(id: &'static str) -> Stateful<Div> {
    let area = div().id(id);
    if !cfg!(target_os = "macos") {
        return area;
    }
    area.on_mouse_down(MouseButton::Left, |_, _, _| {
        HELD.store(true, Ordering::Relaxed);
    })
    .on_mouse_up(MouseButton::Left, |_, _, _| {
        HELD.store(false, Ordering::Relaxed)
    })
    .on_mouse_up_out(MouseButton::Left, |_, _, _| {
        HELD.store(false, Ordering::Relaxed);
    })
    .on_mouse_move(|event, window, _| {
        if event.dragging() && HELD.swap(false, Ordering::Relaxed) {
            window.start_window_move();
        }
    })
    .on_click(|event, window, _| {
        if event.click_count() == 2 {
            window.titlebar_double_click();
        }
    })
}
