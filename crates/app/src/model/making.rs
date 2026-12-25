//! Folders that were asked for and that the server has not confirmed yet. They
//! show at once, because a server can take seconds.

use barre_core::protocol::{AccountId, Command, Folder, FolderChange};

use super::Model;

impl Model {
    pub fn make_folder(&mut self, account: AccountId, name: String) {
        self.making.push((account, name.clone()));
        let change = FolderChange::Create(name);
        self.send(Command::ChangeFolder(account, change));
    }

    /// The names that wait in this account.
    pub fn waiting_folders(&self, account: AccountId) -> impl Iterator<Item = &str> {
        let own = self.making.iter().filter(move |(of, _)| *of == account);
        own.map(|(_, name)| name.as_str())
    }

    /// A folder that was not there before has arrived. The server may spell its
    /// name in another way, so any new one counts.
    pub(super) fn folders_arrived(&mut self, account: AccountId, folders: &[Folder]) {
        let old = self.folders.get(&account).map(Vec::as_slice);
        let new = |folder: &Folder| {
            let mut old = old.unwrap_or_default().iter();
            !old.any(|before| before.id == folder.id)
        };
        if folders.iter().any(new) {
            self.making.retain(|(of, _)| *of != account);
        }
    }
}
