use std::time::Duration;

use barre_core::protocol::{Command, Event};
use barre_core::secrecy::SecretString;
use gpui::{Entity, TestAppContext, VisualTestContext};
use gpui_component::WindowExt;

use super::{ask_to_remove, failure};
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::{open, set_idle};

fn send(shell: &Entity<Shell>, cx: &mut VisualTestContext, command: Command) {
    shell.read_with(cx, |shell, cx| shell.model().read(cx).send(command));
    cx.run_until_parked();
}

/// The window title and everything a screen reader gets from the window.
fn all_text(cx: &mut VisualTestContext) -> String {
    let title = cx.window_title().unwrap_or_default();
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    title + &tree.unwrap()
}

#[gpui::test]
fn locked_shell_renders_no_mail_text(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_accessibility_activation();
    let secret = SecretString::from("grüße an alle");
    send(&shell, cx, Command::SetPassphrase(secret));
    // A message is open, a mail is being written and the search has a word.
    cx.simulate_keystrokes("j r");
    cx.run_until_parked();
    cx.simulate_input("Secret answer");
    assert!(all_text(cx).contains("Mia"));
    cx.simulate_keystrokes("ctrl-l");
    cx.run_until_parked();

    shell.read_with(cx, |shell, cx| {
        assert!(shell.is_locked() && !shell.holds_mail());
        let model = shell.model().read(cx);
        assert!(model.rows.is_empty() && model.opened.is_none());
        assert!(model.accounts.is_empty() && model.found.is_none());
    });
    let text = all_text(cx);
    for part in ["Mia", "Studio", "Secret", "example.com"] {
        assert!(!text.contains(part), "{part} in {text}");
    }

    // Shortcuts do nothing, and a wrong passphrase opens nothing.
    cx.simulate_keystrokes("ctrl-k ctrl-, escape");
    cx.simulate_input("wrong");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(shell.read_with(cx, |shell, _| shell.is_locked()
        && shell.settings().is_none()));
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    assert!(shell.read_with(cx, |shell, cx| {
        shell.model().read(cx).unlock_failed.is_some()
    }));

    cx.simulate_input("grüße an alle");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    shell.read_with(cx, |shell, cx| {
        assert!(!shell.is_locked());
        assert!(!shell.model().read(cx).rows.is_empty());
    });
}

#[gpui::test]
fn a_lock_from_outside_also_drops_the_composer(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("j r");
    cx.run_until_parked();
    cx.simulate_input("Secret answer");
    send(&shell, cx, Command::Lock);
    assert!(shell.read_with(cx, |shell, _| shell.is_locked() && !shell.holds_mail()));
}

#[gpui::test]
fn locking_without_a_passphrase_asks_for_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-l");
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.simulate_input("grüße an alle");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("grüße an alle");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    let locks = shell.read_with(cx, |shell, cx| shell.model().read(cx).settings.app_lock);
    assert!(locks);
}

/// With a passphrase, and locked after five minutes.
fn protected(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let secret = SecretString::from("grüße an alle");
    send(&shell, cx, Command::SetPassphrase(secret));
    (shell, cx)
}

fn pass(cx: &mut VisualTestContext, seconds: u64) {
    for _ in 0..seconds {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
}

fn is_locked(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> bool {
    shell.read_with(cx, |shell, _| shell.is_locked())
}

#[gpui::test]
fn it_locks_when_nobody_is_there(cx: &mut TestAppContext) {
    let (shell, cx) = protected(cx);
    set_idle(Duration::from_secs(299));
    pass(cx, 6);
    assert!(!is_locked(&shell, cx));
    set_idle(Duration::from_secs(300));
    pass(cx, 6);
    assert!(is_locked(&shell, cx));
}

/// The lock would hide why there is no mail, and there is none to protect.
#[gpui::test]
fn it_does_not_lock_over_the_page_that_says_why_there_is_no_mail(cx: &mut TestAppContext) {
    let (shell, cx) = protected(cx);
    let reason = Event::CannotOpen("The disk is full.".into());
    shell.update_in(cx, |shell, window, cx| shell.take(reason, None, window, cx));
    set_idle(Duration::from_secs(300));
    pass(cx, 6);
    assert!(!is_locked(&shell, cx));
}

#[gpui::test]
fn after_five_wrong_ones_the_lock_screen_counts_down(cx: &mut TestAppContext) {
    let (shell, cx) = protected(cx);
    send(&shell, cx, Command::Lock);
    let wait = |cx: &mut VisualTestContext| {
        shell.read_with(cx, |shell, cx| {
            let failed = &shell.model().read(cx).unlock_failed;
            failed.as_ref().map(|failed| failed.wait)
        })
    };
    let give = |cx: &mut VisualTestContext, text: &str| {
        cx.simulate_input(text);
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
    };
    for _ in 0..5 {
        give(cx, "wrong");
    }
    assert_eq!(wait(cx), Some(1));
    pass(cx, 1);
    give(cx, "wrong");
    assert_eq!(wait(cx), Some(2));
    // Typed too early. It stays in the field until the pause is over.
    give(cx, "grüße an alle");
    assert!(is_locked(&shell, cx) && wait(cx) == Some(2));
    pass(cx, 2);
    assert_eq!(wait(cx), Some(0));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!is_locked(&shell, cx));
}

#[gpui::test]
fn who_forgot_the_passphrase_can_delete_everything(cx: &mut TestAppContext) {
    let (shell, cx) = protected(cx);
    cx.simulate_accessibility_activation();
    send(&shell, cx, Command::Lock);
    assert!(all_text(cx).contains("Forgot passphrase"));
    send(&shell, cx, Command::DeleteAllData);
    assert!(!is_locked(&shell, cx));
    shell.read_with(cx, |shell, cx| {
        let model = shell.model().read(cx);
        assert!(model.accounts.is_empty() && !model.settings.app_lock);
    });
}

#[test]
fn the_seconds_are_counted_in_words() {
    assert_eq!(failure("Wrong passphrase.", 0), "Wrong passphrase.");
    assert!(failure("Wrong passphrase.", 1).ends_with(" in 1 second."));
    assert!(failure("Wrong passphrase.", 2).ends_with(" in 2 seconds."));
}

/// The engine may be busy, for example with removing an account.
#[gpui::test]
fn the_window_is_covered_before_the_engine_answers(cx: &mut TestAppContext) {
    let (shell, cx) = protected(cx);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    shell.update_in(cx, |shell, window, cx| {
        assert!(shell.model().read(cx).opened.is_some());
        shell.lock_when(|_| true, window, cx);
        assert!(shell.is_locked());
        let model = shell.model().read(cx);
        assert!(model.rows.is_empty() && model.opened.is_none());
    });
    cx.run_until_parked();
    assert!(is_locked(&shell, cx));
    cx.simulate_input("grüße an alle");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!is_locked(&shell, cx));
}

#[gpui::test]
fn the_lock_is_only_turned_off_with_the_passphrase(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let secret = SecretString::from("grüße an alle");
    send(&shell, cx, Command::SetPassphrase(secret));
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    cx.update(|window, cx| ask_to_remove(&model, window, cx));
    cx.run_until_parked();

    cx.simulate_input("wrong");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(model.read_with(cx, |model, _| model.settings.app_lock));
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));

    cx.simulate_input("grüße an alle");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!model.read_with(cx, |model, _| model.settings.app_lock));
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}
