use std::time::Duration;

use gpui::{Entity, TestAppContext, VisualContext, VisualTestContext};

use super::Shell;
use super::tests::open;
use crate::demo::DemoState;
use crate::keys::ShowWelcome;
use crate::welcome::GOING;

fn after_the_opening(cx: &mut VisualTestContext) {
    cx.dispatch_action(ShowWelcome);
    cx.run_until_parked();
    let windows = cx.windows();
    assert_eq!(windows.len(), 2);
    let main = cx.window_handle();
    let intro = windows.into_iter().find(|window| *window != main);
    cx.cx.simulate_keystrokes(intro.unwrap(), "enter");
    cx.executor()
        .advance_clock(Duration::from_secs_f32(GOING + 0.1));
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
}

fn shows_setup(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> bool {
    shell.read_with(cx, |shell, _| shell.setup().is_some())
}

#[gpui::test]
fn the_opening_ends_at_the_sign_in(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|window, cx| shell.update(cx, |shell, cx| shell.open_setup(window, cx)));
    after_the_opening(cx);
    assert!(shows_setup(&shell, cx));
}

#[gpui::test]
fn the_opening_changes_nothing_else(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    after_the_opening(cx);
    assert!(!shows_setup(&shell, cx));
    assert!(shell.read_with(cx, |shell, _| shell.shows_mail()));
}
