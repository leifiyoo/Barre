//! Hands a mail to the engine and waits for its answer.

use barre_i18n::t;
use std::time::Duration;

use barre_core::protocol::{Command, Ticket};
use gpui::Context;
use gpui::prelude::FluentBuilder;
use gpui_component::WindowExt;

use super::{Composer, ComposerEvent, Phase, doubt};

/// How long the check stays before the composer closes.
const CHECK_STAYS: Duration = Duration::from_millis(600);

impl Composer {
    /// Now, or at the time in the fields.
    pub fn send(&mut self, cx: &mut Context<Self>) {
        match self.planned_time(cx) {
            Ok(at) => self.send_at(at, cx),
            Err(error) => {
                self.error = Some(error.into());
                cx.notify();
            }
        }
    }

    pub(super) fn send_at(&mut self, at: Option<i64>, cx: &mut Context<Self>) {
        self.check_and_send(at, true, cx);
    }

    /// `ask` is off once the user said to send it as it is.
    fn check_and_send(&mut self, at: Option<i64>, ask: bool, cx: &mut Context<Self>) {
        if self.phase != Phase::Writing {
            return;
        }
        let (mut mail, error) = self.collect(cx);
        mail.at = at;
        self.error = match self.reading {
            0 => error,
            _ => Some(t("The files are still being attached. Send again in a moment.").into()),
        };
        let has_files = !self.files.is_empty() || !self.start.kept.is_empty();
        let text = self.text.read(cx).value();
        let seen = mail.draft.to.len() + mail.draft.cc.len();
        let question = doubt::question(&mail.draft.subject, &text, has_files, seen);
        if let Some(question) = question.filter(|_| ask && self.error.is_none()) {
            self.ask_first(question, at, cx);
        } else if self.error.is_none() {
            let ticket = self.model.update(cx, |model, _| model.next_ticket());
            self.phase = Phase::Sending(ticket);
            // Undo opens it again, and closing it then has to keep it.
            self.start.unsaved = self.is_changed(cx) || self.asked > 0;
            self.start.mail = mail.clone();
            cx.emit(ComposerEvent::Sending(ticket, Box::new(self.start.clone())));
            self.hand_over(Command::Send(ticket, mail), cx);
        }
        cx.notify();
    }

    /// Asks in a dialog. A second click on "Send" opens no second one.
    fn ask_first(
        &self,
        (title, detail): (&'static str, &'static str),
        at: Option<i64>,
        cx: &mut Context<Self>,
    ) {
        let (this, window) = (cx.entity().downgrade(), self.window);
        cx.defer(move |cx| {
            // Fails only when the window is gone.
            let _ = window.update(cx, |_, window, cx| {
                if window.has_active_dialog(cx) {
                    return;
                }
                window.open_alert_dialog(cx, move |dialog, _, _| {
                    let this = this.clone();
                    dialog
                        .confirm()
                        .title(title)
                        .when(!detail.is_empty(), |dialog| dialog.description(detail))
                        .ok_text(t("Send anyway"))
                        .on_ok(move |_, _, cx| {
                            // Fails only when the composer is gone.
                            let _ = this.update(cx, |this, cx| {
                                this.check_and_send(at, false, cx);
                            });
                            true
                        })
                });
            });
        });
    }

    /// The draft this mail replaces is about to go, so the reader lets go of
    /// it. Otherwise it could be continued with its old text.
    pub(super) fn hand_over(&self, command: Command, cx: &mut Context<Self>) {
        let old = self.start.mail.replaces;
        self.model.update(cx, |model, cx| {
            model.send(command);
            if old.is_some() && model.open == old {
                model.close();
                cx.notify();
            }
        });
    }

    /// The engine took the mail. Shows the check for a moment.
    pub fn sent(&mut self, ticket: Ticket, cx: &mut Context<Self>) {
        if self.phase != Phase::Sending(ticket) {
            return;
        }
        self.phase = Phase::Sent;
        self.check = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CHECK_STAYS).await;
            // Fails only when the composer is gone.
            let _ = this.update(cx, |_, cx| cx.emit(ComposerEvent::Closed));
        }));
        cx.notify();
    }

    /// The engine could not take the mail. Nothing written is lost.
    /// False if this was about another one.
    pub fn failed(&mut self, ticket: Ticket, reason: &str, cx: &mut Context<Self>) -> bool {
        let about_this = self.phase == Phase::Sending(ticket);
        if about_this {
            self.phase = Phase::Writing;
            self.error = Some(reason.to_owned());
            self.save_soon(cx);
            cx.notify();
        }
        about_this
    }
}
