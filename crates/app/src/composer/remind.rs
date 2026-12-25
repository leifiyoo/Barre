//! What happens if nobody answers the mail. Not called "Remind me": that puts an open
//! mail away for later.

use gpui::{Context, IntoElement, Styled};
use gpui_component::Sizable;
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::menu::PopupMenuItem;

use super::Composer;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{dropdown, menu_item};

/// Days, with what the menu and the button say.
const CHOICES: [(Option<u16>, &str, &str); 4] = [
    (None, "Do nothing", "If no answer"),
    (Some(1), "After 1 day", "No answer: 1 day"),
    (Some(3), "After 3 days", "No answer: 3 days"),
    (Some(7), "After 1 week", "No answer: 1 week"),
];

impl Composer {
    pub(super) fn remind_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let chosen = self.start.mail.remind;
        let says = CHOICES
            .iter()
            .find(|(days, ..)| *days == chosen)
            .map_or("If no answer", |(.., says)| says);
        let button = Button::new("remind")
            .ghost()
            .small()
            .label(says)
            .text_color(look.ink_secondary);
        let this = cx.entity().downgrade();
        dropdown(
            "remind",
            button,
            gpui::Anchor::TopRight,
            move |menu, _, _| {
                let menu = menu.item(PopupMenuItem::label("No answer? Show it again"));
                CHOICES.iter().fold(menu, |menu, &(days, name, _)| {
                    let this = this.clone();
                    let icon = (days == chosen).then_some(IconName::Check);
                    menu.item(menu_item(name, icon).on_click(move |_, _, cx| {
                        // Fails only when the composer is gone.
                        let _ = this.update(cx, |this, cx| {
                            this.start.mail.remind = days;
                            cx.notify();
                        });
                    }))
                })
            },
        )
    }
}
