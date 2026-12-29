//! What the engine reported last, as plain data for the views.

use barre_i18n::{t, translate};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use barre_core::mime::Address;
use barre_core::protocol::{
    Account, AccountId, AttachmentRow, Command, Engine, Event, Folder, FolderId, MailingList,
    MessageId, Notice, Opened, Role, Row, Service, Settings, Ticket, View,
};
use gpui::RenderImage;

use crate::composer::Unsaved;
use crate::drag::Ghost;
use crate::list::{Selection, one_line};
use crate::updates::Update;

mod accounts;
mod ai;
mod aim;
mod forget;
mod reading;
mod servers;
mod tile;
mod unread;

pub use ai::{AiWay, Connecting, Said, Summary};
pub use reading::{Design, Document, Sheet};
pub use servers::Servers;
pub use tile::Tile;

pub struct Model {
    engine: Arc<dyn Engine>,
    pub accounts: Vec<Account>,
    /// The engine has reported the accounts, even if there are none.
    pub greeted: bool,
    /// What the command search asked for, and the answer.
    pub found: Option<(String, Vec<Row>)>,
    /// The last search that the servers were asked for.
    pub servers: Option<(String, Servers)>,
    /// People for the start of a name in the composer.
    pub suggested: (String, Vec<Address>),
    pub folders: HashMap<AccountId, Vec<Folder>>,
    pub view: View,
    pub rows: Rc<Vec<Row>>,
    /// All of the view, also what `unread_only` hides.
    every: Rc<Vec<Row>>,
    pub unread_only: bool,
    /// The attached files, while their list is on screen.
    pub files: Rc<Vec<AttachmentRow>>,
    /// False until the engine answered for the current view.
    pub loaded: bool,
    pub selection: Selection,
    /// Alive while mails are dragged.
    pub carried: gpui::WeakEntity<Ghost>,
    /// The message in the reader. The content follows a moment later.
    pub open: Option<MessageId>,
    pub opened: Option<Rc<Opened>>,
    /// It and the others of its conversation, oldest first.
    pub conversation: Rc<Vec<Row>>,
    /// Its line as it was when it was opened. The list may not have it.
    open_row: Option<Row>,
    /// Why the open message is not on screen, if it could not be opened.
    pub not_opened: Option<String>,
    /// Pictures of the open message only, so the memory is bounded.
    pub pictures: HashMap<String, Arc<RenderImage>>,
    /// The attached documents of the open message, by their part.
    pub documents: HashMap<u32, Document>,
    /// How the open message looks.
    pub design: Design,
    /// The user wants only the text of the open message.
    pub as_text: bool,
    /// The user asked for the remote pictures of the open message.
    pub images_wanted: bool,
    /// False for invented mail.
    pub real: bool,
    /// Pictures of closed messages. The window still has to free them.
    unused: Vec<Arc<RenderImage>>,
    pub settings: Settings,
    /// Sites that have not answered about their logo yet.
    pub logos_loading: usize,
    /// Senders of newsletters. `None` until they were asked for.
    pub lists: Option<Vec<MailingList>>,
    /// Mails whose list is being left right now.
    pub leaving: HashSet<MessageId>,
    /// What the last command did, while it can be taken back.
    pub undoable: Option<String>,
    /// The number of the last mail that was sent.
    tickets: u64,
    /// The user asked for new mail, and the servers have not answered yet.
    pub refreshing: bool,
    pub offline: bool,
    /// Folders that the server is still making, by account and name.
    making: Vec<(AccountId, String)>,
    /// Why messages in the outbox were not sent.
    pub failures: HashMap<MessageId, String>,
    /// When messages in the outbox are to be sent.
    pub scheduled: HashMap<MessageId, i64>,
    /// The scheduled message that opens again once it is a draft.
    pub editing: Option<MessageId>,
    /// A sentence to show once.
    pub error: Option<String>,
    /// The same about something that worked. One of both at a time.
    pub news: Option<String>,
    pub locked: bool,
    pub unlock_failed: Option<UnlockFailed>,
    pub unsaved: Unsaved,
    /// What the AI says about the open message.
    pub summary: Option<Summary>,
    /// `None` if nothing is being connected.
    pub connecting: Option<Connecting>,
    pub update: Update,
    /// This build knows where to report that it is used.
    pub statistics: bool,
}

/// Why the lock screen is still there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlockFailed {
    pub reason: String,
    /// Seconds until the next try.
    pub wait: u64,
}

impl Model {
    pub fn new(engine: Arc<dyn Engine>, real: bool) -> Self {
        Self {
            engine,
            accounts: Vec::new(),
            greeted: false,
            found: None,
            servers: None,
            suggested: Default::default(),
            folders: HashMap::new(),
            view: View::AllInboxes,
            rows: Rc::default(),
            every: Rc::default(),
            unread_only: false,
            files: Rc::default(),
            loaded: false,
            selection: Selection::default(),
            carried: gpui::WeakEntity::new_invalid(),
            open: None,
            opened: None,
            conversation: Rc::default(),
            open_row: None,
            not_opened: None,
            pictures: HashMap::new(),
            documents: HashMap::new(),
            design: Design::None,
            as_text: false,
            images_wanted: false,
            real,
            unused: Vec::new(),
            settings: Settings::default(),
            logos_loading: 0,
            lists: None,
            leaving: HashSet::new(),
            undoable: None,
            tickets: 0,
            refreshing: false,
            offline: false,
            making: Vec::new(),
            failures: HashMap::new(),
            scheduled: HashMap::new(),
            editing: None,
            error: None,
            news: None,
            locked: false,
            unlock_failed: None,
            unsaved: Unsaved::default(),
            summary: None,
            connecting: None,
            update: Update::Unchecked,
            statistics: false,
        }
    }

    /// The list can take a long time to answer, so nobody waits for it. A second
    /// click meanwhile does nothing.
    pub fn leave_list(&mut self, id: MessageId) {
        if self.leaving.insert(id) {
            self.send(Command::Unsubscribe(id));
        }
    }

    pub fn send(&self, command: Command) {
        self.engine.send(command);
    }

    /// Where this build of Barre can sign in with the browser.
    pub fn browser_services(&self) -> Vec<Service> {
        let all = Service::ALL.into_iter();
        let own = !self.settings.microsoft_client_id.is_empty();
        all.filter(|service| {
            self.engine.offers(*service) || (own && *service == Service::Microsoft)
        })
        .collect()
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
                    | Event::Scheduled(_)
            )
        {
            return;
        }
        match event {
            // The setup screen opens it.
            Event::OpenBrowser(_) | Event::OpenFile(_) | Event::DraftFound(..) => {}
            // The window shows a page for it.
            Event::CannotOpen(_) => {}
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
                let had = |all: &Self, id| all.folder(id).is_some();
                let open = match self.view {
                    View::Folder(id) if had(self, id) => Some(id),
                    _ => None,
                };
                self.folders_arrived(account, &folders);
                self.folders.insert(account, folders);
                if open.is_some_and(|id| !had(self, id)) {
                    self.show(View::AllInboxes);
                }
            }
            Event::Rows(view, rows) if view == self.view => self.rows_arrived(rows),
            Event::Attachments(files) if self.view == View::Attachments => {
                self.files = Rc::new(files);
                self.loaded = true;
            }
            Event::Opened(id, opened) if self.open == Some(id) || id.is_file() => {
                self.not_opened = None;
                if self.open != Some(id) {
                    // It is in no list.
                    self.close();
                    self.selection = Selection::default();
                    self.open = Some(id);
                }
                match (opened.designed, &self.design) {
                    // The same message again. Its page stays until the next one.
                    (true, Design::Drawn(_)) => {}
                    (true, _) => self.set_design(Design::Coming),
                    (false, _) => self.set_design(Design::None),
                }
                self.opened = Some(Rc::new(*opened));
            }
            Event::Conversation(id, rows) if self.open == Some(id) => {
                self.conversation = Rc::new(rows);
            }
            // Answers to a question that nobody asks any more. Pictures go
            // through `add_picture` and `add_page`.
            Event::Rows(..)
            | Event::Attachments(..)
            | Event::Conversation(..)
            | Event::Opened(..)
            | Event::Image(..)
            | Event::Thumbnail(..)
            | Event::Face(..)
            | Event::Sheet { .. }
            | Event::Page(..) => {}
            Event::Suggested(words, people) => self.suggested = (words, people),
            Event::Found(words, rows) => self.found = Some((words, rows)),
            Event::Searched { words, problem } => self.servers_answered(&words, problem),
            Event::Failures(failures) => self.failures = failures.into_iter().collect(),
            Event::Scheduled(all) => self.scheduled = all.into_iter().collect(),
            Event::NewMail(_) => {}
            Event::LogosLoading(left) => self.logos_loading = left,
            Event::Refreshed => self.refreshing = false,
            Event::Undoable { what, .. } => self.undoable = Some(translate(&what).into_owned()),
            Event::Lists(lists) => self.lists = Some(lists),
            Event::Left(id) => {
                self.leaving.remove(&id);
            }
            Event::Settings(settings) => {
                if settings.ai.is_some() {
                    self.connecting = None;
                } else {
                    self.close_summary();
                }
                self.settings = *settings;
            }
            Event::Answer(asked, answer) => self.answered(asked, answer),
            Event::AiRefused(reason) => self.ai_refused(reason),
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

    fn notice(&mut self, notice: Notice) {
        match notice {
            Notice::Offline => {
                self.offline = true;
                // What was asked for is lost with the connection.
                self.making.clear();
            }
            Notice::Online => {
                self.offline = false;
                // What could not be fetched can be now.
                self.open_again();
            }
            // The window has the mail and deals with it.
            Notice::Sent(_)
            | Notice::NotSent { .. }
            | Notice::TakenBack(_)
            | Notice::Unscheduled(_)
            | Notice::NotAdded(_)
            | Notice::Saved(_)
            | Notice::NotSaved { .. } => {}
            Notice::UnlockFailed { wait, checked } => {
                let reason = match checked {
                    true => t("Wrong passphrase."),
                    false => t("Too many wrong tries. This passphrase was not checked."),
                };
                self.unlock_failed = Some(UnlockFailed {
                    reason: reason.into(),
                    wait,
                });
            }
            Notice::CannotUnlock(reason) => {
                let reason = translate(&reason).into_owned();
                self.unlock_failed = Some(UnlockFailed { reason, wait: 0 });
            }
            Notice::NotOpened { id, reason } => {
                if self.open == Some(id) && self.opened.is_none() {
                    self.not_opened = Some(translate(&reason).into_owned());
                }
            }
            Notice::Error(sentence) => {
                // Perhaps a folder was refused. It must not wait for ever.
                self.making.clear();
                self.error = Some(translate(&sentence).into_owned());
                self.news = None;
            }
            Notice::Done(sentence) => {
                self.news = Some(translate(&sentence).into_owned());
                self.error = None;
            }
        }
    }

    /// Looks for new mail in all accounts.
    pub fn refresh(&mut self) {
        if !self.refreshing && !self.locked && !self.accounts.is_empty() {
            self.refreshing = true;
            self.send(Command::Refresh);
        }
    }

    pub fn show(&mut self, view: View) {
        if view != self.view {
            self.close();
            self.selection = Selection::default();
            self.rows = Rc::default();
            self.every = Rc::default();
            self.unread_only = false;
            self.files = Rc::default();
            self.loaded = false;
            self.view = view;
        }
        self.send(Command::Show(self.view.clone()));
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

    /// Makes a draft of a scheduled message again, to change it or to leave it.
    pub fn unschedule(&mut self, id: MessageId, edit: bool) {
        self.editing = edit.then_some(id);
        self.send(Command::Unschedule(id));
    }

    /// The trash folders whose mail the list shows.
    pub fn trashes_in_view(&self) -> Vec<FolderId> {
        let all = self.folders.values().flatten();
        let trashes = all.filter(|folder| folder.role == Some(Role::Trash));
        let shown = trashes.filter(|folder| match self.view {
            View::AllTrash => true,
            View::Folder(id) => folder.id == id,
            _ => false,
        });
        shown.map(|folder| folder.id).collect()
    }

    /// The spam folder that the list shows.
    pub fn spam_in_view(&self) -> Option<FolderId> {
        let mut all = self.folders.values().flatten();
        let View::Folder(id) = self.view else {
            return None;
        };
        let spam = all.find(|folder| folder.id == id && folder.role == Some(Role::Spam));
        spam.map(|folder| folder.id)
    }

    /// The name above the list.
    pub fn title(&self) -> String {
        match &self.view {
            View::AllInboxes => t("All inboxes").into(),
            View::Flagged => t("Pinned").into(),
            View::AllDrafts => t("Drafts").into(),
            View::AllSent => t("Sent").into(),
            View::AllArchived => t("Archive").into(),
            View::AllTrash => t("Trash").into(),
            View::Outbox => t("Outbox").into(),
            View::Attachments => t("Attachments").into(),
            View::Snoozed => t("Reminders").into(),
            View::Search(words) => one_line(words),
            View::Folder(id) => self
                .folder(*id)
                .map_or_else(String::new, |folder| one_line(&folder.name)),
        }
    }
}

mod making;
#[cfg(test)]
mod tests;
