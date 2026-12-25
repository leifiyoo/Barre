//! Tells Windows about new mail.

use async_channel::{Receiver, Sender};
use barre_core::notify::Announcement;
use barre_core::protocol::MessageId;
use barre_platform::notify::{Notice, Notifier};
use gpui::{Context, Task, Window};

use super::Shell;
use super::pages::Page;

/// Never change it: Windows keeps the choices of the user under this name.
pub const APP_ID: &str = "Barre.Mail";

pub struct Notices {
    /// `None` for invented mail and once the window closes.
    windows: Option<Notifier>,
    clicked: Sender<Option<MessageId>>,
}

impl Notices {
    pub fn start(real: bool) -> (Self, Receiver<Option<MessageId>>) {
        let (clicked, clicks) = async_channel::unbounded();
        let windows = real.then(|| Notifier::new(APP_ID, "Barre")).flatten();
        (Self { windows, clicked }, clicks)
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
                clicked: Box::new(move || {
                    // Fails when the window is gone.
                    let _ = clicked.try_send(new.open);
                }),
            });
        }
    }

    /// The window is gone, so only Windows can say that Barre is not.
    pub fn still_running(&self, locked: bool) {
        let text = match locked {
            true => "It is locked. Open it with the icon by the clock.",
            false => "Quit it with the icon by the clock.",
        };
        let new = Announcement {
            title: "Barre is still running".into(),
            text: text.into(),
            detail: String::new(),
            open: None,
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
        clicks: Receiver<Option<MessageId>>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(open) = clicks.recv().await {
                let done = this.update_in(cx, |this, window, cx| {
                    this.bring_up(window, cx);
                    this.open_announced(open, window, cx);
                });
                if done.is_err() {
                    break;
                }
            }
        })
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
