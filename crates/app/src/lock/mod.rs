//! The app lock: the screen while locked, setting a passphrase and removing it.

mod auto;
mod dialogs;
mod passphrase;
mod remove;
mod strength;
#[cfg(test)]
mod tests;

use barre_i18n::{t, tn};
use std::time::Duration;

use barre_core::protocol::Command;
use barre_core::secrecy::SecretString;
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Role,
    StatefulInteractiveElement, Styled, Subscription, Task, Window, div,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{Disableable, Icon, v_flex};

pub use auto::AutoLock;
pub use dialogs::{ask_passphrase, ask_to_remove};
pub use passphrase::{PassphraseForm, PassphraseSet};

use crate::model::Model;
use crate::settings::ask_delete_all;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{field, quiet_button, title, wide_button};

/// Covers the whole window. Nothing here says whose mail it is.
pub struct LockScreen {
    model: Entity<Model>,
    field: Entity<InputState>,
    /// The engine is looking at a passphrase.
    trying: bool,
    /// Counts down the seconds until the next try.
    countdown: Option<Task<()>>,
    _subscriptions: [Subscription; 2],
}

impl LockScreen {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(t("Passphrase"))
        });
        field.update(cx, |field, cx| field.focus(window, cx));
        Self {
            _subscriptions: [
                cx.subscribe_in(&field, window, |this, _, event, window, cx| match event {
                    InputEvent::PressEnter { .. } => this.unlock(window, cx),
                    InputEvent::Change => this.typed(cx),
                    _ => {}
                }),
                cx.observe(&model, |this, _, cx| this.answered(cx)),
            ],
            model,
            field,
            trying: false,
            countdown: None,
        }
    }

    /// Seconds until the next try.
    fn wait(&self, cx: &Context<Self>) -> u64 {
        let failed = &self.model.read(cx).unlock_failed;
        failed.as_ref().map_or(0, |failed| failed.wait)
    }

    fn typed(&mut self, cx: &mut Context<Self>) {
        // The field is also emptied after a try, and the pause has to stay.
        if !self.trying && self.wait(cx) == 0 && !self.field.read(cx).value().is_empty() {
            self.model.update(cx, |model, cx| {
                model.unlock_failed = None;
                cx.notify();
            });
        }
    }

    fn unlock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.trying || self.wait(cx) > 0 || self.field.read(cx).value().is_empty() {
            return;
        }
        let given = SecretString::from(self.field.read(cx).value().to_string());
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.trying = true;
        self.model.update(cx, |model, cx| {
            model.unlock_failed = None;
            model.send(Command::Unlock(given));
            cx.notify();
        });
        cx.notify();
    }

    fn answered(&mut self, cx: &mut Context<Self>) {
        if self.model.read(cx).unlock_failed.is_some() {
            self.trying = false;
        }
        if self.wait(cx) > 0 && self.countdown.is_none() {
            self.countdown = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    // Fails only when the lock screen is gone.
                    if !this.update(cx, |this, cx| this.count(cx)).unwrap_or(false) {
                        return;
                    }
                }
            }));
        }
        cx.notify();
    }

    /// False when the pause is over.
    fn count(&mut self, cx: &mut Context<Self>) -> bool {
        self.model.update(cx, |model, cx| {
            if let Some(failed) = &mut model.unlock_failed {
                failed.wait = failed.wait.saturating_sub(1);
            }
            cx.notify();
        });
        let more = self.wait(cx) > 0;
        if !more {
            self.countdown = None;
        }
        more
    }
}

/// The reason, and how long to wait.
fn failure(reason: &str, wait: u64) -> String {
    match wait {
        0 => reason.to_owned(),
        wait => {
            let count = usize::try_from(wait).unwrap_or(usize::MAX);
            let again = tn(
                count,
                "Try again in {n} second.",
                "Try again in {n} seconds.",
            );
            format!("{reason} {again}")
        }
    }
}

impl Render for LockScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let waits = self.wait(cx) > 0;
        let failed = self.model.read(cx).unlock_failed.as_ref().map(|failed| {
            div()
                .id("unlock-failed")
                .role(Role::Alert)
                // Without the seconds, or a screen reader would count along.
                .aria_label(failed.reason.clone())
                .text_center()
                .text_color(look.negative)
                .child(failure(&failed.reason, failed.wait))
        });
        let forgot = quiet_button("forgot-passphrase", t("Forgot passphrase"))
            .text_color(look.ink_secondary)
            .on_click(cx.listener(|this, _, window, cx| {
                let text = t(
                    "Without the passphrase, Barre cannot open what it saved on this \
                              computer. Resetting removes it. Your mail stays at your provider. \
                              Unsent mail and drafts saved only here are lost.",
                );
                ask_delete_all(&this.model, text, window, cx);
            }));
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .text_size(look.text())
            .child(
                v_flex()
                    .w(look.size(320.0))
                    .gap_3()
                    .items_center()
                    .child(
                        Icon::new(IconName::Mark)
                            .size(look.size(32.0))
                            .text_color(look.ink),
                    )
                    .child(title(t("Barre is locked"), look.text_title()).pt_2().pb_4())
                    .child(field(&self.field, t("Passphrase"), cx))
                    .children(failed)
                    .child(
                        wide_button("unlock", t("Unlock"))
                            .loading(self.trying)
                            .disabled(waits)
                            .on_click(cx.listener(|this, _, window, cx| this.unlock(window, cx))),
                    )
                    .child(forgot),
            )
    }
}
