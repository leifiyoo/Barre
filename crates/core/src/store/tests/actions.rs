use barre_net::Flags;

use super::messages::{mailbox, new};
use super::*;
use crate::protocol::{AccountId, Flag, FolderId, MessageId, Role, View};
use crate::store::{Change, Target, Waiting};

const LATER: i64 = i64::MAX;

fn subjects(store: &Store, folder: FolderId) -> Vec<String> {
    let rows = store.rows(&View::Folder(folder), 10, 0).unwrap();
    rows.into_iter().map(|row| row.subject).collect()
}

fn next(store: &mut Store, account: AccountId) -> Option<Waiting> {
    store.next_change(account, LATER).unwrap()
}

fn uids(waiting: &Waiting) -> Vec<Option<u32>> {
    waiting.messages.iter().map(|one| one.uid).collect()
}

const ARCHIVE: Target = Target::Role(Role::Archive);

#[test]
fn a_flag_shows_at_once_and_the_server_hears_later() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    let ids = store
        .upsert_headers(inbox, &[new(1, "one"), new(2, "two")])
        .unwrap();
    store.flag(&ids, Flag::Seen, true).unwrap();
    assert!(!store.rows(&View::AllInboxes, 10, 0).unwrap()[0].unread);
    // The server still says the old thing.
    store.set_flags(inbox, &[(1, Flags::default())]).unwrap();
    store.upsert_headers(inbox, &[new(2, "two")]).unwrap();
    let rows = store.rows(&View::AllInboxes, 10, 0).unwrap();
    assert!(rows.iter().all(|row| !row.unread));
    let waiting = next(&mut store, account).unwrap();
    assert_eq!(waiting.change, Change::Flag(Flag::Seen, true));
    assert_eq!(uids(&waiting), [Some(1), Some(2)]);
    store.change_done(&waiting).unwrap();
    assert_eq!(next(&mut store, account), None);
    // From now on the server knows better.
    store.set_flags(inbox, &[(1, Flags::default())]).unwrap();
    assert!(store.rows(&View::AllInboxes, 10, 0).unwrap()[1].unread);
}

#[test]
fn a_flag_that_is_taken_back_never_reaches_the_server() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    store.flag(&ids, Flag::Flagged, true).unwrap();
    store.flag(&ids, Flag::Flagged, false).unwrap();
    assert_eq!(next(&mut store, account), None);
}

#[test]
fn a_moved_message_stays_moved_while_the_server_does_not_know() {
    let (_dir, mut store, account, [inbox, archive, ..]) = mailbox();
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    let moves = store.shift(&ids, None, ARCHIVE).unwrap();
    assert_eq!((moves.moved.len(), moves.without_folder), (1, false));
    let check = |store: &Store| {
        assert_eq!(subjects(store, inbox), [""; 0]);
        assert_eq!(subjects(store, archive), ["one"]);
    };
    check(&store);
    // A sync reads both folders before the server heard of it.
    store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    store.set_flags(inbox, &[(1, Flags::default())]).unwrap();
    store.drop_unconfirmed(archive).unwrap();
    check(&store);
    assert_eq!(store.uids(archive).unwrap(), [0; 0]);
    let waiting = next(&mut store, account).unwrap();
    assert_eq!(waiting.change, Change::Move(archive));
    store.change_done(&waiting).unwrap();
    assert_eq!(store.uids(inbox).unwrap(), [0; 0]);
    // The server says where it is now.
    let mut there = new(1, "one");
    there.uid = 9;
    assert_eq!(store.upsert_headers(archive, &[there]).unwrap(), []);
    store.drop_unconfirmed(archive).unwrap();
    check(&store);
    assert_eq!(store.uids(archive).unwrap(), [9]);
}

/// Some servers change the time of arrival when they move a message.
#[test]
fn a_moved_message_is_recognized_with_another_time_of_arrival() {
    let (_dir, mut store, account, [inbox, archive, ..]) = mailbox();
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    store.shift(&ids, None, ARCHIVE).unwrap();
    let waiting = next(&mut store, account).unwrap();
    store.change_done(&waiting).unwrap();
    let mut there = new(1, "one");
    (there.uid, there.key) = (9, [7; 32]);
    assert_eq!(store.upsert_headers(archive, &[there.clone()]).unwrap(), []);
    assert_eq!(subjects(&store, archive), ["one"]);
    // A second one is another message.
    (there.uid, there.key) = (10, [8; 32]);
    assert_eq!(store.upsert_headers(archive, &[there]).unwrap().len(), 1);
}

/// Everyone who got a mail knows its `Message-ID`.
#[test]
fn a_mail_that_borrows_the_id_of_a_moved_one_stays_another_mail() {
    let (_dir, mut store, account, [inbox, archive, ..]) = mailbox();
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    store.shift(&ids, None, ARCHIVE).unwrap();
    let mut other = new(1, "Pay this");
    (other.uid, other.key, other.content) = (9, [7; 32], Some([7; 32]));
    // The same text, but nothing was moved yet.
    let mut early = new(1, "one");
    (early.uid, early.key) = (8, [6; 32]);
    let all = [early, other];
    assert_eq!(store.upsert_headers(archive, &all).unwrap().len(), 2);
    let waiting = next(&mut store, account).unwrap();
    store.change_done(&waiting).unwrap();
    assert_eq!(subjects(&store, archive).len(), 3);
}

#[test]
fn a_refused_move_puts_everything_back() {
    let (_dir, mut store, account, [inbox, archive, ..]) = mailbox();
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    store.shift(&ids, None, ARCHIVE).unwrap();
    let waiting = next(&mut store, account).unwrap();
    store.change_refused(&waiting).unwrap();
    assert_eq!(subjects(&store, inbox), ["one"]);
    assert_eq!(subjects(&store, archive), [""; 0]);
    assert_eq!(next(&mut store, account), None);
}

#[test]
fn undo_cancels_what_waits_and_turns_back_what_is_done() {
    let (_dir, mut store, account, [inbox, archive, ..]) = mailbox();
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    let moves = store.shift(&ids, None, ARCHIVE).unwrap();
    store.shift_back(&moves.moved).unwrap();
    assert_eq!(subjects(&store, inbox), ["one"]);
    assert_eq!(next(&mut store, account), None);
    // Now the server is in the middle of it.
    let moves = store.shift(&ids, None, ARCHIVE).unwrap();
    let first = next(&mut store, account).unwrap();
    store.shift_back(&moves.moved).unwrap();
    assert_eq!(subjects(&store, inbox), ["one"]);
    assert_eq!(subjects(&store, archive), [""; 0]);
    store.change_done(&first).unwrap();
    assert_eq!(subjects(&store, inbox), ["one"]);
    let mut there = new(1, "one");
    there.uid = 9;
    store.upsert_headers(archive, &[there]).unwrap();
    assert_eq!(subjects(&store, archive), [""; 0]);
    let back = next(&mut store, account).unwrap();
    assert_eq!(
        (back.change, uids(&back)),
        (Change::Move(inbox), vec![Some(9)])
    );
}

/// A flag and a move, a move and a flag: the order matters.
#[test]
fn changes_keep_their_order() {
    let (_dir, mut store, account, [inbox, archive, _, spam, _]) = mailbox();
    let ids = store
        .upsert_headers(inbox, &[new(1, "one"), new(2, "two")])
        .unwrap();
    store.flag(&ids[..1], Flag::Seen, true).unwrap();
    store.shift(&ids, None, ARCHIVE).unwrap();
    store.flag(&ids[1..], Flag::Flagged, true).unwrap();
    store
        .shift(&ids[1..], Some(archive), Target::Role(Role::Spam))
        .unwrap();
    let mut seen = Vec::new();
    while let Some(waiting) = next(&mut store, account) {
        seen.push((waiting.folder.id, waiting.change, waiting.messages.len()));
        store.change_done(&waiting).unwrap();
    }
    assert_eq!(
        seen,
        [
            (inbox, Change::Flag(Flag::Seen, true), 1),
            (inbox, Change::Move(archive), 2),
            (inbox, Change::Flag(Flag::Flagged, true), 1),
            (archive, Change::Flag(Flag::Flagged, true), 1),
            (archive, Change::Move(spam), 1),
        ]
    );
}

#[test]
fn an_account_without_the_folder_says_so() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    let moves = store.shift(&ids, None, Target::Role(Role::Trash)).unwrap();
    assert!(moves.moved.is_empty() && moves.without_folder);
    assert_eq!(subjects(&store, inbox), ["one"]);
}

#[test]
fn a_message_deleted_for_good_is_gone_at_once() {
    let (_dir, mut store, account, [_, _, _, spam, _]) = mailbox();
    let ids: Vec<MessageId> = store.upsert_headers(spam, &[new(1, "one")]).unwrap();
    store.remove_messages(&ids, spam).unwrap();
    assert_eq!(subjects(&store, spam), [""; 0]);
    let waiting = next(&mut store, account).unwrap();
    assert_eq!(
        (waiting.change, uids(&waiting)),
        (Change::Remove, vec![Some(1)])
    );
    store.change_done(&waiting).unwrap();
    assert_eq!(store.uids(spam).unwrap(), [0; 0]);
}

#[test]
fn a_message_comes_back_if_the_folder_it_moved_to_is_gone() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    store.shift(&ids, None, ARCHIVE).unwrap();
    assert_eq!(subjects(&store, inbox), [""; 0]);
    let left = super::accounts::remote("INBOX", Some(barre_net::Role::Inbox));
    store.set_folders(account, &[left]).unwrap();
    assert_eq!(subjects(&store, inbox), ["one"]);
}

/// Only the place that the user sees counts.
#[test]
fn a_message_is_deleted_for_good_only_out_of_the_trash() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    let mut folders: Vec<_> = ["INBOX", "Archive", "Trash"]
        .into_iter()
        .zip([
            barre_net::Role::Inbox,
            barre_net::Role::Archive,
            barre_net::Role::Trash,
        ])
        .map(|(path, role)| super::accounts::remote(path, Some(role)))
        .collect();
    folders.reverse();
    store.set_folders(account, &folders).unwrap();
    let places = store.places(account).unwrap();
    let trash = places.iter().find(|one| one.path == "Trash").unwrap().id;
    let ids = store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    let copy = crate::store::NewMessage {
        uid: 7,
        ..new(1, "one")
    };
    assert_eq!(store.upsert_headers(trash, &[copy]).unwrap(), []);
    assert_eq!(store.in_trash(&ids, None).unwrap(), []);
    assert_eq!(store.in_trash(&ids, Some(inbox)).unwrap(), []);
    assert_eq!(
        store.in_trash(&ids, Some(trash)).unwrap(),
        [(ids[0], trash)]
    );
}
