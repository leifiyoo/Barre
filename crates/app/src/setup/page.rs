//! How the screen looks around its steps.

use gpui::prelude::FluentBuilder;
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render,
    Role, StatefulInteractiveElement, Styled, Window, div,
};
use gpui_component::{Icon, Sizable, h_flex, v_flex};

use super::{Setup, Step};
use crate::theme::{ActiveLook, IconName};
use crate::ui::icon_button;

impl Render for Setup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let (title, parts) = self.parts(cx);
        let can_go_back = match self.step {
            Step::Address => self.can_leave,
            Step::SignIn => true,
            Step::Passphrase(_) | Step::Updates => false,
        };
        let error = self.error.clone().map(|error| {
            div()
                .id("setup-error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_color(look.negative)
                .child(error)
        });
        v_flex()
            .id("setup")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter" && this.focus.is_focused(window) {
                    this.go_on(window, cx);
                }
            }))
            .size_full()
            .overflow_y_scroll()
            .text_size(look.text())
            .child(
                h_flex()
                    .h(look.size(52.0))
                    .flex_none()
                    .px_4()
                    .when(can_go_back, |row| {
                        row.child(
                            icon_button("setup-back", IconName::Back, "Back")
                                .small()
                                .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                        )
                    }),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .px_6()
                    .pb(look.size(52.0))
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(look.size(400.0))
                            .gap_3()
                            .items_center()
                            .child(
                                Icon::new(IconName::Mark)
                                    .size(look.size(26.0))
                                    .text_color(look.ink),
                            )
                            .child(
                                div()
                                    .max_w_full()
                                    .pb_3()
                                    .truncate()
                                    .text_size(look.size(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .children(parts)
                            .children(error),
                    ),
            )
    }
}
