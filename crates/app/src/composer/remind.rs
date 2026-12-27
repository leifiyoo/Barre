//! The choice to be reminded if nobody answers the mail.

use barre_i18n::{key, t, tf};
use gpui::{Context, InteractiveElement, IntoElement, ParentElement, Styled, WeakEntity, div};
use gpui_component::h_flex;
use gpui_component::menu::PopupMenu;

use super::Composer;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{icon_button, menu_icon, submenu_item};

/// Days, with what the menu says and what stands on the mail once it is chosen.
const CHOICES: [(Option<u16>, &str, &str); 4] = [
    (None, key("Don't remind me"), ""),
    (Some(1), key("After 1 day"), key("1 day")),
    (Some(3), key("After 3 days"), key("3 days")),
    (Some(7), key("After 1 week"), key("1 week")),
];

pub(super) fn menu(menu: PopupMenu, this: WeakEntity<Composer>, chosen: Option<u16>) -> PopupMenu {
    CHOICES.iter().fold(menu, |menu, &(days, name, _)| {
        let this = this.clone();
        let item = submenu_item(t(name)).on_click(move |_, _, cx| {
            // Fails only when the composer is gone.
            let _ = this.update(cx, |this, cx| this.set_remind(days, cx));
        });
        match days == chosen {
            true => menu.item(item.icon(menu_icon(IconName::Check))),
            false => menu.item(item),
        }
    })
}

impl Composer {
    fn set_remind(&mut self, days: Option<u16>, cx: &mut Context<Self>) {
        self.start.mail.remind = days;
        cx.notify();
    }

    /// Says that a reminder is set, and takes it away again.
    pub(super) fn remind_row(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let look = *cx.look();
        let chosen = self.start.mail.remind?;
        let (.., after) = CHOICES.iter().find(|(days, ..)| *days == Some(chosen))?;
        let line = div().min_w_0().text_color(look.ink_secondary).child(tf(
            "Reminds you in {after} if nobody replies",
            &[("after", t(after))],
        ));
        let off = icon_button("no-reminder", IconName::Close, t("Don't remind me"))
            .text_color(look.ink_secondary)
            .on_click(cx.listener(|this, _, _, cx| this.set_remind(None, cx)));
        Some(
            h_flex()
                .debug_selector(|| "reminder".into())
                .flex_none()
                .gap_1()
                .text_size(look.text())
                .child(line)
                .child(off),
        )
    }
}
