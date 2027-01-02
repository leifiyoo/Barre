use barre_core::protocol::Command;
use gpui::TestAppContext;

use crate::demo::DemoState;
use crate::model::{Said, Summary};
use crate::reader::tests::{change, click, open_row};
use crate::shell::tests::open;

#[gpui::test]
fn a_summary_belongs_to_one_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Train tickets");
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    assert!(cx.debug_bounds("summary").is_none());
    click("summarize", cx);
    assert!(cx.debug_bounds("summary").is_some());
    assert!(cx.debug_bounds("summarize").is_none());
    let here = model.read_with(cx, |model, _| model.summary.clone());
    let there = matches!(
        here,
        Some(Summary {
            said: Said::Here(_),
            ..
        })
    );
    assert!(there, "{here:?}");
    open_row(&shell, cx, |row| row.subject != "Train tickets");
    assert!(cx.debug_bounds("summary").is_none());
}

#[gpui::test]
fn without_an_ai_there_is_no_button(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |_| true);
    assert!(cx.debug_bounds("summarize").is_some());
    change(&shell, cx, |model| model.send(Command::DisconnectAi));
    assert!(cx.debug_bounds("summarize").is_none());
}

#[gpui::test]
fn a_question_is_answered_below_the_summary(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Train tickets");
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    click("summarize", cx);
    click("ask-more", cx);
    let asked = |cx: &mut gpui::VisualTestContext| {
        model.read_with(cx, |model, _| model.summary.clone().unwrap().more)
    };
    // Nothing was typed yet.
    assert!(asked(cx).is_empty());
    click("question", cx);
    cx.simulate_input("Which platform?");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let more = asked(cx);
    let [(question, Said::Here(answer))] = &more[..] else {
        panic!("{more:?}");
    };
    assert_eq!(question, "Which platform?");
    assert!(answer.contains("platform 6"), "{answer}");
    // The field is empty again, so the same words are not asked twice.
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(asked(cx).len(), 1);
}

#[gpui::test]
fn an_opened_mail_is_summed_up_only_while_that_is_on(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Train tickets");
    assert!(cx.debug_bounds("summary").is_none());
    change(&shell, cx, |model| {
        model.settings.summarize_opened = true;
        model.send(Command::SetSettings(Box::new(model.settings.clone())));
    });
    open_row(&shell, cx, |row| row.subject != "Train tickets");
    assert!(cx.debug_bounds("summary").is_some());
}
