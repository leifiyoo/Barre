use barre_core::mime::{Block, Span};
use gpui::{TestAppContext, px};

use super::tests::{change, click, open_row};
use crate::demo::DemoState;
use crate::shell::tests::open;

#[gpui::test]
fn a_message_unfolds_where_its_line_was(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |row| row.subject.contains("Studio visit"));
    let first = shell.read_with(cx, |shell, cx| {
        let model = shell.model().read(cx);
        assert!(model.conversation.len() > 1);
        model.conversation[0].id
    });
    assert_ne!(first, id);
    let selector: &'static str = format!("folded-{}", first.0).leak();
    let line = cx.debug_bounds(selector).unwrap().top();
    click(selector, cx);
    cx.run_until_parked();
    let head = cx.debug_bounds("open-head").unwrap().top();
    assert!((head - line).abs() < px(1.0), "{head:?} {line:?}");
}

#[gpui::test]
fn the_quote_of_a_mail_in_the_conversation_is_folded(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject.contains("Studio visit"));
    change(&shell, cx, |model| {
        let said = |text| Block::Paragraph(vec![Span::plain(text)]);
        let mut opened = (**model.opened.as_ref().unwrap()).clone();
        opened.message.body = vec![said("Yes."), Block::Quote(vec![said("Shall we?")])];
        model.opened = Some(std::rc::Rc::new(opened));
    });
    let folded = cx.debug_bounds("quoted").unwrap().top();
    click("quoted", cx);
    // The quote is above the button now.
    assert!(cx.debug_bounds("quoted").unwrap().top() > folded);
}
