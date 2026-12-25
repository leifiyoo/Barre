//! One menu beside "Send" for what can be chosen about sending.

use gpui::{Anchor, Context, IntoElement, Styled};
use gpui_component::Icon;

use super::Composer;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{dropdown, icon_button};

impl Composer {
    pub(super) fn options_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let this = cx.entity().downgrade();
        let chosen = self.start.mail.remind;
        let button = icon_button("send-options", IconName::More, "More ways to send")
            .text_color(cx.look().ink_secondary);
        dropdown(
            "send-options",
            button,
            Anchor::BottomRight,
            move |menu, window, cx| {
                let (later, remind) = (this.clone(), this.clone());
                menu.submenu_with_icon(
                    Some(Icon::new(IconName::Clock)),
                    "Send later",
                    window,
                    cx,
                    move |menu, _, _| super::later::menu(menu, later.clone()),
                )
                .submenu_with_icon(
                    Some(Icon::new(IconName::Bell)),
                    "Remind me if no reply",
                    window,
                    cx,
                    move |menu, _, _| super::remind::menu(menu, remind.clone(), chosen),
                )
            },
        )
    }
}
