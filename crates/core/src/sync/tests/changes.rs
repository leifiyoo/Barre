use super::*;
use crate::protocol::{Flag, FolderId};
use crate::store::Target;

impl Setup {
    /// A mailbox with `count` mails in the inbox, read once.
    async fn synced(count: u32) -> (Self, Vec<MessageId>) {
        let setup = Self::new();
        for n in 1..=count {
            setup.fake.deliver("INBOX", raw(n));
        }
        setup.mailbox().sync_all(&nothing).await.unwrap();
        setup.fake.lock().log.clear();
        let ids = setup.rows().into_iter().rev().map(|row| row.id).collect();
        (setup, ids)
    }

    fn folder(&self, path: &str) -> FolderId {
        let places = self.vault.store().places(self.account).unwrap();
        places.into_iter().find(|one| one.path == path).unwrap().id
    }

    fn in_folder(&self, path: &str) -> Vec<String> {
        let view = View::Folder(self.folder(path));
        let rows = self.vault.store().rows(&view, 10, 0).unwrap();
        rows.into_iter().map(|row| row.subject).collect()
    }

    fn on_server(&self, path: &str) -> usize {
        self.fake.lock().folders[path].mails.len()
    }

    fn shift(&self, ids: &[MessageId], role: Role) {
        let target = Target::Role(role);
        self.vault.store().shift(ids, None, target).unwrap();
    }

    /// What it was told, without what it was asked.
    fn told(&self) -> Vec<String> {
        let log = self.fake.lock().log.clone();
        let told = |line: &String| {
            ["set", "move", "expunge", "append"]
                .iter()
                .any(|start| line.starts_with(start))
        };
        log.into_iter().filter(told).collect()
    }
}

#[tokio::test]
async fn what_was_done_offline_reaches_the_server_in_order() {
    let (setup, ids) = Setup::synced(3).await;
    {
        let mut store = setup.vault.store();
        store.flag(&ids[..2], Flag::Seen, true).unwrap();
        store.flag(&ids[2..], Flag::Flagged, true).unwrap();
    }
    setup.shift(&ids[..1], Role::Archive);
    setup.shift(&ids[1..2], Role::Trash);
    let changes = setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(changes.refused, [""; 0]);
    assert_eq!(changes.new, []);
    assert_eq!(
        setup.told(),
        [
            "set INBOX [1, 2] true",
            "set INBOX [3] true",
            "move INBOX [1] Archive",
            "move INBOX [2] Trash",
        ]
    );
    assert_eq!(setup.subjects(), ["mail 3"]);
    assert_eq!(setup.in_folder("Archive"), ["mail 1"]);
    assert_eq!(setup.in_folder("Trash"), ["mail 2"]);
    // They are the same messages as before, and nothing is told twice.
    let archive = View::Folder(setup.folder("Archive"));
    let rows = setup.vault.store().rows(&archive, 1, 0).unwrap();
    assert_eq!(rows[0].id, ids[0]);
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.told().len(), 4);
}

#[tokio::test]
async fn a_refusal_puts_the_message_back_and_says_why() {
    let (setup, ids) = Setup::synced(1).await;
    setup.shift(&ids, Role::Archive);
    setup.fake.lock().refuse = Some("move".into());
    let refused = setup.mailbox().push(&nothing).await.unwrap();
    assert_eq!(refused.len(), 1);
    assert!(refused[0].contains("not today"), "{refused:?}");
    assert_eq!(setup.subjects(), ["mail 1"]);
    assert_eq!(setup.in_folder("Archive"), [""; 0]);
}

#[tokio::test]
async fn a_lost_answer_does_not_move_a_message_twice() {
    let (setup, ids) = Setup::synced(2).await;
    setup.shift(&ids[..1], Role::Archive);
    setup.fake.lock().drop_after = Some("move".into());
    setup.mailbox().push(&nothing).await.unwrap_err();
    setup.vault.store().restart_changes(setup.account).unwrap();
    setup.mailbox().push(&nothing).await.unwrap();
    assert_eq!(setup.told().len(), 1);
    assert_eq!(
        (setup.on_server("INBOX"), setup.on_server("Archive")),
        (1, 1)
    );
    assert_eq!(setup.in_folder("Archive"), ["mail 1"]);
    assert_eq!(setup.subjects(), ["mail 2"]);
}

/// A server without `MOVE` copies, and the connection can drop before it
/// deletes.
#[tokio::test]
async fn a_message_that_was_only_copied_is_not_copied_again() {
    let (setup, ids) = Setup::synced(1).await;
    setup.shift(&ids, Role::Archive);
    setup.fake.lock().drop_on = Some("move".into());
    setup.mailbox().push(&nothing).await.unwrap_err();
    setup.fake.lock().drop_on = None;
    let copy = setup.fake.lock().folders["INBOX"].mails[&1].clone();
    let uid = setup.fake.deliver("Archive", raw(1));
    setup
        .fake
        .lock()
        .folders
        .get_mut("Archive")
        .unwrap()
        .mails
        .insert(uid, copy);
    setup.vault.store().restart_changes(setup.account).unwrap();
    setup.mailbox().push(&nothing).await.unwrap();
    assert_eq!(setup.told(), ["expunge INBOX [1]"]);
    assert_eq!(
        (setup.on_server("INBOX"), setup.on_server("Archive")),
        (0, 1)
    );
}

#[tokio::test]
async fn new_numbers_on_the_server_do_not_hit_the_wrong_message() {
    let (setup, ids) = Setup::synced(2).await;
    setup.shift(&ids[..1], Role::Archive);
    {
        let mut server = setup.fake.lock();
        let inbox = server.folders.get_mut("INBOX").unwrap();
        inbox.validity = 2;
        let (one, two) = (inbox.mails[&1].clone(), inbox.mails[&2].clone());
        inbox.mails = [(1, two), (2, one)].into();
    }
    setup.mailbox().push(&nothing).await.unwrap();
    assert_eq!(setup.told(), ["move INBOX [2] Archive"]);
    assert_eq!(setup.subjects(), ["mail 2"]);
}

#[tokio::test]
async fn a_message_that_is_gone_on_the_server_does_not_block_the_others() {
    let (setup, ids) = Setup::synced(2).await;
    setup
        .fake
        .lock()
        .folders
        .get_mut("INBOX")
        .unwrap()
        .mails
        .remove(&1);
    setup.shift(&ids[..1], Role::Archive);
    setup
        .vault
        .store()
        .flag(&ids[1..], Flag::Seen, true)
        .unwrap();
    setup.mailbox().push(&nothing).await.unwrap();
    assert!(setup.fake.lock().folders["INBOX"].mails[&2].flags.seen);
    assert_eq!(setup.in_folder("Archive"), [""; 0]);
}
