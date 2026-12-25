use barre_core::mime::{Block, Span};
use gpui::{Entity, TestAppContext, VisualTestContext};

use super::ReaderPane;
use super::page_tests::sheet;
use super::tests::{change, open_row};
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

fn reader(shell: &Entity<Shell>, cx: &VisualTestContext) -> Entity<ReaderPane> {
    shell.read_with(cx, |shell, _| shell.reader().clone())
}

/// The current place, from 1, and how many there are.
fn count(shell: &Entity<Shell>, cx: &VisualTestContext) -> (usize, usize) {
    reader(shell, cx).read_with(cx, |reader, _| {
        let find = reader.find.as_ref().unwrap();
        (find.current + 1, find.total.get())
    })
}

fn type_in(words: &str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("ctrl-f");
    cx.run_until_parked();
    cx.simulate_input(words);
    cx.run_until_parked();
}

#[gpui::test]
fn ctrl_f_finds_a_word_on_a_page_and_esc_closes(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |_| true);
    change(&shell, cx, |model| model.add_page(id, Some(sheet(None))));
    type_in("o", cx);
    assert!(cx.debug_bounds("find").is_some());
    // "Two words", "below" and "Shop".
    assert_eq!(count(&shell, cx), (1, 4));
    cx.simulate_keystrokes("enter enter");
    assert_eq!(count(&shell, cx), (3, 4));
    cx.simulate_keystrokes("shift-enter");
    assert_eq!(count(&shell, cx), (2, 4));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    // The mail stays open.
    assert!(cx.debug_bounds("find").is_none());
    assert!(cx.debug_bounds("page").is_some());
}

#[gpui::test]
fn ctrl_f_counts_the_places_in_a_text_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |_| true);
    change(&shell, cx, |model| {
        let mut opened = (**model.opened.as_ref().unwrap()).clone();
        opened.message.body = vec![
            Block::Paragraph(vec![Span::plain("Lunch at noon?")]),
            Block::Code("noon".into()),
        ];
        model.opened = Some(std::rc::Rc::new(opened));
        model.as_text = true;
    });
    type_in("NOON", cx);
    assert_eq!(count(&shell, cx), (1, 2));
}
