//! The two buttons on the side of a mouse, as in a browser: back closes what is
//! on top, forward opens the mail again that was closed last.

use gpui::{Context, Div, InteractiveElement, MouseButton, NavigationDirection, Stateful, Window};

use super::Shell;
use crate::keys;

impl Shell {
    pub(super) fn side_buttons(
        &self,
        pane: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let back = MouseButton::Navigate(NavigationDirection::Back);
        let forward = MouseButton::Navigate(NavigationDirection::Forward);
        pane.on_mouse_down(
            back,
            cx.listener(|_, _, window, cx| window.dispatch_action(Box::new(keys::Close), cx)),
        )
        .on_mouse_down(
            forward,
            cx.listener(|this, _, window, cx| this.go_forward(window, cx)),
        )
    }

    /// Only if nothing is in the way and the mail is still in the list.
    fn go_forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.left else {
            return;
        };
        if self.writing.is_some() || !self.shows_mail() {
            return;
        }
        self.model.update(cx, |model, cx| {
            let listed = model.rows.iter().any(|row| row.id == id || row.opens == id);
            if model.open.is_none() && listed {
                model.open(id);
                cx.notify();
            }
        });
        window.focus(&self.focus, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Modifiers, MouseButton, MouseDownEvent, NavigationDirection, TestAppContext,
        VisualTestContext, point, px,
    };

    use crate::demo::DemoState;
    use crate::reader::tests::open_row;
    use crate::shell::tests::open;

    fn press(direction: NavigationDirection, cx: &mut VisualTestContext) {
        cx.simulate_event(MouseDownEvent {
            position: point(px(600.0), px(400.0)),
            button: MouseButton::Navigate(direction),
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn the_side_buttons_close_a_mail_and_open_it_again(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |row| row.subject == "Train tickets");
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let shown = model.read_with(cx, |model, _| model.open);
        press(NavigationDirection::Back, cx);
        assert_eq!(model.read_with(cx, |model, _| model.open), None);
        press(NavigationDirection::Forward, cx);
        assert_eq!(model.read_with(cx, |model, _| model.open), shown);
        cx.simulate_keystrokes("ctrl-w");
        cx.run_until_parked();
        assert_eq!(model.read_with(cx, |model, _| model.open), None);
    }
}
