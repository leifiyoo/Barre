use std::collections::HashMap;
use std::sync::Arc;

use async_channel::Sender;
use barre_core::mime::decode_image;
use barre_core::protocol::{
    Account, AccountId, AccountState, AiLogin, Command, Event, Flag, Folder, FolderId, MessageId,
    Notice, PageSize, Role, Settings, Ticket, View,
};
use barre_core::secrecy::SecretString;

use super::DemoState;
use super::fixtures::{ICLOUD, Mail, accounts, folder, folders, mail, p};
use super::mails::{mails, many};
use super::painter::Painter;
use super::view::sender;

/// Not a folder of any account: messages that could not be sent yet.
pub(super) const OUTBOX: FolderId = FolderId(-1);

/// Everything the demo knows.
pub struct World {
    pub(super) state: DemoState,
    pub(super) now: i64,
    events: Sender<Event>,
    pub(super) accounts: Vec<Account>,
    pub(super) mails: Vec<(MessageId, Mail)>,
    pub(super) view: View,
    pub(super) open: Option<MessageId>,
    pub(super) painter: Option<Painter>,
    pub(super) page_size: PageSize,
    /// The open message may show its pictures.
    pub(super) images: bool,
    pub(super) settings: Settings,
    pub(super) passphrase: Option<SecretString>,
    /// Wrong passphrases in a row.
    pub(super) wrong: u32,
    /// Where the last moved messages were. `None` for one that was new.
    pub(super) undo: Vec<(MessageId, Option<FolderId>)>,
    /// The draft of the composer that saved last.
    pub(super) writing: Option<(Ticket, MessageId)>,
    /// The mail that undo would stop.
    pub(super) undo_sent: Option<Ticket>,
    /// The mails that wait for a time of the user's choice.
    pub(super) planned: Vec<(MessageId, i64)>,
    /// Senders that the user unsubscribed from.
    pub(super) left: Vec<String>,
    /// Snoozed mail and when it wakes.
    pub(super) snoozed: Vec<(MessageId, i64)>,
    /// The folders of each account.
    pub(super) tree: HashMap<AccountId, Vec<Folder>>,
}

impl World {
    pub fn new(
        state: DemoState,
        now: i64,
        events: Sender<Event>,
        painter: Option<Painter>,
    ) -> Self {
        let mut accounts = accounts();
        let problem = match state {
            DemoState::FirstSync => AccountState::FirstSync,
            DemoState::SignInExpired | DemoState::BrowserOpen => AccountState::SignInExpired,
            DemoState::NotOffered => AccountState::NotOffered,
            DemoState::MailboxFull => {
                AccountState::MailboxFull("5 GB of 5 GB used. New mail is refused.".into())
            }
            DemoState::CertificateChanged => AccountState::CertificateChanged {
                host: "imap.mail.me.com".into(),
                port: 993,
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
        let tree = accounts.iter().map(|one| (one.id, folders(one.id)));
        Self {
            tree: tree.collect(),
            state,
            now,
            events,
            accounts,
            mails: (1..).map(MessageId).zip(list).collect(),
            left: Vec::new(),
            view: View::AllInboxes,
            open: None,
            painter,
            page_size: PageSize::default(),
            images: false,
            settings: Settings {
                trusted_senders: vec![super::designs::SHOP_ADDRESS.into()],
                ai: Some(super::ai::connected(&AiLogin::ChatGpt)),
                ..Settings::default()
            },
            passphrase: None,
            wrong: 0,
            undo: Vec::new(),
            writing: None,
            undo_sent: None,
            planned: Vec::new(),
            snoozed: Vec::new(),
        }
    }

    /// What an engine reports when it starts.
    pub fn greet(&mut self) {
        self.emit(Event::Settings(Box::new(self.settings.clone())));
        if self.state == DemoState::CannotOpen {
            let reason = "The mail database cannot be read. It is damaged or belongs to another \
                          key. Reset Barre, and it gets your mail from the server again.";
            return self.emit(Event::CannotOpen(reason.into()));
        }
        self.refresh();
        match self.state {
            DemoState::Offline => self.emit(Event::Notice(Notice::Offline)),
            DemoState::SendFailed => {
                if let Some((id, _)) = self.mails.iter().find(|(_, mail)| mail.folder == OUTBOX) {
                    let reason = "The server refused the address nils@example.com.";
                    self.emit(Event::Failures(vec![(*id, reason.into())]));
                }
            }
            _ => {}
        }
    }

    pub fn handle(&mut self, command: Command) {
        match command {
            Command::Show(view) => {
                self.view = view;
                self.emit(self.list());
            }
            Command::Open(id) => {
                self.open = Some(id);
                self.open(id);
            }
            Command::Find(words) => {
                let rows = self.find_words(&words);
                self.emit(Event::Found(words, rows));
            }
            // All its mail is here already.
            Command::SearchServer(words) => {
                let problem = (self.state == DemoState::Offline)
                    .then(|| "Not searched, because there is no connection: iCloud.".into());
                self.emit(Event::Searched { words, problem });
            }
            Command::Suggest(words) => self.suggest(words),
            Command::LoadImages(id) => {
                self.images = true;
                self.send_images(id, true);
                self.paint();
            }
            Command::Face(site) => {
                if let Some(sign) = super::designs::sign(&site) {
                    self.emit(Event::Face(site, Arc::new(sign)));
                }
            }
            Command::PageSize(size) => {
                self.page_size = size;
                self.paint();
            }
            Command::Set { ids, flag, on } => {
                self.change(&ids, |mail| match flag {
                    Flag::Seen => mail.unread = !on,
                    Flag::Flagged => mail.flagged = on,
                    Flag::Answered => {}
                });
                self.refresh();
            }
            Command::ReadAll(folders) => {
                for (_, mail) in &mut self.mails {
                    mail.unread &= !folders.contains(&mail.folder);
                }
                self.refresh();
            }
            Command::Mute { ids, on } => {
                self.mute(&ids, on);
                self.refresh();
            }
            Command::Move { ids, to } => self.relocate(&ids, "Moved", |_| to),
            Command::Archive(ids) => self.relocate_to(&ids, "Archived", Role::Archive),
            Command::Spam(ids) => self.relocate_to(&ids, "Moved to spam", Role::Spam),
            Command::Delete(ids) => self.delete(&ids),
            Command::Trash(ids) => self.relocate_to(&ids, "Deleted", Role::Trash),
            // The demo has no reminders.
            Command::DismissReminder(_) => {}
            Command::ChangeFolder(account, change) => self.change_folder(account, change),
            Command::EmptyTrash(trash) => self.empty_trash(trash),
            Command::Undo => self.undo(),
            Command::Snooze { ids, until } => {
                self.snoozed.extend(ids.into_iter().map(|id| (id, until)));
                self.refresh();
            }
            Command::Unsnooze(ids) => {
                self.snoozed.retain(|(id, _)| !ids.contains(id));
                self.refresh();
            }
            Command::Send(ticket, mail) => self.send(mail, Some(ticket)),
            Command::FindDraft(to) => self.find_draft(to),
            Command::SaveDraft(mail) => self.send(mail, None),
            Command::DiscardDraft { writing, replaces } => self.discard(writing, replaces),
            Command::Unschedule(id) => self.unschedule(id),
            Command::Retry(id) => {
                self.change(&[id], |mail| mail.folder = folder(ICLOUD, Role::Sent));
                self.emit(Event::Notice(Notice::Sent(None)));
                self.refresh();
            }
            Command::AddAccount(new) => self.add_account(new),
            Command::UpdateAccount(changed) => {
                self.change_account(changed.id, |account| *account = changed);
            }
            Command::RemoveAccount(id) => {
                self.accounts.retain(|account| account.id != id);
                self.mails.retain(|(_, mail)| owner(mail.folder) != id);
                self.refresh();
            }
            Command::SignIn(_, login) if self.waits_for_browser(&login) => {}
            Command::SignIn(id, _) | Command::TrustCertificate(id, _) => {
                self.change_account(id, |account| account.state = AccountState::Ready);
            }
            Command::SignOut(id) => {
                self.change_account(id, |account| account.state = AccountState::SignInExpired);
            }
            Command::SetSettings(settings) => {
                self.settings = *settings.clone();
                self.emit(Event::Settings(settings));
                self.refresh();
            }
            Command::SetPassphrase(new) => self.set_passphrase(Some(new)),
            Command::RemovePassphrase(current) => self.remove_passphrase(&current),
            Command::Lock => self.emit(Event::Locked),
            Command::Unlock(given) => self.unlock(&given),
            Command::Trust(address) => {
                self.settings.trusted_senders.push(address);
                self.emit(Event::Settings(Box::new(self.settings.clone())));
                if let Some(id) = self.open {
                    self.open(id);
                }
            }
            Command::OpenAgain => {
                self.state = DemoState::Normal;
                self.greet();
            }
            Command::DeleteAllData => {
                self.state = DemoState::Normal;
                self.accounts.clear();
                self.mails.clear();
                self.settings = Settings::default();
                self.passphrase = None;
                self.wrong = 0;
                self.emit(Event::StartedOver);
                self.greet();
            }
            Command::Block(address) => {
                let from: Vec<_> = self
                    .mails
                    .iter()
                    .filter(|(_, mail)| sender(&mail.message).1 == address)
                    .map(|(id, _)| *id)
                    .collect();
                self.settings.blocked_senders.push(address);
                self.emit(Event::Settings(Box::new(self.settings.clone())));
                self.relocate_to(&from, "Sender blocked", Role::Spam);
            }
            // Nothing to talk to and nothing to write in the demo.
            Command::Unsubscribe(id) => {
                self.leave(id);
                let said = "Unsubscribed. It can take a few days.";
                self.emit(Event::Notice(Notice::Done(said.into())));
                self.emit(Event::Left(id));
            }
            Command::ShowLists => self.show_lists(),
            Command::StopAdding | Command::AnswerInvite { .. } => {}
            Command::Refresh => self.emit(Event::Refreshed),
            Command::OpenMail(_) => {
                let none = "The demo opens no files.";
                self.emit(Event::Notice(Notice::Error(none.into())));
            }
            Command::SaveAttachment { .. }
            | Command::SaveMail { .. }
            | Command::SaveAttachments { .. }
            | Command::OpenAttachment { .. } => {
                let none = "The demo neither saves nor opens files.";
                self.emit(Event::Notice(Notice::Error(none.into())));
            }
            Command::ShowPages { id, part } => self.send_pages(id, part),
            Command::Thumbnail(ticket, file) => {
                let picture = decode_image(&file).ok().map(Arc::new);
                self.emit(Event::Thumbnail(ticket, picture));
            }
            Command::Print(order) => {
                // Fails only when nobody waits any more.
                let _ = order.done.try_send(Err("The demo does not print.".into()));
            }
            Command::SavePdf(order) => {
                let _ = order.done.try_send(Err("The demo does not print.".into()));
            }
            Command::StopConnectingAi => {}
            Command::ConnectAi(login) => {
                self.settings.ai = Some(super::ai::connected(&login));
                self.emit(Event::Settings(Box::new(self.settings.clone())));
            }
            Command::SetAiModel(id) => {
                if let Some(ai) = &mut self.settings.ai {
                    ai.model = id;
                }
                self.emit(Event::Settings(Box::new(self.settings.clone())));
            }
            Command::DisconnectAi => {
                self.settings.ai = None;
                self.emit(Event::Settings(Box::new(self.settings.clone())));
            }
            Command::Ask(question) => {
                let asked = question.asked();
                let answer = Event::Answer(asked, Ok(super::ai::answer(&question)));
                if cfg!(test) {
                    self.emit(answer);
                    return;
                }
                let events = self.events.clone();
                // As long as a real one takes, so that the wait can be seen.
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(2400));
                    // Fails only when the window is gone.
                    let _ = events.try_send(answer);
                });
            }
            Command::StopAsking(_) => {}
        }
    }

    pub(super) fn emit(&self, event: Event) {
        // Fails only when the window is gone, and then nobody is listening.
        let _ = self.events.try_send(event);
    }

    /// Reports accounts, folders and the current view again.
    pub(super) fn refresh(&self) {
        let mut accounts = self.accounts.clone();
        for account in &mut accounts {
            let mut all = self.mails.iter();
            let waits = all.any(|(_, mail)| mail.folder == OUTBOX && account.id == ICLOUD);
            account.only_here = waits.into();
        }
        self.emit(Event::Accounts(accounts));
        let waits = |id| self.find(id).is_some_and(|mail| mail.folder == OUTBOX);
        let planned = self.planned.iter().filter(|(id, _)| waits(*id));
        self.emit(Event::Scheduled(planned.copied().collect()));
        for account in &self.accounts {
            self.emit(Event::Folders(account.id, self.folders(account.id)));
        }
        self.emit(self.list());
        if let Some(id) = self.open {
            self.emit(Event::Conversation(id, self.conversation(id)));
        }
    }

    pub(super) fn change(&mut self, ids: &[MessageId], change: impl Fn(&mut Mail)) {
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

    fn undo(&mut self) {
        for (id, place) in std::mem::take(&mut self.undo) {
            match place {
                Some(place) => self.change(&[id], |mail| mail.folder = place),
                None => self.mails.retain(|(other, _)| *other != id),
            }
        }
        if let Some(ticket) = self.undo_sent.take() {
            self.emit(Event::Notice(Notice::TakenBack(ticket)));
        }
        self.refresh();
    }
}

pub(super) fn owner(folder: FolderId) -> AccountId {
    AccountId(folder.0 / 10)
}
