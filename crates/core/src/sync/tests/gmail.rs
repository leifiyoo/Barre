//! Gmail has labels instead of folders. A mail is once in "All mail" and shows
//! up again under each of its labels.

use barre_net::Role as Remote;

use super::fake::{Folder, Mail, Server};
use super::*;
use crate::protocol::Flag;

const ALL: &str = "[Gmail]/All Mail";
const TRASH: &str = "[Gmail]/Trash";

/// What Gmail does with mails that were taken out of a folder. Gives back those
/// that are new in the other one.
pub(super) fn after_move(server: &mut Server, moved: Vec<Mail>, to: &str) -> Vec<Mail> {
    let role = server.folders[to].role;
    let leaves_all = matches!(role, Some(Remote::Trash | Remote::Spam));
    let is_same = |one: &Mail, mail: &Mail| one.gmail.is_some() && one.gmail == mail.gmail;
    let mut new = Vec::new();
    for mail in moved {
        if leaves_all {
            for folder in server.folders.values_mut() {
                folder.mails.retain(|_, one| !is_same(one, &mail));
            }
        }
        let there = server.folders[to].mails.values();
        if !there.into_iter().any(|one| is_same(one, &mail)) {
            new.push(mail);
        }
    }
    new
}

impl Setup {
    async fn at_gmail(count: u32) -> (Self, Vec<MessageId>) {
        let setup = Self::new();
        {
            let mut server = setup.fake.lock();
            for old in ["Archive", "Trash", "Sent", "Drafts"] {
                server.folders.remove(old);
            }
            for (path, role) in [
                (ALL, Some(Remote::All)),
                (TRASH, Some(Remote::Trash)),
                ("[Gmail]/Starred", Some(Remote::Flagged)),
                ("Travel", None),
            ] {
                let folder = Folder {
                    role,
                    validity: 1,
                    next: 1,
                    ..Folder::default()
                };
                server.folders.insert(path.into(), folder);
            }
        }
        for n in 1..=count {
            setup.arrive(n, &["INBOX", ALL]);
        }
        setup.mailbox().sync_all(&nothing).await.unwrap();
        setup.fake.lock().log.clear();
        let ids = setup.rows().into_iter().rev().map(|row| row.id).collect();
        (setup, ids)
    }

    fn arrive(&self, n: u32, paths: &[&str]) {
        for path in paths {
            let uid = self.fake.deliver(path, raw(n));
            let mut server = self.fake.lock();
            let mail = server.folders.get_mut(*path).unwrap();
            let mail = mail.mails.get_mut(&uid).unwrap();
            (mail.gmail, mail.received) = (Some(u64::from(n)), NOW + i64::from(n));
        }
    }

    async fn catch_up(&self) {
        let changes = self.mailbox().sync_all(&nothing).await.unwrap();
        assert_eq!(changes.refused, [""; 0]);
    }
}

#[tokio::test]
async fn a_mail_with_several_labels_is_one_mail() {
    let (setup, _) = Setup::at_gmail(2).await;
    setup.arrive(3, &["Travel", ALL]);
    setup.catch_up().await;
    assert_eq!(setup.subjects(), ["mail 2", "mail 1"]);
    assert_eq!(setup.in_folder(ALL), ["mail 3", "mail 2", "mail 1"]);
    assert_eq!(setup.in_folder("Travel"), ["mail 3"]);
    let found = View::Search("mail".into());
    let rows = setup.vault.store().rows(&found, 10, 0).unwrap();
    assert_eq!(rows.len(), 3);
}

#[tokio::test]
async fn archiving_takes_the_inbox_label_away() {
    let (setup, ids) = Setup::at_gmail(2).await;
    setup.shift(&ids[..1], Role::Archive);
    assert_eq!(setup.subjects(), ["mail 2"]);
    assert_eq!(setup.in_folder(ALL), ["mail 2", "mail 1"]);
    setup.catch_up().await;
    assert_eq!(setup.told(), [format!("move INBOX [1] {ALL}")]);
    setup.catch_up().await;
    assert_eq!(setup.subjects(), ["mail 2"]);
    assert_eq!(setup.in_folder(ALL), ["mail 2", "mail 1"]);
    assert_eq!((setup.on_server("INBOX"), setup.on_server(ALL)), (1, 2));
    // And back, as undo does it.
    setup.shift(&ids[..1], Role::Inbox);
    setup.catch_up().await;
    setup.catch_up().await;
    assert_eq!(setup.subjects(), ["mail 2", "mail 1"]);
    assert_eq!(setup.on_server("INBOX"), 2);
}

#[tokio::test]
async fn deleting_goes_to_the_trash_from_everywhere() {
    let (setup, ids) = Setup::at_gmail(3).await;
    setup.shift(&ids[..1], Role::Trash);
    setup.catch_up().await;
    setup.catch_up().await;
    assert_eq!(setup.told(), [format!("move INBOX [1] {TRASH}")]);
    assert_eq!(setup.in_folder(TRASH), ["mail 1"]);
    assert_eq!(setup.in_folder(ALL), ["mail 3", "mail 2"]);
    // The user looks at all mail and deletes one that is in the inbox too.
    let all = Some(setup.folder(ALL));
    let trash = crate::store::Target::Role(Role::Trash);
    setup.vault.store().shift(&ids[1..2], all, trash).unwrap();
    // Gmail takes the other labels away. Barre hears of it with the next sync.
    setup.catch_up().await;
    setup.catch_up().await;
    assert_eq!(setup.in_folder(TRASH), ["mail 2", "mail 1"]);
    assert_eq!(setup.subjects(), ["mail 3"]);
    assert_eq!((setup.on_server("INBOX"), setup.on_server(ALL)), (1, 1));
}

#[tokio::test]
async fn a_read_mail_is_read_under_every_label() {
    let (setup, ids) = Setup::at_gmail(1).await;
    let seen = |setup: &Setup| {
        let all = View::Folder(setup.folder(ALL));
        let store = setup.vault.store();
        let row = |view: &View| !store.rows(view, 1, 0).unwrap()[0].unread;
        (row(&View::AllInboxes), row(&all))
    };
    assert_eq!(seen(&setup), (false, false));
    let mark = setup.vault.store().flag(&ids, Flag::Seen, true);
    mark.unwrap();
    assert_eq!(seen(&setup), (true, true));
    setup.catch_up().await;
    assert_eq!(seen(&setup), (true, true));
}
