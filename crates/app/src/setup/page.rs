//! How the screen looks around its steps.

use std::time::Instant;

use barre_i18n::t;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render,
    Role, ScrollHandle, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use gpui_component::tooltip::Tooltip;
use gpui_component::{Icon, h_flex, v_flex};

use super::{Setup, Step};
use crate::keys::ShowWelcome;
use crate::layout::BAR;
use crate::theme::{ActiveLook, IconName, fonts};
use crate::ui::silk::NIGHT;
use crate::ui::{Fade, glide, icon_button, language_picker, quiet_button, spoken_name};

impl Render for Setup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let scroll = window.use_keyed_state("setup-scroll", cx, |_, _| ScrollHandle::new());
        let scroll = scroll.read(cx).clone();
        let (name, parts) = self.parts(cx);
        let still = cx.reduce_motion();
        let screen = window.viewport_size();
        let time = match still {
            true => 0.0,
            false => self
                .started
                .get_or_insert_with(Instant::now)
                .elapsed()
                .as_secs_f32(),
        };
        if !still && !cfg!(test) {
            window.request_animation_frame();
        }
        // Lower than in the setup, so that the fields stay on the night.
        let light = self.silk.draw(time, 0.42, screen, window);
        let can_go_back = match self.step {
            Step::Address => self.can_leave,
            Step::SignIn => true,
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
                    .gap_3()
                    .when(can_go_back, |row| {
                        row.child(
                            icon_button("setup-back", IconName::Back, t("Back"))
                                .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                        )
                    })
                    .child(self.brand())
                    .child(div().flex_1())
                    .child(self.language()),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .px_6()
                    .pb(screen.height * 0.16)
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(look.size(400.0))
                            .gap_3()
                            .items_center()
                            .child(
                                div()
                                    .w_full()
                                    .text_center()
                                    .pb_4()
                                    .font_family(fonts::OPENING)
                                    .text_size(look.size(34.0))
                                    .line_clamp(2)
                                    .child(name),
                            )
                            .children(parts)
                            .children(error),
                    ),
            );
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(NIGHT))
            .child(light)
            .child(div().absolute().top_0().left_0().size_full().child(page))
            .child(glide("setup-glide", &scroll).fade(Fade::into_color(rgb(NIGHT).into())))
    }
}

impl Setup {
    /// The mark and the name. A click on the mark shows the opening again.
    fn brand(&self) -> AnyElement {
        let mark = div()
            .id("setup-mark")
            .debug_selector(|| "setup-mark".into())
            .cursor_pointer()
            .tooltip(|window, cx| Tooltip::new(t("Opening animation")).build(window, cx))
            .on_click(|_, window, cx| {
                window.dispatch_action(Box::new(ShowWelcome), cx);
            })
            .child(Icon::new(IconName::Mark).size(px(20.0)));
        h_flex()
            .pl(px(12.0))
            .gap_2()
            .font_family(fonts::OPENING)
            .text_size(px(21.0))
            .child(mark)
            .child("Barre")
            .into_any_element()
    }

    /// In the corner of every step, under its own name so that it is found in
    /// any language.
    fn language(&self) -> AnyElement {
        let name = spoken_name();
        let spoken = format!("{}: {name}", t("Language"));
        let button = quiet_button("setup-language", name)
            .dropdown_caret(true)
            .accessibility_label(spoken);
        language_picker(button, gpui::Anchor::TopRight, self.model.clone())
    }
}
