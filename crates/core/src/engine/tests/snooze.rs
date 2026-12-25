use super::*;
use crate::sync::now;

impl Running {
    pub(super) fn new_mail(&self) -> Vec<crate::notify::Announcement> {
        self.wait("a notification", |event| match event {
            Event::NewMail(new) => Some(new),
            _ => None,
        })
    }

    fn snooze(&self, id: MessageId, until: i64) {
        self.engine.send(Command::Snooze {
            ids: vec![id],
            until,
        });
    }
}

#[test]
fn a_snoozed_mail_leaves_the_list_and_undo_brings_it_back() {
    let setup = Setup::new(2);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let rows = run.rows(2);
    run.snooze(rows[0].id, now() + 3600);
    assert_eq!(run.rows(1)[0].id, rows[1].id);
    run.engine.send(Command::Undo);
    run.rows(2);
}

#[test]
fn a_mail_wakes_at_its_time_unread() {
    let setup = Setup::new(2);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let rows = run.rows(2);
    run.engine.send(Command::Set {
        ids: vec![rows[1].id],
        flag: crate::protocol::Flag::Seen,
        on: true,
    });
    run.snooze(rows[1].id, now() + 1);
    run.rows(1);
    assert_eq!(run.new_mail()[0].open, Some(rows[1].id));
    run.engine.send(Command::Show(View::AllInboxes));
    let back = run.rows(2);
    // Where it is in the list is tested with the store.
    assert!(back.iter().any(|row| row.id == rows[1].id && row.unread));
}

#[test]
fn what_fell_due_while_barre_was_closed_wakes_at_the_start() {
    let setup = Setup::new(2);
    let oldest = {
        let run = setup.start();
        run.state(|state| *state == AccountState::Ready);
        run.rows(2)[1].id
    };
    setup.store().snooze(&[oldest], now() - 60).unwrap();
    let run = setup.start();
    assert_eq!(run.new_mail()[0].open, Some(oldest));
}
