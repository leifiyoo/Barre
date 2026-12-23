use barre_core::protocol::Command;
use barre_core::secrecy::SecretString;
use gpui::{Entity, TestAppContext, VisualTestContext};
use gpui_component::WindowExt;

use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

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
    send(&shell, cx, Command::SetPassphrase(Some(secret)));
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
    assert!(shell.read_with(cx, |shell, cx| shell.model().read(cx).unlock_failed));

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
