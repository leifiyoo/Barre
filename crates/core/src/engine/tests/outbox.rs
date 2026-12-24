use barre_mime::{Address, Draft, DraftFile};

use super::*;
use crate::protocol::{Outgoing, Ticket, UndoSend};
use crate::store::Delay;

fn person(email: &str) -> Address {
    Address {
        name: None,
        email: email.into(),
    }
}

pub(super) fn mail(subject: &str) -> Outgoing {
    Outgoing {
        draft: Draft {
            from: person("me@example.com"),
            to: vec![person("mia@example.com")],
            bcc: vec![person("ada@example.com")],
            subject: subject.into(),
            text: "See you at ten.".into(),
            ..Draft::default()
        },
        ..Outgoing::default()
    }
}

impl Setup {
    fn sent(&self) -> Vec<(Vec<String>, String)> {
        let outbox = self.to.outbox.lock().unwrap();
        let all = outbox.sent.iter();
        all.map(|(to, raw)| (to.clone(), String::from_utf8_lossy(raw).into_owned()))
            .collect()
    }

    fn answer_sending_with(&self, error: Option<SendError>) {
        self.to.outbox.lock().unwrap().refuse = error;
    }

    pub(super) fn store(&self) -> Store {
        Store::open_with_keyring(&database(self.dir.path()), &*self.secrets)
            .unwrap()
            .0
    }

    fn on_server(&self, path: &str) -> usize {
        self.to.fake.lock().folders[path].mails.len()
    }

    /// An engine whose first sync is over, and that sends at once.
    pub(super) fn ready(&self) -> Running {
        let run = self.start();
        run.state(|state| *state == AccountState::Ready);
        run.engine.send(Command::SetSettings(Box::new(Settings {
            undo_send: UndoSend::Off,
            ..Settings::default()
        })));
        run
    }
}

impl Running {
    fn failure(&self) -> (MessageId, String) {
        self.wait("a failure", |event| match event {
            Event::Failures(failures) => failures.into_iter().next(),
            _ => None,
        })
    }

    pub(super) fn taken(&self) {
        self.wait("the mail taken over", |event| match event {
            Event::Notice(Notice::Sent(_)) => Some(()),
            Event::Notice(Notice::NotSent { reason, .. }) => panic!("{reason}"),
            _ => None,
        });
    }

    /// `None` if the engine says that it is too late.
    pub(super) fn taken_back(&self) -> Option<Ticket> {
        self.wait("an answer to undo", |event| match event {
            Event::Notice(Notice::TakenBack(ticket)) => Some(Some(ticket)),
            Event::Notice(Notice::Error(reason)) => {
                assert!(reason.contains("already on its way"), "{reason}");
                Some(None)
            }
            _ => None,
        })
    }

    fn show(&self, view: View, count: usize) -> Vec<Row> {
        self.engine.send(Command::Show(view.clone()));
        self.wait("a view", |event| match event {
            Event::Rows(shown, rows) if shown == view && rows.len() == count => Some(rows),
            _ => None,
        })
    }

    fn drafts(&self, count: usize) -> Vec<Row> {
        let mut folder = None;
        self.engine
            .send(Command::Sync(crate::protocol::AccountId(1)));
        self.wait("drafts", |event| {
            if let Event::Folders(_, folders) = event {
                let drafts =
                    |one: &crate::protocol::Folder| one.role == Some(crate::protocol::Role::Drafts);
                folder = folders.into_iter().find(drafts);
            }
            folder.as_ref().map(|_| ())
        });
        self.show(View::Folder(folder.unwrap().id), count)
    }
}

fn until(what: &str, wanted: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !wanted() {
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_mail_is_sent_and_a_copy_is_kept() {
    let setup = Setup::new(0);
    let run = setup.ready();
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    run.taken();
    until("sent", || setup.sent().len() == 1);
    let (to, raw) = setup.sent().remove(0);
    assert_eq!(to, ["mia@example.com", "ada@example.com"]);
    assert!(
        raw.contains("Subject: Visit") && !raw.contains("ada@"),
        "{raw}"
    );
    until("the copy", || setup.on_server("Sent") == 1);
    let rows = run.show(View::AllSent, 1);
    // Only the user's own copy says who got a blind copy.
    let opened = run.opened(rows[0].id);
    assert_eq!(opened.message.headers.bcc, [person("ada@example.com")]);
    run.show(View::Outbox, 0);
}

#[test]
fn it_says_so_if_no_copy_can_be_kept() {
    let setup = Setup::new(0);
    setup.to.fake.lock().folders.remove("Sent");
    let run = setup.ready();
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    run.wait("a word about it", |event| match event {
        Event::Notice(Notice::Error(what)) => what.contains("no copy").then_some(()),
        _ => None,
    });
    assert_eq!(setup.sent().len(), 1);
}

#[test]
fn undo_stops_a_mail() {
    let setup = Setup::new(0);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    let sent = run.wait("undo", |event| match event {
        Event::Undoable { sent, .. } => Some(sent),
        _ => None,
    });
    assert_eq!(sent, Some(Ticket(1)));
    run.show(View::Outbox, 1);
    run.engine.send(Command::Undo);
    assert_eq!(run.taken_back(), Some(Ticket(1)));
    run.show(View::Outbox, 0);
    assert_eq!(
        setup
            .store()
            .next_outgoing(crate::protocol::AccountId(1))
            .unwrap(),
        None
    );
}

#[test]
fn a_mail_that_waits_for_undo_is_sent_after_a_restart() {
    let setup = Setup::new(0);
    {
        let run = setup.start();
        run.state(|state| *state == AccountState::Ready);
        run.engine.send(Command::Send(Ticket(1), mail("Visit")));
        run.taken();
    }
    assert_eq!(setup.sent().len(), 0);
    {
        // The undo time is over.
        let store = setup.store();
        let next = store.next_outgoing(crate::protocol::AccountId(1)).unwrap();
        store.send_later(next.unwrap().0, 0, Delay::Server).unwrap();
    }
    let _run = setup.start();
    until("sent", || setup.sent().len() == 1);
}

#[test]
fn a_refused_recipient_is_named_and_the_mail_can_be_corrected() {
    let setup = Setup::new(0);
    let run = setup.ready();
    setup.answer_sending_with(Some(SendError::Recipient {
        address: "mia@example.com".into(),
        reason: "No such user".into(),
    }));
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    let (id, reason) = run.failure();
    assert!(reason.contains("mia@example.com") && reason.contains("No such user"));
    assert!(run.opened(id).draft);
    drop(run);
    let run = setup.start();
    assert_eq!(run.failure(), (id, reason));
    setup.answer_sending_with(None);
    run.engine.send(Command::Retry(id));
    until("sent", || setup.sent().len() == 1);
    run.show(View::Outbox, 0);
}

#[test]
fn a_mail_with_a_lost_answer_is_not_sent_again() {
    for keeps in [true, false] {
        let setup = Setup::new(0);
        let run = setup.ready();
        setup.answer_sending_with(Some(SendError::Unsure));
        setup.to.outbox.lock().unwrap().keeps = keeps;
        run.engine.send(Command::Send(Ticket(1), mail("Visit")));
        if keeps {
            run.show(View::AllSent, 1);
            run.show(View::Outbox, 0);
        } else {
            assert!(run.failure().1.contains("cannot tell"));
            run.show(View::Outbox, 1);
        }
        assert_eq!(setup.sent().len(), 1, "{keeps}");
    }
}

#[test]
fn a_mail_waits_for_the_network() {
    let setup = Setup::new(0);
    let run = setup.ready();
    setup.answer_sending_with(Some(NetError::Unreachable.into()));
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    run.taken();
    let due = || {
        setup
            .store()
            .next_outgoing(crate::protocol::AccountId(1))
            .unwrap()
    };
    until("a next try", || due().is_some_and(|(_, due)| due > 0));
    run.show(View::Outbox, 1);
    assert!(setup.store().failures().unwrap().is_empty());
}

#[test]
fn a_mail_without_a_real_recipient_is_not_taken() {
    let setup = Setup::new(0);
    let run = setup.ready();
    for (to, says) in [(vec![], "recipient"), (vec![person("mia")], "mia")] {
        let mut mail = mail("Visit");
        mail.draft.bcc = Vec::new();
        mail.draft.to = to;
        run.engine.send(Command::Send(Ticket(7), mail));
        let reason = run.wait("a refusal", |event| match event {
            Event::Notice(Notice::NotSent { ticket, reason }) => {
                assert_eq!(ticket, Ticket(7));
                Some(reason)
            }
            _ => None,
        });
        assert!(reason.contains(says), "{reason}");
    }
}

#[test]
fn each_save_of_a_composer_replaces_the_one_before() {
    let setup = Setup::new(0);
    let run = setup.ready();
    let mut first = mail("Old draft");
    first.draft.files = vec![DraftFile {
        name: "plan.txt".into(),
        mime: "text/plain".into(),
        bytes: b"ten o'clock".to_vec(),
    }];
    run.engine.send(Command::SaveDraft(first));
    let old = run.drafts(1)[0].id;
    let part = run.opened(old).message.attachments[0].part;
    // It is opened again, and the composer saves as the user types.
    for subject in ["One", "Two", "Three"] {
        let mut mail = mail(subject);
        mail.draft.to = vec![person("mia@example.com"), person("jon")];
        mail.parts = vec![(old, part)];
        mail.replaces = Some(old);
        mail.writing = Some(Ticket(3));
        run.engine.send(Command::SaveDraft(mail));
    }
    let rows = run.wait("the last save", |event| match event {
        Event::Rows(_, rows) if rows.iter().any(|row| row.subject == "Three") => Some(rows),
        _ => None,
    });
    assert_eq!(rows.len(), 1);
    let opened = run.opened(rows[0].id);
    assert!(opened.draft);
    // What cannot be sent yet is not lost.
    assert_eq!(opened.message.headers.to[1].email, "jon");
    assert_eq!(opened.message.headers.bcc[0].email, "ada@example.com");
    assert_eq!(opened.message.attachments[0].name, "plan.txt");
    // Sending it takes the draft away.
    let mut last = mail("Three");
    last.writing = Some(Ticket(3));
    run.engine.send(Command::Send(Ticket(4), last));
    until("sent", || setup.sent().len() == 1);
    run.drafts(0);
}

#[test]
fn the_last_draft_is_saved_when_barre_ends() {
    let setup = Setup::new(0);
    let run = setup.ready();
    run.engine.send(Command::SaveDraft(mail("Last words")));
    run.engine.finish();
    drop(run);
    let store = setup.store();
    let folders = store.folders(crate::protocol::AccountId(1)).unwrap();
    let is_drafts =
        |one: &&crate::protocol::Folder| one.role == Some(crate::protocol::Role::Drafts);
    let drafts = folders.iter().find(is_drafts).unwrap().id;
    let rows = store.rows(&View::Folder(drafts), 10, 0).unwrap();
    assert_eq!(rows.len(), 1);
}

#[test]
fn a_draft_without_a_sender_goes_to_no_provider() {
    let setup = Setup::new(0);
    let run = setup.ready();
    for (place, from) in ["", "old@example.com"].into_iter().enumerate() {
        let mut mail = mail("Whose?");
        mail.draft.from = person(from);
        run.engine.send(Command::SaveDraft(mail));
        let id = run.drafts(place + 1)[0].id;
        // None of the user's addresses, so they have to choose one.
        let from = run.opened(id).message.headers.from;
        assert_ne!(from[0].email, "me@example.com");
    }
    let next = setup.store().next_change_at(crate::protocol::AccountId(1));
    assert_eq!(next.unwrap(), None);
}

/// The server may be busy for a while, but not forever. Without a network Barre
/// just waits.
#[test]
fn a_mail_is_tried_again_until_the_server_had_enough_time() {
    for (error, gives_up) in [
        (SendError::Later("Come back later.".into()), true),
        (SendError::Net(NetError::Unreachable), false),
    ] {
        let setup = Setup::new(0);
        let run = setup.ready();
        setup.answer_sending_with(Some(error));
        run.engine.send(Command::Send(Ticket(1), mail("Patience")));
        run.taken();
        let store = setup.store();
        let waits = || {
            let next = store.next_outgoing(crate::protocol::AccountId(1)).unwrap();
            next.filter(|(_, due)| *due > crate::sync::changes::now())
        };
        until("it waits for the next try", || waits().is_some());
        let (id, _) = waits().unwrap();
        // The network does not count.
        for _ in 0..8 {
            store.send_later(id, 0, Delay::Network).unwrap();
        }
        for _ in 0..if gives_up { 8 } else { 0 } {
            store.send_later(id, 0, Delay::Server).unwrap();
        }
        // Another mail wakes the outbox.
        run.engine.send(Command::Send(Ticket(2), mail("Wake up")));
        if gives_up {
            let (failed, reason) = run.failure();
            assert_eq!(failed, id);
            assert!(reason.contains("Come back later."), "{reason}");
        } else {
            until("it waits again", || waits().is_some());
            assert_eq!(store.failures().unwrap(), []);
        }
    }
}

/// A folder that the server does not let us read is no reason to leave the
/// user without an answer.
#[test]
fn an_unsure_mail_is_settled_even_if_a_folder_cannot_be_read() {
    for folder in ["select Archive", "select Sent"] {
        let setup = Setup::new(0);
        setup.to.fake.lock().refuse = Some(folder.into());
        let run = setup.ready();
        setup.answer_sending_with(Some(SendError::Unsure));
        run.engine.send(Command::Send(Ticket(1), mail("Visit")));
        assert!(run.failure().1.contains("cannot tell"), "{folder}");
    }
}

#[test]
fn closing_barre_waits_for_a_mail_that_is_on_its_way() {
    let setup = Setup::new(0);
    let run = setup.ready();
    setup.to.outbox.lock().unwrap().slow = [Duration::ZERO, Duration::from_millis(600)];
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    run.taken();
    drop(run);
    assert_eq!(setup.sent().len(), 1);
    let rows = setup.store().rows(&View::AllSent, 10, 0).unwrap();
    assert_eq!(rows.len(), 1);
}

/// The server never answered, so it is clear that it has nothing.
#[test]
fn a_mail_that_never_got_to_the_server_is_sent_after_a_restart() {
    let setup = Setup::new(0);
    let run = setup.ready();
    setup.to.outbox.lock().unwrap().slow[0] = Duration::from_secs(60);
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    run.taken();
    let start = Instant::now();
    drop(run);
    assert!(start.elapsed() < Duration::from_secs(8));
    assert_eq!(setup.sent().len(), 0);
    setup.to.outbox.lock().unwrap().slow[0] = Duration::ZERO;
    let _run = setup.start();
    until("sent", || setup.sent().len() == 1);
}

#[test]
fn a_mail_goes_out_as_soon_as_the_network_is_back() {
    let setup = Setup::new(0);
    {
        let run = setup.ready();
        setup.answer_sending_with(Some(NetError::Unreachable.into()));
        run.engine.send(Command::Send(Ticket(1), mail("Visit")));
        run.taken();
        let store = setup.store();
        let next = || store.next_outgoing(crate::protocol::AccountId(1)).unwrap();
        until("a next try", || next().is_some_and(|(_, due)| due > 0));
    }
    setup.answer_sending_with(None);
    let _run = setup.start();
    // Not after the half minute that it had to wait.
    until("sent", || setup.sent().len() == 1);
}

/// iCloud wants the name before the @ here and the whole address there.
#[test]
fn each_server_gets_the_name_that_it_wants() {
    let setup = Setup::with_user(1, Some("me"));
    let run = setup.ready();
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    until("sent", || setup.sent().len() == 1);
    assert_eq!(setup.to.users.lock().unwrap()[0], "me");
    assert_eq!(setup.to.outbox.lock().unwrap().users, ["mia-login"]);
}

#[test]
fn a_changed_certificate_for_sending_also_waits_for_the_user() {
    let setup = Setup::new(1);
    let run = setup.ready();
    let changed = NetError::CertificateChanged {
        fingerprint: [7; 32],
    };
    setup.answer_sending_with(Some(changed.into()));
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    let account = run.state(|state| matches!(state, AccountState::CertificateChanged { .. }));
    setup.answer_sending_with(None);
    run.engine
        .send(Command::TrustCertificate(account.id, [7; 32]));
    until("sent", || setup.sent().len() == 1);
    let pins = setup.to.outbox.lock().unwrap().pins.clone();
    assert_eq!(pins, [None, Some([7; 32])]);
}

/// The server for sending can be the same host with another certificate.
#[test]
fn a_certificate_counts_only_for_its_port() {
    let setup = Setup::new(1);
    // Turns the time for undo off.
    drop(setup.ready());
    setup.refuse(Some(NetError::CertificateChanged {
        fingerprint: [7; 32],
    }));
    let run = setup.start();
    let account = run.state(|state| matches!(state, AccountState::CertificateChanged { .. }));
    setup.refuse(None);
    run.engine
        .send(Command::TrustCertificate(account.id, [7; 32]));
    run.state(|state| *state == AccountState::Ready);
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    until("sent", || setup.sent().len() == 1);
    assert_eq!(setup.to.outbox.lock().unwrap().pins, [None]);
}
