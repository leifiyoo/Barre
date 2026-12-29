use barre_core::protocol::{RemoteImages, Settings};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};

use super::*;
use crate::demo::DemoState;
use crate::keys::SetUp;
use crate::shell::Shell;
use crate::shell::tests::open;

#[test]
fn a_new_user_is_asked_what_has_no_answer() {
    use Question::*;
    let fresh = Settings::default();
    let asked = questions(Round::First, &fresh, true, true);
    assert_eq!(
        asked,
        [Accounts, Autostart, Images, Lock, MailApp, Statistics]
    );
    let answered = Settings {
        app_lock: true,
        share_statistics: Some(false),
        ..Settings::default()
    };
    let asked = questions(Round::First, &answered, false, true);
    assert_eq!(asked, [Accounts, Autostart, Images]);
    // Asked for again, the yes can be taken back.
    assert!(questions(Round::Again, &answered, false, true).contains(&Statistics));
}

#[test]
fn an_old_user_is_only_asked_for_the_yes() {
    let fresh = Settings::default();
    let asked = questions(Round::Consent, &fresh, true, true);
    assert_eq!(asked, [Question::Statistics]);
    // A build that reports nowhere asks nothing.
    assert!(questions(Round::Consent, &fresh, true, false).is_empty());
}

fn click(name: &'static str, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    let at = cx.debug_bounds(name).expect(name).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn settings(shell: &Entity<Shell>, cx: &VisualTestContext) -> Settings {
    shell.read_with(cx, |shell, cx| shell.model().read(cx).settings.clone())
}

fn closes(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(LIFT * 2);
    cx.run_until_parked();
    assert!(cx.debug_bounds("tour").is_none());
}

#[gpui::test]
fn every_change_applies_at_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.dispatch_action(SetUp);
    let before = settings(&shell, cx).start_with_windows;
    click("tour-autostart", cx);
    assert_eq!(settings(&shell, cx).start_with_windows, !before);
    click("tour-images", cx);
    assert_eq!(settings(&shell, cx).remote_images, RemoteImages::Always);
    // And back again.
    click("tour-images", cx);
    assert_eq!(settings(&shell, cx).remote_images, RemoteImages::Ask);
    click("tour-done", cx);
    closes(cx);
}

fn counted(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        let model = shell.read(cx).model().clone();
        model.update(cx, |model, cx| {
            model.statistics = true;
            cx.notify();
        });
    });
    shell.update_in(cx, |shell, window, cx| shell.ask_consent(window, cx));
}

fn answered(clicks: usize, share: bool, cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    assert!(cx.debug_bounds("tour").is_none());
    counted(&shell, cx);
    assert_eq!(settings(&shell, cx).share_statistics, None);
    for _ in 0..clicks {
        click("tour-statistics", cx);
    }
    click("tour-done", cx);
    assert_eq!(settings(&shell, cx).share_statistics, Some(share));
    closes(cx);
}

#[gpui::test]
fn a_yes_is_kept(cx: &mut TestAppContext) {
    answered(1, true, cx);
}

#[gpui::test]
fn done_without_a_click_is_a_no(cx: &mut TestAppContext) {
    answered(0, false, cx);
}

#[gpui::test]
fn the_passphrase_asks_in_place(cx: &mut TestAppContext) {
    let (_, cx) = open(DemoState::Normal, cx);
    cx.dispatch_action(SetUp);
    click("tour-lock", cx);
    assert!(cx.debug_bounds("tour-done").is_none());
    // Escape closes the fields, not the page.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.debug_bounds("tour-done").is_some());
}
