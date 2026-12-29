//! What just happened, in one quiet line at the foot of the list: a step that can be
//! taken back, and what went wrong or worked that belongs to no place on screen.

use barre_i18n::{t, translate};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Pixels, Role,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::{Sizable, h_flex, v_flex};

use super::Shell;
use super::pages::Page;
use crate::keys;
use crate::layout::{GAP, Panes, panes, sidebar_width};
use crate::list::one_line;
use crate::motion;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{icon_button, quiet_button};

/// Around the lines inside their column.
const SIDE: f32 = 12.0;

impl Shell {
    pub(super) fn status(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.lock.is_some() {
            return None;
        }
        let failed = self.failure_line(window, cx);
        let undo = self.undo_line(window, cx);
        if failed.is_none() && undo.is_none() {
            return None;
        }
        let (left, width) = self.status_column(window, cx);
        Some(
            v_flex()
                .absolute()
                .bottom(px(16.0))
                .left(left)
                .w(width)
                .px(px(SIDE))
                .items_center()
                .gap_2()
                .children(failed)
                .children(undo)
                .into_any_element(),
        )
    }

    /// The column of the list, where mails come and go. The whole window elsewhere.
    fn status_column(&self, window: &mut Window, cx: &mut Context<Self>) -> (Pixels, Pixels) {
        let all = crate::frame::width(window);
        if !matches!(self.page, Page::Mail) {
            return (px(0.0), all);
        }
        let side = sidebar_width(window, cx);
        match (panes(window, cx), self.reading(cx)) {
            (Panes::Two, true) => (side, self.list_width(window, cx)),
            (Panes::Two, false) => (side, all - side - px(GAP)),
            (Panes::One, false) => (side, all - side - px(GAP)),
            (Panes::One, true) => (px(0.0), all),
        }
    }

    fn line(&self, id: &'static str, cx: &Context<Self>) -> gpui::Stateful<gpui::Div> {
        let look = cx.look();
        h_flex()
            .id(id)
            .debug_selector(move || id.into())
            .occlude()
            .max_w_full()
            .min_h(look.size(40.0))
            .gap_2()
            .pl_4()
            .pr_1()
            .py_1()
            // Round like the button inside, so that the corners run alongside.
            .rounded(px(20.0))
            .bg(look.menu())
            .shadow(look.lift())
            .text_size(look.text_small())
    }

    fn failure_line(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let model = self.model.read(cx);
        let failed = model.error.is_some();
        let text = model.error.as_ref().or(model.news.as_ref());
        // Some come from below the app, in English.
        let now = text.map(|text| (one_line(&translate(text)), failed));
        let ((text, failed), part) = motion::staying("status-line-here", now, window, cx)?;
        let hide = icon_button("hide-error", IconName::Close, t("Close"))
            .small()
            .on_click(cx.listener(|this, _, _, cx| this.hide_error(cx)));
        let look = *cx.look();
        let line = self
            .line("status-line", cx)
            .role(match failed {
                true => Role::Alert,
                false => Role::Status,
            })
            .aria_label(text.clone())
            .text_color(match failed {
                true => look.negative,
                false => look.ink,
            })
            .child(div().min_w_0().child(text))
            .child(hide);
        Some(motion::risen(line, part).into_any_element())
    }

    /// Says what just happened and takes it back on a click.
    fn undo_line(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let what = self.model.read(cx).undoable.clone();
        let what = what.filter(|_| matches!(self.page, Page::Mail));
        let (what, part) = motion::staying("undo-line-here", what, window, cx)?;
        let line = self
            .line("undo-line", cx)
            .role(Role::Status)
            .aria_label(what.clone())
            .child(div().min_w_0().child(what))
            .child(quiet_button("undo", t("Undo")).on_click(|_, window, cx| {
                window.dispatch_action(Box::new(keys::Undo), cx);
            }));
        Some(motion::risen(line, part).into_any_element())
    }
}
