//! The answer as a card at the foot of the message, where the line to answer was.

use barre_i18n::t;
use gpui::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use gpui_component::{h_flex, v_flex};

use super::{Composer, ComposerEvent};
use crate::theme::{ActiveLook, IconName};
use crate::ui::icon_button;

/// The card grows with the text, but the message above has to stay in sight.
const ROWS: (usize, usize) = (3, 9);

impl Composer {
    pub fn set_small(&mut self, small: bool, cx: &mut Context<Self>) {
        if self.small == small {
            return;
        }
        self.small = small;
        let (least, most) = if small { ROWS } else { (1, 1) };
        self.text
            .update(cx, |text, cx| text.set_auto_grow(least, most, cx));
    }

    pub(super) fn card(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let buttons = h_flex()
            .flex_none()
            .child(
                icon_button("grow-composer", IconName::Expand, t("More room"))
                    .text_color(look.ink_secondary)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(ComposerEvent::Grown))),
            )
            .child(self.close_button(cx));
        h_flex().w_full().justify_center().child(
            div()
                .w_full()
                .max_w(look.size(crate::reader::TEXT_WIDTH))
                .px_6()
                .pt_2()
                .pb_4()
                .child(
                    v_flex()
                        .debug_selector(|| "answer-card".into())
                        .w_full()
                        .pl_4()
                        .pr_3()
                        .pt_2()
                        .pb_3()
                        .gap_2()
                        .rounded(px(16.0))
                        .bg(look.frame)
                        .child(
                            h_flex()
                                .w_full()
                                .items_start()
                                .gap_3()
                                .child(div().flex_1().min_w_0().child(self.people_rows(cx)))
                                .child(buttons),
                        )
                        .child(self.text_field(cx).flex_none())
                        .children(self.snippet_list(cx))
                        .children(self.original_button(cx))
                        .children(self.file_rows(cx))
                        .children(self.error_line(cx))
                        .children(self.plan_row(cx))
                        .children(self.remind_row(cx))
                        .children(self.help_panel(cx))
                        .child(self.actions(cx)),
                ),
        )
    }
}
