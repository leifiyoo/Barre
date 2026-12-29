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
        [Accounts, Lock, Autostart, Images, MailApp, Statistics, Done]
    );
    let answered = Settings {
        app_lock: true,
        share_statistics: Some(false),
        ..Settings::default()
    };
    let asked = questions(Round::First, &answered, false, true);
    assert_eq!(asked, [Accounts, Autostart, Images, Done]);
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
fn every_answer_applies_at_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.dispatch_action(SetUp);
    // No further account.
    click("tour-no", cx);
    // No passphrase.
    click("tour-no", cx);
    click("tour-yes", cx);
    assert!(settings(&shell, cx).start_with_windows);
    click("tour-yes", cx);
    assert_eq!(settings(&shell, cx).remote_images, RemoteImages::Always);
    // Back, and the other way.
    cx.simulate_keystrokes("escape");
    click("tour-no", cx);
    assert_eq!(settings(&shell, cx).remote_images, RemoteImages::Ask);
    // Mail links, and then the end.
    click("tour-no", cx);
    click("tour-yes", cx);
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

fn answered(button: &'static str, share: bool, cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    assert!(cx.debug_bounds("tour").is_none());
    counted(&shell, cx);
    assert_eq!(settings(&shell, cx).share_statistics, None);
    click(button, cx);
    assert_eq!(settings(&shell, cx).share_statistics, Some(share));
    closes(cx);
}

#[gpui::test]
fn a_yes_is_kept(cx: &mut TestAppContext) {
    answered("tour-yes", true, cx);
}

#[gpui::test]
fn a_no_is_kept_too(cx: &mut TestAppContext) {
    answered("tour-no", false, cx);
}

#[gpui::test]
fn the_passphrase_asks_in_place(cx: &mut TestAppContext) {
    let (_, cx) = open(DemoState::Normal, cx);
    cx.dispatch_action(SetUp);
    click("tour-no", cx);
    click("tour-yes", cx);
    assert!(cx.debug_bounds("tour-yes").is_none());
    // Escape closes the fields, not the questions.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.debug_bounds("tour-yes").is_some());
}
