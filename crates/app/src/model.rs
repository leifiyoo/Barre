//! What the engine reported last, as plain data for the views.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use barre_core::mime::Address;
use barre_core::protocol::{
    Account, AccountId, Command, Engine, Event, Folder, FolderId, MessageId, Notice, Opened, Role,
    Row, Settings, View,
};
use gpui::RenderImage;

use crate::list::Selection;

pub struct Model {
    engine: Arc<dyn Engine>,
    pub accounts: Vec<Account>,
    /// The engine has reported the accounts, even if there are none.
    pub greeted: bool,
    /// What the command search asked for, and the answer.
    pub found: Option<(String, Vec<Row>)>,
    pub folders: HashMap<AccountId, Vec<Folder>>,
    pub view: View,
    pub rows: Rc<Vec<Row>>,
    /// False until the engine answered for the current view.
    pub loaded: bool,
    pub selection: Selection,
    /// The message in the reader. The content follows a moment later.
    pub open: Option<MessageId>,
    pub opened: Option<Rc<Opened>>,
    /// Pictures of the open message only, so the memory is bounded.
    pub pictures: HashMap<String, Arc<RenderImage>>,
    /// The user asked for the remote pictures of the open message.
    pub images_wanted: bool,
    /// Pictures of closed messages. The window still has to free them.
    unused: Vec<Arc<RenderImage>>,
    pub settings: Settings,
    /// What the last command did, while it can be taken back.
    pub undoable: Option<String>,
    pub offline: bool,
    /// Why messages in the outbox were not sent.
    pub failures: HashMap<MessageId, String>,
    /// A sentence to show once.
    pub error: Option<String>,
    pub locked: bool,
    pub unlock_failed: bool,
}

impl Model {
    pub fn new(engine: Arc<dyn Engine>) -> Self {
        Self {
            engine,
            accounts: Vec::new(),
            greeted: false,
            found: None,
            folders: HashMap::new(),
            view: View::AllInboxes,
            rows: Rc::default(),
            loaded: false,
            selection: Selection::default(),
            open: None,
            opened: None,
            pictures: HashMap::new(),
            images_wanted: false,
            unused: Vec::new(),
            settings: Settings::default(),
            undoable: None,
            offline: false,
            failures: HashMap::new(),
            error: None,
            locked: false,
            unlock_failed: false,
        }
    }

    pub fn send(&self, command: Command) {
        self.engine.send(command);
    }

    pub fn apply(&mut self, event: Event) {
        // An answer that was under way when the app locked must not bring mail
        // back onto the screen.
        if self.locked
            && !matches!(
                event,
                Event::Unlocked | Event::Notice(_) | Event::Settings(_)
            )
        {
            return;
        }
        match event {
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
            Event::Found(words, rows) => self.found = Some((words, rows)),
            Event::NewMail(_) => {}
            Event::Undoable(what) => self.undoable = Some(what),
            Event::Settings(settings) => self.settings = *settings,
            Event::Locked => self.lock(),
            Event::Unlocked => {
                self.locked = false;
                self.unlock_failed = false;
                self.send(Command::Show(self.view.clone()));
            }
            Event::Notice(notice) => self.notice(notice),
        }
    }

    fn notice(&mut self, notice: Notice) {
        match notice {
            Notice::Offline => self.offline = true,
            Notice::Online => self.offline = false,
            Notice::Sent => {}
            Notice::SendFailed { id, reason } => {
                self.failures.insert(id, reason);
            }
            Notice::UnlockFailed => self.unlock_failed = true,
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

    pub fn open(&mut self, id: MessageId) {
        if self.open != Some(id) {
            self.close();
            self.open = Some(id);
            self.send(Command::Open(id));
        }
    }

    pub fn close(&mut self) {
        self.open = None;
        self.opened = None;
        self.images_wanted = false;
        self.unused
            .extend(self.pictures.drain().map(|(_, picture)| picture));
    }

    /// Runs `command` on the marked messages, which leave the list, and opens
    /// the message after them.
    pub fn move_selection(&mut self, command: impl FnOnce(Vec<MessageId>) -> Command) {
        let ids = self.selection.ids(&self.rows);
        if ids.is_empty() {
            return;
        }
        let was_open = self.open.is_some();
        let next = self.selection.leave(&self.rows);
        self.close();
        self.send(command(ids));
        if let Some(next) = next.filter(|_| was_open) {
            self.open(next);
        }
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

    pub fn row(&self, id: MessageId) -> Option<&Row> {
        self.rows.iter().find(|row| row.id == id)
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
        self.accounts.iter().find(|account| {
            let mut all = std::iter::once(&account.address).chain(&account.aliases);
            all.any(|own| own.eq_ignore_ascii_case(email))
        })
    }

    /// Sends a message from the outbox again.
    pub fn retry(&mut self, id: MessageId) {
        self.failures.remove(&id);
        self.send(Command::Retry(id));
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

    /// True if the list shows a folder with this role.
    pub fn in_folder(&self, role: Role) -> bool {
        match &self.view {
            View::Folder(id) => self
                .folder(*id)
                .is_some_and(|folder| folder.role == Some(role)),
            _ => false,
        }
    }

    /// The name above the list.
    pub fn title(&self) -> String {
        match &self.view {
            View::AllInboxes => "All inboxes".into(),
            View::Flagged => "Flagged".into(),
            View::AllSent => "Sent".into(),
            View::Outbox => "Outbox".into(),
            View::Search(words) => words.clone(),
            View::Folder(id) => self
                .folder(*id)
                .map_or_else(String::new, |folder| folder.name.clone()),
        }
    }
}

#[cfg(test)]
mod tests;
