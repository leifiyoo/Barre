use gpui::{Entity, TestAppContext, VisualContext, VisualTestContext};

use super::Shell;
use super::tests::open;
use crate::demo::DemoState;
use crate::welcome::Tour;

fn tour(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<Entity<Tour>> {
    shell.update(cx, |shell, _| {
        shell.tour.as_ref().map(|(tour, _)| tour.clone())
    })
}

#[gpui::test]
fn the_tour_takes_the_keys_and_leaves_the_mail_alone(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|window, cx| {
        shell.update(cx, |shell, cx| shell.start_tour(window, cx));
    });
    cx.run_until_parked();
    let mails = shell.update(cx, |shell, cx| shell.model.read(cx).rows.len());
    for key in ["e", "c", "v"] {
        cx.simulate_keystrokes(key);
        cx.executor().advance_clock(crate::welcome::REST);
        cx.run_until_parked();
        // Ctrl K is the third step.
        if key == "c" {
            cx.simulate_keystrokes("ctrl-k");
            cx.executor().advance_clock(crate::welcome::REST);
            cx.run_until_parked();
        }
    }
    assert!(tour(&shell, cx).is_some_and(|tour| tour.update(cx, |tour, _| tour.is_done())));
    shell.update(cx, |shell, cx| {
        assert_eq!(shell.model.read(cx).rows.len(), mails);
        assert!(shell.writing.is_none() && shell.voice.is_none());
        assert!(shell.model.read(cx).settings.toured);
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(tour(&shell, cx).is_none());
}

#[gpui::test]
fn escape_skips_the_tour(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|window, cx| {
        shell.update(cx, |shell, cx| shell.start_tour(window, cx));
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(tour(&shell, cx).is_none());
}

#[gpui::test]
fn the_opening_can_be_skipped_and_the_tour_follows(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.dispatch_action(crate::keys::ShowWelcome);
    cx.run_until_parked();
    let windows = cx.windows();
    assert_eq!(windows.len(), 2);
    let main = cx.window_handle();
    let intro = windows.into_iter().find(|window| *window != main);
    cx.cx.simulate_keystrokes(intro.unwrap(), "escape");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
    assert!(tour(&shell, cx).is_some());
}
