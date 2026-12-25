use super::outbox::mail;
use super::*;
use crate::protocol::{Outgoing, Ticket};

#[test]
fn a_mail_without_an_answer_is_announced_and_listed() {
    let setup = Setup::new(1);
    let run = setup.ready();
    run.rows(1);
    run.engine.send(Command::Send(
        Ticket(1),
        Outgoing {
            // Due as soon as it is sent.
            remind: Some(0),
            ..mail("Offer")
        },
    ));
    let new = run.new_mail();
    assert_eq!(new[0].title, "No answer yet");
    let id = new[0].open.unwrap();
    run.engine.send(Command::Show(View::AllInboxes));
    let rows = run.rows(2);
    assert!(rows.iter().any(|row| row.id == id && row.unanswered));
    run.engine.send(Command::DismissReminder(vec![id]));
    run.rows(1);
}
