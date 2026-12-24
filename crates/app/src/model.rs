//! What the engine reported last, as plain data for the views.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use barre_core::mime::Address;
use barre_core::protocol::{
    Account, AccountId, Command, Engine, Event, Folder, FolderId, MessageId, Notice, Opened, Role,
    Row, Service, Settings, Ticket, View,
};
use gpui::RenderImage;

use crate::composer::Unsaved;
use crate::list::{Selection, one_line};

mod accounts;
mod aim;

pub struct Model {
    engine: Arc<dyn Engine>,
    pub accounts: Vec<Account>,
    /// The engine has reported the accounts, even if there are none.
    pub greeted: bool,
    /// What the command search asked for, and the answer.
    pub found: Option<(String, Vec<Row>)>,
    /// People for the start of a name in the composer.
    pub suggested: (String, Vec<Address>),
    pub folders: HashMap<AccountId, Vec<Folder>>,
    pub view: View,
    pub rows: Rc<Vec<Row>>,
    /// False until the engine answered for the current view.
    pub loaded: bool,
    pub selection: Selection,
    /// The message in the reader. The content follows a moment later.
    pub open: Option<MessageId>,
    pub opened: Option<Rc<Opened>>,
    /// Its line as it was when it was opened. The list may not have it.
    open_row: Option<Row>,
    /// Pictures of the open message only, so the memory is bounded.
    pub pictures: HashMap<String, Arc<RenderImage>>,
    /// The user asked for the remote pictures of the open message.
    pub images_wanted: bool,
    /// Pictures of closed messages. The window still has to free them.
    unused: Vec<Arc<RenderImage>>,
    pub settings: Settings,
    /// What the last command did, while it can be taken back.
    pub undoable: Option<String>,
    /// The number of the last mail that was sent.
    tickets: u64,
    pub offline: bool,
    /// Why messages in the outbox were not sent.
    pub failures: HashMap<MessageId, String>,
    /// A sentence to show once.
    pub error: Option<String>,
    pub locked: bool,
    pub unlock_failed: Option<UnlockFailed>,
    pub unsaved: Unsaved,
}

/// Why the lock screen is still there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlockFailed {
    pub reason: String,
    /// Seconds until the next try.
    pub wait: u64,
}

impl Model {
    pub fn new(engine: Arc<dyn Engine>) -> Self {
        Self {
            engine,
            accounts: Vec::new(),
            greeted: false,
            found: None,
            suggested: Default::default(),
            folders: HashMap::new(),
            view: View::AllInboxes,
            rows: Rc::default(),
            loaded: false,
            selection: Selection::default(),
            open: None,
            opened: None,
            open_row: None,
            pictures: HashMap::new(),
            images_wanted: false,
            unused: Vec::new(),
            settings: Settings::default(),
            undoable: None,
            tickets: 0,
            offline: false,
            failures: HashMap::new(),
            error: None,
            locked: false,
            unlock_failed: None,
            unsaved: Unsaved::default(),
        }
    }

    pub fn send(&self, command: Command) {
        self.engine.send(command);
    }

    /// Where this build of Barre can sign in with the browser.
    pub fn browser_services(&self) -> Vec<Service> {
        let all = Service::ALL.into_iter();
        all.filter(|service| self.engine.offers(*service)).collect()
    }

    pub fn next_ticket(&mut self) -> Ticket {
        self.tickets += 1;
        Ticket(self.tickets)
    }

    pub fn apply(&mut self, event: Event) {
        // An answer that was under way when the app locked must not bring mail
        // back onto the screen.
        if self.locked
            && !matches!(
                event,
                Event::Unlocked
                    | Event::StartedOver
                    | Event::Notice(_)
                    | Event::Settings(_)
                    // With the reasons of the server, but without mail.
                    | Event::Failures(_)
            )
        {
            return;
        }
        match event {
            // The setup screen opens it.
            Event::OpenBrowser(_) => {}
            Event::Accounts(accounts) => {
                self.folders
                    .retain(|id, _| accounts.iter().any(|account| account.id == *id));
                self.accounts = accounts;
                let gone = self.opened.as_ref().is_some_and(|opened| {
                    let mut ids = self.accounts.iter().map(|account| account.id);
                    !ids.any(|id| id == opened.account)
                });
                if gone {
                    self.close();
                }
                self.greeted = true;
            }
            Event::Folders(account, folders) => {
                self.folders.insert(account, folders);
            }
            Event::Rows(view, rows) if view == self.view => {
                self.selection.retain(&rows);
                self.rows = Rc::new(rows);
                self.loaded = true;
            }
            Event::Opened(id, opened) if self.open == Some(id) => {
                self.opened = Some(Rc::new(*opened));
            }
            // Answers to a question that nobody asks any more. Pictures go
            // through `add_picture`.
            Event::Rows(..) | Event::Opened(..) | Event::Image(..) => {}
            Event::Suggested(words, people) => self.suggested = (words, people),
            Event::Found(words, rows) => self.found = Some((words, rows)),
            Event::Failures(failures) => self.failures = failures.into_iter().collect(),
            Event::NewMail(_) => {}
            Event::Undoable { what, .. } => self.undoable = Some(what),
            Event::Settings(settings) => self.settings = *settings,
            Event::Locked => self.lock(),
            Event::Unlocked => {
                self.locked = false;
                self.unlock_failed = None;
                self.send(Command::Show(self.view.clone()));
            }
            Event::StartedOver => self.start_over(),
            Event::Notice(notice) => self.notice(notice),
        }
    }

    /// Forgets everything, also what a lock keeps.
    fn start_over(&mut self) {
        self.close();
        *self = Self {
            unused: std::mem::take(&mut self.unused),
            // A late answer must not match a new mail.
            tickets: self.tickets,
            ..Self::new(self.engine.clone())
        };
    }

    fn notice(&mut self, notice: Notice) {
        match notice {
            Notice::Offline => self.offline = true,
            Notice::Online => self.offline = false,
            // The window has the mail and deals with it.
            Notice::Sent(_)
            | Notice::NotSent { .. }
            | Notice::TakenBack(_)
            | Notice::NotAdded(_)
            | Notice::Saved(_)
            | Notice::NotSaved { .. } => {}
            Notice::UnlockFailed { wait, checked } => {
                let reason = match checked {
                    true => "Wrong passphrase.",
                    false => "Too many wrong ones before. This passphrase was not checked.",
                };
                self.unlock_failed = Some(UnlockFailed {
                    reason: reason.into(),
                    wait,
                });
            }
            Notice::CannotUnlock(reason) => {
                self.unlock_failed = Some(UnlockFailed { reason, wait: 0 });
            }
            Notice::Error(sentence) => self.error = Some(sentence),
        }
    }

    /// Drops everything that came out of a mail.
    fn lock(&mut self) {
        self.close();
        let engine = self.engine.clone();
        let unused = std::mem::take(&mut self.unused);
        let settings = std::mem::take(&mut self.settings);
        *self = Self {
            settings,
            unused,
            locked: true,
            // A late answer must not match a new mail.
            tickets: self.tickets,
            // Reported only when it changes. No mail in it.
            offline: self.offline,
            failures: std::mem::take(&mut self.failures),
            // Nobody else has these. They are not shown until it is unlocked.
            unsaved: std::mem::take(&mut self.unsaved),
            ..Self::new(engine)
        };
    }

    pub fn show(&mut self, view: View) {
        if view != self.view {
            self.close();
            self.selection = Selection::default();
            self.rows = Rc::default();
            self.loaded = false;
            self.view = view;
        }
        self.send(Command::Show(self.view.clone()));
    }

    pub fn close(&mut self) {
        self.open = None;
        self.opened = None;
        self.open_row = None;
        self.images_wanted = false;
        self.unused
            .extend(self.pictures.drain().map(|(_, picture)| picture));
    }

    /// Keeps a picture if its message is still open.
    pub fn add_picture(&mut self, id: MessageId, key: String, picture: Arc<RenderImage>) {
        if self.open == Some(id) && !self.locked {
            self.unused.extend(self.pictures.insert(key, picture));
        } else {
            self.unused.push(picture);
        }
    }

    /// Pictures that nobody shows any more.
    pub fn take_unused_pictures(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.unused)
    }

    /// The unread messages of all inboxes.
    pub fn unread(&self) -> u32 {
        self.folders
            .values()
            .flatten()
            .filter(|folder| folder.role == Some(Role::Inbox))
            .map(|folder| folder.unread)
            .sum()
    }

    pub fn folder(&self, id: FolderId) -> Option<&Folder> {
        self.folders
            .values()
            .flatten()
            .find(|folder| folder.id == id)
    }

    /// Sends a message from the outbox again.
    pub fn retry(&mut self, id: MessageId) {
        self.failures.remove(&id);
        self.send(Command::Retry(id));
    }

    /// The name above the list.
    pub fn title(&self) -> String {
        match &self.view {
            View::AllInboxes => "All inboxes".into(),
            View::Flagged => "Flagged".into(),
            View::AllSent => "Sent".into(),
            View::Outbox => "Outbox".into(),
            View::Search(words) => one_line(words),
            View::Folder(id) => self
                .folder(*id)
                .map_or_else(String::new, |folder| one_line(&folder.name)),
        }
    }
}

#[cfg(test)]
mod tests;
