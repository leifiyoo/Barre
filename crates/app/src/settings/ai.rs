//! The AI: pick one, and it is on. Nothing here explains what it does. The buttons
//! at a mail do.

use barre_core::protocol::{Ai, AiLogin, AiProvider, Command, SummaryLimit};
use barre_core::secrecy::SecretString;
use barre_i18n::{key, t, tf};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, InteractiveElement, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Styled, Subscription,
    Window, div,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{Disableable, h_flex, v_flex};

use super::page::{change, group, picker, row, row_with_note};
use crate::model::{AiWay, Model};
use crate::motion;
use crate::theme::ActiveLook;
use crate::ui::{field, plain_button, quiet_button, switch};

const USAGE: &str = "https://chatgpt.com/settings/usage";
const SOME_KEY: &str = key("API key from Claude, OpenAI or Gemini");
const LIMITS: [(SummaryLimit, &str); 4] = [
    (SummaryLimit::Ten, key("10")),
    (SummaryLimit::Thirty, key("30")),
    (SummaryLimit::Hundred, key("100")),
    (SummaryLimit::NoLimit, key("No limit")),
];

pub struct AiPane {
    model: Entity<Model>,
    key: Entity<InputState>,
    _model: Subscription,
    _key: Subscription,
}

impl AiPane {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let key = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(t(SOME_KEY))
        });
        Self {
            _model: cx.observe_in(&model, window, |this, model, window, cx| {
                // The key is kept now. It does not have to stay in the field.
                let on = model.read(cx).settings.ai.is_some();
                if on && !this.key.read(cx).value().is_empty() {
                    this.key.update(cx, |key, cx| key.set_value("", window, cx));
                }
                cx.notify();
            }),
            _key: cx.subscribe(&key, |this, _, event, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => this.connect_key(cx),
                _ => {}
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

    fn connect(&self, login: AiLogin, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.connect_ai(login);
            cx.notify();
        });
    }

    fn connect_key(&self, cx: &mut Context<Self>) {
        let key = self.key.read(cx).value().trim().to_owned();
        if !key.is_empty() && !self.waits(AiWay::Key, cx) {
            self.connect(AiLogin::Key(SecretString::from(key)), cx);
        }
    }

    fn waits(&self, way: AiWay, cx: &App) -> bool {
        let connecting = self.model.read(cx).connecting.as_ref();
        connecting.is_some_and(|one| one.way == way && one.refused.is_none())
    }

    /// Below the row that it is about.
    fn error(&self, way: AiWay, cx: &App) -> Option<AnyElement> {
        let connecting = self.model.read(cx).connecting.as_ref()?;
        let reason = connecting
            .refused
            .clone()
            .filter(|_| connecting.way == way)?;
        let error = div()
            .id("ai-error")
            .debug_selector(|| "ai-error".into())
            .role(Role::Alert)
            .aria_label(reason.clone())
            .pb_3()
            .text_color(cx.look().negative)
            .child(reason);
        Some(error.into_any_element())
    }

    fn way(
        &self,
        way: AiWay,
        [id, title, note, button]: [&'static str; 4],
        login: AiLogin,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let waits = self.waits(way, cx);
        let model = self.model.clone();
        let cancel = (waits && way.is_in_browser()).then(|| {
            quiet_button("ai-cancel", t("Cancel"))
                .debug_selector(|| "ai-cancel".into())
                .on_click(move |_, _, cx| {
                    model.update(cx, |model, cx| {
                        model.stop_connecting();
                        cx.notify();
                    });
                })
        });
        let connect = plain_button(id, button)
            .debug_selector(move || id.into())
            .accessibility_label(format!("{button}: {title}"))
            .loading(waits)
            .on_click(cx.listener(move |this, _, _, cx| this.connect(login.clone(), cx)));
        let buttons = h_flex().gap_2().children(cancel).child(connect);
        v_flex()
            .w_full()
            .child(row_with_note(title, note, buttons, cx))
            .children(self.error(way, cx))
            .into_any_element()
    }

    fn key(&self, cx: &mut Context<Self>) -> AnyElement {
        let empty = self.key.read(cx).value().trim().is_empty();
        let line = h_flex()
            .w_full()
            .py_3()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(field(&self.key, t(SOME_KEY), cx)),
            )
            .child(
                plain_button("ai-key", t("Connect"))
                    .debug_selector(|| "ai-key".into())
                    .accessibility_label(t("Connect with this key"))
                    .disabled(empty)
                    .loading(self.waits(AiWay::Key, cx))
                    .on_click(cx.listener(|this, _, _, cx| this.connect_key(cx))),
            );
        v_flex()
            .w_full()
            .child(line)
            .children(self.error(AiWay::Key, cx))
            .into_any_element()
    }

    fn off(&self, cx: &mut Context<Self>) -> AnyElement {
        let ways = [
            self.way(
                AiWay::ChatGpt,
                [
                    "ai-chatgpt",
                    "ChatGPT",
                    t("Your subscription"),
                    t("Continue with ChatGPT"),
                ],
                AiLogin::ChatGpt,
                cx,
            ),
            self.way(
                AiWay::ClaudeCode,
                [
                    "ai-claude",
                    "Claude",
                    t("Your subscription, through Claude Code"),
                    t("Connect"),
                ],
                AiLogin::ClaudeCode,
                cx,
            ),
            self.way(
                AiWay::OpenRouter,
                ["ai-openrouter", "OpenRouter", "", t("Connect")],
                AiLogin::OpenRouter,
                cx,
            ),
            self.way(
                AiWay::Ollama,
                ["ai-ollama", "Ollama", t("On this computer"), t("Connect")],
                AiLogin::Ollama,
                cx,
            ),
        ];
        v_flex()
            .w_full()
            .gap_6()
            .child(group(ways, cx))
            .child(group([self.key(cx)], cx))
            .into_any_element()
    }

    fn on(&self, ai: Ai, cx: &App) -> AnyElement {
        let model = self.model.clone();
        let off = plain_button("ai-off", t("Disconnect"))
            .debug_selector(|| "ai-off".into())
            .on_click(move |_, _, cx| model.read(cx).send(Command::DisconnectAi));
        let account = ai.account.unwrap_or_default();
        let mut rows = vec![row_with_note(ai.provider.name(), account, off, cx)];
        rows.extend(self.summaries(ai.provider.name(), cx));
        if ai.models.len() > 1 {
            let chosen = ai.models.iter().position(|one| one.id == ai.model);
            let names = ai.models.iter();
            let names = names.map(|one| SharedString::from(&one.name)).collect();
            let (model, models) = (self.model.clone(), ai.models);
            let set = move |place: usize, cx: &mut App| {
                if let Some(one) = models.get(place) {
                    model.read(cx).send(Command::SetAiModel(one.id.clone()));
                }
            };
            let picker = picker(t("Model"), names, chosen.unwrap_or(0), set);
            rows.push(row(t("Model"), picker, cx));
        }
        // OpenAI asks for a way there.
        if ai.provider == AiProvider::ChatGpt {
            let open = plain_button("ai-usage", t("Manage usage"));
            rows.push(row(
                t("Usage"),
                open.on_click(|_, _, cx| cx.open_url(USAGE)),
                cx,
            ));
        }
        group(rows, cx)
    }

    /// The switch says which AI reads, because it reads without a click. While it
    /// is on, how many mails a day.
    fn summaries(&self, ai: &str, cx: &App) -> Vec<Div> {
        let settings = &self.model.read(cx).settings;
        let (on, limit) = (settings.list_summaries, settings.summaries_a_day);
        let model = self.model.clone();
        let title = tf("{ai} summarizes new mail", &[("ai", ai)]);
        let value = switch(title.clone(), on, move |on, _, cx| {
            change(&model, cx, |settings| settings.list_summaries = on);
        });
        let mut rows = vec![row(title, value, cx)];
        if on {
            let names = LIMITS.iter().map(|(_, name)| t(name).into()).collect();
            let chosen = LIMITS.iter().position(|(one, _)| *one == limit);
            let model = self.model.clone();
            let title = t("Summaries a day");
            let picker = picker(title, names, chosen.unwrap_or(0), move |place, cx| {
                if let Some((limit, _)) = LIMITS.get(place) {
                    change(&model, cx, |settings| settings.summaries_a_day = *limit);
                }
            });
            rows.push(row(title, picker, cx));
        }
        rows
    }
}

impl Render for AiPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ai = self.model.read(cx).settings.ai.clone();
        let id = if ai.is_some() {
            "ai-is-on"
        } else {
            "ai-is-off"
        };
        let content = match ai {
            Some(ai) => self.on(ai, cx),
            None => self.off(cx),
        };
        motion::arrive(div().w_full().map(|page| page.child(content)), id)
    }
}
