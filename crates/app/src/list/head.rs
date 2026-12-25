use barre_core::protocol::View;
use gpui::{
    AppContext, Context, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div, px, rems,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Icon, Sizable, h_flex};

use super::ListPane;
use crate::keys;
use crate::layout::BAR;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, floating, floating_bar, glass_button, icon_button};

/// Of what floats over the list.
const HEIGHT: f32 = 40.0;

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
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(look.size(BAR))
            .px_2()
            .gap_2();
        if let Some(search) = &self.search {
            let field = floating_bar("search-bar")
                .size_full()
                .child(div().w(px(12.0)))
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
                )
                .child(div().w(px(6.0)));
            return bar.child(div().w_full().h(look.size(HEIGHT)).child(field));
        }
        let model = self.model.read(cx);
        let title = model.title();
        let spoken = match model.offline {
            true => format!("{title}, offline. Choose a folder"),
            false => format!("{title}. Choose a folder"),
        };
        let button = by_keyboard(h_flex().id("choose-folder"), &look)
            .role(Role::Button)
            .aria_label(spoken)
            .debug_selector(|| "choose-folder".into())
            .min_w_0()
            .h(look.size(HEIGHT))
            .px_4()
            .gap_1p5()
            .rounded_full()
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::ShowFolders), cx))
            .child(
                crate::ui::title(title, look.size(20.0))
                    .min_w_0()
                    .truncate(),
            )
            .child(
                Icon::new(IconName::CaretDown)
                    .size(look.size(14.0))
                    .flex_none()
                    .text_color(look.ink_secondary),
            );
        let offline = model.offline.then(|| {
            h_flex()
                .flex_none()
                .gap_1p5()
                .pr_2p5()
                .text_size(look.text_small())
                .text_color(look.ink_secondary)
                .child(Icon::new(IconName::Offline).size(look.size(14.0)))
                .child("Offline")
        });
        bar.justify_between()
            .child(
                div()
                    .min_w_0()
                    .child(floating("title-bar").max_w_full().child(button.min_w_0())),
            )
            .child(
                h_flex()
                    .flex_none()
                    .children(offline)
                    .child(write_button(cx)),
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

    /// Searches as if the user had typed it.
    pub fn search_for(&mut self, words: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.start_search(window, cx);
        if let Some(search) = &self.search {
            let input = search.input.clone();
            input.update(cx, |input, cx| {
                input.set_value(words.to_owned(), window, cx)
            });
        }
        self.look_for(words.to_owned(), cx);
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

/// Above the list, because that is where a new mail starts. It has a word on it:
/// a pencil alone could also mean "edit".
fn write_button(cx: &gpui::App) -> impl IntoElement + use<> {
    div().debug_selector(|| "write".into()).child(
        floating("write-glass").child(
            glass_button("write", "New mail", cx)
                .icon(Icon::new(IconName::Write))
                .h(rems(HEIGHT / 16.0))
                .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Write), cx)),
        ),
    )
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
