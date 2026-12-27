//! A mail is kept while it is written, without a second copy.

use std::time::Duration;

use gpui::{Entity, TestAppContext, VisualTestContext};

use super::tests::{composer, drafts};
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

fn pause(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(3));
    cx.run_until_parked();
}

fn write(cx: &mut VisualTestContext, subject: &str) {
    cx.simulate_keystrokes("c");
    cx.simulate_input("mia@example.com");
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input(subject);
}

fn count(shell: &Entity<Shell>, cx: &mut VisualTestContext, start: &str) -> usize {
    let all = drafts(shell, cx);
    all.iter().filter(|one| one.starts_with(start)).count()
}

#[gpui::test]
fn a_pause_saves_what_was_written_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write(cx, "Later");
    assert_eq!(count(&shell, cx, "Later"), 0);
    pause(cx);
    assert!(composer(&shell, cx).is_some());
    assert_eq!(count(&shell, cx, "Later"), 1);
    cx.simulate_input(" on");
    pause(cx);
    cx.simulate_input("!");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let all = drafts(&shell, cx);
    let found: Vec<_> = all.iter().filter(|one| one.starts_with("Later")).collect();
    assert_eq!(found, ["Later on!"]);
}

#[gpui::test]
fn writing_without_a_pause_is_saved_too(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write(cx, "Fast");
    for _ in 0..12 {
        cx.simulate_input("a");
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    assert_eq!(count(&shell, cx, "Fast"), 1);
}

#[gpui::test]
fn quitting_keeps_the_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write(cx, "Going");
    let composing = composer(&shell, cx).unwrap();
    cx.cx.update(|cx| {
        cx.shutdown();
        assert_eq!(composing.read(cx).asked, 1);
    });
}

#[gpui::test]
fn a_saved_mail_is_no_draft_once_it_is_sent(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write(cx, "Later");
    pause(cx);
    cx.simulate_keystrokes("ctrl-enter");
    pause(cx);
    assert_eq!(count(&shell, cx, "Later"), 0);
}

#[gpui::test]
fn a_mail_that_undo_brings_back_is_not_lost(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    // The first is sent before a pause, the second after one.
    for (subject, paused) in [("Quick", false), ("Slow", true)] {
        write(cx, subject);
        if paused {
            pause(cx);
        }
        cx.simulate_keystrokes("ctrl-enter");
        cx.run_until_parked();
        cx.dispatch_action(crate::keys::Undo);
        cx.run_until_parked();
        assert!(composer(&shell, cx).is_some());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(count(&shell, cx, subject), 1, "{subject}");
    }
}

#[gpui::test]
fn closing_the_window_keeps_the_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write(cx, "Last words");
    assert!(cx.simulate_close());
    cx.run_until_parked();
    assert_eq!(count(&shell, cx, "Last words"), 1);
}
