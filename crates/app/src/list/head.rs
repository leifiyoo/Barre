use std::time::Duration;

use barre_core::protocol::View;
use gpui::{
    Animation, AnimationExt, AppContext, Context, InteractiveElement, IntoElement, ParentElement,
    Role as A11y, StatefulInteractiveElement, Styled, Transformation, Window, div, percentage, px,
    rems,
};
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Icon, Sizable, h_flex};

use super::ListPane;
use crate::keys;
use crate::layout::BAR;
use crate::sidebar::Emptied;
use crate::theme::{ActiveLook, IconName};
use crate::ui::field_menu;
use crate::ui::{bar_button, by_keyboard, floating, floating_bar, glass_button, icon_button};

/// Of what floats over the list.
const HEIGHT: f32 = 40.0;
/// The longest name of a view that is surely shown whole.
const SHORT: usize = 14;
/// The arrow of the refresh, once around.
const ROUND: Duration = Duration::from_millis(800);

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
                        .context_menu(field_menu(&search.input))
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
            .role(A11y::Button)
            .aria_label(spoken)
            .debug_selector(|| "choose-folder".into())
            .min_w_0()
            .h(look.size(HEIGHT))
            .px_4()
            .gap_1p5()
            .rounded_full()
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::ShowFolders), cx))
            .child({
                // A short name is never cut: the first measurement can stay and
                // leave only dots.
                let short = title.chars().count() <= SHORT;
                let name = crate::ui::title(title, look.size(20.0));
                match short {
                    true => name.flex_none().whitespace_nowrap(),
                    false => name.min_w_0().truncate(),
                }
            })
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
        let empty = self.empty_button(cx);
        // Beside an open mail there is no room for both words.
        let narrow = empty.is_some() && self.model.read(cx).open.is_some();
        bar.justify_between()
            .child(
                div()
                    .min_w_0()
                    .child(floating("title-bar").max_w_full().child(button.min_w_0())),
            )
            .child(
                h_flex()
                    .flex_none()
                    .gap_1p5()
                    .children(offline)
                    .children(empty)
                    .children(self.unread_button(cx))
                    .child(self.refresh_button(cx))
                    .child(write_button(narrow, cx)),
            )
    }

    /// In the trash or spam, if there is mail.
    fn empty_button(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let model = self.model.read(cx);
        let trashes = model.trashes_in_view();
        let (folders, what) = match (trashes.is_empty(), model.spam_in_view()) {
            (false, _) => (trashes, Emptied::Trash),
            (true, Some(spam)) => (vec![spam], Emptied::Spam),
            (true, None) => return None,
        };
        if model.rows.is_empty() {
            return None;
        }
        let shown = self.model.clone();
        let button = glass_button("empty-trash", what.label(), cx)
            .h(rems(HEIGHT / 16.0))
            .on_click(move |_, window, cx| {
                crate::sidebar::ask_empty(&shown, folders.clone(), what, window, cx)
            });
        let place = div().debug_selector(|| "empty-trash".into());
        Some(place.child(floating("empty-trash-glass").child(button)))
    }

    /// Where there is unread mail to pick out. While it is on, it says so.
    fn unread_button(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let model = self.model.read(cx);
        let on = model.unread_only;
        let here = !matches!(
            model.view,
            View::Attachments | View::Outbox | View::AllDrafts | View::AllSent | View::Search(_)
        );
        if !here {
            return None;
        }
        let button = match on {
            true => glass_button("unread-only", "Unread", cx)
                .icon(Icon::new(IconName::Close))
                .h(rems(HEIGHT / 16.0))
                .tooltip("Show all mail"),
            false => bar_button("unread-only", IconName::Mail, "Show only unread", cx)
                .size(rems(HEIGHT / 16.0)),
        };
        let button =
            button.on_click(|_, window, cx| window.dispatch_action(Box::new(keys::UnreadOnly), cx));
        let place = div().debug_selector(|| "unread-only".into());
        Some(place.child(floating("unread-glass").child(button)))
    }

    /// Turns while the servers are asked, and at least once around: a flicker would look
    /// like nothing happened.
    fn refresh_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let once = self.asked.is_some_and(|asked| asked.elapsed() < ROUND);
        let turns = once || self.model.read(cx).refreshing;
        let icon = Icon::new(IconName::Refresh).size(look.size(16.0));
        let icon = match turns {
            false => icon.into_any_element(),
            true => icon
                .with_animation(
                    "refresh-turns",
                    Animation::new(ROUND).repeat(),
                    |icon, time| icon.transform(Transformation::rotate(percentage(time))),
                )
                .into_any_element(),
        };
        let clear = look.canvas.opacity(0.0);
        let bare = ButtonCustomVariant::new(cx)
            .color(clear)
            .hover(clear)
            .active(clear)
            .foreground(look.ink);
        let name = match turns {
            true => "Looking for new mail",
            false => "Look for new mail",
        };
        div().debug_selector(|| "refresh".into()).child(
            floating("refresh-glass").child(
                Button::new("refresh")
                    .custom(bare)
                    .size(rems(HEIGHT / 16.0))
                    .rounded(px(999.0))
                    .accessibility_label(name)
                    .tooltip(name)
                    .child(icon)
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(keys::Refresh), cx);
                    }),
            ),
        )
    }

    pub fn start_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The files have their own field.
        if self.focus_files(window, cx) {
            return;
        }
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

    /// Opens the search with `words` already in it.
    pub fn search_for(&mut self, words: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.start_search(window, cx);
        let Some(search) = &self.search else { return };
        let words = words.to_owned();
        search.input.update(cx, |input, cx| {
            input.set_value(words.clone(), window, cx);
        });
        self.look_for(words, cx);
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
            return self.clear_files(window, cx);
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
/// a pencil alone could also mean "edit". Only where `narrow` is there no room for it.
fn write_button(narrow: bool, cx: &gpui::App) -> impl IntoElement + use<> {
    let button = match narrow {
        true => bar_button("write", IconName::Write, "New mail", cx).size(rems(HEIGHT / 16.0)),
        false => glass_button("write", "New mail", cx)
            .icon(Icon::new(IconName::Write))
            .h(rems(HEIGHT / 16.0)),
    };
    let button = button.on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Write), cx));
    div()
        .debug_selector(|| "write".into())
        .child(floating("write-glass").child(button))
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
