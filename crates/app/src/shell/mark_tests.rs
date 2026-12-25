//! Marking several messages by keyboard.

use gpui::{TestAppContext, VisualTestContext, px, size};

use super::tests::{model, open};
use crate::demo::DemoState;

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
