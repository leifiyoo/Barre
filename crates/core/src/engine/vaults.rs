use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::lock::forget_key;
use crate::log;
use crate::protocol::Settings;
use crate::sandbox::Reader;
use crate::secrets::SecretStore;
use crate::store::{MailFiles, Store, StoreError};
use crate::sync::{SyncError, Vault};

const DATABASE: &str = "mail.db";
const FILES: &str = "mail";

pub type Opened = (Arc<Vault>, Arc<Vault>, Settings);

/// Opens the stored mail twice, for the accounts and for the window. The window
/// does not wait then while an account writes.
pub fn vaults(
    data: PathBuf,
    secrets: &dyn SecretStore,
    reader: Arc<dyn Reader>,
) -> Result<Opened, SyncError> {
    let database = data.join(DATABASE);
    let (store, key) = Store::open_with_keyring(&database, secrets)?;
    let files = || MailFiles::new(data.join(FILES), &key);
    let again = Store::open(&database, &key)?;
    let settings = store.settings()?;
    store.forget_tries()?;
    store.interrupt_sending()?;
    let vault = Vault::new(store, files()?, reader.clone());
    let views = Vault::new(again, files()?, reader);
    Ok((Arc::new(vault), Arc::new(views), settings))
}

/// Deletes the mail, the settings, the key and the log. Nothing else in the
/// folder is touched.
///
/// The key goes first: without it, nobody can read what is left if this stops
/// in the middle.
pub fn delete_all(data: &Path, secrets: &dyn SecretStore) -> Result<(), SyncError> {
    forget_key(secrets).map_err(StoreError::from)?;
    Store::delete(&data.join(DATABASE))?;
    MailFiles::delete_all(&data.join(FILES))?;
    log::clear();
    log::note("all data was deleted");
    Ok(())
}
