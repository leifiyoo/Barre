use barre_mime::{Address, Headers, Message};
use barre_net::Flags;
use tempfile::TempDir;

use super::accounts::{add, remote, store};
use super::*;
use crate::protocol::{AccountId, FolderId, MessageId, Row, View};

pub(super) const NOW: i64 = 1_800_000_000;

/// An account with an inbox and an archive.
pub(super) fn mailbox() -> (TempDir, Store, AccountId, [FolderId; 5]) {
    let (dir, mut store) = store();
    let account = add(&mut store, "me@example.com");
    let folders = folders_of(&mut store, account);
    (dir, store, account, folders)
}

fn folders_of(store: &mut Store, account: AccountId) -> [FolderId; 5] {
    use barre_net::Role;
    let folders = [
        remote("INBOX", Some(Role::Inbox)),
        remote("Archive", Some(Role::Archive)),
        remote("Sent", Some(Role::Sent)),
        remote("Spam", Some(Role::Spam)),
        remote("Bills", None),
    ];
    store.set_folders(account, &folders).unwrap();
    let places = store.places(account).unwrap();
    std::array::from_fn(|i| places[i].id)
}

pub(super) fn address(email: &str) -> Address {
    Address {
        name: Some(email.split('@').next().unwrap().to_owned()),
        email: email.into(),
    }
}

/// Message `n`, one minute newer than the one before.
pub(crate) fn new(n: u32, subject: &str) -> NewMessage {
    let mut key = [0; 32];
    key[..4].copy_from_slice(&n.to_le_bytes());
    NewMessage {
        uid: n,
        flags: Flags::default(),
        key,
        content: Some(key),
        headers: Headers {
            message_id: Some(format!("{n}@example.com")),
            from: vec![address("Mia@example.com")],
            subject: subject.into(),
            ..Headers::default()
        },
        received: NOW + i64::from(n) * 60,
        size: 1_000,
        gmail_thread: None,
    }
}

fn subjects(rows: &[Row]) -> Vec<&str> {
    rows.iter().map(|row| row.subject.as_str()).collect()
}

#[test]
fn rows_are_newest_first_and_come_in_parts() {
    let (_dir, mut store, _, [inbox, archive, ..]) = mailbox();
    let mut second = new(2, "two");
    second.flags.seen = true;
    store
        .upsert_headers(inbox, &[new(1, "one"), new(3, "three"), second])
        .unwrap();
    store.upsert_headers(archive, &[new(4, "four")]).unwrap();
    let rows = store.rows(&View::AllInboxes, 10, 0).unwrap();
    assert_eq!(subjects(&rows), ["three", "two", "one"]);
    assert!(rows[0].unread && !rows[1].unread);
    assert_eq!((rows[0].from.as_str(), rows[0].count), ("Mia", 1));
    assert_eq!(rows[0].address, "mia@example.com");
    let part = store.rows(&View::Folder(inbox), 1, 1).unwrap();
    assert_eq!(subjects(&part), ["two"]);
}

#[test]
fn the_same_messages_again_add_nothing_but_new_flags() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    let mut one = new(1, "one");
    assert_eq!(
        store.upsert_headers(inbox, &[one.clone()]).unwrap().len(),
        1
    );
    assert_eq!(store.folders(account).unwrap()[0].unread, 1);
    one.flags.seen = true;
    assert_eq!(store.upsert_headers(inbox, &[one]).unwrap(), []);
    assert_eq!(store.rows(&View::AllInboxes, 10, 0).unwrap().len(), 1);
    assert_eq!(store.folders(account).unwrap()[0].unread, 0);
}

#[test]
fn a_message_in_two_folders_is_stored_once() {
    let (_dir, mut store, account, [inbox, _, _, _, bills]) = mailbox();
    let mut one = new(1, "one");
    one.flags.flagged = true;
    store.upsert_headers(inbox, &[one.clone()]).unwrap();
    let there = [(70, one.flags, one.key), (71, one.flags, [9; 32])];
    assert_eq!(store.place_known(bills, &there).unwrap(), [71]);
    assert_eq!(store.rows(&View::Folder(bills), 10, 0).unwrap().len(), 1);
    assert_eq!(store.rows(&View::Flagged, 10, 0).unwrap().len(), 1);
    // Taken out of one folder, it is still in the other.
    store.remove_uids(inbox, &[1]).unwrap();
    assert_eq!(store.sweep_messages(account).unwrap(), []);
    store.clear_folder(bills).unwrap();
    assert_eq!(store.sweep_messages(account).unwrap(), []);
    assert_eq!(store.sweep_messages(account).unwrap().len(), 1);
    assert_eq!(store.find("one").unwrap(), []);
}

#[test]
fn answers_join_the_conversation_in_any_order() {
    let (_dir, mut store, _, [inbox, archive, ..]) = mailbox();
    let answer = |n, to: &[u32]| {
        let mut answer = new(n, "Re: one");
        answer.headers.references = to.iter().map(|to| format!("{to}@example.com")).collect();
        answer
    };
    // 3 and 4 are strangers until 2 connects them.
    let mut third = answer(3, &[]);
    third.headers.in_reply_to = Some("2@example.com".into());
    let batch = [answer(4, &[1]), third, new(9, "other"), answer(2, &[1])];
    store.upsert_headers(inbox, &batch).unwrap();
    store.upsert_headers(archive, &[new(1, "one")]).unwrap();
    let rows = store.rows(&View::AllInboxes, 10, 0).unwrap();
    let counts: Vec<_> = rows.iter().map(|row| row.count).collect();
    assert_eq!(counts, [1, 4, 4, 4]);
}

#[test]
fn a_conversation_is_one_line() {
    let (_dir, mut store, _, [inbox, archive, _, spam, _]) = mailbox();
    let mut batch = [1, 2, 3, 4, 9].map(|n| new(n, &n.to_string()));
    for message in &mut batch[..4] {
        message.gmail_thread = Some(8);
    }
    batch[0].flags.seen = true;
    batch[3].flags.seen = true;
    let ids = store.upsert_headers(inbox, &batch).unwrap();
    let mut elsewhere = [new(5, "5"), new(6, "6")];
    elsewhere[0].gmail_thread = Some(8);
    elsewhere[1].gmail_thread = Some(8);
    let kept = store.upsert_headers(archive, &elsewhere[..1]).unwrap();
    store.upsert_headers(spam, &elsewhere[1..]).unwrap();
    let rows = store.conversations(&View::AllInboxes, 10).unwrap();
    assert_eq!(subjects(&rows), ["9", "4"]);
    assert_eq!(rows[1].others, [ids[2], ids[1], ids[0]]);
    assert_eq!((rows[1].count, rows[1].unread), (5, true));
    // The oldest unread one.
    assert_eq!(rows[1].opens, ids[1]);
    assert_eq!(rows[0].opens, rows[0].id);
    let all = store.conversation(ids[0]).unwrap();
    assert_eq!(subjects(&all), ["1", "2", "3", "4", "5"]);
    assert_eq!(all[4].id, kept[0]);
    assert!(!all[0].unread && all[1].unread);
}

#[test]
fn a_mail_to_yourself_is_in_the_conversation_once() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    // The copy in "Sent" differs in the lines that a server adds.
    let mut batch = [new(1, "plan"), new(2, "plan")];
    batch[0].headers.message_id = Some("<a@example.com>".into());
    batch[0].headers.date = Some(1_700_000_000);
    batch[1].headers = batch[0].headers.clone();
    let ids = store.upsert_headers(inbox, &batch).unwrap();
    assert_eq!(ids.len(), 2);
    let all = store.conversation(ids[1]).unwrap();
    assert_eq!(all.iter().map(|row| row.id).collect::<Vec<_>>(), [ids[1]]);
    assert_eq!(
        store.conversations(&View::AllInboxes, 10).unwrap()[0].count,
        1
    );
}

#[test]
fn gmail_says_what_belongs_together() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mut batch = [new(1, "one"), new(2, "two")];
    batch[0].gmail_thread = Some(8);
    batch[1].gmail_thread = Some(8);
    store.upsert_headers(inbox, &batch).unwrap();
    assert_eq!(store.rows(&View::AllInboxes, 1, 0).unwrap()[0].count, 2);
}

#[test]
fn flags_change_and_deleted_messages_are_hidden() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    store
        .upsert_headers(inbox, &[new(1, "one"), new(2, "two")])
        .unwrap();
    let deleted = Flags {
        deleted: true,
        ..Flags::default()
    };
    assert!(
        store
            .set_flags(inbox, &[(1, deleted), (8, deleted)])
            .unwrap()
    );
    assert!(!store.set_flags(inbox, &[(1, deleted)]).unwrap());
    let rows = store.rows(&View::AllInboxes, 10, 0).unwrap();
    assert_eq!(subjects(&rows), ["two"]);
    assert_eq!(store.uids(inbox).unwrap(), [1, 2]);
}

#[test]
fn a_stored_body_fills_the_preview_and_the_search() {
    let (_dir, mut store, account, [inbox, _, _, spam, _]) = mailbox();
    let mut large = new(3, "large");
    large.size = 90_000_000;
    let batch = [new(1, "one"), new(2, "two"), large];
    let ids = store.upsert_headers(inbox, &batch).unwrap();
    store.upsert_headers(spam, &[new(5, "win")]).unwrap();
    let missing = |store: &Store| store.missing_bodies(account, NOW, 50_000_000, 10).unwrap();
    assert_eq!(missing(&store), [ids[1], ids[0]]);
    let message = Message {
        text: "The  Münster\nkeys are here".into(),
        excerpt: "The Münster keys are here".into(),
        ..Message::default()
    };
    store.set_body(ids[0], &message).unwrap();
    store.set_body_problem(ids[1], "It is damaged.").unwrap();
    assert_eq!(missing(&store), []);
    let found = store.find("munst key").unwrap();
    assert_eq!(found[0].preview, "The Münster keys are here");
    assert_eq!(store.body_state(ids[0]).unwrap(), BodyState::Stored);
    let problem = BodyState::Problem("It is damaged.".into());
    assert_eq!(store.body_state(ids[1]).unwrap(), problem);
    // Deleted while the worker read it.
    store.set_body(MessageId(99), &message).unwrap();
    assert_eq!(store.body_state(MessageId(99)).unwrap(), BodyState::Missing);
}

#[test]
fn an_account_takes_everything_along() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    let other = add(&mut store, "other@example.com");
    let [other_inbox, ..] = folders_of(&mut store, other);
    store.upsert_headers(inbox, &[new(1, "one")]).unwrap();
    store.upsert_headers(other_inbox, &[new(1, "one")]).unwrap();
    store.remove_account(account).unwrap();
    assert_eq!(store.find("one").unwrap().len(), 1);
    for table in [
        "account",
        "login",
        "message",
        "placement",
        "mention",
        "message_search",
    ] {
        let count: i64 = store
            .db
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, 1, "{table}");
    }
}

#[test]
fn files_go_with_their_message() {
    let (dir, mut store, account, [inbox, ..]) = mailbox();
    let files = MailFiles::new(dir.path().join("mail"), &key(1)).unwrap();
    let ids = store
        .upsert_headers(inbox, &[new(1, "one"), new(2, "two")])
        .unwrap();
    for id in &ids {
        files.write(*id, b"mail").unwrap();
    }
    let half = fs::File::create(dir.path().join("mail/01/1.new")).unwrap();
    let shard = dir.path().join("mail/01");
    for name in ["barre-fixture.new", "unrelated-fixture.txt"] {
        fs::File::create(shard.join(name))
            .unwrap()
            .set_modified(std::time::SystemTime::now() - Duration::from_secs(4_000))
            .unwrap();
    }
    let sweep = |store: &Store| files.sweep(|id| store.has_message(id)).unwrap();
    assert_eq!(sweep(&store), 0);
    assert!(dir.path().join("mail/01/1.new").exists());
    assert!(!shard.join("barre-fixture.new").exists());
    assert!(shard.join("unrelated-fixture.txt").exists());
    half.set_modified(std::time::SystemTime::now() - Duration::from_secs(4_000))
        .unwrap();
    drop(half);
    store.remove_uids(inbox, &[1]).unwrap();
    for _ in 0..2 {
        store.sweep_messages(account).unwrap();
    }
    assert_eq!(sweep(&store), 0);
    assert!(!dir.path().join("mail/01/1.new").exists());
    assert!(files.read(ids[0]).unwrap().is_none());
    assert!(files.read(ids[1]).unwrap().is_some());
    store.remove_account(account).unwrap();
    assert_eq!(sweep(&store), 0);
    assert!(files.read(ids[1]).unwrap().is_none());
}

#[test]
fn a_preview_of_an_older_version_is_made_anew() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let ids = store
        .upsert_headers(inbox, &[new(1, "one"), new(2, "two")])
        .unwrap();
    let message = Message {
        excerpt: "html, body { }".into(),
        ..Message::default()
    };
    store.set_body(ids[0], &message).unwrap();
    store.set_body(ids[1], &message).unwrap();
    assert_eq!(store.old_previews(10).unwrap(), []);
    // What the step to the new version does.
    store.db.execute("UPDATE body SET old = 1", []).unwrap();
    assert_eq!(store.old_previews(10).unwrap(), [ids[1], ids[0]]);
    store.renew_preview(ids[1], Some("Lunch")).unwrap();
    // It cannot be read any more.
    store.renew_preview(ids[0], None).unwrap();
    assert_eq!(store.old_previews(10).unwrap(), []);
    let rows = store.rows(&View::AllInboxes, 10, 0).unwrap();
    let previews: Vec<_> = rows.iter().map(|row| row.preview.as_str()).collect();
    assert_eq!(previews, ["Lunch", "html, body { }"]);
}

/// Somebody who got the same mail can send a copy with other content first.
#[test]
fn two_mails_in_one_folder_are_never_taken_for_one() {
    let (_dir, mut store, _, [inbox, archive, ..]) = mailbox();
    let mut twin = new(1, "Invoice");
    twin.uid = 2;
    let there = [(2, twin.flags, twin.key)];
    let first = store.upsert_headers(inbox, &[new(1, "Invoice")]).unwrap();
    assert_eq!(store.place_known(inbox, &there).unwrap(), [2]);
    let second = store.upsert_headers(inbox, &[twin.clone()]).unwrap();
    assert_eq!((first.len(), second.len()), (1, 1));
    // Known from now on, and still the same mail in another folder.
    assert_eq!(store.place_known(inbox, &there).unwrap(), [0; 0]);
    assert_eq!(store.place_known(archive, &there).unwrap(), [0; 0]);
    assert_eq!(store.rows(&View::AllInboxes, 10, 0).unwrap().len(), 2);
}

/// The process that read the headers can fail on a good mail, such as when the
/// computer went to sleep.
#[test]
fn the_whole_message_fills_in_headers_that_are_missing() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mut empty = new(1, "");
    let mut whole = new(1, "Rent");
    whole.headers.message_id = Some("rent@example.com".into());
    empty.headers = Default::default();
    let id = store.upsert_headers(inbox, &[empty]).unwrap()[0];
    let mut answer = new(2, "Re: Rent");
    answer.headers.in_reply_to = Some("rent@example.com".into());
    store.upsert_headers(inbox, &[answer]).unwrap();
    let message = Message {
        headers: whole.headers,
        ..Message::default()
    };
    store.set_body(id, &message).unwrap();
    let row = store
        .find("rent")
        .unwrap()
        .into_iter()
        .find(|row| row.id == id);
    let row = row.unwrap();
    assert_eq!((row.subject.as_str(), row.count), ("Rent", 2));
    assert!(!row.address.is_empty());
}

#[test]
fn only_unread_mail_of_accounts_that_want_it_is_announced() {
    let (_dir, mut store, account, [inbox, archive, ..]) = mailbox();
    let mut read = new(2, "two");
    read.flags.seen = true;
    let mut ids = store.upsert_headers(inbox, &[new(1, "one"), read]).unwrap();
    ids.extend(store.upsert_headers(archive, &[new(3, "three")]).unwrap());
    assert_eq!(
        subjects(&store.worth_announcing(&ids, false).unwrap()),
        ["one"]
    );
    let mut changed = store.accounts().unwrap().remove(0);
    assert_eq!(changed.id, account);
    changed.notify = false;
    store.update_account(&changed).unwrap();
    assert_eq!(store.worth_announcing(&ids, false).unwrap(), []);
}

#[test]
fn a_muted_conversation_is_not_announced() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mut first = new(1, "one");
    first.headers.message_id = Some("one@example.com".into());
    let mut ids = store.upsert_headers(inbox, &[first]).unwrap();
    store.set_muted(&ids, true).unwrap();
    let mut answer = new(2, "Re: one");
    answer.headers.in_reply_to = Some("one@example.com".into());
    ids.extend(
        store
            .upsert_headers(inbox, &[answer, new(3, "other")])
            .unwrap(),
    );
    assert_eq!(
        subjects(&store.worth_announcing(&ids, false).unwrap()),
        ["other"]
    );
    let muted = |store: &Store| store.find("one").unwrap().iter().all(|row| row.muted);
    assert!(muted(&store));
    // A reminder was asked for.
    assert_eq!(store.worth_announcing(&ids, true).unwrap().len(), 3);
    // Any of its messages turns it on again.
    store.set_muted(&ids[1..2], false).unwrap();
    assert!(!muted(&store));
    assert_eq!(store.worth_announcing(&ids, false).unwrap().len(), 3);
}

#[test]
fn a_conversation_stays_muted_when_it_joins_another() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mut early = new(1, "one");
    early.headers.message_id = Some("one@example.com".into());
    let mut late = new(2, "two");
    late.headers.message_id = Some("two@example.com".into());
    let ids = store.upsert_headers(inbox, &[early, late]).unwrap();
    store.set_muted(&ids[1..], true).unwrap();
    let mut both = new(3, "both");
    both.headers.references = vec!["one@example.com".into(), "two@example.com".into()];
    let third = store.upsert_headers(inbox, &[both]).unwrap();
    assert_eq!(store.worth_announcing(&third, false).unwrap(), []);
}

#[test]
fn the_archive_of_gmail_is_all_mail_without_the_other_folders() {
    use barre_net::Role;
    let (_dir, mut store) = store();
    let account = add(&mut store, "me@example.com");
    let folders = [
        remote("INBOX", Some(Role::Inbox)),
        remote("[Gmail]/All Mail", Some(Role::All)),
    ];
    store.set_folders(account, &folders).unwrap();
    let places = store.places(account).unwrap();
    let place = |role| {
        let mut all = places.iter();
        all.find(|place| place.role == Some(role)).unwrap().id
    };
    let (inbox, all) = (
        place(crate::protocol::Role::Inbox),
        place(crate::protocol::Role::All),
    );
    let both = new(1, "still here");
    let one = std::slice::from_ref(&both);
    store.upsert_headers(inbox, one).unwrap();
    store
        .upsert_headers(all, &[both, new(2, "archived")])
        .unwrap();
    let rows = store.rows(&View::AllArchived, 10, 0).unwrap();
    assert_eq!(subjects(&rows), ["archived"]);
}

#[test]
fn the_trash_of_all_accounts_shows_what_was_thrown_away() {
    use barre_net::Role;
    let (_dir, mut store, account, _) = mailbox();
    let folders = [
        remote("INBOX", Some(Role::Inbox)),
        remote("Trash", Some(Role::Trash)),
    ];
    store.set_folders(account, &folders).unwrap();
    let places = store.places(account).unwrap();
    let find = |path: &str| places.iter().find(|place| place.path == path).unwrap().id;
    let (inbox, trash) = (find("INBOX"), find("Trash"));
    store.upsert_headers(inbox, &[new(1, "kept")]).unwrap();
    store.upsert_headers(trash, &[new(2, "thrown")]).unwrap();
    let rows = store.rows(&View::AllTrash, 10, 0).unwrap();
    assert_eq!(subjects(&rows), ["thrown"]);
}

#[test]
fn flagged_mail_stays_on_top_of_its_folder() {
    let (_dir, mut store, _, [inbox, archive, ..]) = mailbox();
    let mut old = new(1, "old");
    old.flags.flagged = true;
    old.gmail_thread = Some(8);
    let mut reply = new(2, "reply");
    reply.gmail_thread = Some(8);
    store
        .upsert_headers(inbox, &[old, reply, new(3, "newer")])
        .unwrap();
    store.upsert_headers(archive, &[new(4, "four")]).unwrap();
    // A short part has it too, so a long list shows it at once.
    let part = store.rows(&View::AllInboxes, 1, 0).unwrap();
    assert_eq!(subjects(&part), ["old"]);
    let rows = store.rows(&View::Folder(inbox), 10, 0).unwrap();
    assert_eq!(subjects(&rows), ["old", "newer", "reply"]);
    // The whole conversation, shown by its newest mail.
    let rows = store.conversations(&View::AllInboxes, 10).unwrap();
    assert_eq!(subjects(&rows), ["reply", "newer"]);
    assert!(rows[0].flagged);
}
