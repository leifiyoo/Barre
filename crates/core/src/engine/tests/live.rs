use super::*;
use crate::protocol::{Outgoing, Ticket};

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
    assert!(other.exists());
    drop(run);
    assert!(setup.store().accounts().unwrap().is_empty());
}

/// Such as after the keyring lost the key.
#[test]
fn a_database_that_does_not_open_can_be_deleted() {
    let setup = Setup::new(3);
    setup.secrets.delete("database-key").unwrap();
    let run = setup.start();
    assert!(run.error().contains("key"));
    run.engine
        .send(Command::Send(Ticket(4), Outgoing::default()));
    run.wait("the mail comes back", |event| match event {
        Event::Notice(Notice::NotSent { ticket, .. }) => (ticket == Ticket(4)).then_some(()),
        _ => None,
    });
    run.engine.send(Command::DeleteAllData);
    run.no_accounts();
}
