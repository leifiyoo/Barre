use super::*;
use crate::protocol::{Flag, Role};

impl Running {
    fn undoable(&self) -> String {
        self.wait("undo", |event| match event {
            Event::Undoable { what, .. } => Some(what),
            _ => None,
        })
    }
}

/// Waits until the server looks as wanted.
fn until(setup: &Setup, what: &str, wanted: impl Fn(&Setup) -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !wanted(setup) {
        assert!(Instant::now() < end, "the server never had: {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn count(setup: &Setup, path: &str) -> usize {
    setup.to.fake.lock().folders[path].mails.len()
}

#[test]
fn archive_and_undo_reach_the_server() {
    let setup = Setup::new(2);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let rows = run.rows(2);
    run.engine.send(Command::Archive(vec![rows[0].id]));
    assert_eq!(run.undoable(), "Archived");
    assert_eq!(run.rows(1)[0].subject, "mail 1");
    until(&setup, "the archived mail", |setup| {
        count(setup, "Archive") == 1
    });
    run.engine.send(Command::Undo);
    run.rows(2);
    until(&setup, "the mail back", |setup| count(setup, "INBOX") == 2);
}

#[test]
fn reading_and_deleting_work_without_a_connection() {
    let setup = Setup::new(2);
    let rows = {
        let run = setup.start();
        run.state(|state| *state == AccountState::Ready);
        run.rows(2)
    };
    setup.refuse(Some(NetError::Unreachable));
    {
        let run = setup.start();
        run.rows(2);
        run.engine.send(Command::Set {
            ids: vec![rows[1].id],
            flag: Flag::Seen,
            on: true,
        });
        run.engine.send(Command::Delete(vec![rows[0].id]));
        assert!(!run.rows(1)[0].unread);
    }
    assert_eq!(count(&setup, "INBOX"), 2);
    setup.refuse(None);
    let run = setup.start();
    until(&setup, "both changes", |setup| {
        let server = setup.to.fake.lock();
        server.folders["Trash"].mails.len() == 1 && server.folders["INBOX"].mails[&1].flags.seen
    });
    assert!(!run.rows(1)[0].unread);
}

#[test]
fn deleting_in_the_trash_is_for_good() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let id = run.rows(1)[0].id;
    run.engine.send(Command::Delete(vec![id]));
    until(&setup, "the mail in the trash", |setup| {
        count(setup, "Trash") == 1
    });
    let trash = run.wait("folders", |event| match event {
        Event::Folders(_, folders) => folders
            .into_iter()
            .find(|folder| folder.role == Some(Role::Trash)),
        _ => None,
    });
    run.engine.send(Command::Show(View::Folder(trash.id)));
    run.rows(1);
    run.engine.send(Command::Delete(vec![id]));
    run.rows(0);
    until(&setup, "an empty trash", |setup| count(setup, "Trash") == 0);
}

#[test]
fn reading_all_reaches_the_server() {
    let setup = Setup::new(2);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let inbox = run.wait("folders", |event| match event {
        Event::Folders(_, folders) => folders
            .into_iter()
            .find(|folder| folder.role == Some(Role::Inbox)),
        _ => None,
    });
    run.rows(2);
    run.engine.send(Command::ReadAll(vec![inbox.id]));
    until(&setup, "all mail read", |setup| {
        let server = setup.to.fake.lock();
        server.folders["INBOX"]
            .mails
            .values()
            .all(|mail| mail.flags.seen)
    });
}

#[test]
fn a_search_never_deletes_for_good() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let id = run.rows(1)[0].id;
    run.engine.send(Command::Delete(vec![id]));
    until(&setup, "the mail in the trash", |setup| {
        count(setup, "Trash") == 1
    });
    run.engine.send(Command::Show(View::AllInboxes));
    run.rows(0);
    run.engine.send(Command::Delete(vec![id]));
    run.engine.send(Command::Show(View::AllTrash));
    assert_eq!(run.rows(1)[0].id, id);
    assert_eq!(count(&setup, "Trash"), 1);
}

#[test]
fn moving_to_the_trash_never_deletes_for_good() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let id = run.rows(1)[0].id;
    run.engine.send(Command::Trash(vec![id]));
    until(&setup, "the mail in the trash", |setup| {
        count(setup, "Trash") == 1
    });
    run.engine.send(Command::Show(View::AllTrash));
    run.rows(1);
    run.engine.send(Command::Trash(vec![id]));
    run.engine.send(Command::Show(View::AllInboxes));
    run.rows(0);
    run.engine.send(Command::Show(View::AllTrash));
    run.rows(1);
    assert_eq!(count(&setup, "Trash"), 1);
}

#[test]
fn a_refusal_is_told_and_the_message_comes_back() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let id = run.rows(1)[0].id;
    setup.to.fake.lock().refuse = Some("move".into());
    run.engine.send(Command::Archive(vec![id]));
    run.rows(0);
    assert!(run.error().contains("not today"));
    run.rows(1);
}
