//! What a right click on a message in the list offers.

use barre_core::protocol::{Flag, MessageId, Row};
use barre_i18n::t;
use gpui::{App, Context, Entity, Window};
use gpui_component::menu::PopupMenu;

use crate::keys;
use crate::layout::{Panes, panes};
use crate::model::Model;
use crate::moving;
use crate::snooze;
use crate::theme::IconName;
use crate::ui::menu_item;

/// Marks the row, so that it is plain what the menu acts on. Rows that are marked
/// already stay marked together.
pub(super) fn aim(model: &Entity<Model>, id: MessageId, window: &Window, cx: &mut App) {
    let alone = panes(window, cx) == Panes::One;
    model.update(cx, |model, cx| {
        if model.selection.contains(id) {
            return;
        }
        // In a narrow window the message would cover the list and its menu.
        match alone {
            true => model.selection.click(id),
            false => model.open(id),
        }
        cx.notify();
    });
}

pub(super) fn row_menu(
    model: Entity<Model>,
    row: &Row,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + use<> {
    let (id, unread, flagged) = (row.id, row.unread, row.flagged);
    let muted = row.muted;
    move |menu, window, cx| {
        aim(&model, id, window, cx);
        let alone = model.read(cx).selection.len() <= 1;
        let answer = |name, icon, action: fn() -> Box<dyn gpui::Action>| {
            let model = model.clone();
            menu_item(name, Some(icon))
                .disabled(!alone)
                // Shows its key.
                .action(action())
                .on_click(move |_, window, cx| {
                    // Only an open message can be answered.
                    model.update(cx, |model, cx| {
                        model.open(id);
                        cx.notify();
                    });
                    window.dispatch_action(action(), cx);
                })
        };
        // Opening the message may have marked it as read since the menu was built,
        // so these two say what they set and do not turn it around.
        let set = |name, icon, flag, on| {
            let model = model.clone();
            menu_item(name, Some(icon)).on_click(move |_, _, cx| {
                model.update(cx, |model, cx| {
                    model.set_targets(flag, on);
                    cx.notify();
                });
            })
        };
        let read = match unread {
            true => t("Mark as read"),
            false => t("Mark as unread"),
        };
        let flag = match flagged {
            true => t("Unpin"),
            false => t("Pin"),
        };
        let spam = match model.read(cx).in_spam() {
            true => menu_item(t("Not spam"), Some(IconName::Tray)),
            false => menu_item(t("Spam"), Some(IconName::Spam)),
        };
        let mute = {
            let model = model.clone();
            let name = match muted {
                true => t("Unmute conversation"),
                false => t("Mute conversation"),
            };
            let icon = if muted {
                IconName::Bell
            } else {
                IconName::BellOff
            };
            menu_item(name, Some(icon)).on_click(move |_, _, cx| {
                model.update(cx, |model, cx| {
                    model.mute(!muted);
                    cx.notify();
                });
            })
        };
        let menu = menu
            .item(answer(t("Reply"), IconName::Reply, || {
                Box::new(keys::Reply)
            }))
            .item(answer(t("Reply all"), IconName::ReplyAll, || {
                Box::new(keys::ReplyAll)
            }))
            .item(answer(t("Forward"), IconName::Forward, || {
                Box::new(keys::Forward)
            }))
            .separator()
            .item(set(read, IconName::Mail, Flag::Seen, unread))
            .item(set(flag, IconName::Flag, Flag::Flagged, !flagged))
            .item(mute)
            .separator()
            .item(menu_item(t("Archive"), Some(IconName::Archive)).action(Box::new(keys::Archive)))
            .item(spam.action(Box::new(keys::Spam)))
            .item(menu_item(t("Delete"), Some(IconName::Trash)).action(Box::new(keys::Delete)));
        let menu = moving::menu_items(menu, &model, window, cx);
        snooze::menu_items(menu, &model, window, cx)
    }
}
