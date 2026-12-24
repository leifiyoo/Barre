//! Adds an account, or signs in to one again. Nothing is stored before both
//! servers took the password.

use tokio::task::JoinHandle;

use super::check::{CHANGED, Check, Refusal};
use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use crate::protocol::{
    AccountId, AccountState, Event, NewAccount, NewLogin, NotAdded, Notice, PinnedCertificate,
    Settings,
};
use crate::providers::{Provider, service_at};
use crate::store::{NewStoredAccount, StoredLogin};

const OTHER_SERVERS: &str = "The servers of this account belong to somebody else.";
const NOT_STORED: &str = "The sign-in could not be saved on this computer.";
const HERE_ALREADY: &str = "This account is already here.";

/// The sign-in that is being checked. Dropping it ends the check.
pub(super) struct Checking {
    task: JoinHandle<()>,
    number: u64,
}

impl Drop for Checking {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// What a check found.
pub(super) enum Checked {
    New(NewStoredAccount, Vec<PinnedCertificate>),
    Again(AccountId, StoredLogin),
    Refused(NotAdded),
    /// The certificate is not the one that the user confirmed for this account.
    Paused(AccountId, AccountState),
}

impl<C: Connect> Core<C> {
    pub async fn add_account(&mut self, new: NewAccount) {
        let address = new.address.trim().to_owned();
        match self.is_here(&address).await {
            Ok(false) => {}
            Ok(true) => return self.not_added(NotAdded::Reason(HERE_ALREADY.into())),
            Err(reason) => return self.not_added(NotAdded::Reason(reason)),
        }
        let mut settings = self.settings.clone();
        pin(&mut settings, &new.pins);
        let provider = Provider::of(&address);
        let check = Check {
            connect: self.connect.clone(),
            settings,
            provider,
            may_pin: true,
            events: self.events.clone(),
            visitor: None,
        };
        self.check(async move {
            check
                .new_account(address, new.login, new.servers, new.pins)
                .await
                .unwrap_or_else(Checked::Refused)
        });
    }

    pub async fn sign_in(&mut self, id: AccountId, login: NewLogin) {
        let known = self.views.run(move |views| {
            let store = views.store();
            // The name can differ from the address.
            Ok((store.servers(id)?, store.user_name(id)?))
        });
        let (servers, user) = match known.await {
            Ok((Some(servers), Some(user))) => (servers, user),
            Ok(_) => return,
            Err(error) => return self.not_added(NotAdded::Reason(error.to_string())),
        };
        // Nobody but the service itself gets to see a token.
        if let NewLogin::Browser(service) = login
            && service_at(&servers.imap.host) != Some(service)
        {
            return self.not_added(NotAdded::Reason(OTHER_SERVERS.into()));
        }
        let mut check = Check {
            connect: self.connect.clone(),
            settings: self.settings.clone(),
            provider: Provider::of(&user),
            may_pin: false,
            events: self.events.clone(),
            visitor: None,
        };
        self.check(async move {
            let tried = async {
                let (login, proof) = check.prove(user, login).await?;
                check.both(&servers, login.user(), &proof).await?;
                Ok(login)
            };
            match tried.await {
                Ok(login) => Checked::Again(id, login),
                Err(Refusal::Changed(state)) => Checked::Paused(id, state),
                Err(refusal) => Checked::Refused(refusal.into()),
            }
        });
    }

    /// The user does not want to wait for the answer any longer.
    pub fn stop_adding(&mut self) {
        self.checking = None;
    }

    fn check(&mut self, work: impl Future<Output = Checked> + Send + 'static) {
        self.checks += 1;
        let number = self.checks;
        let reports = self.reports.clone();
        let task = tokio::spawn(async move {
            // Fails only when the engine is going away.
            let _ = reports.try_send(Report::Checked(number, Box::new(work.await)));
        });
        self.checking = Some(Checking { task, number });
    }

    /// Stores what was checked, unless the user gave up in the meantime.
    pub async fn checked(&mut self, number: u64, found: Checked) {
        if self
            .checking
            .take_if(|check| check.number == number)
            .is_none()
        {
            return;
        }
        match found {
            Checked::New(new, pins) => self.store_account(new, &pins).await,
            Checked::Again(id, login) => {
                if self
                    .write(move |views| Ok(views.store().set_login(id, Some(&login))?))
                    .await
                {
                    self.start(id).await;
                    self.show_accounts().await;
                } else {
                    self.not_added(NotAdded::Reason(NOT_STORED.into()));
                }
            }
            Checked::Refused(why) => self.not_added(why),
            Checked::Paused(id, state) => {
                self.stop(id);
                self.problems.insert(id, state);
                self.not_added(NotAdded::Reason(CHANGED.into()));
                self.show_accounts().await;
            }
        }
    }

    async fn store_account(&mut self, new: NewStoredAccount, pins: &[PinnedCertificate]) {
        // First, or an end in between would leave an account that never
        // connects.
        if !pins.is_empty() {
            let mut settings = self.settings.clone();
            pin(&mut settings, pins);
            self.set_settings(settings).await;
        }
        let stored = self
            .views
            .run(move |views| Ok(views.store().add_account(&new)?));
        match stored.await {
            Ok(id) => {
                self.start(id).await;
                self.show_accounts().await;
            }
            Err(error) => self.not_added(NotAdded::Reason(error.to_string())),
        }
    }

    async fn is_here(&self, address: &str) -> Result<bool, String> {
        let address = address.to_owned();
        let same = self.views.run(move |views| {
            let accounts = views.store().accounts()?;
            Ok(accounts
                .iter()
                .any(|one| one.address.eq_ignore_ascii_case(&address)))
        });
        same.await.map_err(|error| error.to_string())
    }

    fn not_added(&self, why: NotAdded) {
        self.emit(Event::Notice(Notice::NotAdded(why)));
    }
}

fn pin(settings: &mut Settings, new: &[PinnedCertificate]) {
    let pins = &mut settings.pinned_certificates;
    pins.retain(|old| !new.iter().any(|one| one.is_for(&old.host, old.port)));
    pins.extend_from_slice(new);
}
