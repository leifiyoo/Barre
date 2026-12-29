use gpui::Context;

use super::Shell;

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
}
