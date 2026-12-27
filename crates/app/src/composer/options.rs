//! "Send" and, in the same button, the arrow with what can be chosen about it.

use barre_i18n::t;
use gpui::prelude::FluentBuilder;
use gpui::{Anchor, Context, IntoElement, ParentElement, Styled, div, px};
use gpui_component::button::Button;
use gpui_component::{ActiveTheme, Disableable, Icon, h_flex};

use super::{Composer, Phase};
use crate::theme::{ActiveLook, IconName};
use crate::ui::{arrow_button, dropdown, primary_button};

/// How high the two buttons are.
const LOW: f32 = 28.0;

impl Composer {
    pub(super) fn send_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let (send, sent) = match (&self.plan, self.start.mail.at) {
            (_, Some(_)) => (t("Schedule"), t("Scheduled")),
            (Some(_), None) => (t("Schedule"), t("Sent")),
            (None, None) => (t("Send"), t("Sent")),
        };
        let button = primary_button("send", send)
            // Lower and narrower than other buttons: it is two in one.
            .h(look.size(LOW))
            .min_w(look.size(64.0))
            .rounded_tr(px(0.0))
            .rounded_br(px(0.0))
            .on_click(cx.listener(|this, _, _, cx| this.send(cx)));
        let button = match self.phase {
            Phase::Writing => button,
            Phase::Sending(_) => button.loading(true),
            Phase::Sent => button
                .icon(Icon::new(IconName::Check))
                .label(sent)
                .disabled(true),
        };
        // The line between the two, inside the one button that they look like.
        let colors = cx.theme();
        let line = div()
            .h(look.size(LOW))
            .flex()
            .items_center()
            .bg(colors.primary)
            .child(
                div()
                    .w(px(1.0))
                    .h(look.size(14.0))
                    .bg(colors.primary_foreground.opacity(0.35)),
            );
        h_flex()
            .child(button)
            .child(line)
            .child(self.options_button(cx))
    }

    fn options_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let this = cx.entity().downgrade();
        let chosen = self.start.mail.remind;
        let button = arrow_button("send-options", Icon::new(IconName::CaretDown), cx)
            .h(cx.look().size(LOW))
            .accessibility_label(t("More ways to send"))
            .tooltip(t("Send later or remind me"))
            .rounded_tl(px(0.0))
            .rounded_bl(px(0.0))
            .map(|button: Button| match self.phase {
                Phase::Writing => button,
                _ => button.disabled(true),
            });
        dropdown(
            "send-options",
            button,
            Anchor::BottomRight,
            move |menu, window, cx| {
                let (later, remind) = (this.clone(), this.clone());
                menu.submenu_with_icon(
                    Some(Icon::new(IconName::Clock)),
                    t("Send later"),
                    window,
                    cx,
                    move |menu, _, _| super::later::menu(menu, later.clone()),
                )
                .submenu_with_icon(
                    Some(Icon::new(IconName::Bell)),
                    t("Remind me if no reply"),
                    window,
                    cx,
                    move |menu, _, _| super::remind::menu(menu, remind.clone(), chosen),
                )
            },
        )
    }
}
