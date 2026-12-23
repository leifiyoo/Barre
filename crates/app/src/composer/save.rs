//! Keeps what is being written in the drafts.

use std::time::Duration;

use barre_core::protocol::Command;
use gpui::Context;

use super::{Composer, Phase};

/// A pause in the writing. Long enough not to save in the middle of a word.
const PAUSE: Duration = Duration::from_secs(2);

impl Composer {
    /// Something changed. Saves once the user pauses.
    pub(super) fn save_soon(&mut self, cx: &mut Context<Self>) {
        self.saving = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            // Fails only when the composer is gone.
            let _ = this.update(cx, |this, cx| this.save(cx));
        }));
    }

    /// Puts the mail into the drafts, if there is anything new in it.
    pub fn save(&mut self, cx: &mut Context<Self>) {
        self.saving = None;
        // Once it is with the engine, a draft would be a second copy.
        if self.phase != Phase::Writing || !self.is_changed(cx) {
            return;
        }
        let (mail, _) = self.collect(cx);
        self.hand_over(Command::SaveDraft(mail), cx);
        self.before = self.values(cx);
        self.files_changed = false;
        self.start.unsaved = false;
    }

    pub(super) fn is_changed(&self, cx: &Context<Self>) -> bool {
        self.start.unsaved || self.files_changed || self.values(cx) != self.before
    }
}
