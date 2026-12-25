use super::*;
use crate::protocol::{FolderChange, FolderId};
use barre_net::Role as NetRole;
use std::sync::atomic::{AtomicUsize, Ordering};

fn paths(setup: &Setup) -> Vec<String> {
    setup.fake.lock().folders.keys().cloned().collect()
}

fn id(setup: &Setup, path: &str) -> FolderId {
    let store = setup.vault.store();
    let places = store.places(setup.account).unwrap();
    places.iter().find(|place| place.path == path).unwrap().id
}

/// True if the server did it: then it shows at once, with no look at all folders.
async fn change(mailbox: &mut Mailbox<Fake>, change: FolderChange) -> bool {
    let shown = AtomicUsize::new(0);
    let progress = || {
        shown.fetch_add(1, Ordering::SeqCst);
    };
    let compare = mailbox.serve(Job::Folder(change), &progress).await.unwrap();
    assert_ne!(compare, shown.load(Ordering::SeqCst) == 1);
    !compare
}

#[tokio::test]
async fn folders_are_made_renamed_and_deleted_on_the_server() {
    let setup = Setup::new();
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    assert!(change(&mut mailbox, FolderChange::Create("Travel".into())).await);
    let travel = id(&setup, "Travel");
    setup.fake.deliver("Travel", raw(1));
    mailbox.sync_all(&nothing).await.unwrap();
    assert!(change(&mut mailbox, FolderChange::Rename(travel, "Trips".into())).await);
    assert!(paths(&setup).contains(&"Trips".into()));
    // The same folder, with its mail.
    assert_eq!(id(&setup, "Trips"), travel);
    assert_eq!(setup.vault.store().uids(travel).unwrap(), [1]);
    assert!(change(&mut mailbox, FolderChange::Delete(travel)).await);
    assert!(!paths(&setup).contains(&"Trips".into()));
    assert!(setup.vault.store().place(travel).unwrap().is_none());
}

#[tokio::test]
async fn a_folder_with_a_role_stays_and_a_refusal_is_said() {
    let setup = Setup::new();
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    let inbox = id(&setup, "INBOX");
    change(&mut mailbox, FolderChange::Delete(inbox)).await;
    change(&mut mailbox, FolderChange::Rename(inbox, "Old".into())).await;
    assert!(paths(&setup).contains(&"INBOX".into()));
    assert!(!change(&mut mailbox, FolderChange::Create("Archive".into())).await);
    let said = mailbox.take_found().refused;
    assert_eq!(said, ["The mail server refused: The folder exists."]);
}

#[tokio::test]
async fn an_emptied_trash_is_empty_on_the_server() {
    let setup = Setup::new();
    assert_eq!(
        setup.fake.lock().folders["Trash"].role,
        Some(NetRole::Trash)
    );
    setup.fake.deliver("Trash", raw(1));
    setup.fake.deliver("Trash", raw(2));
    setup.fake.deliver("INBOX", raw(3));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    // Nothing happens to any other folder.
    let inbox = id(&setup, "INBOX");
    setup.vault.store().empty_trash(inbox).unwrap();
    let trash = id(&setup, "Trash");
    setup.vault.store().empty_trash(trash).unwrap();
    mailbox.push(&nothing).await.unwrap();
    assert!(setup.fake.lock().folders["Trash"].mails.is_empty());
    assert_eq!(setup.fake.lock().folders["INBOX"].mails.len(), 1);
}
