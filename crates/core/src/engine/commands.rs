use secrecy::SecretString;

use super::connect::Connect;
use super::run::Core;
use crate::lock::{self, Cost, UnlockError};
use crate::protocol::{Command, Event, Notice, Role, SenderPictures, Settings};
use crate::store::{StoreError, Target};
use crate::sync::changes::now;
use crate::sync::{SyncError, Vault};

impl<C: Connect> Core<C> {
    pub async fn handle(&mut self, command: Command) {
        match command {
            Command::Show(view) => self.show(view).await,
            Command::OpenMail(path) => self.open_mail_file(path),
            Command::Open(id) => {
                self.open_message(id);
                self.show_conversation().await;
            }
            Command::FindDraft(to) => self.find_draft(to).await,
            Command::Find(words) => self.find(words).await,
            Command::SearchServer(words) => self.search_server(words),
            Command::Refresh => self.look_for_mail(),
            Command::AddAccount(new) => self.add_account(new).await,
            Command::StopAdding => self.stop_adding(),
            Command::UpdateAccount(account) => self.update_account(account).await,
            Command::RemoveAccount(id) => self.remove_account(id).await,
            Command::SignIn(id, login) => self.sign_in(id, login).await,
            Command::SignOut(id) => self.sign_out(id).await,
            Command::SetSettings(settings) => self.set_settings(*settings).await,
            Command::Trust(address) => self.trust(address).await,
            Command::TrustCertificate(id, sha256) => self.trust_certificate(id, sha256).await,
            Command::Block(address) => self.block(address).await,
            Command::Unsubscribe(id) => self.unsubscribe(id).await,
            Command::AnswerInvite { id, answer, queued } => {
                self.answer_invite(id, answer, queued).await
            }
            Command::ShowLists => self.show_lists(),
            Command::Face(site) => self.show_face(site),
            Command::LoadImages(id) => self.load_images(id),
            Command::PageSize(size) => self.set_page_size(size),
            Command::Set { ids, flag, on } => self.set_flag(ids, flag, on).await,
            Command::ReadAll(folders) => self.read_all(folders).await,
            Command::Mute { ids, on } => self.mute(ids, on).await,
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
            Command::Trash(ids) => {
                let trash = Target::Role(Role::Trash);
                self.relocate(ids, trash, "Deleted").await;
            }
            Command::DismissReminder(ids) => self.dismiss_reminders(ids).await,
            Command::Snooze { ids, until } => self.snooze(ids, until).await,
            Command::Unsnooze(ids) => self.unsnooze(ids).await,
            Command::ChangeFolder(account, change) => self.change_folder(account, change),
            Command::EmptyTrash(folder) => self.empty_trash(folder).await,
            Command::Undo => self.undo().await,
            Command::Suggest(words) => self.suggest(words).await,
            Command::Send(ticket, mail) => {
                self.send_mail(ticket, mail).await;
            }
            Command::Retry(id) => self.send_again(id).await,
            Command::Unschedule(id) => self.unschedule(id).await,
            Command::SaveDraft(mail) => self.save_draft(mail).await,
            Command::DiscardDraft { writing, replaces } => {
                self.discard_draft(writing, replaces).await;
            }
            Command::SetPassphrase(new) => self.set_passphrase(new).await,
            Command::RemovePassphrase(current) => self.remove_passphrase(current).await,
            // They end `Core::run`, or there is nothing to do.
            Command::Lock | Command::Unlock(_) | Command::OpenAgain | Command::DeleteAllData => {}
            Command::SaveMail { id, to } => self.save_mail(id, to),
            Command::SaveAttachment { id, part, to } => self.save_attachment(id, part, to),
            Command::SaveAttachments { id, parts, folder } => {
                self.save_attachments(id, parts, folder);
            }
            Command::OpenAttachment { id, part } => self.open_attachment(id, part),
            Command::ShowPages { id, part } => self.show_pages(id, part),
            Command::Thumbnail(ticket, file) => self.show_thumbnail(ticket, file),
            Command::Print(order) => self.print(order),
            Command::SavePdf(order) => self.save_pdf(order),
            Command::ConnectAi(login) => self.connect_ai(login),
            Command::StopConnectingAi => self.asking.stop_connecting(),
            Command::DisconnectAi => self.disconnect_ai().await,
            Command::SetAiModel(id) => self.set_ai_model(id).await,
            Command::Ask(question) => self.ask(question),
            Command::StopAsking(asked) => self.asking.stop(asked),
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

    /// Another passphrase needs the lock turned off first, which takes the old
    /// one.
    async fn set_passphrase(&mut self, new: SecretString) {
        let (secrets, key) = (self.secrets.clone(), self.key.clone());
        let work = move || {
            let done = match lock::is_locked(&*secrets) {
                Ok(false) => lock::set_passphrase(&*secrets, &key, &new, Cost::default()),
                checked => checked.map(drop),
            };
            // It can also be half done, so the keyring says what is true now.
            (done, lock::is_locked(&*secrets))
        };
        let Ok((done, locked)) = tokio::task::spawn_blocking(work).await else {
            return self.fail(&SyncError::Stopped);
        };
        for error in done.err().into_iter().chain(locked.err()) {
            self.fail(&StoreError::from(error).into());
        }
        if let Ok(locked) = locked {
            self.app_lock_is(locked);
        }
    }

    async fn remove_passphrase(&mut self, current: SecretString) {
        let (secrets, key) = (self.secrets.clone(), self.key.clone());
        let work = move || lock::remove_passphrase(&*secrets, &key, &current, now());
        let (wait, checked) = match tokio::task::spawn_blocking(work).await {
            Ok(Ok(())) => return self.app_lock_is(false),
            Ok(Err(UnlockError::Wrong(wait))) => (wait, true),
            Ok(Err(UnlockError::TooSoon(wait))) => (wait, false),
            Ok(Err(UnlockError::Secret(error))) => {
                return self.fail(&StoreError::from(error).into());
            }
            Err(_) => return self.fail(&SyncError::Stopped),
        };
        self.emit(Event::Notice(Notice::UnlockFailed { wait, checked }));
    }

    fn app_lock_is(&mut self, on: bool) {
        self.settings.app_lock = on;
        self.emit(Event::Settings(Box::new(self.settings.clone())));
    }

    pub async fn set_settings(&mut self, mut settings: Settings) {
        // Only a passphrase and a sign-in change these.
        settings.app_lock = self.settings.app_lock;
        settings.ai = self.settings.ai.clone();
        let stored = settings.clone();
        if !self
            .write(move |views| Ok(views.store().set_settings(&stored)?))
            .await
        {
            return;
        }
        let every = settings.summarize_all != self.settings.summarize_all;
        let regroup = settings.conversations != self.settings.conversations;
        let summaries = settings.list_summaries != self.settings.list_summaries
            || settings.summaries_a_day != self.settings.summaries_a_day
            || every;
        let pins = settings.pinned_certificates != self.settings.pinned_certificates;
        // With "All" everything that is there may stay.
        let forget = self.settings.sender_pictures != settings.sender_pictures
            && settings.sender_pictures != SenderPictures::All;
        let load = self.settings.sender_pictures != settings.sender_pictures
            && settings.sender_pictures == SenderPictures::All;
        self.connect.use_own_client(&settings.microsoft_client_id);
        self.settings = settings;
        if forget {
            self.forget_faces().await;
        }
        self.emit(Event::Settings(Box::new(self.settings.clone())));
        if load {
            self.load_faces().await;
        }
        if every {
            self.write(|views| Ok(views.store().forget_skipped_summaries()?))
                .await;
        }
        if summaries {
            self.asking.list = tokio::task::JoinSet::new();
            self.summarize_new();
        }
        if regroup || summaries {
            self.show_rows().await;
            self.show_conversation().await;
        }
        if pins {
            // A certificate that is no longer accepted must not stay in use.
            let running: Vec<_> = self.running.keys().copied().collect();
            for id in running {
                self.start(id).await;
            }
        }
    }
}
