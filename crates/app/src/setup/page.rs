//! How the screen looks around its steps.

use barre_i18n::t;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render,
    Role, ScrollHandle, StatefulInteractiveElement, Styled, Window, div,
};
use gpui_component::tooltip::Tooltip;
use gpui_component::{Icon, h_flex, v_flex};

use super::{Setup, Step};
use crate::keys::ShowWelcome;
use crate::layout::BAR;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{Fade, glide, icon_button, language_name, language_picker, quiet_button, title};

impl Render for Setup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let scroll = window.use_keyed_state("setup-scroll", cx, |_, _| ScrollHandle::new());
        let scroll = scroll.read(cx).clone();
        let (name, about, parts) = self.parts(cx);
        let can_go_back = match self.step {
            Step::Address => self.can_leave,
            Step::SignIn => true,
            Step::Passphrase(_) | Step::MailApp => false,
        };
        let error = self.error.clone().map(|error| {
            div()
                .id("setup-error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_color(look.negative)
                .child(error)
        });
        let page = v_flex()
            .id("setup")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter" && this.focus.is_focused(window) {
                    this.go_on(window, cx);
                }
            }))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .text_size(look.text())
            .child(
                h_flex()
                    .h(look.size(BAR))
                    .flex_none()
                    .px_3()
                    .when(can_go_back, |row| {
                        row.child(
                            icon_button("setup-back", IconName::Back, t("Back"))
                                .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                        )
                    })
                    .child(div().flex_1())
                    .child(self.language(cx)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .px_6()
                    .pb(look.size(BAR))
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(look.size(400.0))
                            .gap_3()
                            .items_center()
                            .child(
                                // Quiet, for whoever wants to see the opening again.
                                div()
                                    .id("setup-mark")
                                    .debug_selector(|| "setup-mark".into())
                                    .cursor_pointer()
                                    .tooltip(|window, cx| {
                                        Tooltip::new(t("Play the opening animation"))
                                            .build(window, cx)
                                    })
                                    .on_click(|_, window, cx| {
                                        window.dispatch_action(Box::new(ShowWelcome), cx);
                                    })
                                    .child(
                                        Icon::new(IconName::Mark)
                                            .size(look.size(32.0))
                                            .text_color(look.ink),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .w_full()
                                    .items_center()
                                    .text_center()
                                    .pt_2()
                                    .pb_4()
                                    .gap_2()
                                    .child(
                                        title(name, look.text_title()).max_w_full().line_clamp(2),
                                    )
                                    .children(about.map(|about| {
                                        div()
                                            .text_size(look.text_body())
                                            .text_color(look.ink_secondary)
                                            .child(about)
                                    })),
                            )
                            .children(parts)
                            .children(error),
                    ),
            );
        div()
            .size_full()
            .relative()
            .child(page)
            .child(glide("setup-glide", &scroll).fade(Fade::into_color(look.canvas)))
    }
}

impl Setup {
    /// In the corner of every step, under its own name so that it is found in
    /// any language.
    fn language(&self, cx: &App) -> AnyElement {
        let name = language_name(&self.model.read(cx).settings.language);
        let spoken = format!("{}: {name}", t("Language"));
        let button = quiet_button("setup-language", name)
            .dropdown_caret(true)
            .accessibility_label(spoken);
        language_picker(button, gpui::Anchor::TopRight, self.model.clone())
    }
}
