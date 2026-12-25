use gpui::{ClipboardItem, TestAppContext};

use super::tests::{click, open_row};
use crate::demo::DemoState;
use crate::shell::tests::open;

#[gpui::test]
fn ctrl_a_takes_the_whole_mail_and_a_press_lets_it_go(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Train tickets");
    let copied = |cx: &mut gpui::VisualTestContext| {
        cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
        cx.simulate_keystrokes("ctrl-c");
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .unwrap_or_default()
    };
    cx.simulate_keystrokes("ctrl-a");
    cx.run_until_parked();
    let all = copied(cx);
    assert!(all.starts_with("Train tickets\nFrom: "), "{all}");
    assert!(all.contains("\n\n"), "{all}");
    // A press on the head of the mail is a new selection.
    click("recipients", cx);
    assert_eq!(copied(cx), "");
}
