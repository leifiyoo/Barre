//! Keeps Barre by the clock when its window is closed.

use std::path::PathBuf;

use async_channel::{Receiver, Sender};
use barre_platform::autostart;
use barre_platform::badge::mark_taskbar;
use barre_platform::tray::{Tray, TrayEvent};
use barre_platform::window::{hide_window, show_window};
use gpui::{AppContext, Context, Task, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use super::Shell;
use super::pages::Page;

pub struct Background {
    /// False for invented mail, which leaves nothing in Windows.
    real: bool,
    tray: Option<Tray>,
    /// The window is hidden.
    pub away: bool,
    /// What Windows was told last about the sign-in.
    autostart: Option<bool>,
    chosen: Sender<TrayEvent>,
    /// There is unread mail, and the icons show it.
    unread: bool,
    /// Tells the taskbar.
    mark: Option<Task<()>>,
}

impl Background {
    /// `away` if Barre starts without showing its window.
    pub fn start(real: bool, away: bool) -> (Self, Receiver<TrayEvent>) {
        let (chosen, choices) = async_channel::unbounded();
        let mut background = Self {
            real,
            tray: None,
            away: real && away,
            autostart: None,
            chosen,
            unread: false,
            mark: None,
        };
        // Without the icon nobody could reach a hidden window.
        if background.away {
            background.show_icon(true);
            background.away = cfg!(windows) || background.tray.is_some();
        }
        (background, choices)
    }

    fn show_icon(&mut self, wanted: bool) {
        if !wanted || !self.real {
            self.tray = None;
        } else if self.tray.is_none() {
            let chosen = self.chosen.clone();
            self.tray = Tray::new("Barre", move |event| {
                // Fails when the window is gone.
                let _ = chosen.try_send(event);
            });
            if let Some(tray) = &self.tray {
                tray.set_unread(self.unread);
            }
        }
    }

    /// Takes the icon away.
    pub fn end(&mut self) {
        self.tray = None;
    }
}

/// Takes the window from the screen. The icon brings it back.
pub(super) fn put_away(window: &mut Window, cx: &mut gpui::App) {
    if let Some(handle) = handle(window) {
        hide_window(handle);
    } else if cfg!(target_os = "macos") {
        cx.hide();
    } else {
        // Linux cannot hide a window. A minimized one stays in the dock, so it
        // is never lost.
        window.minimize_window();
    }
}

pub(super) fn handle(window: &Window) -> Option<isize> {
    let handle = HasWindowHandle::window_handle(window).map(|handle| handle.as_raw());
    match handle {
        Ok(RawWindowHandle::Win32(handle)) => Some(handle.hwnd.get()),
        _ => None,
    }
}

impl Shell {
    /// Puts the dot on the icons while an inbox has unread mail. A locked Barre
    /// knows of none. `again` puts it there once more, because a window that was
    /// hidden comes back to the taskbar without it.
    pub(super) fn follow_unread(&mut self, again: bool, window: &Window, cx: &mut Context<Self>) {
        let unread = self.model.read(cx).unread() > 0;
        let background = &mut self.background;
        if !background.real || (unread == background.unread && !(again && unread)) {
            return;
        }
        background.unread = unread;
        if let Some(tray) = &background.tray {
            tray.set_unread(unread);
        }
        background.mark = handle(window).map(|handle| {
            cx.background_spawn(async move {
                // No button while the window is hidden.
                mark_taskbar(handle, unread);
            })
        });
    }

    pub(super) fn wait_for_tray(
        choices: Receiver<TrayEvent>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(chosen) = choices.recv().await {
                let done = this.update_in(cx, |this, window, cx| match chosen {
                    TrayEvent::Open => this.bring_up(window, cx),
                    TrayEvent::Quit => {
                        this.bring_up(window, cx);
                        if !this.asks_before_quitting(window, cx) {
                            this.quit(window, cx);
                        }
                    }
                });
                if done.is_err() {
                    break;
                }
            }
        })
    }

    /// The settings arrived or changed.
    pub(super) fn follow_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_language(window, cx);
        self.report_statistics(cx);
        let settings = &self.model.read(cx).settings;
        let (keep, start) = (settings.keep_running, settings.start_with_windows);
        let background = &mut self.background;
        background.show_icon(keep || background.away);
        if !background.real || background.autostart == Some(start) {
            return;
        }
        background.autostart = Some(start);
        let taken = cx.background_spawn(async move {
            let done = match start {
                true => std::env::current_exe()
                    .and_then(|program: PathBuf| autostart::enable(&program, "--background")),
                false => autostart::disable(),
            };
            if done.is_err() {
                barre_core::log::note("The system did not take the choice about starting Barre");
            }
        });
        // Only now can the system say that it has this turned off.
        cx.spawn(async move |this, cx| {
            taken.await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                if let Page::Settings(page, _) = &this.page {
                    page.update(cx, |page, cx| page.look_again(cx));
                }
            });
        })
        .detach();
    }

    /// The close button. True if the window may close.
    pub(crate) fn closing(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let stays = self.background.tray.is_some() && self.model.read(cx).settings.keep_running;
        if !stays || (cfg!(windows) && handle(window).is_none()) {
            if self.asks_before_quitting(window, cx) {
                return false;
            }
            self.leave(cx);
            return true;
        }
        self.keep_writing(cx);
        self.look_for_update(cx);
        // Only once ever. A locked Barre cannot remember that it said it.
        let tell = self.lock.is_none() && !self.model.read(cx).settings.told_still_running;
        if tell {
            crate::settings::change(&self.model, cx, |settings| {
                settings.told_still_running = true;
            });
        }
        // Closing used to end Barre, so it must not leave the mail open to others.
        self.lock_when(|settings| settings.app_lock, window, cx);
        self.background.away = true;
        put_away(window, cx);
        // After the lock, which takes all notifications back.
        if tell {
            self.notices.still_running(self.lock.is_some());
        }
        false
    }

    pub(super) fn bring_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.background.away) {
            if let Some(handle) = handle(window) {
                show_window(handle);
            }
            // Unhides on macOS. Elsewhere the window is only minimized.
            cx.activate(true);
            let keep = self.model.read(cx).settings.keep_running;
            self.background.show_icon(keep);
            self.look_for_update(cx);
        }
        window.activate_window();
    }

    pub(crate) fn quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave(cx);
        window.remove_window();
        // Another window, such as the opening of the first start, would keep
        // the program alive.
        cx.quit();
    }
}
