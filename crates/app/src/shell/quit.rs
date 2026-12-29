//! Scheduled mail only leaves while Barre runs, so ending it is asked about.

use barre_i18n::{t, tn};
use std::sync::Arc;

use barre_core::protocol::Engine;
use gpui::{App, Context, Window};
use gpui_component::WindowExt;

use super::Shell;

impl Shell {
    /// Actions start where the focus is. A row that had it can leave with its
    /// panel, and then no key and no button would do anything.
    pub(super) fn regain_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A dialog looks after its own.
        if !window.has_active_dialog(cx) {
            window.focus(&self.focus, cx);
        }
    }

    /// The window is about to close.
    pub(super) fn leave(&mut self, cx: &mut Context<Self>) {
        self.keep_writing(cx);
        self.save_place();
        self.update_on_the_way_out(cx);
        self.notices.end();
        self.background.end();
    }

    /// macOS quits from the Dock or at sign-out, and Windows ends at sign-out,
    /// without asking the window. The process is gone right after, so the mail
    /// that is being written has to be on disk before.
    pub(super) fn keep_on_quit(&self, engine: Arc<dyn Engine>, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        App::on_app_quit(cx, move |cx| {
            // Fails when the window closed, and then the mail was saved already.
            let _ = this.update(cx, |this, cx| {
                this.keep_writing(cx);
                this.save_place();
            });
            engine.finish();
            async {}
        })
        .detach();
    }

    /// True if Barre stays open for now, because a dialog asks.
    pub(crate) fn asks_before_quitting(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let now = jiff::Timestamp::now().as_second();
        let all = self.model.read(cx).scheduled.values();
        let waiting = all.filter(|at| **at > now).count();
        if waiting == 0 || self.lock.is_some() {
            return false;
        }
        if window.has_active_dialog(cx) {
            return true;
        }
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let this = this.clone();
            dialog
                .confirm()
                .title(t("Quit Barre?"))
                .description(waiting_text(waiting))
                .ok_text(t("Quit"))
                .on_ok(move |_, window, cx| {
                    let this = this.clone();
                    window.defer(cx, move |window, cx| {
                        // Fails only when the window is gone already.
                        let _ = this.update(cx, |this, cx| this.quit(window, cx));
                    });
                    true
                })
        });
        true
    }
}

fn waiting_text(waiting: usize) -> String {
    match waiting {
        1 => t("A scheduled mail is only sent while Barre runs.").into(),
        some => tn(
            some,
            "{n} scheduled mail is only sent while Barre runs.",
            "{n} scheduled mails are only sent while Barre runs.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use barre_core::protocol::MessageId;
    use gpui::TestAppContext;

    use super::*;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[gpui::test]
    fn scheduled_mail_is_named_before_quitting(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let asked = shell.update_in(cx, |shell, window, cx| {
            shell.asks_before_quitting(window, cx)
        });
        assert!(!asked);
        shell.update_in(cx, |shell, window, cx| {
            let later = jiff::Timestamp::now().as_second() + 3600;
            shell.model().update(cx, |model, _| {
                model.scheduled.insert(MessageId(1), later);
            });
            assert!(shell.asks_before_quitting(window, cx));
            // A second close asks nothing new and does not quit.
            assert!(shell.asks_before_quitting(window, cx));
        });
        assert_eq!(
            waiting_text(2),
            "2 scheduled mails are only sent while Barre runs."
        );
    }
}
