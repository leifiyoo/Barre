//! When the opening comes: once for a new user, and again on request.

use gpui::{Context, Window};

use super::Shell;
use crate::keys;
use crate::settings::change;
use crate::welcome::open_intro;

impl Shell {
    /// Setup was opened because there is no account at all.
    pub(super) fn first_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.welcomes || self.model.read(cx).settings.welcomed {
            return;
        }
        // Stored right away, so that it shows once, however Barre is closed.
        change(&self.model, cx, |settings| settings.welcomed = true);
        self.opening = Some(open_intro(window, cx));
    }

    /// Goes back to where it was asked for.
    pub(super) fn on_show_welcome(
        &mut self,
        _: &keys::ShowWelcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.lock.is_none() {
            self.opening = Some(open_intro(window, cx));
        }
    }
}
