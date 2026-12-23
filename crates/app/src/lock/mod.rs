//! The app lock: the screen while locked, and setting a passphrase.

mod passphrase;
#[cfg(test)]
mod tests;

use barre_core::protocol::Command;
use barre_core::secrecy::SecretString;
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Role,
    StatefulInteractiveElement, Styled, Subscription, Window, div,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Icon, v_flex};

pub use passphrase::{PassphraseForm, PassphraseSet};

use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use crate::ui::primary_button;

/// Covers the whole window. Nothing here says whose mail it is.
pub struct LockScreen {
    model: Entity<Model>,
    field: Entity<InputState>,
    _enter: Subscription,
}

impl LockScreen {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Passphrase")
        });
        field.update(cx, |field, cx| field.focus(window, cx));
        Self {
            _enter: cx.subscribe_in(&field, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => this.unlock(window, cx),
                InputEvent::Change => this.model.update(cx, |model, cx| {
                    model.unlock_failed = false;
                    cx.notify();
                }),
                _ => {}
            }),
            model,
            field,
        }
    }

    fn unlock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let given = SecretString::from(self.field.read(cx).value().to_string());
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.model.read(cx).send(Command::Unlock(given));
    }
}

impl Render for LockScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let wrong = self.model.read(cx).unlock_failed.then(|| {
            div()
                .id("unlock-failed")
                .role(Role::Alert)
                .aria_label("Wrong passphrase.")
                .text_color(look.negative)
                .child("Wrong passphrase.")
        });
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .bg(look.canvas)
            .text_size(look.text())
            .child(
                v_flex()
                    .w(look.size(280.0))
                    .gap_3()
                    .items_center()
                    .child(
                        Icon::new(IconName::Mark)
                            .size(look.size(26.0))
                            .mb_3()
                            .text_color(look.ink),
                    )
                    .child(Input::new(&self.field).aria_label("Passphrase"))
                    .children(wrong)
                    .child(
                        primary_button("unlock", "Unlock")
                            .w_full()
                            .on_click(cx.listener(|this, _, window, cx| this.unlock(window, cx))),
                    ),
            )
    }
}
