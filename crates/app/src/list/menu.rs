//! What a right click on a message in the list offers.

use barre_core::protocol::{Flag, MessageId, Row};
use gpui::{App, Context, Entity, Window};
use gpui_component::menu::{PopupMenu, PopupMenuItem};

use crate::keys;
use crate::layout::{Panes, panes};
use crate::model::Model;
use crate::theme::IconName;
use crate::ui::menu_icon;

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
    move |menu, window, cx| {
        aim(&model, id, window, cx);
        let alone = model.read(cx).selection.len() <= 1;
        let answer = |name, icon, action: fn() -> Box<dyn gpui::Action>| {
            let model = model.clone();
            PopupMenuItem::new(name)
                .icon(menu_icon(icon))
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
            PopupMenuItem::new(name)
                .icon(menu_icon(icon))
                .on_click(move |_, _, cx| {
                    model.update(cx, |model, cx| {
                        model.set_targets(flag, on);
                        cx.notify();
                    });
                })
        };
        let read = match unread {
            true => "Mark as read",
            false => "Mark as unread",
        };
        let flag = match flagged {
            true => "Remove flag",
            false => "Flag",
        };
        menu.item(answer("Reply", IconName::Reply, || Box::new(keys::Reply)))
            .item(answer("Reply all", IconName::ReplyAll, || {
                Box::new(keys::ReplyAll)
            }))
            .item(answer("Forward", IconName::Forward, || {
                Box::new(keys::Forward)
            }))
            .separator()
            .item(set(read, IconName::Mail, Flag::Seen, unread))
            .item(set(flag, IconName::Flag, Flag::Flagged, !flagged))
            .separator()
            .menu_with_icon(
                "Archive",
                menu_icon(IconName::Archive),
                Box::new(keys::Archive),
            )
            .menu_with_icon("Spam", menu_icon(IconName::Spam), Box::new(keys::Spam))
            .menu_with_icon("Delete", menu_icon(IconName::Trash), Box::new(keys::Delete))
    }
}
