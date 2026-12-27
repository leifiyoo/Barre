use barre_core::protocol::View;
use barre_i18n::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use gpui_component::v_flex;

use super::ListPane;
use crate::model::Servers;
use crate::theme::ActiveLook;
use crate::ui::plain_button;

impl ListPane {
    /// Offers to look on the servers too, and says how that went. Only in a
    /// search.
    pub(super) fn servers(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let look = *cx.look();
        let model = self.model.read(cx);
        if !matches!(model.view, View::Search(_)) {
            return None;
        }
        let searched = model.servers_searched().cloned();
        let quiet = |sentence: String| {
            div()
                .text_center()
                .text_size(look.text())
                .text_color(look.ink_secondary)
                .child(sentence)
        };
        let button = |label: &'static str| {
            plain_button("search-server", label).on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |model, cx| {
                    model.search_servers();
                    cx.notify();
                });
            }))
        };
        Some(match searched {
            None => button(t("Search the server")).into_any_element(),
            Some(Servers::Asked) => button(t("Searching the server"))
                .loading(true)
                .into_any_element(),
            Some(Servers::Answered(None)) => {
                quiet(t("The server was searched too.").into()).into_any_element()
            }
            Some(Servers::Answered(Some(problem))) => v_flex()
                .items_center()
                .gap_2()
                .child(quiet(problem))
                .child(button(t("Try again")))
                .into_any_element(),
        })
    }
}
