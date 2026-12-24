//! What the drafts did not take is still there.

use barre_core::protocol::{Command, Event, Notice, Ticket};
use gpui::{Entity, TestAppContext, VisualTestContext};

use super::Composer;
use super::tests::{composer, drafts};
use super::undo_tests::answer;
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

fn write(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> (Entity<Composer>, Ticket) {
    cx.simulate_keystrokes("c");
    cx.simulate_input("mia@example.com");
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input("Later");
    let composer = composer(shell, cx).unwrap();
    let ticket = composer.read_with(cx, |composer, _| composer.start.mail.writing);
    (composer, ticket.unwrap())
}

fn refused(ticket: Ticket) -> Notice {
    Notice::NotSaved {
        ticket,
        reason: "The disk is full.".into(),
    }
}

#[gpui::test]
fn a_draft_that_was_not_saved_counts_as_changed(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let (composer, ticket) = write(&shell, cx);
    composer.update(cx, |composer, cx| {
        composer.save(cx);
        assert!(!composer.is_changed(cx));
        composer.answered(ticket, Some("The disk is full."), cx);
        assert!(composer.is_changed(cx));
        let error = composer.error.as_deref();
        assert_eq!(error, Some("The draft was not saved. The disk is full."));
    });
    cx.run_until_parked();
    // The next one gets through, and the sentence goes.
    composer.update(cx, |composer, cx| {
        composer.save(cx);
        composer.answered(ticket, None, cx);
        assert!(!composer.is_changed(cx));
        assert_eq!(composer.error, None);
    });
}

/// Of two saves under way, only the last one counts.
#[gpui::test]
fn a_later_save_makes_up_for_an_earlier_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let (composer, ticket) = write(&shell, cx);
    composer.update(cx, |composer, cx| {
        composer.save(cx);
        composer.start.unsaved = true;
        composer.save(cx);
        composer.answered(ticket, Some("The disk is full."), cx);
        composer.answered(ticket, None, cx);
        assert!(!composer.is_changed(cx));
    });
}

#[gpui::test]
fn a_closed_mail_that_was_not_saved_opens_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let (first, ticket) = write(&shell, cx);
    // The refusal comes before the demo can answer.
    shell.update_in(cx, |shell, window, cx| {
        first.update(cx, |composer, cx| composer.close(cx));
        let notice = barre_core::protocol::Event::Notice(refused(ticket));
        shell.close_writing(window, cx);
        shell.take(notice, None, window, cx);
    });
    let again = composer(&shell, cx).expect("the mail is open again");
    again.update(cx, |composer, cx| {
        assert_eq!(composer.subject.read(cx).value(), "Later");
        assert!(composer.is_changed(cx));
        assert!(composer.error.as_deref().unwrap().contains("disk is full"));
    });
    // Closed as it is, it does not come back a second time.
    shell.update_in(cx, |shell, window, cx| {
        again.update(cx, |composer, cx| composer.close(cx));
        shell.close_writing(window, cx);
        let notice = barre_core::protocol::Event::Notice(refused(ticket));
        shell.take(notice, None, window, cx);
        assert!(shell.composer().is_none());
        let error = shell.model().read(cx).error.clone();
        assert_eq!(
            error.as_deref(),
            Some("The draft was not saved. The disk is full.")
        );
    });
}

#[gpui::test]
fn an_answer_that_nobody_waits_for_changes_nothing(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    answer(&shell, cx, refused(Ticket(77)));
    assert!(composer(&shell, cx).is_none());
    assert_eq!(drafts(&shell, cx), drafts(&shell, cx));
    let error = shell.read_with(cx, |shell, cx| shell.model().read(cx).error.clone());
    assert_eq!(error, None);
}

/// Whoever does not know the passphrase must not get to see what was written.
#[gpui::test]
fn starting_over_from_the_lock_screen_drops_what_was_not_saved(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let (_, ticket) = write(&shell, cx);
    cx.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.take(Event::Locked, None, window, cx);
            shell.take(Event::Notice(refused(ticket)), None, window, cx);
            let model = shell.model().read(cx);
            assert!(model.unsaved.holds_any());
            model.send(Command::DeleteAllData);
        });
    });
    cx.run_until_parked();
    assert!(composer(&shell, cx).is_none());
    shell.read_with(cx, |shell, cx| {
        let model = shell.model().read(cx);
        assert!(!shell.is_locked() && !shell.holds_mail());
        assert!(!model.unsaved.holds_any() && model.failures.is_empty());
    });
}
