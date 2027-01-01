//! The connection ends in the middle of something, again and again.

use barre_mime::Headers;

use super::*;
use crate::protocol::Flag;
use crate::store::{People, Target};
use crate::sync::changes::now;

impl Setup {
    /// Something that the server should store.
    fn draft(&self) -> MessageId {
        let headers = Headers {
            message_id: Some("draft@me.example".into()),
            subject: "Draft".into(),
            ..Headers::default()
        };
        let mut store = self.vault.store();
        let id = store.add_written(self.account, &headers, 7, &People::default(), NOW);
        let id = id.unwrap();
        self.vault.files.write(id, b"a draft").unwrap();
        store.place_draft(id, Some(0)).unwrap();
        id
    }

    /// Connects once more, as an account does after its connection ended.
    /// Returns what the user hears.
    async fn again(&self) -> Vec<String> {
        let restarted = self.vault.store().restart_changes(self.account, now());
        let said = restarted.unwrap();
        let _ = self.mailbox().sync_all(&nothing).await;
        said
    }
}

#[tokio::test]
async fn an_upload_that_breaks_the_connection_does_not_keep_new_mail_away() {
    let setup = Setup::new();
    setup.mailbox().sync_all(&nothing).await.unwrap();
    setup.draft();
    setup.fake.lock().drop_on = Some("append".into());
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap_err();
    assert_eq!(setup.subjects(), ["mail 1"]);
}

#[tokio::test]
async fn an_upload_that_never_works_waits_and_the_rest_goes_on() {
    let setup = Setup::new();
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let draft = setup.draft();
    setup.fake.lock().drop_on = Some("append".into());
    setup.fake.deliver("Archive", raw(1));
    for _ in 0..4 {
        assert_eq!(setup.again().await, [""; 0]);
    }
    let said = setup.again().await;
    assert!(said.len() == 1 && said[0].contains("uploaded"), "{said:?}");
    assert_eq!(setup.vault.store().find("mail 1").unwrap().len(), 1);
    // It is still here, and nobody hears about it a second time.
    let at = setup.vault.store().next_change_at(setup.account).unwrap();
    assert!(at.unwrap() > now() + 60);
    assert!(setup.vault.store().has_message(draft).unwrap());
    assert_eq!(setup.again().await, [""; 0]);
}

/// Nobody knows whether the server has it, so nothing may be uploaded later
/// that the user has replaced.
#[tokio::test]
async fn a_draft_that_was_replaced_after_a_broken_upload_is_not_uploaded() {
    let setup = Setup::new();
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let draft = setup.draft();
    setup.fake.lock().drop_on = Some("append".into());
    for _ in 0..5 {
        setup.again().await;
    }
    setup.fake.lock().drop_on = None;
    setup.vault.store().drop_written(draft).unwrap();
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.fake.asked("append"), 0);
    let at = setup.vault.store().next_change_at(setup.account).unwrap();
    assert_eq!(at, None);
}

#[tokio::test]
async fn a_change_that_always_breaks_the_connection_is_taken_back() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let id = setup.rows()[0].id;
    let archive = Target::Role(Role::Archive);
    setup.vault.store().shift(&[id], None, archive).unwrap();
    setup.fake.lock().drop_on = Some("move".into());
    for _ in 0..4 {
        assert_eq!(setup.again().await, [""; 0]);
        assert_eq!(setup.subjects(), [""; 0]);
    }
    let said = setup.again().await;
    assert!(
        said.len() == 1 && said[0].contains("took the change back"),
        "{said:?}"
    );
    assert_eq!(setup.subjects(), ["mail 1"]);
}

/// Such as a file that a virus scanner took away or a disk that broke.
#[tokio::test]
async fn a_mail_that_cannot_be_read_here_does_not_stop_the_sync() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let draft = setup.draft();
    let name = format!("mail/{:02x}/{}.mail", draft.0, draft.0);
    std::fs::write(setup.dir.path().join(name), "broken").unwrap();
    let id = setup.rows()[0].id;
    setup.vault.store().flag(&[id], Flag::Seen, true).unwrap();
    let changes = setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(changes.refused.len(), 1);
    assert!(changes.refused[0].contains("cannot be read"));
    assert!(setup.fake.lock().folders["INBOX"].mails[&1].flags.seen);
    let changes = setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(changes.refused, [""; 0]);
}

#[tokio::test]
async fn a_missing_draft_file_is_not_marked_as_uploaded() {
    let setup = Setup::new();
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let draft = setup.draft();
    setup.vault.files.remove(draft);

    let changes = setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(changes.refused.len(), 1);
    assert!(changes.refused[0].contains("cannot be read"));
    assert_eq!(setup.fake.asked("append"), 0);
    for _ in 0..2 {
        setup.mailbox().sync_all(&nothing).await.unwrap();
    }
    let store = setup.vault.store();
    assert!(store.has_message(draft).unwrap());
    assert!(
        store
            .next_change_at(setup.account)
            .unwrap()
            .is_some_and(|at| at > now())
    );
}

#[tokio::test]
async fn an_account_with_only_an_inbox_tells_the_server_too() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    let only_inbox = |path: &String, _: &mut fake::Folder| path == "INBOX";
    setup.fake.lock().folders.retain(only_inbox);
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let id = setup.rows()[0].id;
    setup.vault.store().flag(&[id], Flag::Seen, true).unwrap();
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert!(setup.fake.lock().folders["INBOX"].mails[&1].flags.seen);
}

#[tokio::test]
async fn what_the_user_should_hear_survives_a_lost_connection() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let id = setup.rows()[0].id;
    let archive = Target::Role(Role::Archive);
    setup.vault.store().shift(&[id], None, archive).unwrap();
    setup.fake.deliver("INBOX", raw(2));
    {
        let mut server = setup.fake.lock();
        server.refuse = Some("move".into());
        server.drop_on = Some("select Trash".into());
    }
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap_err();
    let found = mailbox.take_found();
    assert_eq!((found.new.len(), found.refused.len()), (1, 1));
    assert_eq!(mailbox.take_found(), Changes::default());
}
