//! Hands a mail to the engine and waits for its answer.

use std::time::Duration;

use barre_core::protocol::{Command, Ticket};
use gpui::Context;

use super::{Composer, ComposerEvent, Phase};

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
        if self.phase != Phase::Writing {
            return;
        }
        let (mut mail, error) = self.collect(cx);
        mail.at = at;
        self.error = match self.reading {
            0 => error,
            _ => Some("The files are still being attached. Send again in a moment.".into()),
        };
        if self.error.is_none() {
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
