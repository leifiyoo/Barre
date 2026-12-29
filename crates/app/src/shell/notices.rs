//! Tells Windows about new mail.

use crate::places;
use async_channel::{Receiver, Sender};
use barre_core::notify::Announcement;
use barre_core::protocol::{Command, Flag, MessageId};
use barre_i18n::{key, t};
use barre_platform::notify::{Notice, Notifier};
use gpui::{Context, Task, Window};

use super::Shell;
use super::pages::Page;

const READ: &str = "read";
const ARCHIVE: &str = "archive";
const BUTTONS: [(&str, &str); 2] = [(key("Mark as read"), READ), (key("Archive"), ARCHIVE)];

/// What was clicked in a notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// The notification itself.
    Open(Option<MessageId>),
    Read(MessageId),
    Archive(MessageId),
}

fn click_of(open: Option<MessageId>, button: &str) -> Click {
    match (open, button) {
        (Some(id), READ) => Click::Read(id),
        (Some(id), ARCHIVE) => Click::Archive(id),
        _ => Click::Open(open),
    }
}

/// Never change it: Windows keeps the choices of the user under this name.
pub const APP_ID: &str = "Barre.Mail";

const ICON: &[u8] = include_bytes!("../../../../packaging/unix/barre-256.png");

pub struct Notices {
    /// `None` for invented mail and once the window closes.
    windows: Option<Notifier>,
    clicked: Sender<Click>,
}

impl Notices {
    pub fn start(real: bool) -> (Self, Receiver<Click>) {
        let (clicked, clicks) = async_channel::unbounded();
        let icon = places::notification_icon().map(|file| (file, ICON));
        let windows = real.then(|| Notifier::new(APP_ID, "Barre", icon)).flatten();
        (Self { windows, clicked }, clicks)
    }

    /// The question of the system, where it has one. Asked when there is mail that
    /// Barre could tell of, not before.
    pub fn ask(&self) {
        if let Some(windows) = &self.windows {
            windows.ask();
        }
    }

    fn show(&self, new: Vec<Announcement>, sound: bool) {
        let Some(windows) = &self.windows else {
            return;
        };
        for (at, new) in new.into_iter().enumerate() {
            let clicked = self.clicked.clone();
            windows.show(Notice {
                title: new.title,
                text: new.text,
                detail: new.detail,
                // Several at once are heard once.
                sound: sound && at == 0,
                buttons: match new.quick {
                    true => &BUTTONS,
                    false => &[],
                },
                clicked: Box::new(move |button| {
                    // Fails when the window is gone.
                    let _ = clicked.try_send(click_of(new.open, button));
                }),
            });
        }
    }

    /// The window is gone, so only the system can say that Barre is not.
    pub fn still_running(&self, locked: bool) {
        let text = match (locked, cfg!(target_os = "macos")) {
            (true, false) => t("It is locked. Open it with the icon by the clock."),
            (false, false) => t("Quit it with the icon by the clock."),
            (true, true) => t("It is locked. Open it from the Dock."),
            (false, true) => t("Quit it with Cmd Q."),
        };
        let new = Announcement {
            title: t("Barre is still running").into(),
            text: text.into(),
            detail: String::new(),
            open: None,
            quick: false,
        };
        // It is no news, so it makes no sound.
        self.show(vec![new], false);
    }

    /// They may say what a mail is about.
    pub fn clear(&self) {
        if let Some(windows) = &self.windows {
            windows.clear();
        }
    }

    /// Waits until Windows has taken them all back.
    pub fn end(&mut self) {
        self.windows = None;
    }
}

impl Shell {
    pub(super) fn wait_for_clicks(
        clicks: Receiver<Click>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(click) = clicks.recv().await {
                let done = this.update_in(cx, |this, window, cx| this.clicked(click, window, cx));
                if done.is_err() {
                    break;
                }
            }
        })
    }

    fn clicked(&mut self, click: Click, window: &mut Window, cx: &mut Context<Self>) {
        let command = match click {
            Click::Open(open) => {
                self.bring_up(window, cx);
                return self.open_announced(open, window, cx);
            }
            // The window stays where it is. A locked Barre changes nothing.
            _ if self.lock.is_some() => return,
            Click::Read(id) => Command::Set {
                ids: vec![id],
                flag: Flag::Seen,
                on: true,
            },
            Click::Archive(id) => Command::Archive(vec![id]),
        };
        self.model.read(cx).send(command);
    }

    pub(super) fn tell_of(&self, new: Vec<Announcement>, window: &Window, cx: &mut Context<Self>) {
        // Whoever looks at Barre sees the new line.
        if self.lock.is_none() && (self.background.away || !window.is_window_active()) {
            self.notices.show(new, self.model.read(cx).settings.sound);
        }
    }

    pub(super) fn open_announced(
        &mut self,
        id: Option<MessageId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Nobody wants to lose a half filled in account.
        if self.lock.is_some() || matches!(self.page, Page::Setup(..)) {
            return;
        }
        if let Some(id) = id {
            self.show_mail(window, cx);
            self.model.update(cx, |model, cx| {
                model.open(id);
                cx.notify();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_acts_on_its_mail() {
        let id = MessageId(4);
        assert_eq!(click_of(Some(id), READ), Click::Read(id));
        assert_eq!(click_of(Some(id), ARCHIVE), Click::Archive(id));
        assert_eq!(click_of(Some(id), ""), Click::Open(Some(id)));
        assert_eq!(click_of(None, ARCHIVE), Click::Open(None));
    }
}
