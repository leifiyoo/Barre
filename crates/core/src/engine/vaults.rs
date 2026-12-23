use std::path::PathBuf;
use std::sync::Arc;

use crate::protocol::Settings;
use crate::sandbox::Reader;
use crate::secrets::SecretStore;
use crate::store::{MailFiles, Store};
use crate::sync::{SyncError, Vault};

/// Opens the stored mail twice, for the accounts and for the window. The window
/// does not wait then while an account writes.
pub fn vaults(
    data: PathBuf,
    secrets: &dyn SecretStore,
    reader: Arc<dyn Reader>,
) -> Result<(Arc<Vault>, Arc<Vault>, Settings), SyncError> {
    let database = data.join("mail.db");
    let (store, key) = Store::open_with_keyring(&database, secrets)?;
    let files = || MailFiles::new(data.join("mail"), &key);
    let again = Store::open(&database, &key)?;
    let settings = store.settings()?;
    store.forget_tries()?;
    store.interrupt_sending()?;
    let vault = Vault::new(store, files()?, reader.clone());
    let views = Vault::new(again, files()?, reader);
    Ok((Arc::new(vault), Arc::new(views), settings))
}
