use async_channel::Sender;
use barre_core::mime::Draft;
use barre_core::protocol::{
    Account, AccountId, AccountState, Command, Event, Flag, FolderId, KeepOffline, MessageId,
    Notice, Role, Settings, View,
};
use barre_core::secrecy::{ExposeSecret, SecretString};

use super::DemoState;
use super::fixtures::{GMAIL, ICLOUD, Mail, accounts, folder, mail, p};
use super::mails::{mails, many};
use super::view::sender;

/// Not a folder of any account: messages that could not be sent yet.
pub(super) const OUTBOX: FolderId = FolderId(-1);

/// Everything the demo knows.
pub struct World {
    state: DemoState,
    now: i64,
    events: Sender<Event>,
    pub(super) accounts: Vec<Account>,
    pub(super) mails: Vec<(MessageId, Mail)>,
    pub(super) view: View,
    pub(super) settings: Settings,
    passphrase: Option<SecretString>,
    /// Where the last moved messages were. `None` for one that was new.
    undo: Vec<(MessageId, Option<FolderId>)>,
}

impl World {
    pub fn new(state: DemoState, now: i64, events: Sender<Event>) -> Self {
        let mut accounts = accounts();
        let problem = match state {
            DemoState::FirstSync => AccountState::FirstSync,
            DemoState::SignInExpired => AccountState::SignInExpired,
            DemoState::MailboxFull => {
                AccountState::MailboxFull("5 GB of 5 GB used. New mail is refused.".into())
            }
            DemoState::CertificateChanged => AccountState::CertificateChanged {
                old: std::array::from_fn(|i| (i as u8).wrapping_mul(37)),
                new: std::array::from_fn(|i| (i as u8).wrapping_mul(91).wrapping_add(5)),
            },
            _ => AccountState::Ready,
        };
        if let Some(account) = accounts.first_mut() {
            account.state = problem;
        }
        let mut list = match state {
            DemoState::FirstSync | DemoState::Empty => Vec::new(),
            DemoState::Many => many(now, 100_000),
            _ => mails(now),
        };
        if state == DemoState::SendFailed {
            let mut failed = mail(
                super::fixtures::person("Robin Hale", "me"),
                "Print sizes",
                now - 90,
                vec![p("A2 for the poster, A5 for the flyer.")],
            );
            failed.folder = OUTBOX;
            list.push(failed);
        }
        Self {
            state,
            now,
            events,
            accounts,
            mails: (1..).map(MessageId).zip(list).collect(),
            view: View::AllInboxes,
            settings: Settings::default(),
            passphrase: None,
            undo: Vec::new(),
        }
    }

    /// What an engine reports when it starts.
    pub fn greet(&mut self) {
        self.emit(Event::Settings(Box::new(self.settings.clone())));
        self.refresh();
        match self.state {
            DemoState::Offline => self.emit(Event::Notice(Notice::Offline)),
            DemoState::SendFailed => {
                if let Some((id, _)) = self.mails.iter().find(|(_, mail)| mail.folder == OUTBOX) {
                    self.emit(Event::Notice(Notice::SendFailed {
                        id: *id,
                        reason: "The server refused the address nils@example.com.".into(),
                    }));
                }
            }
            _ => {}
        }
    }

    pub fn handle(&mut self, command: Command) {
        match command {
            Command::Show(view) => {
                self.view = view;
                self.emit(Event::Rows(self.view.clone(), self.rows()));
            }
            Command::Open(id) => self.open(id),
            Command::LoadImages(id) => self.send_images(id, true),
            Command::Set { ids, flag, on } => {
                self.change(&ids, |mail| match flag {
                    Flag::Seen => mail.unread = !on,
                    Flag::Flagged => mail.flagged = on,
                    Flag::Answered => {}
                });
                self.refresh();
            }
            Command::Move { ids, to } => self.relocate(&ids, "Moved", |_| to),
            Command::Archive(ids) => self.relocate_to(&ids, "Archived", Role::Archive),
            Command::Spam(ids) => self.relocate_to(&ids, "Moved to spam", Role::Spam),
            Command::Delete(ids) => self.delete(&ids),
            Command::Undo => self.undo(),
            Command::Send(draft) => self.send(draft, Role::Sent),
            Command::SaveDraft(draft) => self.send(draft, Role::Drafts),
            Command::Retry(id) => {
                self.change(&[id], |mail| mail.folder = folder(ICLOUD, Role::Sent));
                self.emit(Event::Notice(Notice::Sent));
                self.refresh();
            }
            Command::AddAccount(new) => self.add_account(new.address),
            Command::UpdateAccount(changed) => {
                self.change_account(changed.id, |account| *account = changed);
            }
            Command::RemoveAccount(id) => {
                self.accounts.retain(|account| account.id != id);
                self.mails.retain(|(_, mail)| owner(mail.folder) != id);
                self.refresh();
            }
            Command::SignIn(id, _) | Command::TrustCertificate(id, _) => {
                self.change_account(id, |account| account.state = AccountState::Ready);
            }
            Command::SignOut(id) => {
                self.change_account(id, |account| account.state = AccountState::SignInExpired);
            }
            Command::SetSettings(settings) => {
                self.settings = *settings.clone();
                self.emit(Event::Settings(settings));
            }
            Command::SetPassphrase(passphrase) => {
                self.settings.app_lock = passphrase.is_some();
                self.passphrase = passphrase;
                self.emit(Event::Settings(Box::new(self.settings.clone())));
            }
            Command::Lock => self.emit(Event::Locked),
            Command::Unlock(given) => self.unlock(&given),
            Command::Trust(address) => {
                self.settings.trusted_senders.push(address);
                self.emit(Event::Settings(Box::new(self.settings.clone())));
            }
            Command::DeleteAllData => {
                self.accounts.clear();
                self.mails.clear();
                self.settings = Settings::default();
                self.greet();
            }
            Command::Block(address) => {
                let from: Vec<_> = self
                    .mails
                    .iter()
                    .filter(|(_, mail)| sender(&mail.message).1 == address)
                    .map(|(id, _)| *id)
                    .collect();
                self.relocate_to(&from, "Sender blocked", Role::Spam);
            }
            // Nothing to talk to and nothing to write in the demo.
            Command::Unsubscribe(_)
            | Command::Sync(_)
            | Command::SearchServer(_)
            | Command::SaveAttachment { .. } => {}
        }
    }

    pub(super) fn emit(&self, event: Event) {
        // Fails only when the window is gone, and then nobody is listening.
        let _ = self.events.try_send(event);
    }

    /// Reports accounts, folders and the current view again.
    fn refresh(&self) {
        self.emit(Event::Accounts(self.accounts.clone()));
        for account in &self.accounts {
            self.emit(Event::Folders(account.id, self.folders(account.id)));
        }
        self.emit(Event::Rows(self.view.clone(), self.rows()));
    }

    fn change(&mut self, ids: &[MessageId], change: impl Fn(&mut Mail)) {
        for (id, mail) in &mut self.mails {
            if ids.contains(id) {
                change(mail);
            }
        }
    }

    fn change_account(&mut self, id: AccountId, change: impl FnOnce(&mut Account)) {
        if let Some(account) = self.accounts.iter_mut().find(|account| account.id == id) {
            change(account);
        }
        self.refresh();
    }

    fn relocate_to(&mut self, ids: &[MessageId], done: &str, role: Role) {
        self.relocate(ids, done, |mail| folder(owner(mail.folder), role));
    }

    fn relocate(&mut self, ids: &[MessageId], done: &str, to: impl Fn(&Mail) -> FolderId) {
        let mut moved = Vec::new();
        for (id, mail) in &mut self.mails {
            if ids.contains(id) {
                moved.push((*id, Some(mail.folder)));
                mail.folder = to(mail);
            }
        }
        if !moved.is_empty() {
            self.undo = moved;
            self.emit(Event::Undoable(done.into()));
        }
        self.refresh();
    }

    fn delete(&mut self, ids: &[MessageId]) {
        self.mails.retain(|(id, mail)| {
            !(ids.contains(id) && mail.folder == folder(owner(mail.folder), Role::Trash))
        });
        self.relocate_to(ids, "Deleted", Role::Trash);
    }

    fn undo(&mut self) {
        for (id, place) in std::mem::take(&mut self.undo) {
            match place {
                Some(place) => self.change(&[id], |mail| mail.folder = place),
                None => self.mails.retain(|(other, _)| *other != id),
            }
        }
        self.refresh();
    }

    fn send(&mut self, draft: Draft, role: Role) {
        let account = self
            .accounts
            .iter()
            .find(|account| account.address == draft.from.email)
            .map_or(ICLOUD, |account| account.id);
        let body: Vec<_> = draft.text.lines().map(p).collect();
        let mut new = mail(draft.from, &draft.subject, self.now, body).at(account, role);
        new.message.headers.to = draft.to;
        new.message.headers.cc = draft.cc;
        let id = MessageId(self.mails.iter().map(|(id, _)| id.0).max().unwrap_or(0) + 1);
        self.mails.push((id, new));
        if role == Role::Sent {
            self.undo = vec![(id, None)];
            self.emit(Event::Notice(Notice::Sent));
            self.emit(Event::Undoable("Sent".into()));
        }
        self.refresh();
    }

    fn add_account(&mut self, address: String) {
        let id = self.accounts.iter().map(|account| account.id.0).max();
        self.accounts.push(Account {
            id: AccountId(id.unwrap_or(GMAIL.0) + 1),
            name: address.clone(),
            address,
            sender_name: String::new(),
            signature: String::new(),
            aliases: Vec::new(),
            keep_offline: KeepOffline::Year,
            notify: true,
            state: AccountState::Ready,
        });
        self.refresh();
    }

    fn unlock(&self, given: &SecretString) {
        let fits = match &self.passphrase {
            Some(right) => right.expose_secret() == given.expose_secret(),
            None => !given.expose_secret().is_empty(),
        };
        if fits {
            self.emit(Event::Unlocked);
            self.refresh();
        } else {
            self.emit(Event::Notice(Notice::UnlockFailed));
        }
    }
}

fn owner(folder: FolderId) -> AccountId {
    AccountId(folder.0 / 10)
}
