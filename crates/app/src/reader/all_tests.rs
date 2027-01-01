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

#[gpui::test]
fn copying_all_uses_the_body_that_is_on_screen(cx: &mut TestAppContext) {
    use super::{page_tests::sheet, tests::change};
    use barre_core::mime::{Block, Span};

    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |_| true);
    change(&shell, cx, |model| {
        let opened = std::rc::Rc::make_mut(model.opened.as_mut().unwrap());
        opened.message.text = "Plain-text alternative".into();
        opened.message.body = vec![Block::Paragraph(vec![Span::plain("Visible paragraph")])];
        model.add_page(id, Some(sheet(None)));
    });
    let copy_all = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_keystrokes("ctrl-a");
        cx.run_until_parked();
        cx.simulate_keystrokes("ctrl-c");
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .unwrap_or_default()
    };
    let drawn = copy_all(cx);
    assert!(drawn.contains("Two words"));
    assert!(!drawn.contains("Plain-text alternative"));
    change(&shell, cx, |model| model.as_text = true);
    let text = copy_all(cx);
    assert!(text.contains("Visible paragraph"));
    assert!(!text.contains("Plain-text alternative"));
}
