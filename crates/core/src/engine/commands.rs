use super::connect::Connect;
use super::run::Core;
use crate::protocol::{AccountId, Command, Event, Settings};
use crate::sync::{Job, SyncError, Vault};

impl<C: Connect> Core<C> {
    pub async fn handle(&mut self, command: Command) {
        match command {
            Command::Show(view) => self.show(view).await,
            Command::Open(id) => self.open_message(id),
            Command::Find(words) => self.find(words).await,
            Command::Sync(id) => self.sync_now(id).await,
            Command::SetSettings(settings) => self.set_settings(*settings).await,
            Command::Trust(address) => self.trust(address).await,
            // Pictures in the mail are shown anyway, and those on a server come
            // with milestone 8.
            Command::LoadImages(_) => {}
            // Reading a message marks it, and an error each time would only be
            // noise until changes reach the server in milestone 5.
            Command::Set { .. } => {}
            Command::Move { .. }
            | Command::Archive(_)
            | Command::Delete(_)
            | Command::Spam(_)
            | Command::Undo
            | Command::Send(..)
            | Command::Retry(_)
            | Command::SaveDraft(_)
            | Command::SaveAttachment { .. }
            | Command::Unsubscribe(_)
            | Command::AddAccount(_)
            | Command::UpdateAccount(_)
            | Command::RemoveAccount(_)
            | Command::SignIn(..)
            | Command::SignOut(_)
            | Command::TrustCertificate(..)
            | Command::SetPassphrase(_)
            | Command::Lock
            | Command::Unlock(_)
            | Command::DeleteAllData
            | Command::Block(_)
            | Command::SearchServer(_) => self.say("Barre cannot do this yet."),
        }
    }

    /// Writes something for the user. False if it failed, and then they know.
    async fn write(
        &self,
        work: impl FnOnce(&Vault) -> Result<(), SyncError> + Send + 'static,
    ) -> bool {
        let done = self.views.run(work).await;
        if let Err(error) = &done {
            self.fail(error);
        }
        done.is_ok()
    }

    async fn sync_now(&mut self, id: AccountId) {
        let running = self.running.get(&id);
        if !running.is_some_and(|one| one.jobs.try_send(Job::SyncNow).is_ok()) {
            self.start(id).await;
            self.refresh_soon();
        }
    }

    /// Stores the settings, and reports them only if that worked.
    async fn set_settings(&mut self, settings: Settings) {
        let stored = settings.clone();
        if !self
            .write(move |views| Ok(views.store().set_settings(&stored)?))
            .await
        {
            return;
        }
        let pins = settings.pinned_certificates != self.settings.pinned_certificates;
        self.settings = settings;
        self.emit(Event::Settings(Box::new(self.settings.clone())));
        if pins {
            // A certificate that is no longer accepted must not stay in use.
            let running: Vec<_> = self.running.keys().copied().collect();
            for id in running {
                self.start(id).await;
            }
        }
    }

    async fn trust(&mut self, address: String) {
        let mut settings = self.settings.clone();
        let known = &settings.trusted_senders;
        if !known.iter().any(|one| one.eq_ignore_ascii_case(&address)) {
            settings.trusted_senders.push(address);
            self.set_settings(settings).await;
        }
    }
}
