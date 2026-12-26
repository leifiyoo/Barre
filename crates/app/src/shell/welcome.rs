//! When the opening comes: once for a new user, and again on request.

use std::time::Duration;

use barre_platform::window::cloak;
use gpui::{Context, Window};

use super::{Shell, window_handle};
use crate::keys;
use crate::settings::change;
use crate::welcome::open_intro;

/// As long as an opening that does not come may hold the window back.
const PATIENCE: Duration = Duration::from_secs(4);

impl Shell {
    /// Keeps the window invisible until it is clear whether the opening comes, which
    /// begins with nothing but the desktop.
    pub fn draw_curtain(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.curtain = window_handle(window).is_some_and(|handle| cloak(handle, true));
        self.opening = self.curtain.then(|| {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(PATIENCE).await;
                // Fails only when the window is gone.
                let _ = this.update_in(cx, |this, window, _| this.raise_curtain(window));
            })
        });
    }

    /// The opening has its own hold on the window while it runs.
    pub(super) fn raise_curtain(&mut self, window: &Window) {
        if std::mem::take(&mut self.curtain)
            && let Some(handle) = window_handle(window)
        {
            cloak(handle, false);
        }
    }

    fn open_curtain(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.curtain = false;
        self.opening = Some(open_intro(window, cx));
    }

    /// Setup was opened because there is no account at all.
    pub(super) fn first_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.welcomes || self.model.read(cx).settings.welcomed {
            return;
        }
        // Stored right away, so that it shows once, however Barre is closed.
        change(&self.model, cx, |settings| settings.welcomed = true);
        self.open_curtain(window, cx);
    }

    /// Goes back to where it was asked for.
    pub(super) fn on_show_welcome(
        &mut self,
        _: &keys::ShowWelcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.lock.is_none() {
            self.open_curtain(window, cx);
        }
    }
}
