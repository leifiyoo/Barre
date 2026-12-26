use gpui::{TestAppContext, VisualTestContext};

use super::tests::open;
use crate::composer::tests::composer;
use crate::demo::DemoState;
use crate::reader::tests::{click, open_row};

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..5 {
        cx.run_until_parked();
    }
}

#[gpui::test]
fn what_is_said_opens_as_a_mail_and_is_not_sent(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("v");
    settle(cx);
    assert!(cx.debug_bounds("voice-panel").is_some());
    click("voice-done", cx);
    settle(cx);
    assert!(cx.debug_bounds("voice-panel").is_none());
    let writing = composer(&shell, cx).unwrap();
    let text = writing.read_with(cx, |composer, cx| composer.shown_text(cx));
    assert!(text.contains("Thursday"), "{text}");
}

#[gpui::test]
fn escape_closes_the_microphone_and_keys_do_not_reach_the_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Train tickets");
    let rows = |cx: &VisualTestContext| {
        shell.read_with(cx, |shell, cx| shell.model.read(cx).rows.len())
    };
    let before = rows(cx);
    cx.simulate_keystrokes("v");
    settle(cx);
    cx.simulate_keystrokes("e");
    settle(cx);
    assert_eq!(rows(cx), before);
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(cx.debug_bounds("voice-panel").is_none());
    assert!(composer(&shell, cx).is_none());
}
