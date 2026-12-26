//! When the opening comes: once for a new user, and again on request.

use std::time::Duration;

use barre_platform::window::Curtain;
use gpui::{Context, Window};
use raw_window_handle::HasWindowHandle;

use super::Shell;
use crate::keys;
use crate::settings::change;
use crate::welcome::open_intro;

/// As long as an opening that does not come may hold the window back.
const PATIENCE: Duration = Duration::from_secs(4);

impl Shell {
    /// Keeps the window invisible until it is clear whether the opening comes, which
    /// begins with nothing but the desktop.
    pub fn draw_curtain(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let handle = HasWindowHandle::window_handle(window).ok();
        self.curtain = handle.and_then(Curtain::draw);
        self.opening = self.curtain.is_some().then(|| {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(PATIENCE).await;
                // Fails only when the window is gone.
                let _ = this.update(cx, |this, _| this.raise_curtain());
            })
        });
    }

    /// The opening has its own hold on the window while it runs.
    pub(super) fn raise_curtain(&mut self) {
        self.curtain = None;
    }

    fn open_curtain(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let curtain = self.curtain.take();
        self.opening = Some(open_intro(window, curtain, cx));
    }

    /// Setup was opened because there is no account at all.
    pub(super) fn first_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.welcomes || self.model.read(cx).settings.welcomed {
            return;
        }
        // Stored right away, so that it shows once, however Barre is closed.
        change(&self.model, cx, |settings| settings.welcomed = true);
        if !self.opened {
            self.open_curtain(window, cx);
        }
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
