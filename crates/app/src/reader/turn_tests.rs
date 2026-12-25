use std::rc::Rc;

use barre_core::mime::{Block, PageLetter, PageLine, Span};
use gpui::{TestAppContext, px};

use super::tests::{change, click, open_row};
use crate::demo::DemoState;
use crate::model::{Design, Sheet};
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

#[gpui::test]
fn a_drawn_page_ends_above_the_quote_of_the_conversation(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject.contains("Studio visit"));
    change(&shell, cx, |model| {
        let said = |text| Block::Paragraph(vec![Span::plain(text)]);
        let mut opened = (**model.opened.as_ref().unwrap()).clone();
        let quote = Block::Quote(vec![said("Shall we?")]);
        opened.message.body = vec![said("Yes."), said("On Tue, Mia wrote:"), quote];
        model.opened = Some(Rc::new(opened));
        let line = |text: &str, top| PageLine {
            text: text.into(),
            top,
            height: 20.0,
            letters: text
                .chars()
                .map(|_| PageLetter {
                    bytes: 1,
                    left: 0.0,
                    right: 1.0,
                })
                .collect(),
            goes_on: false,
        };
        model.design = Design::Drawn(Rc::new(Sheet {
            tiles: Vec::new(),
            width: 600.0,
            height: 900.0,
            links: Vec::new(),
            lines: [line("Yes.", 0.0), line("On Tue, Mia wrote:", 300.0)].into(),
            incomplete: false,
        }));
    });
    let folded = cx.debug_bounds("cut-page").unwrap().size;
    assert!(
        (folded.height - folded.width / 2.0).abs() < px(2.0),
        "{folded:?}"
    );
    click("quoted", cx);
    let shown = cx.debug_bounds("page").unwrap().size;
    assert!(
        (shown.height - shown.width * 1.5).abs() < px(2.0),
        "{shown:?}"
    );
}
