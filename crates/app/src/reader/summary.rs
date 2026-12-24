//! What Claude says about the open message. Only there with a key, and only after
//! a click.

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, div, point, px, relative,
};
use gpui_base::SelectableText;
use gpui_component::{Sizable, h_flex, v_flex};

use super::ReaderPane;
use crate::model::Summary;
use crate::motion;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{icon_button, plain_button, quiet_button};

impl ReaderPane {
    /// `None` once there is a summary: its card takes over.
    pub(super) fn summarize_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let model = self.model.read(cx);
        let draft = model.opened.as_ref().is_some_and(|opened| opened.draft);
        if !model.settings.ai || model.summary.is_some() || draft {
            return None;
        }
        let button = quiet_button("summarize", "Summarize")
            .debug_selector(|| "summarize".into())
            .text_color(cx.look().ink_secondary)
            .on_click(cx.listener(|this, _, _, cx| this.summarize(cx)));
        Some(button.into_any_element())
    }

    fn summarize(&mut self, cx: &mut Context<Self>) {
        // The card stands above the text.
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        self.model.update(cx, |model, cx| {
            model.summarize();
            cx.notify();
        });
    }

    pub(super) fn summary(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let look = *cx.look();
        let summary = self.model.read(cx).summary.clone()?;
        let (state, content) = match summary {
            Summary::Coming => (
                "summary-coming",
                div()
                    .text_color(look.ink_secondary)
                    .child("Reading the mail")
                    .into_any_element(),
            ),
            // As plain text. A link in it would be one that nobody checked.
            Summary::Here(text) => (
                "summary-here",
                SelectableText::new("summary-text", text)
                    .document_order(0)
                    .into_any_element(),
            ),
            Summary::Failed(reason) => (
                "summary-failed",
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .gap_2()
                    .justify_between()
                    .child(
                        div()
                            .id("summary-error")
                            .role(Role::Alert)
                            .aria_label(reason.clone())
                            .text_color(look.negative)
                            .child(reason),
                    )
                    .child(
                        plain_button("summary-again", "Try again")
                            .on_click(cx.listener(|this, _, _, cx| this.summarize(cx))),
                    )
                    .into_any_element(),
            ),
        };
        let close = icon_button("close-summary", IconName::Close, "Close the summary")
            .small()
            .text_color(look.ink_secondary)
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |model, cx| {
                    model.close_summary();
                    cx.notify();
                });
            }));
        let card = v_flex()
            .debug_selector(|| "summary".into())
            .w_full()
            .pl_4()
            .pr_2()
            .pt_2()
            .pb_4()
            .gap_1()
            .rounded(px(16.0))
            .bg(look.frame)
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .text_size(look.text())
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Summary by Claude"),
                    )
                    .child(close),
            )
            .child(motion::swap(
                div()
                    .w_full()
                    .pr_2()
                    .text_size(look.text_body())
                    .line_height(relative(1.55))
                    .map(|text| text.child(content)),
                state,
            ));
        let shown = ("summary", self.shown.map_or(0, |id| id.0 as u64));
        Some(motion::open(card, shown).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use barre_core::protocol::Command;
    use gpui::TestAppContext;

    use crate::demo::DemoState;
    use crate::model::Summary;
    use crate::reader::tests::{change, click, open_row};
    use crate::shell::tests::open;

    #[gpui::test]
    fn a_summary_belongs_to_one_message(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |row| row.subject == "Train tickets");
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        assert!(cx.debug_bounds("summary").is_none());
        click("summarize", cx);
        assert!(cx.debug_bounds("summary").is_some());
        assert!(cx.debug_bounds("summarize").is_none());
        let here = model.read_with(cx, |model, _| model.summary.clone());
        assert!(matches!(here, Some(Summary::Here(_))), "{here:?}");
        open_row(&shell, cx, |row| row.subject != "Train tickets");
        assert!(cx.debug_bounds("summary").is_none());
    }

    #[gpui::test]
    fn without_a_key_there_is_no_button(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |_| true);
        assert!(cx.debug_bounds("summarize").is_some());
        change(&shell, cx, |model| model.send(Command::SetAiKey(None)));
        assert!(cx.debug_bounds("summarize").is_none());
    }
}
