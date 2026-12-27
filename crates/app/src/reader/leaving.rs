//! Leaves a mailing list.

use barre_core::mime::{Unsubscribe, page_link};
use barre_core::protocol::{ConfirmLinks, MessageId};
use barre_i18n::{t, tf};
use gpui::{App, Entity, Window};
use gpui_component::WindowExt;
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
    menu_item(leave_label(&list), Some(IconName::Close)).on_click(move |_, window, cx| {
        // Here nothing on screen goes away, so say that the click counted.
        if matches!(list, Unsubscribe::OneClick(_)) {
            model.update(cx, |model, cx| {
                model.news = Some(t("Unsubscribing…").into());
                model.error = None;
                cx.notify();
            });
        }
        leave(&model, id, &list, window, cx);
    })
}

pub fn leave_label(list: &Unsubscribe) -> &'static str {
    match list {
        Unsubscribe::Page(_) => t("Unsubscribe on the web"),
        _ => t("Unsubscribe"),
    }
}

/// The sender chose the address, so everything but the request that is made for
/// this asks first and names it.
pub fn leave(
    model: &Entity<Model>,
    id: MessageId,
    list: &Unsubscribe,
    window: &mut Window,
    cx: &mut App,
) {
    match list {
        Unsubscribe::OneClick(_) => start(model, id, cx),
        Unsubscribe::Mail { to, .. } => ask(model.clone(), id, to, window, cx),
        Unsubscribe::Page(url) => {
            if let Some(link) = page_link(url) {
                click_link(&link, ConfirmLinks::Always, window, cx);
            }
        }
    }
}

fn start(model: &Entity<Model>, id: MessageId, cx: &mut App) {
    model.update(cx, |model, cx| {
        model.leave_list(id);
        cx.notify();
    });
}

fn ask(model: Entity<Model>, id: MessageId, to: &str, window: &mut Window, cx: &mut App) {
    let to = to.to_owned();
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let model = model.clone();
        dialog
            .confirm()
            .title(t("Send a mail to unsubscribe?"))
            .description(tf(
                "It goes to {to} and shows them your address.",
                &[("to", &to)],
            ))
            .ok_text(t("Send"))
            .on_ok(move |_, _, cx| {
                start(&model, id, cx);
                true
            })
    });
}
