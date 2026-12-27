//! Keeps what is being written in the drafts.

use barre_i18n::t;
use std::time::Duration;

use barre_core::protocol::{Command, Ticket};
use gpui::Context;
use gpui_component::WindowExt;
use gpui_component::button::ButtonVariant;

use super::unsaved::not_saved;
use super::{Composer, ComposerEvent, Phase};

/// A pause in the writing. Long enough not to save in the middle of a word.
const PAUSE: Duration = Duration::from_secs(2);
/// Somebody who does not pause would otherwise lose all of it if Barre ended.
const LONGEST: Duration = Duration::from_secs(10);

impl Composer {
    /// Something changed. Saves once the user pauses, or after `LONGEST`.
    pub(super) fn save_soon(&mut self, cx: &mut Context<Self>) {
        self.saving = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            // Fails only when the composer is gone.
            let _ = this.update(cx, |this, cx| this.save(cx));
        }));
        if self.overdue.is_none() {
            self.overdue = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(LONGEST).await;
                // Fails only when the composer is gone.
                let _ = this.update(cx, |this, cx| this.save(cx));
            }));
        }
    }

    /// Asks first, because there is no way back.
    pub(super) fn ask_discard(&mut self, cx: &mut Context<Self>) {
        if self.phase != Phase::Writing {
            return;
        }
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
                        .title(t("Discard this draft?"))
                        .description(t("It is deleted, also at your mail provider."))
                        .ok_text(t("Discard"))
                        .ok_variant(ButtonVariant::Danger)
                        .on_ok(move |_, _, cx| {
                            // Fails only when the composer is gone.
                            let _ = this.update(cx, |this, cx| this.discard(cx));
                            true
                        })
                });
            });
        });
    }

    fn discard(&mut self, cx: &mut Context<Self>) {
        self.saving = None;
        self.overdue = None;
        self.close_help(cx);
        let command = Command::DiscardDraft {
            writing: self.start.mail.writing,
            replaces: self.start.mail.replaces,
        };
        self.hand_over(command, cx);
        cx.emit(ComposerEvent::Closed);
    }

    /// Puts the mail into the drafts, if there is anything new in it.
    pub fn save(&mut self, cx: &mut Context<Self>) {
        self.saving = None;
        self.overdue = None;
        // Once it is with the engine, a draft would be a second copy.
        if self.phase != Phase::Writing || !self.is_changed(cx) {
            return;
        }
        let (mail, _) = self.collect(cx);
        self.hand_over(Command::SaveDraft(mail), cx);
        self.before = self.values(cx);
        self.files_changed = false;
        self.start.unsaved = false;
        self.asked += 1;
    }

    pub(super) fn is_changed(&self, cx: &Context<Self>) -> bool {
        self.start.unsaved || self.touched(cx)
    }

    /// The user changed something since the last save, or since it was opened.
    pub(super) fn touched(&self, cx: &Context<Self>) -> bool {
        self.files_changed || self.values(cx) != self.before
    }

    /// The engine answered a save, with the reason if it did not work. False if
    /// it was about another mail.
    pub fn answered(
        &mut self,
        ticket: Ticket,
        reason: Option<&str>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.start.mail.writing != Some(ticket) {
            return false;
        }
        // Each save has all of the mail, so only the last one counts.
        let last = self.asked == 1;
        self.asked = self.asked.saturating_sub(1);
        if last && self.phase == Phase::Writing {
            self.start.unsaved = reason.is_some();
            self.start.refused = false;
            self.error = reason.map(not_saved);
            cx.notify();
        }
        true
    }

    /// The composer closes before the last save was answered. The mail stays in
    /// memory until then.
    pub(super) fn leave(&mut self, let_go: bool, cx: &mut Context<Self>) {
        // A mail that was sent does not need its draft.
        if self.asked == 0 || self.phase != Phase::Writing {
            return;
        }
        let mut start = self.start.clone();
        start.mail = self.collect(cx).0;
        start.refused = let_go;
        let asked = self.asked;
        self.model
            .update(cx, |model, _| model.unsaved.wait(asked, start));
    }

    /// Says why a mail is open again.
    pub fn explain(&mut self, reason: &str, cx: &mut Context<Self>) {
        self.error = Some(not_saved(reason));
        cx.notify();
    }
}
