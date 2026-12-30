use super::outbox::mail;
use super::*;
use crate::lock;
use crate::lock::tests::secret;
use crate::protocol::{Outgoing, Ticket, UndoSend};

impl Running {
    fn no_accounts(&self) {
        self.wait("no accounts", |event| match event {
            Event::Accounts(accounts) => accounts.is_empty().then_some(()),
            _ => None,
        });
    }
}

#[test]
fn deleting_all_data_leaves_an_empty_barre() {
    let setup = Setup::new(3);
    let run = setup.start();
    run.engine.send(Command::SetSettings(Box::new(Settings {
        theme: ThemeChoice::Dark,
        ..Settings::default()
    })));
    run.rows(3);
    let other = setup.dir.path().join("not ours.txt");
    std::fs::write(&other, "keep").unwrap();
    let taken_out = setup.dir.path().join("open").join("one");
    std::fs::create_dir_all(&taken_out).unwrap();
    std::fs::write(taken_out.join("a.txt"), "secret").unwrap();
    let key = setup.secrets.get("database-key").unwrap().unwrap();
    run.engine.send(Command::DeleteAllData);
    let settings = run.wait("new settings", |event| match event {
        Event::Settings(settings) if settings.theme == ThemeChoice::System => Some(*settings),
        _ => None,
    });
    assert_eq!(settings, Settings::default());
    run.no_accounts();
    assert_eq!(setup.to.open.load(Ordering::SeqCst), 0);
    assert_ne!(setup.secrets.get("database-key").unwrap().unwrap(), key);
    let mail = std::fs::read_dir(setup.dir.path().join("mail")).unwrap();
    assert_eq!(mail.count(), 0);
    assert!(other.exists() && !taken_out.exists());
    drop(run);
    assert!(setup.store().accounts().unwrap().is_empty());
}

/// Such as after the keyring lost the key.
#[test]
fn a_database_that_does_not_open_can_be_deleted() {
    let setup = Setup::new(3);
    setup.secrets.delete("database-key").unwrap();
    let run = setup.start();
    assert!(run.cannot_open().contains("key"));
    run.engine
        .send(Command::Send(Ticket(4), Outgoing::default()));
    run.wait("the mail comes back", |event| match event {
        Event::Notice(Notice::NotSent { ticket, .. }) => (ticket == Ticket(4)).then_some(()),
        _ => None,
    });
    run.engine.send(Command::DeleteAllData);
    run.no_accounts();
}

impl Setup {
    /// Mail behind a passphrase.
    fn protected(count: u32) -> Self {
        let setup = Self::new(count);
        let key = lock::load_or_create_db_key(&*setup.secrets, true).unwrap();
        let cost = lock::tests::CHEAP;
        lock::set_passphrase(&*setup.secrets, &key, &secret("the right one"), cost).unwrap();
        setup
    }
}

impl Running {
    fn locked(&self) {
        self.wait("locked", |event| {
            matches!(event, Event::Locked).then_some(())
        });
    }

    fn unlock(&self) {
        let right = secret("the right one");
        self.engine.send(Command::Unlock(right));
        self.wait("unlocked", |event| {
            // Mail that came first would be dropped by the window.
            assert!(!matches!(event, Event::Rows(..) | Event::Accounts(_)));
            matches!(event, Event::Unlocked).then_some(())
        });
    }
}

/// The window can lock while the engine still tries to open the mail.
#[test]
fn a_passphrase_is_answered_also_if_the_mail_cannot_be_opened() {
    let setup = Setup::protected(1);
    std::fs::write(database(setup.dir.path()), [7; 8192]).unwrap();
    let run = setup.start();
    run.locked();
    for _ in 0..2 {
        run.unlock();
        assert!(run.cannot_open().contains("damaged"));
    }
}

#[test]
fn a_passphrase_is_asked_for_at_the_next_start() {
    let setup = Setup::new(2);
    let run = setup.start();
    run.rows(2);
    let set = Command::SetPassphrase(secret("the right one"));
    run.engine.send(set);
    let on = |event| match event {
        Event::Settings(settings) => Some(settings.app_lock),
        _ => None,
    };
    assert!(run.wait("settings", on));
    // Only the passphrase itself turns it off.
    run.engine.send(Command::SetSettings(Box::default()));
    assert!(run.wait("settings", on));
    drop(run);

    let run = setup.start();
    run.locked();
    run.engine.send(Command::Unlock(secret("wrong")));
    let wait = run.wait("an answer", |event| match event {
        Event::Notice(Notice::UnlockFailed { wait, .. }) => Some(wait),
        _ => None,
    });
    assert_eq!(wait, 0);
    run.unlock();
    assert!(run.wait("settings", on));
    run.rows(2);
    let off = |word| Command::RemovePassphrase(secret(word));
    run.engine.send(off("wrong"));
    run.wait("an answer", |event| {
        matches!(event, Event::Notice(Notice::UnlockFailed { .. })).then_some(())
    });
    run.engine.send(off("the right one"));
    assert!(!run.wait("settings", on));
    drop(run);
    setup.start().rows(2);
}

#[test]
fn locking_closes_the_database_and_ends_every_task() {
    let setup = Setup::protected(2);
    let run = setup.start();
    run.locked();
    assert_eq!(setup.to.open.load(Ordering::SeqCst), 0);
    run.unlock();
    run.rows(2);
    run.engine.send(Command::Lock);
    run.locked();
    // Lock hides the UI immediately, before the queued shutdown completes.
    // A late command gets nothing out of it.
    setup.to.fake.deliver("INBOX", raw(3));
    run.engine.send(Command::Show(View::AllInboxes));
    run.engine.send(Command::Unlock(secret("wrong")));
    run.wait("an answer", |event| {
        assert!(!matches!(event, Event::Rows(..) | Event::Accounts(_)));
        matches!(event, Event::Notice(Notice::UnlockFailed { .. })).then_some(())
    });
    // The failed unlock is processed only after shutdown. On Unix a rename
    // succeeds even while SQLite is open, so the rename is not a barrier.
    // Nothing holds the file any more, so Windows lets it be renamed.
    let (file, moved) = (database(setup.dir.path()), setup.dir.path().join("moved"));
    let end = Instant::now() + Duration::from_secs(5);
    while std::fs::rename(&file, &moved).is_err() {
        assert!(Instant::now() < end, "the database stays open");
        std::thread::sleep(Duration::from_millis(5));
    }
    std::fs::rename(&moved, &file).unwrap();
    assert_eq!(setup.to.open.load(Ordering::SeqCst), 0);
    run.unlock();
    run.rows(3);
}

#[test]
fn a_mail_on_its_way_still_goes_out_after_locking() {
    let setup = Setup::protected(1);
    setup.to.outbox.lock().unwrap().slow = [Duration::ZERO, Duration::from_millis(400)];
    let run = setup.start();
    run.locked();
    run.unlock();
    run.engine.send(Command::SetSettings(Box::new(Settings {
        undo_send: UndoSend::Off,
        ..Settings::default()
    })));
    run.engine.send(Command::Send(Ticket(1), mail("Lunch")));
    let end = Instant::now() + Duration::from_secs(30);
    while setup.to.outbox.lock().unwrap().pins.is_empty() {
        assert!(Instant::now() < end, "nothing is sent");
        std::thread::sleep(Duration::from_millis(2));
    }
    run.engine.send(Command::Lock);
    run.locked();
    run.unlock();
    assert_eq!(setup.to.outbox.lock().unwrap().sent.len(), 1);
}

#[test]
fn without_a_passphrase_nothing_locks() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.rows(1);
    run.engine.send(Command::Lock);
    setup.to.fake.deliver("INBOX", raw(2));
    run.wait("a new mail", |event| {
        assert!(!matches!(event, Event::Locked));
        matches!(event, Event::Rows(_, rows) if rows.len() == 2).then_some(())
    });
}

#[test]
fn who_forgot_the_passphrase_can_start_over() {
    let setup = Setup::protected(1);
    let run = setup.start();
    run.locked();
    run.engine.send(Command::DeleteAllData);
    run.wait("a new start", |event| {
        assert!(!matches!(event, Event::Unlocked));
        matches!(event, Event::StartedOver).then_some(())
    });
    run.no_accounts();
    assert!(!lock::is_locked(&*setup.secrets).unwrap());
}

/// "Wrong" would be a lie, and next to it is a button that deletes everything.
#[test]
fn a_passphrase_given_too_early_is_not_called_wrong() {
    let setup = Setup::protected(1);
    let run = setup.start();
    run.locked();
    let answer = || {
        run.wait("an answer", |event| match event {
            Event::Notice(Notice::UnlockFailed { wait, checked }) => Some((wait, checked)),
            _ => None,
        })
    };
    let mut last = (0, true);
    for _ in 0..7 {
        assert!(last.1);
        run.engine.send(Command::Unlock(secret("wrong")));
        last = answer();
        if last.0 > 0 {
            break;
        }
    }
    run.engine.send(Command::Unlock(secret("the right one")));
    let (wait, checked) = answer();
    assert!(wait > 0 && !checked);
}

/// The window covers itself before it knows whether the engine can lock.
#[test]
fn without_a_passphrase_a_lock_is_answered_with_the_mail() {
    let setup = Setup::new(2);
    let run = setup.start();
    run.rows(2);
    run.engine.send(Command::Lock);
    run.wait("unlocked", |event| {
        assert!(!matches!(event, Event::Locked));
        matches!(event, Event::Unlocked).then_some(())
    });
    run.wait("accounts", |event| {
        matches!(event, Event::Accounts(all) if !all.is_empty()).then_some(())
    });
    run.rows(2);
}
