//! Leaves a mailing list.

use barre_core::mime::{Unsubscribe, page_link};
use barre_core::protocol::MessageId;
use barre_i18n::t;
use gpui::{App, Entity, Window};
use gpui_component::menu::PopupMenuItem;

use super::click_link;
use crate::model::Model;
use crate::theme::IconName;
use crate::ui::menu_item;

pub(super) fn leave_list(
    model: &Entity<Model>,
    id: MessageId,
    list: &Unsubscribe,
) -> PopupMenuItem {
    let (model, list) = (model.clone(), list.clone());
    menu_item(leave_label(&list), Some(IconName::Close))
        .on_click(move |_, window, cx| leave(&model, id, &list, window, cx))
}

pub fn leave_label(list: &Unsubscribe) -> &'static str {
    match list {
        Unsubscribe::Page(_) => t("Unsubscribe on the web"),
        _ => t("Unsubscribe"),
    }
}

/// The click says enough, so nothing asks again. A web page is opened like any
/// other link, with the questions that the settings ask.
pub fn leave(
    model: &Entity<Model>,
    id: MessageId,
    list: &Unsubscribe,
    window: &mut Window,
    cx: &mut App,
) {
    if let Unsubscribe::Page(url) = list {
        let Some(link) = page_link(url) else {
            return;
        };
        let confirm = model.read(cx).settings.confirm_links;
        click_link(&link, confirm, window, cx);
    }
    // Also for a page: the sender is noted as left and does not come back.
    model.update(cx, |model, cx| {
        model.leave_list(id);
        cx.notify();
    });
}
