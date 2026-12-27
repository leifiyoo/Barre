//! What lies over the mail for a while.

use barre_i18n::{t, translate};
use std::time::Duration;

use barre_glass::Bend;
use gpui::prelude::FluentBuilder;
use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div, point, px,
};
use gpui_component::{Sizable, h_flex};

use super::Shell;
use crate::layout::{BAR, GAP, Panes, panes, sidebar_width};
use crate::list::one_line;
use crate::motion;
use crate::theme::{ActiveLook, IconName};
use crate::ui::icon_button;
use crate::ui::moving::{self, Still};
use crate::{keys, sidebar};

/// Long enough to read two sentences.
const ERROR_STAYS: Duration = Duration::from_secs(7);
/// What worked needs only a glance.
const NEWS_STAYS: Duration = Duration::from_secs(4);

impl Shell {
    pub(super) fn on_show_folders(
        &mut self,
        _: &keys::ShowFolders,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Without the list on screen there is nothing to choose a folder for.
        let listed = panes(window, cx) != Panes::One || !self.reading(cx);
        self.folders_open = listed && !self.folders_open;
        cx.notify();
    }

    /// All folders, below the title of the list.
    pub(super) fn folder_panel(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        // They open by themselves while mails are carried.
        let carried = self.model.read(cx).carrying(cx);
        let open = self.folders_open || carried;
        let part = motion::panel("folders-open", open, window, cx);
        if part <= 0.0 && !open {
            return None;
        }
        let look = *cx.look();
        let close = cx.listener(|this, _: &gpui::MouseDownEvent, _, cx| {
            this.folders_open = false;
            cx.notify();
        });
        let around = div()
            .absolute()
            .inset_0()
            // On its way out it is in nobody's way.
            .when(self.folders_open && !carried, |around| {
                around.occlude().on_mouse_down(MouseButton::Left, close)
            });
        let panel = div()
            .id("folder-panel")
            .debug_selector(|| "folder-panel".into())
            .occlude()
            .flex()
            .flex_col()
            .max_h_full()
            .rounded(px(sidebar::ROUND))
            .border_1()
            .border_color(look.ring())
            .bg(look.pane())
            .shadow(look.lift())
            .child(sidebar::folders(&self.model, window, cx));
        // Grows out of the title and goes back into it.
        let size = 0.4 + 0.6 * part;
        let bend = Bend {
            scale: [size; 2],
            shift: [0.0; 2],
        };
        let title = point(sidebar_width(window, cx) + px(GAP + 48.0), px(0.0));
        let [first, last] = moving::ends(bend, Still::Near(title));
        let panel = div()
            .relative()
            .max_h_full()
            .flex()
            .children(first)
            .child(panel.opacity((1.9 * part - 0.2).clamp(0.0, 1.0)))
            .children(last);
        let place = div()
            .absolute()
            .left(sidebar_width(window, cx) + px(GAP))
            .top(look.size(BAR) + px(GAP))
            .bottom(px(GAP))
            .flex()
            .items_start()
            .child(panel);
        Some(div().absolute().inset_0().child(around).child(place))
    }

    pub(super) fn start_error_timer(&mut self, cx: &mut Context<Self>) {
        let stays = match self.model.read(cx).error {
            Some(_) => ERROR_STAYS,
            None => NEWS_STAYS,
        };
        self.error_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(stays).await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| this.hide_error(cx));
        }));
    }

    pub(super) fn hide_error(&mut self, cx: &mut Context<Self>) {
        self.error_timer = None;
        self.model.update(cx, |model, _| {
            model.error = None;
            model.news = None;
        });
        cx.notify();
    }

    /// Something went wrong, or worked, that belongs to no place on screen.
    pub(super) fn error_pill(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if self.lock.is_some() {
            return None;
        }
        let look = *cx.look();
        let model = self.model.read(cx);
        let failed = model.error.is_some();
        let text = model.error.as_ref().or(model.news.as_ref());
        // Some come from below the app, in English.
        let now = text.map(|text| (one_line(&translate(text)), failed));
        let ((text, failed), part) = motion::staying("error-pill-here", now, window, cx)?;
        let hide = icon_button("hide-error", IconName::Close, t("Close"))
            .small()
            .on_click(cx.listener(|this, _, _, cx| this.hide_error(cx)));
        let pill = h_flex()
            .id("error-pill")
            .role(match failed {
                true => Role::Alert,
                false => Role::Status,
            })
            .aria_label(text.clone())
            .occlude()
            .max_w(look.size(440.0))
            .gap_3()
            .pl_4()
            .pr_1p5()
            .py_1p5()
            .rounded(px(20.0))
            .border_1()
            .border_color(look.ring())
            .bg(look.pane())
            .shadow(look.lift())
            .text_size(look.text())
            .text_color(match failed {
                true => look.negative,
                false => look.ink,
            })
            .child(div().flex_1().min_w_0().child(text))
            .child(hide);
        // Above the place of the undo pill, which may be there too.
        let place = h_flex().absolute().bottom(look.size(136.0)).right(px(16.0));
        Some(place.child(motion::risen(pill, part)))
    }
}

#[cfg(test)]
mod tests {
    use barre_core::protocol::{Event, Notice, View};
    use gpui::{TestAppContext, px, size};

    use super::ERROR_STAYS;
    use crate::demo::DemoState;
    use crate::reader::tests::click;
    use crate::shell::tests::open;

    #[gpui::test]
    fn the_folders_open_over_the_list_and_close_again(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_resize(size(px(480.0), px(480.0)));
        cx.dispatch_action(crate::keys::ShowFolders);
        assert!(shell.read_with(cx, |shell, _| shell.folders_open));
        cx.simulate_keystrokes("escape");
        assert!(shell.read_with(cx, |shell, _| !shell.folders_open));

        // Choosing a folder closes it too.
        cx.dispatch_action(crate::keys::ShowFolders);
        shell.update(cx, |shell, cx| {
            shell.model.update(cx, |model, cx| {
                model.show(View::Flagged);
                cx.notify();
            });
        });
        cx.run_until_parked();
        assert!(shell.read_with(cx, |shell, _| !shell.folders_open));
    }

    #[gpui::test]
    fn choosing_a_folder_leaves_new_mail_working(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.update(|_, cx| cx.set_reduce_motion(true));
        cx.dispatch_action(crate::keys::ShowFolders);
        cx.run_until_parked();
        click("account-1", cx);
        click("folder-16", cx);
        assert!(shell.read_with(cx, |shell, _| !shell.folders_open));
        click("write", cx);
        assert!(shell.read_with(cx, |shell, _| shell.composer().is_some()));
    }

    #[gpui::test]
    fn an_error_without_a_place_shows_for_a_while(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let error = Event::Notice(Notice::Error("The disk is full.".into()));
        shell.update_in(cx, |shell, window, cx| shell.take(error, None, window, cx));
        let shown = |cx: &mut gpui::VisualTestContext| {
            shell.read_with(cx, |shell, cx| shell.model.read(cx).error.clone())
        };
        assert_eq!(shown(cx).as_deref(), Some("The disk is full."));
        cx.executor().advance_clock(ERROR_STAYS);
        cx.run_until_parked();
        assert_eq!(shown(cx), None);
    }

    #[gpui::test]
    fn an_error_shows_on_every_page_and_not_over_the_lock(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_accessibility_activation();
        let has_error = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            let tree = cx.update(|window, _| window.debug_a11y_tree_json());
            tree.unwrap().contains("The disk is full.")
        };
        cx.simulate_keystrokes("ctrl-,");
        let error = Event::Notice(Notice::Error("The disk is full.".into()));
        shell.update_in(cx, |shell, window, cx| {
            shell.take(error, None, window, cx);
        });
        assert!(has_error(cx));
        shell.update_in(cx, |shell, window, cx| {
            shell.take(Event::Locked, None, window, cx);
        });
        assert!(!has_error(cx));
        assert!(shell.read_with(cx, |shell, cx| shell.model.read(cx).error.is_none()));
    }
}
