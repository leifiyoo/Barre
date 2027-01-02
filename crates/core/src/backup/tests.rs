use super::*;
use crate::protocol::{AccountState, ConfirmLinks, Filter, RemoteImages, Snippet};

fn account(id: i64, address: &str) -> Account {
    Account {
        id: AccountId(id),
        address: address.into(),
        name: "Me".into(),
        sender_name: String::new(),
        signature: String::new(),
        logo: None,
        logo_width: None,
        aliases: Vec::new(),
        keep_offline: KeepOffline::default(),
        notify: true,
        only_here: 0,
        service: None,
        state: AccountState::default(),
    }
}

fn folders(account: i64, folder: i64) -> HashMap<AccountId, Vec<Folder>> {
    let folder = Folder {
        id: FolderId(folder),
        name: "Bills".into(),
        role: None,
        unread: 0,
    };
    HashMap::from([(AccountId(account), vec![folder])])
}

fn settings() -> Settings {
    Settings {
        filters: vec![Filter {
            from: "shop".into(),
            move_to: Destination::Folder(FolderId(5)),
            ..Filter::default()
        }],
        snippets: vec![Snippet {
            name: "hi".into(),
            text: "Hello!".into(),
        }],
        blocked_senders: vec!["bad@example.com".into()],
        ..Settings::default()
    }
}

#[test]
fn what_is_saved_comes_back_on_another_pc() {
    let mut old = account(1, "me@example.com");
    old.signature = "Best".into();
    old.aliases = vec!["sales@example.com".into()];
    let file = save(&settings(), &[old], &folders(1, 5)).unwrap();
    // Other numbers there.
    let new = account(7, "ME@example.com");
    let now = Settings::default();
    let loaded = load(file.as_bytes(), &now, &[new], &folders(7, 40)).unwrap();
    assert_eq!(
        loaded.settings.filters[0].move_to,
        Destination::Folder(FolderId(40))
    );
    assert_eq!(loaded.settings.snippets.len(), 1);
    assert_eq!(loaded.settings.blocked_senders.len(), 1);
    assert_eq!(loaded.accounts[0].signature, "Best");
    assert_eq!(loaded.accounts[0].aliases, ["sales@example.com"]);
    assert_eq!((loaded.lost_filters, loaded.missing.len()), (0, 0));
    // A second time adds nothing.
    let again = load(
        file.as_bytes(),
        &loaded.settings,
        &loaded.accounts,
        &folders(7, 40),
    )
    .unwrap();
    assert_eq!(again.settings, loaded.settings);
    assert!(again.accounts.is_empty());
}

#[test]
fn what_is_not_there_yet_is_named() {
    let file = save(&settings(), &[account(1, "me@example.com")], &folders(1, 5)).unwrap();
    let loaded = load(file.as_bytes(), &Settings::default(), &[], &HashMap::new()).unwrap();
    assert_eq!(loaded.missing, ["me@example.com"]);
    assert_eq!(loaded.lost_filters, 1);
    assert!(loaded.settings.filters.is_empty());
}

#[test]
fn a_file_cannot_lower_protection() {
    let careless = Settings {
        remote_images: RemoteImages::Always,
        confirm_links: ConfirmLinks::Never,
        strip_tracking: false,
        app_lock: false,
        trusted_senders: vec!["spy@example.com".into()],
        ..Settings::default()
    };
    let file = save(&careless, &[], &HashMap::new()).unwrap();
    let now = Settings {
        app_lock: true,
        notification_details: false,
        ..Settings::default()
    };
    let loaded = load(file.as_bytes(), &now, &[], &HashMap::new()).unwrap();
    assert_eq!(loaded.settings, now);
}

#[test]
fn hostile_files_are_refused_or_cleaned() {
    let now = Settings::default();
    let none = HashMap::new();
    for bad in [
        "",
        "null",
        "{}",
        "[1,2",
        "{\"barre_settings\":0,\"settings\":{}}",
    ] {
        assert_eq!(
            load(bad.as_bytes(), &now, &[], &none).unwrap_err(),
            UNREADABLE
        );
    }
    let newer = "{\"barre_settings\":9,\"settings\":{}}";
    assert_eq!(load(newer.as_bytes(), &now, &[], &none).unwrap_err(), NEWER);
    let large = vec![b' '; LARGEST_BACKUP + 1];
    assert!(load(&large, &now, &[], &none).is_err());
    let injected = "{\"barre_settings\":1,\"settings\":{},\"accounts\":[{\"address\":\
        \"me@example.com\",\"sender_name\":\"A\\r\\nBcc: x@y.z\",\
        \"aliases\":[\"a@b.cc\\r\\nBcc: x@y.z\",\"no\"],\"logo\":[1,2,3]}]}";
    let mine = [account(1, "me@example.com")];
    let loaded = load(injected.as_bytes(), &now, &mine, &none).unwrap();
    let account = &loaded.accounts[0];
    assert!(!account.sender_name.contains(['\r', '\n']));
    assert!(account.aliases.is_empty() && account.logo.is_none());
}

#[test]
fn importing_a_backup_keeps_a_muted_account_quiet() {
    let mut local = account(1, "local@example.com");
    let file = save(
        &Settings::default(),
        std::slice::from_ref(&local),
        &HashMap::new(),
    )
    .unwrap();
    local.notify = false;
    let loaded = load(
        file.as_bytes(),
        &Settings::default(),
        &[local],
        &HashMap::new(),
    )
    .unwrap();
    assert!(loaded.accounts.is_empty());
}
