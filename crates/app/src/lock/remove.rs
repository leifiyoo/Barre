//! Asks for the passphrase before the app lock is turned off.

use barre_core::protocol::Command;
use barre_core::secrecy::SecretString;
use barre_i18n::t;
use gpui::{
    AppContext, Context, Entity, EventEmitter, InteractiveElement, IntoElement, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Subscription, Window, div,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::v_flex;

use super::failure;
use crate::model::Model;
use crate::theme::ActiveLook;
use crate::ui::{field, wide_button};

pub struct RemoveForm {
    model: Entity<Model>,
    field: Entity<InputState>,
    /// The engine is looking at the passphrase.
    trying: bool,
    _subscriptions: [Subscription; 2],
}

pub struct PassphraseRemoved;

impl EventEmitter<PassphraseRemoved> for RemoveForm {}

impl RemoveForm {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(t("Passphrase"))
        });
        field.update(cx, |field, cx| field.focus(window, cx));
        // An answer from before belongs to another try.
        model.update(cx, |model, _| model.unlock_failed = None);
        Self {
            _subscriptions: [
                cx.subscribe_in(&field, window, |this, _, event, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.remove(window, cx);
                    }
                }),
                cx.observe(&model, |this, _, cx| this.answered(cx)),
            ],
            model,
            field,
            trying: false,
        }
    }

    fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.trying || self.field.read(cx).value().is_empty() {
            return;
        }
        let given = SecretString::from(self.field.read(cx).value().to_string());
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.trying = true;
        self.model.update(cx, |model, cx| {
            model.unlock_failed = None;
            model.send(Command::RemovePassphrase(given));
            cx.notify();
        });
        cx.notify();
    }

    fn answered(&mut self, cx: &mut Context<Self>) {
        if !self.trying {
            return;
        }
        let model = self.model.read(cx);
        if !model.settings.app_lock {
            self.trying = false;
            cx.emit(PassphraseRemoved);
        } else if model.unlock_failed.is_some() || model.error.is_some() {
            self.trying = false;
        }
        cx.notify();
    }
}

impl Render for RemoveForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let failed = self.model.read(cx).unlock_failed.as_ref().map(|failed| {
            let text = failure(&failed.reason, failed.wait);
            div()
                .id("remove-failed")
                .role(Role::Alert)
                .aria_label(text.clone())
                .text_color(look.negative)
                .child(text)
        });
        v_flex()
            .w_full()
            .gap_3()
            .text_size(look.text())
            .child(field(&self.field, t("Passphrase"), cx))
            .children(failed)
            .child(
                wide_button("remove-passphrase", t("Turn off"))
                    .loading(self.trying)
                    .on_click(cx.listener(|this, _, window, cx| this.remove(window, cx))),
            )
    }
}
