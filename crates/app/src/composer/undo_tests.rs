//! A mail that was sent comes back with undo, whatever happened in between.

use std::time::Duration;

use gpui::{Entity, TestAppContext, VisualTestContext};

use barre_core::protocol::{Event, Notice, Ticket, UndoSend};

use super::tests::{composer, drafts};
use super::{Composer, Phase, Start};
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

fn write_and_send(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("c");
    cx.simulate_input("mia@example.com");
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input("News");
    cx.simulate_keystrokes("tab");
    cx.simulate_input("Long letter");
    cx.simulate_keystrokes("ctrl-enter");
}

fn assert_text(shell: &Entity<Shell>, cx: &mut VisualTestContext, text: &str) {
    cx.run_until_parked();
    let composer = composer(shell, cx).expect("the mail is open again");
    let found = composer.read_with(cx, |composer, cx| composer.text.read(cx).value());
    assert!(found.starts_with(text), "{found}");
}

#[gpui::test]
fn undo_works_after_another_mail_was_begun(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write_and_send(cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    cx.simulate_keystrokes("c escape z");
    assert_text(&shell, cx, "Long letter");
}

#[gpui::test]
fn undo_works_while_the_check_is_shown(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write_and_send(cx);
    cx.run_until_parked();
    cx.dispatch_action(crate::keys::Undo);
    // Longer than the check would have stayed.
    cx.executor().advance_clock(Duration::from_secs(1));
    assert_text(&shell, cx, "Long letter");
}

#[gpui::test]
fn undo_works_after_the_settings_were_opened(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write_and_send(cx);
    cx.dispatch_action(crate::keys::OpenSettings);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.simulate_keystrokes("z");
    assert_text(&shell, cx, "Long letter");
}

pub fn answer(shell: &Entity<Shell>, cx: &mut VisualTestContext, notice: Notice) {
    shell.update_in(cx, |shell, window, cx| {
        shell.take(Event::Notice(notice), None, window, cx);
    });
}

/// Sends a mail without letting the engine answer yet.
fn send_unanswered(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Entity<Composer> {
    cx.simulate_keystrokes("c");
    cx.simulate_input("mia@example.com");
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input("News");
    let composer = composer(shell, cx).unwrap();
    composer.update(cx, |composer, cx| composer.send(cx));
    composer
}

#[gpui::test]
fn an_answer_to_something_else_leaves_the_mail_alone(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let composer = send_unanswered(&shell, cx);
    let phase = |cx: &VisualTestContext| composer.read_with(cx, |composer, _| composer.phase);
    let reason = || "The disk is full.".to_owned();
    composer.update(cx, |composer, _| composer.phase = Phase::Sending(Ticket(9)));
    answer(&shell, cx, Notice::Sent(None));
    answer(&shell, cx, Notice::Sent(Some(Ticket(8))));
    answer(&shell, cx, Notice::Error(reason()));
    assert_eq!(phase(cx), Phase::Sending(Ticket(9)));
}

#[gpui::test]
fn a_mail_that_was_not_taken_is_never_lost(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let refuse = |ticket| Notice::NotSent {
        ticket,
        reason: "The disk is full.".into(),
    };
    let start = |to: &str| {
        let mut start = Start::default();
        start.mail.draft.subject = to.into();
        Box::new(start)
    };
    // The composer is closed already, so the mail goes to the drafts.
    shell.update(cx, |shell, _| {
        shell.push_sending(Ticket(50), start("Lost?"))
    });
    answer(&shell, cx, refuse(Ticket(50)));
    cx.run_until_parked();
    let error = shell.read_with(cx, |shell, cx| shell.model().read(cx).error.clone());
    assert_eq!(
        error.as_deref(),
        Some("The disk is full. The mail is in the drafts.")
    );
    assert!(drafts(&shell, cx).contains(&"Lost?".to_owned()));
}

#[gpui::test]
fn with_undo_off_a_sent_mail_offers_none(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("j e");
    cx.run_until_parked();
    shell.update(cx, |shell, cx| {
        shell.model().update(cx, |model, _| {
            assert!(model.undoable.is_some());
            model.settings.undo_send = UndoSend::Off;
        });
    });
    write_and_send(cx);
    cx.run_until_parked();
    // Not even for the step before it: undo would stop the mail instead.
    assert!(shell.read_with(cx, |shell, cx| shell.model().read(cx).undoable.is_none()));
}

/// The mail can be on its way already. Opened again, it would be sent twice.
#[gpui::test]
fn undo_waits_until_the_engine_stopped_the_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    write_and_send(cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    shell.update_in(cx, |shell, window, cx| {
        shell.undo_now(window, cx);
        assert!(shell.composer().is_none());
    });
    assert_text(&shell, cx, "Long letter");
}

#[gpui::test]
fn a_mail_is_scheduled_changed_and_cancelled(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("c");
    cx.simulate_input("mia@example.com");
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input("News");
    cx.simulate_keystrokes("tab");
    cx.simulate_input("Long letter");
    cx.run_until_parked();
    let composing = composer(&shell, cx).expect("a new mail");
    let later = jiff::Timestamp::now().as_second() + 3600;
    composing.update(cx, |composer, cx| composer.send_at(Some(later), cx));
    cx.run_until_parked();
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let id = model.read_with(cx, |model, _| {
        assert_eq!(model.scheduled.len(), 1);
        *model.scheduled.keys().next().unwrap()
    });
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    model.update(cx, |model, _| {
        model.show(barre_core::protocol::View::Outbox);
        model.open(id);
    });
    cx.run_until_parked();
    model.update(cx, |model, _| model.unschedule(id, true));
    assert_text(&shell, cx, "Long letter");
    model.read_with(cx, |model, _| assert!(model.scheduled.is_empty()));
}
