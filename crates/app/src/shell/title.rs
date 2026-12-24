//! The title bar. It is ours, so that the search and the main action have a place
//! that is always the same.

use gpui::prelude::FluentBuilder;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use gpui_component::{Icon, TitleBar, h_flex};

use super::Shell;
use crate::keys;
use crate::layout::{Panes, panes};
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, icon_button, primary_button};

const HEIGHT: f32 = 44.0;
const SEARCH_WIDTH: f32 = 380.0;

impl Shell {
    pub(super) fn title_bar(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let look = *cx.look();
        let bar = TitleBar::new()
            .h(look.size(HEIGHT))
            .pl_2()
            .bg(look.frame)
            .border_0();
        if !self.shows_mail() {
            return bar;
        }
        let narrow = panes(window, cx) == Panes::One;
        // The bar moves the window. What can be clicked has to lie over that.
        let over = || div().occlude().flex_none();
        let side = || h_flex().flex_1().min_w_0();
        let sidebar = icon_button("toggle-sidebar", IconName::Sidebar, "Sidebar")
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::ToggleSidebar), cx));
        let write = match narrow {
            true => icon_button("write", IconName::Write, "New mail"),
            false => primary_button("write", "New mail"),
        }
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Write), cx));
        bar.child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap_3()
                .child(
                    side()
                        .when(narrow, |side| side.flex_none())
                        .child(over().child(sidebar)),
                )
                .child(self.search_button(narrow, cx))
                .child(
                    side()
                        .when(narrow, |side| side.flex_none())
                        .justify_end()
                        .pr_2()
                        .child(over().child(write)),
                ),
        )
    }

    /// Looks like a field, and opens one.
    fn search_button(&self, narrow: bool, cx: &Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        by_keyboard(h_flex().id("search-everything"), &look)
            .role(Role::Button)
            .aria_label("Search everything")
            .occlude()
            // A fixed width would push the window buttons out of a narrow window.
            .map(|field| match narrow {
                true => field.flex_1(),
                false => field.w(look.size(SEARCH_WIDTH)).flex_shrink(1.0),
            })
            .min_w_0()
            .h(look.size(28.0))
            .px_2()
            .gap_2()
            .rounded(px(8.0))
            .border_1()
            .border_color(look.hairline)
            .bg(look.canvas)
            .text_size(look.text())
            .text_color(look.ink_secondary)
            .hover(|row| row.bg(look.hover))
            .child(
                Icon::new(IconName::Search)
                    .size(look.size(14.0))
                    .flex_none(),
            )
            .child(div().flex_1().min_w_0().truncate().child("Search"))
            .child(
                div()
                    .flex_none()
                    .text_size(look.text_small())
                    .child("Ctrl K"),
            )
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::SearchAll), cx))
    }
}
