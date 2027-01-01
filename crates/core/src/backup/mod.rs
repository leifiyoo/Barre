//! The settings as a file, to take them to another PC. No passwords and no
//! mail are in it: mail comes from the provider again.

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::protocol::{Account, AccountId, Destination, Folder, FolderId, KeepOffline, Settings};

/// Far more than a full file needs. Larger ones are not read.
pub const LARGEST_BACKUP: usize = 8 * 1024 * 1024;

const VERSION: u32 = 1;
const UNREADABLE: &str = "This is not a settings file of Barre.";
const NEWER: &str = "This file comes from a newer Barre. Update Barre first.";

/// Folders are named, because their numbers differ on each PC.
#[derive(Serialize, Deserialize)]
struct FolderName {
    account: String,
    folder: String,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    address: String,
    name: String,
    sender_name: String,
    signature: String,
    logo: Option<Vec<u8>>,
    logo_width: Option<u32>,
    aliases: Vec<String>,
    keep_offline: KeepOffline,
    notify: bool,
}

#[derive(Serialize, Deserialize)]
struct File {
    barre_settings: u32,
    settings: Settings,
    /// One entry for each filter, in the same order.
    #[serde(default)]
    filter_folders: Vec<Option<FolderName>>,
    #[serde(default)]
    accounts: Vec<Saved>,
}

/// What loading a file changes.
#[derive(Debug)]
pub struct Loaded {
    pub settings: Settings,
    /// Only those that differ from before.
    pub accounts: Vec<Account>,
    /// Addresses in the file that this PC does not have yet.
    pub missing: Vec<String>,
    /// Filters left out because their folder is not there.
    pub lost_filters: usize,
}

pub fn save(
    settings: &Settings,
    accounts: &[Account],
    folders: &HashMap<AccountId, Vec<Folder>>,
) -> Result<String, &'static str> {
    let filter_folders = settings.filters.iter().map(|filter| {
        let Destination::Folder(id) = filter.move_to else {
            return None;
        };
        name_of(id, accounts, folders)
    });
    let accounts_saved = accounts.iter().map(|one| Saved {
        address: one.address.clone(),
        name: one.name.clone(),
        sender_name: one.sender_name.clone(),
        signature: one.signature.clone(),
        logo: one.logo.clone(),
        logo_width: one.logo_width,
        aliases: one.aliases.clone(),
        keep_offline: one.keep_offline,
        notify: one.notify,
    });
    let file = File {
        barre_settings: VERSION,
        filter_folders: filter_folders.collect(),
        accounts: accounts_saved.collect(),
        settings: settings.clone(),
    };
    serde_json::to_string_pretty(&file).map_err(|_| "The settings could not be written.")
}

fn name_of(
    id: FolderId,
    accounts: &[Account],
    folders: &HashMap<AccountId, Vec<Folder>>,
) -> Option<FolderName> {
    accounts.iter().find_map(|account| {
        let mut own = folders.get(&account.id)?.iter();
        let folder = own.find(|folder| folder.id == id)?;
        Some(FolderName {
            account: account.address.clone(),
            folder: folder.name.clone(),
        })
    })
}

/// Settings that protect the user stay as they are on this PC: a file from
/// someone else must not lower them.
pub fn load(
    bytes: &[u8],
    now: &Settings,
    accounts: &[Account],
    folders: &HashMap<AccountId, Vec<Folder>>,
) -> Result<Loaded, &'static str> {
    if bytes.len() > LARGEST_BACKUP {
        return Err(UNREADABLE);
    }
    let file: File = serde_json::from_slice(bytes).map_err(|_| UNREADABLE)?;
    match file.barre_settings {
        VERSION => {}
        0 => return Err(UNREADABLE),
        _ => return Err(NEWER),
    }
    let mut settings = now.clone();
    let theirs = file.settings;
    settings.theme = theirs.theme;
    settings.text_size = theirs.text_size;
    settings.density = theirs.density;
    settings.list_width = theirs.list_width;
    settings.reduce_motion = theirs.reduce_motion;
    settings.glass = theirs.glass;
    settings.mark_read = theirs.mark_read;
    settings.conversations = theirs.conversations;
    settings.undo_send = theirs.undo_send;
    // Import may hide mail previews, but never turn them back on.
    settings.notification_details &= theirs.notification_details;
    settings.sound = theirs.sound;
    settings.keep_running = theirs.keep_running;
    settings.start_with_windows = theirs.start_with_windows;
    for snippet in theirs.snippets {
        let known = settings
            .snippets
            .iter()
            .any(|one| one.name.eq_ignore_ascii_case(&snippet.name));
        if !known {
            settings.snippets.push(snippet);
        }
    }
    settings
        .snippets
        .sort_by_key(|snippet| snippet.name.to_lowercase());
    for address in theirs.blocked_senders {
        let known = settings
            .blocked_senders
            .iter()
            .any(|one| one.eq_ignore_ascii_case(&address));
        if !known {
            settings.blocked_senders.push(address);
        }
    }
    let mut lost_filters = 0;
    let mut names = file.filter_folders.into_iter();
    for mut filter in theirs.filters {
        let name = names.next().flatten();
        if matches!(filter.move_to, Destination::Folder(_)) {
            let found = name.and_then(|name| folder_of(&name, accounts, folders));
            let Some(id) = found else {
                lost_filters += 1;
                continue;
            };
            filter.move_to = Destination::Folder(id);
        }
        if filter.looks_for_something() && !settings.filters.contains(&filter) {
            settings.filters.push(filter);
        }
    }
    let mut changed = Vec::new();
    let mut missing = Vec::new();
    for saved in file.accounts {
        let found = accounts
            .iter()
            .find(|one| one.address.eq_ignore_ascii_case(&saved.address));
        let Some(before) = found else {
            missing.push(saved.address);
            continue;
        };
        let mut account = before.clone();
        take_over(&mut account, saved);
        if account != *before {
            changed.push(account);
        }
    }
    Ok(Loaded {
        settings,
        accounts: changed,
        missing,
        lost_filters,
    })
}

fn folder_of(
    name: &FolderName,
    accounts: &[Account],
    folders: &HashMap<AccountId, Vec<Folder>>,
) -> Option<FolderId> {
    let account = accounts
        .iter()
        .find(|one| one.address.eq_ignore_ascii_case(&name.account))?;
    let mut own = folders.get(&account.id)?.iter();
    own.find(|folder| folder.name == name.folder)
        .map(|one| one.id)
}

fn take_over(account: &mut Account, saved: Saved) {
    let line = |text: String| text.replace(['\r', '\n'], " ");
    let name = line(saved.name);
    if !name.trim().is_empty() {
        account.name = name;
    }
    account.sender_name = line(saved.sender_name);
    account.signature = saved.signature;
    if let Some(picture) = saved.logo.as_deref().and_then(barre_mime::logo) {
        account.logo_width = saved.logo_width.map(|width| picture.width_for(Some(width)));
        account.logo = Some(picture.file.bytes);
    }
    for alias in saved.aliases {
        let known = account
            .aliases
            .iter()
            .chain([&account.address])
            .any(|one| one.eq_ignore_ascii_case(&alias));
        if !known && is_address(&alias) {
            account.aliases.push(alias);
        }
    }
    account.keep_offline = saved.keep_offline;
    // Do not re-enable a muted account when merging an older backup.
    account.notify &= saved.notify;
}

/// Enough to keep line breaks and other text out of a mail header.
pub fn is_address(text: &str) -> bool {
    let clean = !text
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || "<>,;\"".contains(c));
    let parts = text.split_once('@');
    clean
        && parts.is_some_and(|(name, site)| {
            !name.is_empty() && site.contains('.') && !site.contains('@')
        })
}
