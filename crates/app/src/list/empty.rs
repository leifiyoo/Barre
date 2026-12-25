//! What the list shows while it has no rows.

use barre_core::protocol::{AccountState, View};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, div,
};
use gpui_component::{h_flex, v_flex};

use super::{ListPane, row};
use crate::motion;
use crate::theme::ActiveLook;
use crate::ui::{Scene, scene};

impl ListPane {
    pub(super) fn empty(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let model = self.model.read(cx);
        let syncing = model
            .accounts
            .iter()
            .any(|account| account.state == AccountState::FirstSync);
        if !model.loaded || (syncing && !matches!(model.view, View::Search(_))) {
            return self.placeholders(cx);
        }
        let (picture, words) = match &model.view {
            _ if model.unread_only => (Scene::Done, "No unread mail"),
            View::Search(_) => (Scene::Nothing, "Nothing found"),
            View::AllInboxes => (Scene::Done, "Your inbox is empty"),
            View::Flagged => (Scene::Flag, "Nothing pinned"),
            View::AllDrafts => (Scene::Letter, "No drafts"),
            View::AllSent => (Scene::Letter, "Nothing sent yet"),
            View::AllArchived => (Scene::Done, "Nothing archived"),
            View::AllTrash => (Scene::Done, "The trash is empty"),
            View::Snoozed => (Scene::Done, "No reminders"),
            _ => (Scene::Done, "No mail here"),
        };
        let ways = matches!(model.view, View::Search(_)).then(|| {
            div()
                .text_size(look.text_small())
                .text_color(look.ink_secondary)
                .child("You can also type from: subject: is:unread larger:10mb")
        });
        let servers = match &model.view {
            View::Search(_) => self.servers(cx),
            _ => None,
        };
        v_flex()
            .size_full()
            .pt_16()
            .items_center()
            .gap_4()
            // While words are typed the picture must not start again and again.
            .child(scene(picture, cx))
            .child(
                div()
                    .text_size(look.text_body())
                    .text_color(look.ink_secondary)
                    .child(words),
            )
            .children(ways)
            .children(servers)
            .into_any_element()
    }

    /// Gray bars where rows will be.
    pub(super) fn placeholders(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let bar = |width: f32| {
            div()
                .h(look.size(9.0))
                .w(gpui::relative(width))
                .rounded_full()
                .bg(look.selected)
        };
        let bars = v_flex()
            .id("loading")
            .role(Role::Group)
            .aria_label("Loading mail")
            .size_full()
            .overflow_hidden()
            .children((0..12).map(|place| {
                let long = [0.9, 0.7, 0.8][place % 3];
                h_flex()
                    .h(row::height(&look))
                    .flex_none()
                    .px_2p5()
                    .gap_3()
                    .child(
                        div()
                            .size(look.size(36.0))
                            .flex_none()
                            .rounded_full()
                            .bg(look.selected),
                    )
                    .child(v_flex().flex_1().gap_2().child(bar(0.4)).child(bar(long)))
            }));
        // Most views are there at once, and gray bars would only flash.
        motion::later(bars, "loading-bars").into_any_element()
    }
}
