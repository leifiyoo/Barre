use super::connect::Connect;
use super::run::Core;
use crate::protocol::{AccountId, Command, Event, Role, Settings};
use crate::store::Target;
use crate::sync::{Job, SyncError, Vault};

impl<C: Connect> Core<C> {
    pub async fn handle(&mut self, command: Command) {
        match command {
            Command::Show(view) => self.show(view).await,
            Command::Open(id) => self.open_message(id),
            Command::Find(words) => self.find(words).await,
            Command::Sync(id) => self.sync_now(id).await,
            Command::AddAccount(new) => self.add_account(new).await,
            Command::StopAdding => self.stop_adding(),
            Command::UpdateAccount(account) => self.update_account(account).await,
            Command::RemoveAccount(id) => self.remove_account(id).await,
            Command::SignIn(id, login) => self.sign_in(id, login).await,
            Command::SignOut(id) => self.sign_out(id).await,
            Command::SetSettings(settings) => self.set_settings(*settings).await,
            Command::Trust(address) => self.trust(address).await,
            Command::TrustCertificate(id, sha256) => self.trust_certificate(id, sha256).await,
            // Pictures in the mail are shown anyway, and those on a server come
            // with milestone 8.
            Command::LoadImages(_) => {}
            Command::Set { ids, flag, on } => self.set_flag(ids, flag, on).await,
            Command::Move { ids, to } => self.relocate(ids, Target::Folder(to), "Moved").await,
            Command::Archive(ids) => {
                let archive = Target::Role(Role::Archive);
                self.relocate(ids, archive, "Archived").await;
            }
            Command::Spam(ids) => {
                let spam = Target::Role(Role::Spam);
                self.relocate(ids, spam, "Moved to spam").await;
            }
            Command::Delete(ids) => self.delete(ids).await,
            Command::Undo => self.undo().await,
            Command::Suggest(words) => self.suggest(words).await,
            Command::Send(ticket, mail) => self.send_mail(ticket, mail).await,
            Command::Retry(id) => self.send_again(id).await,
            Command::SaveDraft(mail) => self.save_draft(mail).await,
            // Ends `Core::run`, so it never gets here.
            Command::DeleteAllData => {}
            Command::SaveAttachment { .. }
            | Command::Unsubscribe(_)
            | Command::SetPassphrase(_)
            | Command::Lock
            | Command::Unlock(_)
            | Command::Block(_)
            | Command::SearchServer(_) => self.say("Barre cannot do this yet."),
        }
    }

    /// Writes something for the user. False if it failed, and then they know.
    pub async fn write(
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
        // It waits for the user. The same password again could lock the account.
        if self.problems.contains_key(&id) {
            return;
        }
        let running = self.running.get(&id);
        if !running.is_some_and(|one| one.jobs.try_send(Job::SyncNow).is_ok()) {
            self.start(id).await;
            self.refresh_soon();
        }
    }

    /// Stores the settings, and reports them only if that worked.
    pub async fn set_settings(&mut self, settings: Settings) {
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
