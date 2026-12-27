//! What the system was told not to let Barre do, and the way to where that is
//! changed. Only macOS says.

use barre_core::protocol::Settings;
use barre_i18n::t;
use barre_platform::{autostart, notify};
use gpui::{AnyElement, App, AppContext, Context, IntoElement};

use super::{SettingsPane, page};
use crate::ui::plain_button;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Blocked {
    pub notifications: bool,
    pub sign_in: bool,
    /// Barre runs from a place that is gone at the next sign-in.
    pub misplaced: bool,
}

impl SettingsPane {
    /// Asks the system again. The user may just come from its settings.
    pub fn look_again(&mut self, cx: &mut Context<Self>) {
        // Invented mail asks the system nothing.
        if !self.model.read(cx).real {
            return;
        }
        let asked = cx.background_spawn(async {
            Blocked {
                notifications: notify::blocked(),
                sign_in: autostart::blocked(),
                misplaced: std::env::current_exe()
                    .is_ok_and(|program| autostart::misplaced(&program)),
            }
        });
        self.looking = Some(cx.spawn(async move |this, cx| {
            let blocked = asked.await;
            // Fails only when the settings are closed.
            let _ = this.update(cx, |this, cx| {
                if std::mem::replace(&mut this.blocked, blocked) != blocked {
                    cx.notify();
                }
            });
        }));
    }
}

/// Rows only for what is wanted and not allowed.
pub fn rows(blocked: Blocked, settings: &Settings, cx: &App) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    if blocked.notifications {
        let open = plain_button("allow-notifications", t("Open System Settings"))
            .on_click(|_, _, _| notify::open_settings());
        let row = page::row_with_note(
            t("Notifications are off"),
            t("macOS does not let Barre show them."),
            open,
            cx,
        );
        rows.push(row.into_any_element());
    }
    if blocked.misplaced && settings.start_with_windows {
        let row = page::row_with_note(
            t("Barre does not start at sign-in"),
            t("Move Barre to Applications and open it again."),
            gpui::div(),
            cx,
        );
        rows.push(row.into_any_element());
    } else if blocked.sign_in && settings.start_with_windows {
        let open = plain_button("allow-sign-in", t("Open System Settings"))
            .on_click(|_, _, _| autostart::open_settings());
        let row = page::row_with_note(
            t("Barre does not start at sign-in"),
            t("macOS has it turned off."),
            open,
            cx,
        );
        rows.push(row.into_any_element());
    }
    rows
}
