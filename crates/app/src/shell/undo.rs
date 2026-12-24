use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    Styled, Window, div,
};
use gpui_component::h_flex;

use super::Shell;
use crate::keys;
use crate::motion;
use crate::theme::ActiveLook;
use crate::ui::by_keyboard;

impl Shell {
    /// Undo is offered for as long as a sent message waits.
    pub(super) fn start_undo_timer(&mut self, cx: &mut Context<Self>) {
        let delay = self.model.read(cx).settings.undo_send.delay();
        // With "off" there is nothing to stop for a sent message, but a move
        // can still be taken back.
        let delay = delay.max(std::time::Duration::from_secs(5));
        self.undo_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| this.hide_undo(cx));
        }));
    }

    pub(super) fn hide_undo(&mut self, cx: &mut Context<Self>) {
        self.undo_timer = None;
        self.undo_start = None;
        self.model.update(cx, |model, _| model.undoable = None);
        cx.notify();
    }

    /// Says what just happened and takes it back on a click.
    pub(super) fn undo_pill(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let look = *cx.look();
        let what = self.model.read(cx).undoable.clone();
        let (what, part) = motion::staying("undo-pill-here", what, window, cx)?;
        Some(
            h_flex()
                .absolute()
                // Above the line that starts an answer.
                .bottom(look.size(84.0))
                .left_0()
                .right_0()
                .justify_center()
                .child(motion::risen(
                    h_flex()
                        .id("undo-pill")
                        .role(Role::Status)
                        .aria_label(what.clone())
                        .occlude()
                        .gap_3()
                        .pl_4()
                        .pr_1p5()
                        .py_1p5()
                        .rounded_full()
                        // Dark on light, so that it is seen above any mail.
                        .bg(look.ink)
                        .text_color(look.canvas)
                        .text_size(look.text())
                        .child(div().child(what))
                        .child(
                            // Our buttons are tints of ink, which this pill already is.
                            by_keyboard(div().id("undo"), &look)
                                .role(Role::Button)
                                .aria_label("Undo")
                                .h(look.size(32.0))
                                .px_3p5()
                                .flex()
                                .items_center()
                                .rounded_full()
                                .bg(look.canvas.opacity(0.16))
                                .hover(|undo| undo.bg(look.canvas.opacity(0.24)))
                                .active(|undo| undo.bg(look.canvas.opacity(0.3)))
                                .on_click(|_, window, cx| {
                                    window.dispatch_action(Box::new(keys::Undo), cx);
                                })
                                .child("Undo"),
                        ),
                    part,
                )),
        )
    }
}
