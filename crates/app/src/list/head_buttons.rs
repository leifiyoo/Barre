//! The buttons above the list that are not always there.

use barre_core::protocol::View;
use barre_i18n::t;
use gpui::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, rems};
use gpui_component::Icon;
use gpui_component::button::Button;

use super::ListPane;
use super::head::HEIGHT;
use crate::keys;
use crate::sidebar::Emptied;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{bar_button, floating, glass_button};

impl ListPane {
    /// In the trash or spam, if there is mail.
    pub(super) fn emptied(
        &self,
        cx: &gpui::App,
    ) -> Option<(Vec<barre_core::protocol::FolderId>, Emptied)> {
        let model = self.model.read(cx);
        let trashes = model.trashes_in_view();
        let found = match (trashes.is_empty(), model.spam_in_view()) {
            (false, _) => (trashes, Emptied::Trash),
            (true, Some(spam)) => (vec![spam], Emptied::Spam),
            (true, None) => return None,
        };
        (!model.rows.is_empty()).then_some(found)
    }

    pub(super) fn empty_button(
        &self,
        icon: bool,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let (folders, what) = self.emptied(cx)?;
        let button = match icon {
            true => bar_button("empty-trash", IconName::Trash, what.label(), cx)
                .size(rems(HEIGHT / 16.0)),
            false => glass_button("empty-trash", what.label(), cx).h(rems(HEIGHT / 16.0)),
        };
        let shown = self.model.clone();
        let button: Button = button.on_click(move |_, window, cx| {
            crate::sidebar::ask_empty(&shown, folders.clone(), what, window, cx)
        });
        let place = div().debug_selector(|| "empty-trash".into());
        Some(place.child(floating("empty-trash-glass").child(button)))
    }

    /// Whether unread mail can be picked out here.
    pub(super) fn offers_unread(&self, cx: &gpui::App) -> bool {
        !matches!(
            self.model.read(cx).view,
            View::Attachments | View::Outbox | View::AllDrafts | View::AllSent | View::Search(_)
        )
    }

    /// While it is on, it says so, or at least shows it in color.
    pub(super) fn unread_button(
        &self,
        icon: bool,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if !self.offers_unread(cx) {
            return None;
        }
        let accent = cx.look().accent;
        let button = match (self.model.read(cx).unread_only, icon) {
            (true, false) => glass_button("unread-only", t("Unread"), cx)
                .icon(Icon::new(IconName::Close))
                .h(rems(HEIGHT / 16.0))
                .tooltip(t("Show all mail")),
            (true, true) => bar_button("unread-only", IconName::Mail, t("Show all mail"), cx)
                .icon(Icon::new(IconName::Mail).text_color(accent))
                .size(rems(HEIGHT / 16.0)),
            (false, _) => bar_button("unread-only", IconName::Mail, t("Show only unread"), cx)
                .size(rems(HEIGHT / 16.0)),
        };
        let button =
            button.on_click(|_, window, cx| window.dispatch_action(Box::new(keys::UnreadOnly), cx));
        let place = div().debug_selector(|| "unread-only".into());
        Some(place.child(floating("unread-glass").child(button)))
    }
}
