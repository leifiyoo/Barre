//! What the AI says about the open message. Only there once one is connected, and
//! only after a click, or on opening if the user turned that on.

use barre_i18n::t;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Role, StatefulInteractiveElement, Styled, Subscription, Window, div, point, px,
    relative,
};
use gpui_base::SelectableText;
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Sizable, h_flex, v_flex};

use super::ReaderPane;
use crate::model::{Said, Summary};
use crate::motion;
use crate::theme::{ActiveLook, IconName, concentric};
use crate::ui::field_menu;
use crate::ui::{glass_button, icon_button, plain_button, pressable, shine};

/// The corners of the card.
const ROUND: f32 = 20.0;
/// Between the card and the field in it.
const EDGE: f32 = 8.0;

pub(super) struct Field {
    input: Entity<InputState>,
    _enter: Subscription,
}

impl ReaderPane {
    /// `None` once there is a summary: its card takes over.
    pub(super) fn summarize_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let model = self.model.read(cx);
        let draft = model.opened.as_ref().is_some_and(|opened| opened.draft);
        if model.settings.ai.is_none() || model.summary.is_some() || draft {
            return None;
        }
        let button = glass_button("summarize", t("Summarize"), cx)
            .debug_selector(|| "summarize".into())
            .on_click(cx.listener(|this, _, window, cx| this.summarize(window, cx)));
        Some(pressable("summarize-press", button).into_any_element())
    }

    /// Sums up a mail that was just opened, if the user wants that.
    pub(super) fn summarize_opened(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let settings = &model.settings;
        let wanted = settings.summarize_opened && settings.ai.is_some();
        let opened = model.opened.as_ref();
        // A draft is the user's own, and an empty mail says nothing.
        let worth = opened.is_some_and(|mail| !mail.draft && !mail.message.text.trim().is_empty());
        if wanted && worth && model.summary.is_none() && self.summed_up != model.open {
            self.summarize(window, cx);
        }
    }

    fn summarize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Closing the card keeps it closed until the mail is opened again.
        self.summed_up = self.model.read(cx).open;
        // The card stands above the text.
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t("Ask about this mail")));
        self.question = Some(Field {
            _enter: cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                match event {
                    InputEvent::PressEnter { .. } => this.ask_more(window, cx),
                    // The button wakes up.
                    InputEvent::Change => cx.notify(),
                    _ => {}
                }
            }),
            input,
        });
        self.model.update(cx, |model, cx| {
            model.summarize();
            cx.notify();
        });
    }

    fn ask_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Field { input, .. }) = &self.question else {
            return;
        };
        let words = input.read(cx).value().to_string();
        let asked = self.model.update(cx, |model, cx| {
            cx.notify();
            model.ask_more(&words)
        });
        if asked {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    pub(super) fn summary(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let look = *cx.look();
        let summary = self.model.read(cx).summary.clone()?;
        let close = icon_button("close-summary", IconName::Close, t("Close"))
            .small()
            .text_color(look.ink_secondary)
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |model, cx| {
                    model.close_summary();
                    cx.notify();
                });
            }));
        let here = matches!(summary.said, Said::Here(_));
        let field = here.then(|| self.question_field(&summary, cx)).flatten();
        let first = self.said(0, &summary.said, cx);
        let mut more = Vec::new();
        for (place, (asked, said)) in summary.more.iter().enumerate() {
            let asked = div()
                .text_size(look.text())
                .text_color(look.ink_secondary)
                .child(asked.clone());
            let answer = self.said(place + 1, said, cx);
            more.push(v_flex().w_full().pt_3().gap_1().child(asked).child(answer));
        }
        let card = v_flex()
            .debug_selector(|| "summary".into())
            .w_full()
            .p(px(EDGE))
            .gap_3()
            .rounded(px(ROUND))
            .bg(look.frame)
            .child(
                v_flex()
                    .w_full()
                    .pl_2()
                    .gap_1()
                    .when(field.is_none(), |words| words.pb_2())
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .text_size(look.text())
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(t("Summary")))
                            .child(close),
                    )
                    .child(first)
                    .children(more),
            )
            .children(field);
        let shown = ("summary", self.shown.map_or(0, |id| id.0 as u64));
        Some(motion::open(card, shown).into_any_element())
    }

    /// One answer. The summary itself has the place 0.
    fn said(&self, place: usize, said: &Said, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let (state, content) = match said {
            Said::Coming => {
                let words = match place {
                    0 => t("Reading the mail"),
                    _ => t("Looking for the answer"),
                };
                ("said-coming", shine("shine", words, cx).into_any_element())
            }
            // As plain text. A link in it would be one that nobody checked.
            Said::Here(text) => (
                "said-here",
                SelectableText::new(("said-text", place), with_dots(text))
                    .document_order(0)
                    .into_any_element(),
            ),
            Said::Failed(reason) => {
                let again = plain_button(("said-again", place), t("Try again")).on_click(
                    cx.listener(move |this, _, window, cx| match place {
                        0 => this.summarize(window, cx),
                        _ => this.model.update(cx, |model, cx| {
                            model.ask_again();
                            cx.notify();
                        }),
                    }),
                );
                let words = div()
                    .id(("summary-error", place))
                    .role(Role::Alert)
                    .aria_label(reason.clone())
                    .text_color(look.negative)
                    .child(reason.clone());
                let row = h_flex().w_full().flex_wrap().gap_2().justify_between();
                (
                    "said-failed",
                    row.child(words).child(again).into_any_element(),
                )
            }
        };
        motion::arrive(
            div()
                .w_full()
                .pr_2()
                .text_size(look.text_body())
                .line_height(relative(1.55))
                .child(content),
            (state, place),
        )
        .into_any_element()
    }

    fn question_field(&self, summary: &Summary, cx: &mut Context<Self>) -> Option<AnyElement> {
        let look = *cx.look();
        let Field { input, .. } = self.question.as_ref()?;
        let empty = input.read(cx).value().trim().is_empty();
        let send = icon_button("ask-more", IconName::Sent, t("Ask"))
            .debug_selector(|| "ask-more".into())
            .small()
            .text_color(match empty || summary.waits() {
                true => look.ink_secondary,
                false => look.ink,
            })
            .on_click(cx.listener(|this, _, window, cx| this.ask_more(window, cx)));
        let field = h_flex()
            .w_full()
            .h(look.size(40.0))
            .pl_2()
            .pr_1()
            .gap_1()
            .rounded(concentric(ROUND, EDGE))
            // Lighter than the card, like the sheet around it.
            .bg(look.canvas)
            .child(
                div()
                    .debug_selector(|| "question".into())
                    .flex_1()
                    .min_w_0()
                    .child(
                        Input::new(input)
                            .context_menu(field_menu(input))
                            .appearance(false)
                            .aria_label(t("Ask about this mail"))
                            .px_0(),
                    ),
            )
            .child(send);
        Some(motion::swap(field, "question-field").into_any_element())
    }
}

/// The AI starts what is to do with a dash.
fn with_dots(text: &str) -> String {
    let lines = text.lines().map(|line| match line.strip_prefix("- ") {
        Some(rest) => format!("\u{2022} {rest}"),
        None => line.to_owned(),
    });
    lines.collect::<Vec<_>>().join("\n")
}
