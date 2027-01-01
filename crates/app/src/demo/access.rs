//! Adding accounts and unlocking, as the demo does it.

use barre_core::protocol::{
    Account, AccountId, AccountState, Event, KeepOffline, NewAccount, NewLogin, NotAdded, Notice,
    PinnedCertificate,
};
use barre_core::providers::Provider;
use barre_core::secrecy::{ExposeSecret, SecretString};

use super::DemoState;
use super::fixtures::GMAIL;
use super::world::World;

impl World {
    /// An unknown domain has servers of its own, so that all questions of the
    /// setup can be seen.
    pub(super) fn add_account(&mut self, new: NewAccount) {
        let NewAccount {
            address,
            servers,
            pins,
            login,
        } = new;
        if self.waits_for_browser(&login) {
            return;
        }
        let provider = Provider::of(&address);
        let refusal = match (servers, address.rsplit_once('@')) {
            _ if provider != Provider::Other => None,
            (None, Some((_, domain))) => Some(NotAdded::NoServers(domain.to_owned())),
            (Some(servers), _) if pins.is_empty() => {
                Some(NotAdded::Certificate(PinnedCertificate {
                    host: servers.imap.host,
                    port: servers.imap.port,
                    sha256: std::array::from_fn(|i| (i as u8).wrapping_mul(73).wrapping_add(9)),
                }))
            }
            _ => None,
        };
        if let Some(refusal) = refusal {
            return self.emit(Event::Notice(Notice::NotAdded(refusal)));
        }
        let id = self.accounts.iter().map(|account| account.id.0).max();
        self.accounts.push(Account {
            id: AccountId(id.unwrap_or(GMAIL.0) + 1),
            name: provider.name().unwrap_or(&address).to_owned(),
            address,
            sender_name: String::new(),
            signature: String::new(),
            logo: None,
            logo_width: None,
            aliases: Vec::new(),
            keep_offline: KeepOffline::Year,
            only_here: 0,
            service: provider.service(),
            notify: true,
            state: AccountState::Ready,
        });
        self.refresh();
    }

    /// The page is no real address, so nothing opens.
    pub(super) fn waits_for_browser(&self, login: &NewLogin) -> bool {
        let waits = self.state == DemoState::BrowserOpen && matches!(login, NewLogin::Browser(_));
        if waits {
            self.emit(Event::OpenBrowser("demo".into()));
        }
        waits
    }

    pub(super) fn unlock(&mut self, given: &SecretString) {
        if self.takes(given) {
            self.emit(Event::Unlocked);
            self.refresh();
        }
    }

    pub(super) fn set_passphrase(&mut self, new: Option<SecretString>) {
        self.settings.app_lock = new.is_some();
        self.passphrase = new;
        self.emit(Event::Settings(Box::new(self.settings.clone())));
    }

    pub(super) fn remove_passphrase(&mut self, current: &SecretString) {
        if self.takes(current) {
            self.set_passphrase(None);
        }
    }

    /// Whether this is the passphrase. A wrong one is counted and answered.
    fn takes(&mut self, given: &SecretString) -> bool {
        let fits = match &self.passphrase {
            Some(right) => right.expose_secret() == given.expose_secret(),
            None => !given.expose_secret().is_empty(),
        };
        if fits {
            self.wrong = 0;
        } else {
            self.wrong += 1;
            let wait = match self.wrong.checked_sub(5) {
                Some(more) => 1 << more.min(8),
                None => 0,
            };
            self.emit(Event::Notice(Notice::UnlockFailed {
                wait,
                checked: true,
            }));
        }
        fits
    }
}
