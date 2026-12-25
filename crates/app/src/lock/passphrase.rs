use barre_core::protocol::Command;
use barre_core::secrecy::SecretString;
use gpui::{
    AppContext, Context, Entity, EventEmitter, InteractiveElement, IntoElement, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Subscription, Window, div,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::v_flex;

use super::strength::weakness;
use crate::model::Model;
use crate::theme::ActiveLook;
use crate::ui::{field, wide_button};

/// Both fields are fine, or a sentence that says what is wrong.
fn check(first: &str, again: &str) -> Result<(), String> {
    if let Some(weakness) = weakness(first) {
        Err(weakness)
    } else if first != again {
        Err("The passphrases do not match.".into())
    } else {
        Ok(())
    }
}

/// Asks for a new passphrase twice and turns the app lock on.
pub struct PassphraseForm {
    model: Entity<Model>,
    first: Entity<InputState>,
    again: Entity<InputState>,
    error: Option<String>,
    _enter: [Subscription; 2],
}

pub struct PassphraseSet;

impl EventEmitter<PassphraseSet> for PassphraseForm {}

impl PassphraseForm {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let first = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Passphrase")
        });
        let again = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Repeat")
        });
        first.update(cx, |field, cx| field.focus(window, cx));
        Self {
            _enter: [
                cx.subscribe_in(&first, window, |this, _, event, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.again.update(cx, |field, cx| field.focus(window, cx));
                    }
                }),
                cx.subscribe(&again, |this, _, event, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.set(cx);
                    }
                }),
            ],
            model,
            first,
            again,
            error: None,
        }
    }

    fn set(&mut self, cx: &mut Context<Self>) {
        let first = self.first.read(cx).value();
        let again = self.again.read(cx).value();
        match check(&first, &again) {
            Ok(()) => {
                let secret = SecretString::from(first.to_string());
                let model = self.model.read(cx);
                model.send(Command::SetPassphrase(Some(secret)));
                cx.emit(PassphraseSet);
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }
}

impl Render for PassphraseForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let error = self.error.clone().map(|error| {
            div()
                .id("passphrase-error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_color(look.negative)
                .child(error)
        });
        v_flex()
            .w_full()
            .gap_3()
            .text_size(look.text())
            .child(field(&self.first, "Passphrase", cx))
            .child(field(&self.again, "Repeat the passphrase", cx))
            .children(error)
            .child(
                div().text_color(look.ink_secondary).child(
                    "If you forget it, Barre has to be reset. Your mail stays on the server.",
                ),
            )
            .child(
                wide_button("set-passphrase", "Set passphrase")
                    .on_click(cx.listener(|this, _, _, cx| this.set(cx))),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passphrase_is_strong_and_typed_twice() {
        assert!(check("12345678", "12345678").unwrap_err().contains("12"));
        assert!(
            check("grüße an alle", "grüße an all")
                .unwrap_err()
                .contains("match")
        );
        assert_eq!(check("grüße an alle", "grüße an alle"), Ok(()));
    }
}
