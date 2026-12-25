use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::taken_out::{self, TakenOut};
use crate::lock::{forget_key, is_locked};
use crate::log;
use crate::protocol::{Ai, Settings};
use crate::sandbox::Reader;
use crate::secrets::SecretStore;
use crate::store::{DbKey, MailFiles, Store, StoreError};
use crate::sync::{SyncError, Vault};

const DATABASE: &str = "mail.db";
const FILES: &str = "mail";

/// The mail while it is open.
pub struct Opened {
    pub vault: Arc<Vault>,
    pub views: Arc<Vault>,
    pub settings: Settings,
    /// For setting another passphrase.
    pub key: Arc<DbKey>,
    pub taken_out: Arc<TakenOut>,
}

/// Opens the stored mail twice, for the accounts and for the window. The window
/// does not wait then while an account writes. `key` is there if the user just
/// unlocked it.
pub fn vaults(
    data: PathBuf,
    secrets: &dyn SecretStore,
    reader: Arc<dyn Reader>,
    key: Option<DbKey>,
) -> Result<Opened, SyncError> {
    taken_out::clear(&data);
    let database = data.join(DATABASE);
    let (store, key) = match key {
        Some(key) => (Store::open(&database, &key)?, key),
        None => Store::open_with_keyring(&database, secrets)?,
    };
    let files = || MailFiles::new(data.join(FILES), &key);
    let again = Store::open(&database, &key)?;
    // Opening reads only the first pages. Damage in what the window needs has to
    // show up here, where the user is offered a way out.
    for account in again.accounts()? {
        again.folders(account.id)?;
    }
    let mut settings = store.settings()?;
    // The keyring knows. The two could differ after Barre ended in between.
    settings.app_lock = is_locked(secrets).map_err(StoreError::from)?;
    settings.ai = store.ai()?.as_ref().map(Ai::from);
    store.forget_tries()?;
    store.interrupt_sending()?;
    let vault = Vault::new(store, files()?, reader.clone());
    let views = Vault::new(again, files()?, reader);
    Ok(Opened {
        vault: Arc::new(vault),
        views: Arc::new(views),
        settings,
        key: Arc::new(key),
        taken_out: Arc::new(TakenOut::new(&data)),
    })
}

/// Deletes the mail, the settings, the key, opened attachments and the log. Nothing else in the
/// folder is touched.
///
/// The key goes first: without it, nobody can read what is left if this stops
/// in the middle.
pub fn delete_all(data: &Path, secrets: &dyn SecretStore) -> Result<(), SyncError> {
    forget_key(secrets).map_err(StoreError::from)?;
    Store::delete(&data.join(DATABASE))?;
    MailFiles::delete_all(&data.join(FILES))?;
    taken_out::clear(data);
    log::clear();
    log::note("all data was deleted");
    Ok(())
}
