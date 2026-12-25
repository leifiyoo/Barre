//! The line between the list and the open mail, to drag.

use gpui::{
    AppContext, Context, CursorStyle, DragMoveEvent, Empty, InteractiveElement, IntoElement,
    ParentElement, Pixels, StatefulInteractiveElement, Styled, Window, div, px,
};

use super::Shell;
use crate::layout::{chosen_list, dragged_list, list_width};
use crate::settings::change;

/// Wide enough to catch with the pointer.
const GRIP: f32 = 8.0;

struct Divider;

impl Shell {
    /// The width of the list: the one under the pointer while it is dragged.
    pub(super) fn list_width(&self, window: &Window, cx: &gpui::App) -> Pixels {
        match self.list_drag {
            Some(width) => px(chosen_list(width)),
            None => list_width(window, cx),
        }
    }

    pub(super) fn divider(&self, at: Pixels, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("list-divider")
            .debug_selector(|| "list-divider".into())
            .absolute()
            .top_0()
            .bottom_0()
            .left(at - px(GRIP / 2.0))
            .w(px(GRIP))
            .cursor(CursorStyle::ResizeLeftRight)
            .on_drag(Divider, |_, _, _, cx| cx.new(|_| Empty))
            // A double click goes back to the usual width.
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    change(&this.model, cx, |settings| settings.list_width = 0);
                }
            }))
            .child(Empty)
    }

    /// Follows the pointer and saves the width where it is let go.
    pub(super) fn follow_divider(&self, row: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        row.on_drag_move(
            cx.listener(|this, drag: &DragMoveEvent<Divider>, window, cx| {
                let at = drag.event.position.x - drag.bounds.left();
                this.list_drag = Some(dragged_list(at, window, cx));
                cx.notify();
            }),
        )
        .on_drop(cx.listener(|this, _: &Divider, _, cx| {
            if let Some(width) = this.list_drag.take() {
                change(&this.model, cx, |settings| settings.list_width = width);
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, MouseButton, TestAppContext, point, size};

    use super::*;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[gpui::test]
    fn the_list_is_dragged_wider_and_stays_so(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_resize(size(px(1600.0), px(900.0)));
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let first = model.read_with(cx, |model, _| model.rows[0].id);
        model.update(cx, |model, cx| {
            model.open(first);
            cx.notify();
        });
        cx.run_until_parked();
        // The mail slides in first.
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let grip = cx.debug_bounds("list-divider").expect("a divider").center();
        let to = point(grip.x + px(100.0), grip.y);
        cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::default());
        // The first move starts the drag, the next one is heard.
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        let width = model.read_with(cx, |model, _| model.settings.list_width);
        assert!((455..=465).contains(&width), "{width}");
    }
}
