use barre_core::mime::{Address, Draft};
use barre_core::protocol::{
    AccountState, Command, Engine, Event, Flag, MessageId, Notice, Outgoing, Role, Row, Ticket,
    View,
};

use super::fixtures::{ICLOUD, folder};
use super::*;

const NOW: i64 = 1_798_000_000;

fn events(engine: &DemoEngine) -> Vec<Event> {
    std::iter::from_fn(|| engine.events().try_recv().ok()).collect()
}

/// Sends a command and returns the rows of the view shown last.
fn rows(engine: &DemoEngine, command: Command) -> Vec<Row> {
    engine.send(command);
    events(engine)
        .into_iter()
        .filter_map(|event| match event {
            Event::Rows(_, rows) => Some(rows),
            _ => None,
        })
        .next_back()
        .expect("no rows were sent")
}

fn engine(state: DemoState) -> DemoEngine {
    let engine = DemoEngine::new(state, NOW, None);
    events(&engine);
    engine
}

#[test]
fn show_all_inboxes_returns_flagged_rows_first_then_newest() {
    let rows = rows(&engine(DemoState::Normal), Command::Show(View::AllInboxes));
    assert!(rows.len() > 10);
    assert!(rows.is_sorted_by_key(|row| (!row.flagged, -row.date)));
    assert_eq!(rows[0].subject, "Train tickets");
    assert_eq!(rows[1].from, "Mia Berger");
    assert!(rows[1].unread && rows[1].attachments);
}

#[test]
fn archive_removes_the_row_and_undo_restores_it() {
    let engine = engine(DemoState::Normal);
    let before = rows(&engine, Command::Show(View::AllInboxes));
    let id = before[1].id;
    engine.send(Command::Archive(vec![id]));
    let events = events(&engine);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Undoable { what, .. } if what == "Archived"))
    );
    let after = rows(&engine, Command::Show(View::AllInboxes));
    assert!(after.iter().all(|row| row.id != id));
    let archive = View::Folder(folder(ICLOUD, Role::Archive));
    assert!(
        rows(&engine, Command::Show(archive))
            .iter()
            .any(|row| row.id == id)
    );
    engine.send(Command::Undo);
    assert_eq!(rows(&engine, Command::Show(View::AllInboxes)), before);
}

/// `Open` alone changes nothing: the app waits for the delay the user chose.
#[test]
fn a_row_is_read_after_seen_is_set_not_after_open() {
    let engine = engine(DemoState::Normal);
    let id = rows(&engine, Command::Show(View::AllInboxes))[1].id;
    engine.send(Command::Open(id));
    assert!(
        events(&engine)
            .iter()
            .any(|event| matches!(event, Event::Opened(opened, _) if *opened == id))
    );
    assert!(rows(&engine, Command::Show(View::AllInboxes))[1].unread);
    let seen = Command::Set {
        ids: vec![id],
        flag: Flag::Seen,
        on: true,
    };
    assert!(!rows(&engine, seen)[1].unread);
}

#[test]
fn search_finds_words_in_subject_sender_and_text() {
    let engine = engine(DemoState::Normal);
    for (words, subject) in [
        ("INVOICE", "Invoice 2041"),
        ("yuki", "Address in Kyoto"),
        ("thermos", "Packing list"),
    ] {
        let found = rows(&engine, Command::Show(View::Search(words.into())));
        assert_eq!(found[0].subject, subject);
    }
    assert!(rows(&engine, Command::Show(View::Search("zebra".into()))).is_empty());
}

#[test]
fn images_arrive_only_when_asked_for() {
    let engine = engine(DemoState::Normal);
    let letter = rows(&engine, Command::Show(View::Search("gardens".into())))[0].id;
    let is_image = |event: &Event| matches!(event, Event::Image(..));
    engine.send(Command::Open(letter));
    assert!(!events(&engine).iter().any(is_image));
    engine.send(Command::LoadImages(letter));
    assert_eq!(
        events(&engine)
            .iter()
            .filter(|event| is_image(event))
            .count(),
        3
    );
}

#[test]
fn deleting_from_the_trash_is_final() {
    let engine = engine(DemoState::Normal);
    let id = rows(&engine, Command::Show(View::AllInboxes))[0].id;
    engine.send(Command::Delete(vec![id]));
    let trash = View::Folder(folder(ICLOUD, Role::Trash));
    assert_eq!(rows(&engine, Command::Show(trash.clone())).len(), 1);
    engine.send(Command::Delete(vec![id]));
    assert!(rows(&engine, Command::Show(trash)).is_empty());
}

#[test]
fn every_state_shows_what_it_is_named_after() {
    let start = |state| events(&DemoEngine::new(state, NOW, None));
    let has =
        |state, wanted: fn(&Event) -> bool| assert!(start(state).iter().any(wanted), "{state:?}");
    has(DemoState::Offline, |event| {
        matches!(event, Event::Notice(Notice::Offline))
    });
    has(
        DemoState::SendFailed,
        |event| matches!(event, Event::Failures(failures) if !failures.is_empty()),
    );
    let account = |event: &Event, wanted: fn(&AccountState) -> bool| matches!(event, Event::Accounts(all) if all.iter().any(|account| wanted(&account.state)));
    for (state, wanted) in [
        (
            DemoState::FirstSync,
            (|s| matches!(s, AccountState::FirstSync)) as fn(&AccountState) -> bool,
        ),
        (DemoState::SignInExpired, |s| {
            matches!(s, AccountState::SignInExpired)
        }),
        (DemoState::MailboxFull, |s| {
            matches!(s, AccountState::MailboxFull(_))
        }),
        (DemoState::CertificateChanged, |s| {
            matches!(s, AccountState::CertificateChanged { .. })
        }),
    ] {
        assert!(
            start(state).iter().any(|event| account(event, wanted)),
            "{state:?}"
        );
    }
    assert!(rows(&engine(DemoState::Empty), Command::Show(View::AllInboxes)).is_empty());
    assert_eq!(
        rows(&engine(DemoState::SendFailed), Command::Show(View::Outbox)).len(),
        1
    );
    assert_eq!(
        rows(&engine(DemoState::Many), Command::Show(View::AllInboxes)).len(),
        100_000
    );
}

#[test]
fn unknown_ids_change_nothing() {
    let engine = engine(DemoState::Normal);
    let ghost = MessageId(-5);
    engine.send(Command::Open(ghost));
    engine.send(Command::Archive(vec![ghost]));
    engine.send(Command::LoadImages(ghost));
    engine.send(Command::Undo);
    assert!(
        events(&engine)
            .iter()
            .all(|event| !matches!(event, Event::Opened(..)))
    );
}

fn outgoing(subject: &str) -> Outgoing {
    Outgoing {
        draft: Draft {
            from: Address {
                name: None,
                email: "me@example.com".into(),
            },
            subject: subject.into(),
            ..Draft::default()
        },
        ..Outgoing::default()
    }
}

#[test]
fn a_saved_draft_replaces_the_one_before() {
    let engine = engine(DemoState::Normal);
    let drafts = View::Folder(folder(ICLOUD, Role::Drafts));
    let before = rows(&engine, Command::Show(drafts.clone())).len();
    let first = rows(&engine, Command::SaveDraft(outgoing("One")));
    assert_eq!(first.len(), before + 1);
    let id = first.iter().find(|row| row.subject == "One").unwrap().id;
    let second = rows(
        &engine,
        Command::SaveDraft(Outgoing {
            replaces: Some(id),
            ..outgoing("Two")
        }),
    );
    assert_eq!(second.len(), before + 1);
    assert!(second.iter().all(|row| row.subject != "One"));

    // Sending it empties the folder, and undo brings it back.
    let id = second.iter().find(|row| row.subject == "Two").unwrap().id;
    let sent = Outgoing {
        replaces: Some(id),
        ..outgoing("Two")
    };
    assert_eq!(rows(&engine, Command::Send(Ticket(1), sent)).len(), before);
    assert_eq!(rows(&engine, Command::Undo).len(), before + 1);
}

#[test]
fn a_forwarded_message_takes_its_files_along() {
    let engine = engine(DemoState::Normal);
    let all = rows(&engine, Command::Show(View::AllInboxes));
    let source = all.iter().find(|row| row.attachments).unwrap().id;
    let mail = Outgoing {
        parts: vec![(source, 2)],
        ..outgoing("Fwd")
    };
    engine.send(Command::Send(Ticket(1), mail));
    let sent = rows(&engine, Command::Show(View::AllSent));
    assert!(
        sent.iter()
            .any(|row| row.subject == "Fwd" && row.attachments)
    );
}
