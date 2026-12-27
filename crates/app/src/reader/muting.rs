use barre_i18n::t;
use gpui::Entity;
use gpui_component::menu::PopupMenuItem;

use crate::model::Model;
use crate::theme::IconName;
use crate::ui::menu_item;

/// The entry of the menu above a mail.
pub(super) fn mute_item(model: &Entity<Model>, muted: bool) -> PopupMenuItem {
    let model = model.clone();
    let (name, icon) = match muted {
        true => (t("Unmute conversation"), IconName::Bell),
        false => (t("Mute conversation"), IconName::BellOff),
    };
    menu_item(name, Some(icon)).on_click(move |_, _, cx| {
        model.update(cx, |model, cx| {
            model.mute(!muted);
            cx.notify();
        });
    })
}
