//! The choice to be reminded if nobody answers the mail.

use gpui::{Context, IntoElement, Styled};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::{Icon, Sizable};

use super::Composer;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{dropdown, menu_item};

/// Days, with what the menu and the button say.
const CHOICES: [(Option<u16>, &str, &str); 4] = [
    (None, "Don't remind me", ""),
    (Some(1), "If no answer in 1 day", "1 day"),
    (Some(3), "If no answer in 3 days", "3 days"),
    (Some(7), "If no answer in 1 week", "1 week"),
];

impl Composer {
    pub(super) fn remind_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let chosen = self.start.mail.remind;
        let short = CHOICES
            .iter()
            .find(|(days, ..)| *days == chosen)
            .map_or("", |(.., short)| short);
        let button = Button::new("remind")
            .ghost()
            .small()
            .icon(Icon::new(IconName::Bell))
            .text_color(look.ink_secondary)
            .accessibility_label(match chosen {
                Some(_) => format!("Reminder if no answer in {short}"),
                None => "Remind me if nobody answers".into(),
            });
        let button = match chosen {
            Some(_) => button.label(short),
            None => button,
        };
        let this = cx.entity().downgrade();
        dropdown(
            "remind",
            button,
            gpui::Anchor::TopRight,
            move |menu, _, _| {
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
