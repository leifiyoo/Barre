use barre_mime::Headers;

use super::messages::{NOW, address, mailbox, new};
use super::*;
use crate::protocol::{AccountId, FolderId, MessageId, Role, View};
use crate::store::{Change, Copy, People, Target};

fn write(store: &mut Store, account: AccountId, subject: &str) -> MessageId {
    let headers = Headers {
        message_id: Some(format!("{subject}@me.example")),
        from: vec![address("me@example.com")],
        subject: subject.into(),
        ..Headers::default()
    };
    let people = People {
        to: vec![address("mia@example.com")],
        bcc: vec![address("ada@example.com")],
        ..People::default()
    };
    store
        .add_written(account, &headers, 100, &people, NOW)
        .unwrap()
}

fn send(store: &mut Store, account: AccountId, subject: &str) -> MessageId {
    let id = write(store, account, subject);
    store.queue(id, "me@example.com", NOW, None, None).unwrap();
    id
}

#[test]
fn a_failed_reminder_write_does_not_queue_the_mail() {
    let (_dir, mut store, account, _) = with_drafts();
    let id = write(&mut store, account, "Later");
    store
        .db
        .execute_batch(
            "CREATE TEMP TRIGGER fail_reminder BEFORE INSERT ON followup BEGIN
            SELECT RAISE(ABORT, 'test write failure'); END",
        )
        .unwrap();
    let schedule = |store: &mut Store| {
        store.queue_with(
            id,
            "me@example.com",
            NOW,
            None,
            None,
            SendOptions {
                planned: true,
                remind: Some(2),
            },
        )
    };
    assert!(schedule(&mut store).is_err());
    assert_eq!(store.next_outgoing(account).unwrap(), None);
    assert!(store.planned().unwrap().is_empty());

    store
        .db
        .execute_batch("DROP TRIGGER fail_reminder")
        .unwrap();
    schedule(&mut store).unwrap();
    assert_eq!(store.next_outgoing(account).unwrap(), Some((id, NOW)));
    assert_eq!(store.planned().unwrap(), [(id, NOW)]);
}

fn subjects(store: &Store, view: &View) -> Vec<String> {
    let rows = store.rows(view, 10, 0).unwrap();
    rows.into_iter().map(|row| row.subject).collect()
}

/// A mailbox with a folder for drafts. Returns inbox, drafts and sent.
fn with_drafts() -> (tempfile::TempDir, Store, AccountId, [FolderId; 3]) {
    let (dir, mut store, account, [inbox, _, sent, ..]) = mailbox();
    let mut folders: Vec<_> = store.places(account).unwrap();
    folders.retain(|place| place.path != "Bills");
    let role = |path: &str| match path {
        "INBOX" => barre_net::Role::Inbox,
        "Sent" => barre_net::Role::Sent,
        "Spam" => barre_net::Role::Spam,
        _ => barre_net::Role::Archive,
    };
    let mut remote: Vec<_> = folders
        .iter()
        .map(|place| super::accounts::remote(&place.path, Some(role(&place.path))))
        .collect();
    remote.push(super::accounts::remote(
        "Drafts",
        Some(barre_net::Role::Drafts),
    ));
    store.set_folders(account, &remote).unwrap();
    let places = store.places(account).unwrap();
    let drafts = places
        .iter()
        .find(|place| place.path == "Drafts")
        .unwrap()
        .id;
    (dir, store, account, [inbox, drafts, sent])
}

#[test]
fn a_sent_mail_moves_from_the_outbox_to_the_sent_folder() {
    let (_dir, mut store, account, [inbox, _, sent]) = with_drafts();
    let asked = store.upsert_headers(inbox, &[new(1, "Question")]).unwrap();
    let id = write(&mut store, account, "Answer");
    let answers = Some("1@example.com");
    store
        .queue(id, "me@example.com", NOW, None, answers)
        .unwrap();
    assert_eq!(subjects(&store, &View::Outbox), ["Answer"]);
    assert_eq!(store.next_outgoing(account).unwrap(), Some((id, NOW)));
    let envelope = store.begin_sending(id).unwrap().unwrap();
    assert_eq!(envelope.from, "me@example.com");
    assert_eq!(envelope.people.bcc[0].email, "ada@example.com");
    assert_eq!(store.next_outgoing(account).unwrap(), None);
    assert!(!store.take_back(id).unwrap());
    store.sent(id, Copy::Ours).unwrap();
    assert_eq!(subjects(&store, &View::Outbox), [""; 0]);
    assert_eq!(subjects(&store, &View::AllSent), ["Answer"]);
    // The mail that was answered is marked, and the copy goes to the server.
    let first = store.next_change(account, NOW).unwrap().unwrap();
    assert_eq!(first.messages[0].message, asked[0]);
    store.change_done(&first).unwrap();
    let second = store.next_change(account, NOW).unwrap().unwrap();
    assert_eq!((second.folder.id, second.change), (sent, Change::Append));
}

#[test]
fn undo_takes_a_waiting_mail_back() {
    let (_dir, mut store, account, _) = with_drafts();
    let draft = write(&mut store, account, "Draft");
    store.place_draft(draft, Some(NOW)).unwrap();
    let id = write(&mut store, account, "Mail");
    store
        .queue(id, "me@example.com", NOW, Some(draft), None)
        .unwrap();
    assert!(store.take_back(id).unwrap());
    assert!(!store.has_message(id).unwrap());
    assert!(store.facts(draft).unwrap().unwrap().draft);
}

#[test]
fn the_draft_goes_when_its_mail_was_sent() {
    let (_dir, mut store, account, [_, drafts, _]) = with_drafts();
    let draft = write(&mut store, account, "Draft");
    store.place_draft(draft, Some(NOW)).unwrap();
    assert_eq!(subjects(&store, &View::Folder(drafts)), ["Draft"]);
    let id = write(&mut store, account, "Mail");
    store
        .queue(id, "me@example.com", NOW, Some(draft), None)
        .unwrap();
    store.begin_sending(id).unwrap();
    store.sent(id, Copy::Theirs).unwrap();
    assert_eq!(subjects(&store, &View::Folder(drafts)), [""; 0]);
    // The server never had the draft, and it keeps the copy of the mail itself.
    assert_eq!(store.next_change(account, NOW).unwrap(), None);
}

#[test]
fn a_mail_that_was_cut_off_is_never_sent_twice() {
    let (_dir, mut store, account, [_, _, sent]) = with_drafts();
    let found = send(&mut store, account, "found");
    let lost = send(&mut store, account, "lost");
    for id in [found, lost] {
        store.begin_sending(id).unwrap();
        store.send_started(id).unwrap();
    }
    // Barre ends here.
    store.interrupt_sending().unwrap();
    assert_eq!(store.next_outgoing(account).unwrap(), None);
    assert_eq!(store.unsure(account).unwrap(), [found, lost]);
    let mut copy = new(5, "found");
    copy.headers.message_id = Some("found@me.example".into());
    store.upsert_headers(sent, &[copy]).unwrap();
    assert!(store.settle(found, "Nobody knows.").unwrap());
    assert!(!store.settle(lost, "Nobody knows.").unwrap());
    assert_eq!(subjects(&store, &View::AllSent), ["found"]);
    let failures = store.failures().unwrap();
    assert_eq!(failures, [(lost, "Nobody knows.".to_owned())]);
    // Only the user sends it again, or goes on writing it.
    assert_eq!(store.next_outgoing(account).unwrap(), None);
    assert!(store.facts(lost).unwrap().unwrap().draft);
    assert!(store.send_again(lost, NOW).unwrap());
    assert_eq!(store.next_outgoing(account).unwrap(), Some((lost, NOW)));
}

#[test]
fn a_mail_in_the_outbox_survives_the_sweep() {
    let (_dir, mut store, account, _) = with_drafts();
    let id = send(&mut store, account, "Mail");
    for _ in 0..3 {
        store.sweep_messages(account).unwrap();
    }
    assert!(store.has_message(id).unwrap());
}

/// A new account can be used before its folders are known.
#[test]
fn a_draft_waits_here_until_the_server_has_a_folder_for_it() {
    let (_dir, mut store, account, _) = mailbox();
    let id = write(&mut store, account, "Draft");
    store.place_draft(id, Some(NOW)).unwrap();
    let folder = |store: &Store| {
        let folders = store.folders(account).unwrap();
        let mut drafts = folders
            .into_iter()
            .filter(|one| one.role == Some(Role::Drafts));
        let found = drafts.next().unwrap().id;
        assert!(drafts.next().is_none());
        found
    };
    assert_eq!(subjects(&store, &View::Folder(folder(&store))), ["Draft"]);
    assert_eq!(store.next_change(account, NOW).unwrap(), None);
    let remote = |path: &str, role| super::accounts::remote(path, Some(role));
    let inbox = remote("INBOX", barre_net::Role::Inbox);
    store
        .set_folders(account, std::slice::from_ref(&inbox))
        .unwrap();
    assert_eq!(subjects(&store, &View::Folder(folder(&store))), ["Draft"]);
    let drafts = remote("Drafts", barre_net::Role::Drafts);
    store.set_folders(account, &[inbox, drafts]).unwrap();
    assert_eq!(subjects(&store, &View::Folder(folder(&store))), ["Draft"]);
    let next = store.next_change(account, NOW).unwrap().unwrap();
    assert_eq!(
        (next.folder.path.as_str(), next.change),
        ("Drafts", Change::Append)
    );
}

#[test]
fn a_mail_thrown_out_of_the_outbox_is_not_sent() {
    let (_dir, mut store, account, [inbox, ..]) = with_drafts();
    let id = send(&mut store, account, "Mail");
    let other = store.upsert_headers(inbox, &[new(1, "one")]).unwrap()[0];
    assert_eq!(store.trash_outgoing(&[id, other]).unwrap(), [other]);
    assert_eq!(store.next_outgoing(account).unwrap(), None);
}

/// Its sender is not known, so no provider may get it.
#[test]
fn a_draft_can_stay_on_this_computer() {
    let (_dir, mut store, account, [inbox, drafts, _]) = with_drafts();
    let id = write(&mut store, account, "Draft");
    store.place_draft(id, None).unwrap();
    // Not even if it is moved, and back.
    let moves = store.shift(&[id], None, Target::Folder(inbox)).unwrap();
    assert_eq!(subjects(&store, &View::Folder(inbox)), ["Draft"]);
    assert_eq!(store.next_change(account, i64::MAX - 1).unwrap(), None);
    store.shift_back(&moves.moved).unwrap();
    assert_eq!(subjects(&store, &View::Folder(inbox)), [""; 0]);
    assert_eq!(store.next_change(account, i64::MAX - 1).unwrap(), None);
    assert_eq!(store.next_change_at(account).unwrap(), None);
    store.drop_unconfirmed(drafts).unwrap();
    assert_eq!(subjects(&store, &View::Folder(drafts)), ["Draft"]);
}

/// The server renamed or dropped a folder. What only this computer has is not
/// lost with it.
#[test]
fn mail_that_no_server_has_survives_the_end_of_its_folder() {
    let remote = |path: &str, role| super::accounts::remote(path, Some(role));
    for drafts_now in [None, Some("Entwürfe")] {
        let (_dir, mut store, account, _) = with_drafts();
        for (subject, due) in [("Offline", Some(NOW)), ("Whose?", None)] {
            let id = write(&mut store, account, subject);
            store.place_draft(id, due).unwrap();
        }
        let id = send(&mut store, account, "Copy");
        store.begin_sending(id).unwrap();
        store.sent(id, Copy::Ours).unwrap();
        let mut folders = vec![
            remote("INBOX", barre_net::Role::Inbox),
            remote("Gesendet", barre_net::Role::Sent),
        ];
        folders.extend(drafts_now.map(|path| remote(path, barre_net::Role::Drafts)));
        for _ in 0..2 {
            store.set_folders(account, &folders).unwrap();
            store.sweep_messages(account).unwrap();
        }
        let all = store.folders(account).unwrap();
        let drafts: Vec<_> = all
            .iter()
            .filter(|one| one.role == Some(Role::Drafts))
            .collect();
        assert_eq!(drafts.len(), 1, "{drafts_now:?}");
        let mut kept = subjects(&store, &View::Folder(drafts[0].id));
        kept.sort();
        assert_eq!(kept, ["Offline", "Whose?"], "{drafts_now:?}");
        assert_eq!(subjects(&store, &View::AllSent), ["Copy"]);
        let mut uploads = Vec::new();
        while let Some(next) = store.next_change(account, NOW).unwrap() {
            uploads.push(next.folder.path.clone());
            store.change_done(&next).unwrap();
        }
        uploads.sort();
        let mut wanted: Vec<_> = drafts_now.into_iter().chain(["Gesendet"]).collect();
        wanted.sort();
        assert_eq!(uploads, wanted);
    }
}

#[test]
fn a_replaced_draft_does_not_come_back_after_a_refusal() {
    let (_dir, mut store, account, [_, drafts, _]) = with_drafts();
    let id = write(&mut store, account, "Old");
    store.place_draft(id, Some(NOW)).unwrap();
    let upload = store.next_change(account, NOW).unwrap().unwrap();
    // The server is still busy with it when a new version takes its place.
    store.drop_written(id).unwrap();
    store.put_off(&upload, NOW + 600).unwrap();
    while let Some(next) = store.next_change(account, NOW + 600).unwrap() {
        assert_ne!(next.change, Change::Append);
        store.change_done(&next).unwrap();
    }
    assert_eq!(subjects(&store, &View::Folder(drafts)), [""; 0]);
}

/// The copy can show up late in the sent folder.
#[test]
fn a_mail_that_was_sent_after_all_leaves_the_outbox_later() {
    let (_dir, mut store, account, [_, _, sent]) = with_drafts();
    let id = send(&mut store, account, "late");
    store.begin_sending(id).unwrap();
    store.send_started(id).unwrap();
    store.interrupt_sending().unwrap();
    assert!(!store.settle(id, "Nobody knows.").unwrap());
    let mut copy = new(5, "late");
    copy.headers.message_id = Some("late@me.example".into());
    store.upsert_headers(sent, &[copy]).unwrap();
    // The next sync looks again, and so does a click on "Retry".
    assert_eq!(store.unsure(account).unwrap(), [id]);
    assert!(store.send_again(id, NOW).unwrap());
    assert_eq!(store.next_outgoing(account).unwrap(), None);
    assert_eq!(subjects(&store, &View::Outbox), [""; 0]);
    assert_eq!(subjects(&store, &View::AllSent), ["late"]);
}

#[test]
fn a_mail_whose_text_never_left_is_simply_sent_later() {
    let (_dir, mut store, account, _) = with_drafts();
    let id = send(&mut store, account, "Mail");
    store.begin_sending(id).unwrap();
    store.interrupt_sending().unwrap();
    assert_eq!(store.unsure(account).unwrap(), []);
    assert_eq!(store.next_outgoing(account).unwrap(), Some((id, NOW)));
}

#[test]
fn an_unsure_mail_can_be_thrown_away() {
    let (_dir, mut store, account, _) = with_drafts();
    let id = send(&mut store, account, "Mail");
    store.begin_sending(id).unwrap();
    store.send_unsure(id).unwrap();
    assert_eq!(store.trash_outgoing(&[id]).unwrap(), []);
    assert_eq!(subjects(&store, &View::Outbox), [""; 0]);
    // A sync that looked before does not bring it back.
    assert!(!store.settle(id, "Nobody knows.").unwrap());
    assert_eq!(store.failures().unwrap(), []);
}

/// Otherwise it could be opened there and sent a second time.
#[test]
fn a_draft_is_hidden_while_its_mail_is_in_the_outbox() {
    let (_dir, mut store, account, [_, drafts, _]) = with_drafts();
    let draft = write(&mut store, account, "Draft");
    store.place_draft(draft, Some(NOW)).unwrap();
    let id = write(&mut store, account, "Mail");
    store
        .queue(id, "me@example.com", NOW, Some(draft), None)
        .unwrap();
    assert_eq!(subjects(&store, &View::Folder(drafts)), [""; 0]);
    store.take_back(id).unwrap();
    assert_eq!(subjects(&store, &View::Folder(drafts)), ["Draft"]);
}

#[test]
fn the_mails_that_no_server_has_are_counted() {
    let (_dir, mut store, account, [inbox, drafts, _]) = with_drafts();
    let count = |store: &Store| store.accounts().unwrap()[0].only_here;
    store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    assert_eq!(count(&store), 0);
    let draft = write(&mut store, account, "Draft");
    store.place_draft(draft, Some(NOW)).unwrap();
    assert_eq!(count(&store), 1);
    // The mail in the outbox stands for its draft.
    let id = write(&mut store, account, "Mail");
    store
        .queue(id, "me@example.com", NOW, Some(draft), None)
        .unwrap();
    assert_eq!(count(&store), 1);
    assert!(store.take_back(id).unwrap());
    // The server has it now.
    let waiting = store.next_change(account, NOW).unwrap().unwrap();
    assert_eq!(waiting.folder.id, drafts);
    store.change_done(&waiting).unwrap();
    assert_eq!(count(&store), 0);
}
