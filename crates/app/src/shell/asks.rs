//! Opens what Windows hands over, and mail links inside a mail.

use async_channel::Receiver;
use barre_core::mime::{Mailto, mailto};
use barre_core::protocol::Command;
use gpui::{Context, Task, Window};

use super::Shell;
use super::pages::Page;
use crate::ask::Ask;
use crate::keys;

impl Shell {
    pub(super) fn wait_for_asks(
        asks: Receiver<Ask>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(ask) = asks.recv().await {
                let done = this.update_in(cx, |this, window, cx| {
                    if ask == Ask::Quit {
                        return this.quit(window, cx);
                    }
                    this.bring_up(window, cx);
                    this.ask(ask, window, cx);
                });
                if done.is_err() {
                    break;
                }
            }
        })
    }

    pub(super) fn ask(&mut self, ask: Ask, window: &mut Window, cx: &mut Context<Self>) {
        if ask != Ask::Show {
            self.asked = Some(ask);
            self.answer_asked(window, cx);
        }
    }

    /// Waits while Barre is locked, starts or has no account yet.
    pub(super) fn answer_asked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ready = !self.model.read(cx).accounts.is_empty();
        if !ready || self.lock.is_some() || matches!(self.page, Page::Setup(..)) {
            return;
        }
        let Some(ask) = self.asked.take() else {
            return;
        };
        if !self.shows_mail() {
            self.show_mail(window, cx);
        }
        match ask {
            Ask::Show | Ask::Quit => {}
            Ask::Write(mail) => self.write_to(mail, window, cx),
            Ask::Open(path) => self.model.read(cx).send(Command::OpenMail(path)),
        }
    }

    pub(super) fn on_write_to(
        &mut self,
        to: &keys::WriteTo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(mail) = mailto(&to.link).filter(|_| self.shows_mail()) {
            self.write_to(mail, window, cx);
        }
    }

    /// Nothing is sent: the user sees the mail first.
    fn write_to(&mut self, mail: Mailto, window: &mut Window, cx: &mut Context<Self>) {
        let mut new = self.empty_mail(cx);
        let draft = &mut new.mail.draft;
        draft.text.insert_str(0, &mail.text);
        (draft.to, draft.cc, draft.subject) = (mail.to, mail.cc, mail.subject);
        self.write(new, window, cx);
    }
}
