//! Whose mail it is, and who writes.

use barre_core::mime::Address;
use barre_core::protocol::{Account, AccountId, View};

use super::Model;

impl Model {
    /// Every address the user can write from, with the name others see.
    pub fn own_addresses(&self) -> Vec<Address> {
        let ids = self.accounts.iter().map(|account| account.id);
        ids.flat_map(|id| self.addresses_of(id)).collect()
    }

    /// The main address of an account, then its aliases.
    pub fn addresses_of(&self, id: AccountId) -> Vec<Address> {
        let Some(account) = self.accounts.iter().find(|account| account.id == id) else {
            return Vec::new();
        };
        let aliases = account.aliases.iter().map(|alias| Address {
            email: alias.clone(),
            ..account.as_sender()
        });
        std::iter::once(account.as_sender())
            .chain(aliases)
            .collect()
    }

    pub fn account_of(&self, email: &str) -> Option<&Account> {
        Account::owner(&self.accounts, email)
    }

    /// The account of the folder on screen. `None` for views of all accounts.
    pub fn shown_account(&self) -> Option<AccountId> {
        let View::Folder(id) = &self.view else {
            return None;
        };
        let mut all = self.folders.iter();
        let found = all.find(|(_, folders)| folders.iter().any(|folder| folder.id == *id));
        found.map(|(account, _)| *account)
    }

    /// The account that writes new mail: that of the open folder, else the one
    /// from the settings, else the first.
    pub fn writing_account(&self) -> Option<&Account> {
        let find = |id: AccountId| self.accounts.iter().find(move |account| account.id == id);
        self.shown_account()
            .and_then(find)
            .or_else(|| self.settings.default_account.and_then(find))
            .or(self.accounts.first())
    }
}
