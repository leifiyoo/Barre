//! Help from Claude. It is off until the user enters a key of their own.

use barre_core::protocol::Command;
use barre_core::secrecy::SecretString;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Subscription, Window, div,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{h_flex, v_flex};

use super::page::{group, quiet, row_with_note};
use crate::model::{AiKey, Model};
use crate::motion;
use crate::theme::ActiveLook;
use crate::ui::{field, plain_button, primary_button, quiet_button};

/// Where Anthropic gives out keys.
const KEYS: &str = "https://platform.claude.com/settings/keys";
const WHAT: &str = "Claude can summarize a mail and help you write one. You need a key from \
                    Anthropic, and Anthropic bills you for what you use.";
/// Also in `docs/privacy.md`.
const SENT: &str = "Nothing is sent until you click. A summary sends the text of that one mail, \
                    its subject and the name of the sender to Anthropic. Writing sends your text \
                    and the mail you answer. Anthropic usually keeps this for 30 days.";

pub struct AiPane {
    model: Entity<Model>,
    key: Entity<InputState>,
    _model: Subscription,
    _enter: Subscription,
}

impl AiPane {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let key = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("API key")
        });
        Self {
            _model: cx.observe_in(&model, window, |this, model, window, cx| {
                // The key is kept now. It does not have to stay in the field.
                if model.read(cx).settings.ai && !this.key.read(cx).value().is_empty() {
                    this.key.update(cx, |key, cx| key.set_value("", window, cx));
                }
                cx.notify();
            }),
            _enter: cx.subscribe(&key, |this, _, event, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.turn_on(cx);
                }
            }),
            model,
            key,
        }
    }

    #[cfg(test)]
    pub fn type_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let key = key.to_owned();
        self.key
            .update(cx, |field, cx| field.set_value(key, window, cx));
    }

    fn turn_on(&mut self, cx: &mut Context<Self>) {
        let key = self.key.read(cx).value().trim().to_owned();
        self.model.update(cx, |model, cx| {
            if key.is_empty() {
                model.ai_key = AiKey::Refused("Enter your key first.".into());
            } else if model.ai_key != AiKey::Checking {
                model.try_ai_key(SecretString::from(key));
            }
            cx.notify();
        });
    }

    fn off(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let state = self.model.read(cx).ai_key.clone();
        let error = match &state {
            AiKey::Refused(reason) => Some(
                div()
                    .id("ai-error")
                    .role(Role::Alert)
                    .aria_label(reason.clone())
                    .text_color(look.negative)
                    .child(reason.clone()),
            ),
            _ => None,
        };
        let buttons = h_flex()
            .gap_2()
            .child(
                primary_button("ai-on", "Turn on")
                    .debug_selector(|| "ai-on".into())
                    .loading(state == AiKey::Checking)
                    .on_click(cx.listener(|this, _, _, cx| this.turn_on(cx))),
            )
            .child(quiet_button("ai-keys", "Get a key").on_click(|_, _, cx| cx.open_url(KEYS)));
        v_flex()
            .w_full()
            .gap_4()
            .child(WHAT)
            .child(field(&self.key, "API key", cx))
            .children(error)
            .child(buttons)
            .child(quiet(SENT, cx))
            .into_any_element()
    }

    fn on(&self, cx: &App) -> AnyElement {
        let model = self.model.clone();
        let remove = plain_button("ai-off", "Remove key")
            .debug_selector(|| "ai-off".into())
            .on_click(move |_, _, cx| model.read(cx).send(Command::SetAiKey(None)));
        let rows = [
            row_with_note(
                "Claude is on",
                "Your key is in the encrypted database on this computer.",
                remove,
                cx,
            ),
            row_with_note(
                "Summarize",
                "Above an open mail, for the short version of it.",
                div(),
                cx,
            ),
            row_with_note(
                "Write with AI",
                "Below a mail you write. You decide whether to use the text.",
                div(),
                cx,
            ),
        ];
        v_flex()
            .w_full()
            .gap_4()
            .child(group(rows, cx))
            .child(quiet(SENT, cx))
            .into_any_element()
    }
}

impl Render for AiPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let on = self.model.read(cx).settings.ai;
        let content = match on {
            true => self.on(cx),
            false => self.off(cx),
        };
        let id = if on { "ai-is-on" } else { "ai-is-off" };
        motion::arrive(div().w_full().child(content), id)
    }
}
