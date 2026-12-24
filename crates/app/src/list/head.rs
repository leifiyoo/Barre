use barre_core::protocol::View;
use gpui::prelude::FluentBuilder;
use gpui::{AppContext, Context, FontWeight, IntoElement, ParentElement, Styled, Window, div};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Icon, Sizable, h_flex};

use super::ListPane;
use crate::keys;
use crate::theme::{ActiveLook, IconName};
use crate::ui::icon_button;

/// The search field, while it stands in for the title.
pub struct Search {
    pub input: gpui::Entity<InputState>,
    /// The view to return to.
    before: View,
    _typing: gpui::Subscription,
}

impl ListPane {
    /// The name of the view, or the search field, above the list.
    pub(super) fn head(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let bar = h_flex()
            .h(look.size(52.0))
            .flex_none()
            .pl_4()
            .pr_3()
            .gap_1();
        if let Some(search) = &self.search {
            return bar
                .child(
                    Input::new(&search.input)
                        .appearance(false)
                        .aria_label("Search mail")
                        .prefix(Icon::new(IconName::Search).size(look.size(16.0))),
                )
                .child(
                    icon_button("close-search", IconName::Close, "Close search")
                        .small()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.end_search(window, cx);
                        })),
                );
        }
        let offline = self.model.read(cx).offline;
        bar.child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(
                    div()
                        .truncate()
                        .text_size(look.text_body())
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.model.read(cx).title()),
                )
                .when(offline, |line| {
                    line.child(
                        h_flex()
                            .gap_1()
                            .px_2()
                            .py_0p5()
                            .rounded_full()
                            .bg(look.selected)
                            .text_size(look.text_small())
                            .child(Icon::new(IconName::Offline).size(look.size(13.0)))
                            .child("Offline"),
                    )
                }),
        )
        .child(
            icon_button("search-mail", IconName::Search, "Search mail")
                .small()
                .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::SearchMail), cx)),
        )
        .child(
            icon_button("write", IconName::Write, "Write")
                .small()
                .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Write), cx)),
        )
    }

    pub fn start_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(search) = &self.search {
            search.input.update(cx, |input, cx| input.focus(window, cx));
            return;
        }
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search mail"));
        input.update(cx, |input, cx| input.focus(window, cx));
        let typing = cx.subscribe(&input, |this, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                let words = input.read(cx).value().trim().to_owned();
                this.look_for(words, cx);
            }
        });
        self.search = Some(Search {
            input,
            before: self.model.read(cx).view.clone(),
            _typing: typing,
        });
        cx.notify();
    }

    fn look_for(&mut self, words: String, cx: &mut Context<Self>) {
        let Some(search) = &self.search else { return };
        let view = if words.is_empty() {
            search.before.clone()
        } else {
            View::Search(words)
        };
        self.model.update(cx, |model, cx| {
            model.show(view);
            cx.notify();
        });
    }

    /// Returns to the view from before the search.
    pub fn end_search(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(search) = self.search.take() else {
            return false;
        };
        self.model.update(cx, |model, cx| {
            if matches!(model.view, View::Search(_)) {
                model.show(search.before);
            }
            cx.notify();
        });
        window.focus(&self.focus, cx);
        cx.notify();
        true
    }
}

#[cfg(test)]
impl ListPane {
    pub fn search_input(&self) -> Option<gpui::Entity<InputState>> {
        Some(self.search.as_ref()?.input.clone())
    }

    pub fn search_text(&self, cx: &gpui::App) -> Option<String> {
        Some(self.search_input()?.read(cx).value().to_string())
    }
}
