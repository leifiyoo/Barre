use super::*;

/// Takes the mail out of one folder and puts it into another, as a server does.
fn move_mail(fake: &Fake, uid: u32, from: &str, to: &str) {
    let folder = |path: &str, server: &mut fake::Server| {
        let folder = server.folders.get_mut(path).unwrap();
        folder.mails.remove(&uid)
    };
    let mail = folder(from, &mut fake.lock()).unwrap();
    let uid = fake.deliver(to, mail.raw);
    let mut server = fake.lock();
    let folder = server.folders.get_mut(to).unwrap();
    folder.mails.get_mut(&uid).unwrap().received = mail.received;
}

#[tokio::test]
async fn a_message_that_went_away_and_came_back_is_the_same() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let id = setup.rows()[0].id;
    move_mail(&setup.fake, 1, "INBOX", "Archive");
    move_mail(&setup.fake, 1, "Archive", "INBOX");
    let changes = setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(changes.new, []);
    assert_eq!(setup.rows()[0].id, id);
}

/// It moves into a folder that this pass has read already.
#[tokio::test]
async fn a_message_that_moves_during_a_sync_is_kept() {
    let setup = Setup::new();
    setup.fake.deliver("Archive", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let id = setup.vault.store().find("mail 1").unwrap()[0].id;
    setup.fake.deliver("INBOX", raw(2));
    let moved = std::sync::Once::new();
    let progress = || {
        if setup.rows().len() == 1 {
            moved.call_once(|| move_mail(&setup.fake, 1, "Archive", "INBOX"));
        }
    };
    setup.mailbox().sync_all(&progress).await.unwrap();
    assert!(moved.is_completed());
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.vault.store().find("mail 1").unwrap()[0].id, id);
}

#[tokio::test]
async fn a_deleted_message_leaves_no_file() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    mailbox.fetch_next_body(0).await.unwrap();
    let id = setup.rows()[0].id;
    assert!(setup.vault.files.read(id).unwrap().is_some());
    {
        let mut server = setup.fake.lock();
        let inbox = server.folders.get_mut("INBOX").unwrap();
        inbox.mails.clear();
    }
    // It is gone when two passes in a row did not see it.
    for _ in 0..2 {
        mailbox.sync_all(&nothing).await.unwrap();
    }
    assert!(setup.vault.files.read(id).unwrap().is_none());
}

#[tokio::test]
async fn a_moved_message_keeps_its_place_in_the_store() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let id = setup.rows()[0].id;
    let mail = setup
        .fake
        .lock()
        .folders
        .get_mut("INBOX")
        .unwrap()
        .mails
        .remove(&1);
    // Servers keep the time of arrival when they move a message.
    let mail = mail.unwrap();
    setup.fake.deliver("Archive", mail.raw);
    {
        let mut server = setup.fake.lock();
        let archive = server.folders.get_mut("Archive").unwrap();
        archive.mails.get_mut(&1).unwrap().received = mail.received;
    }
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.rows(), []);
    let location = setup.vault.store().location(id).unwrap().unwrap();
    assert_eq!(location.folder.path, "Archive");
    assert_eq!(setup.reader.asked.load(Ordering::Relaxed), 1);
}

/// A sender can send the same headers twice with another text.
#[tokio::test]
async fn a_twin_that_arrived_at_another_time_is_a_message_of_its_own() {
    let setup = Setup::new();
    setup.fake.deliver("Archive", raw(9));
    setup.fake.deliver("INBOX", raw(1));
    setup.fake.deliver("INBOX", raw(9));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.vault.store().find("mail 9").unwrap().len(), 2);
}

#[tokio::test]
async fn without_a_time_of_arrival_nothing_is_taken_for_the_same() {
    let setup = Setup::new();
    for path in ["INBOX", "Archive"] {
        setup.fake.deliver(path, raw(9));
        let mut server = setup.fake.lock();
        let folder = server.folders.get_mut(path).unwrap();
        folder.mails.get_mut(&1).unwrap().received = 0;
    }
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.vault.store().find("mail 9").unwrap().len(), 2);
}
