//! Marking several messages by keyboard.

use barre_core::protocol::View;
use gpui::{TestAppContext, VisualTestContext, px, size};

use super::tests::{model, open};
use crate::demo::DemoState;
use crate::keys;

#[gpui::test]
fn several_messages_are_marked_by_keyboard(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let marked = |cx: &VisualTestContext| model(&shell, cx, |model| model.selection.len());
    let all = model(&shell, cx, |model| model.rows.len());
    cx.simulate_keystrokes("j shift-j shift-down");
    assert_eq!(marked(cx), 3);
    cx.simulate_keystrokes("shift-k");
    assert_eq!(marked(cx), 2);
    cx.simulate_keystrokes("e");
    assert_eq!(model(&shell, cx, |model| model.rows.len()), all - 2);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    // With a mail open, `Ctrl A` means its text.
    cx.simulate_keystrokes("ctrl-a");
    assert_eq!(marked(cx), 1);
    cx.simulate_keystrokes("escape ctrl-a");
    assert_eq!(marked(cx), all);
}

/// Whoever reads a mail there means its text, and the next key could delete
/// everything.
#[gpui::test]
fn a_list_that_is_not_on_screen_is_not_marked(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_resize(size(px(600.0), px(800.0)));
    cx.simulate_keystrokes("j ctrl-a shift-j");
    assert_eq!(model(&shell, cx, |model| model.selection.len()), 1);
    cx.simulate_keystrokes("escape ctrl-a");
    assert!(model(&shell, cx, |model| model.selection.len()) > 1);
}

#[gpui::test]
fn deleting_in_the_trash_asks_first(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    model.update(cx, |model, _| {
        let first = model.rows[0].id;
        model.open(first);
    });
    cx.run_until_parked();
    cx.dispatch_action(keys::Delete);
    model.update(cx, |model, _| model.show(View::AllTrash));
    cx.run_until_parked();
    let trashed = model.read_with(cx, |model, _| model.rows.len());
    assert!(trashed > 0);
    model.update(cx, |model, _| {
        let first = model.rows[0].id;
        model.open(first);
    });
    cx.run_until_parked();
    cx.dispatch_action(keys::Delete);
    cx.run_until_parked();
    model.read_with(cx, |model, _| assert_eq!(model.rows.len(), trashed));
    cx.dispatch_action(gpui_base::actions::Confirm { secondary: false });
    cx.run_until_parked();
    model.read_with(cx, |model, _| assert_eq!(model.rows.len(), trashed - 1));
}

#[gpui::test]
fn many_mails_at_once_ask_before_they_go_to_the_trash(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let shown = |cx: &VisualTestContext| model(&shell, cx, |model| model.rows.len());
    let all = shown(cx);
    cx.simulate_keystrokes("ctrl-a");
    let many = model(&shell, cx, |model| model.whole(&model.targets()).len());
    assert!(many > 10, "{many}");
    cx.dispatch_action(keys::Delete);
    cx.run_until_parked();
    assert_eq!(shown(cx), all);
    cx.dispatch_action(gpui_base::actions::Confirm { secondary: false });
    cx.run_until_parked();
    assert_eq!(shown(cx), 0);
}

#[gpui::test]
fn only_unread_mail_can_be_shown(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let count = |cx: &mut gpui::VisualTestContext| model.read_with(cx, |model, _| model.rows.len());
    let all = count(cx);
    cx.simulate_keystrokes("shift-u");
    cx.run_until_parked();
    let unread = count(cx);
    assert!(unread > 0 && unread < all);
    // Opening reads it, and it stays under the eyes.
    let first = model.read_with(cx, |model, _| model.rows[0].id);
    model.update(cx, |model, _| model.open(first));
    cx.run_until_parked();
    model.read_with(cx, |model, _| {
        assert!(model.rows.iter().any(|row| row.id == first))
    });
    cx.simulate_keystrokes("shift-u");
    cx.run_until_parked();
    assert_eq!(count(cx), all);
}
