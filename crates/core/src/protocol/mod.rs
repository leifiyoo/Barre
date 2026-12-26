//! What the app and the engine say to each other.
//!
//! The app sends a `Command` and later receives `Event`s. It never waits for an
//! answer, so a slow server cannot block the window.

mod command;
mod event;
mod filter;
mod settings;
mod spoken;

pub use barre_net::{AiModel, AiProvider, Service};
pub use command::{
    AiLogin, Asked, Command, FolderChange, NewAccount, NewLogin, OpenMail, Outgoing, PageSize,
    Printing, Question, ServerAddress, Servers,
};
pub use event::{
    Account, AccountState, AttachmentRow, Event, Flag, Folder, MOST_PAGES, MailingList, NotAdded,
    Notice, Opened, Role, Row, View,
};
pub use filter::{Destination, Filter};
pub use settings::{
    Ai, ConfirmLinks, Density, LockAfter, MarkRead, MotionChoice, PinnedCertificate, RemoteImages,
    SenderPictures, Settings, Snippet, TextSize, ThemeChoice, UndoSend,
};
pub use spoken::Spoken;

use async_channel::Receiver;
use serde::{Deserialize, Serialize};

/// Does the mail work: the real one or the demo.
pub trait Engine: Send + Sync {
    /// Queues a command and returns at once.
    fn send(&self, command: Command);
    /// The answers. Every event goes to one receiver only, so there is one
    /// reader: the main window.
    fn events(&self) -> Receiver<Event>;
    /// Whether this build can sign in there with the browser.
    fn offers(&self, service: Service) -> bool;
    /// Does what was asked for so far, before Barre ends. Takes no new command.
    fn finish(&self) {}
}

macro_rules! ids {
    ($($name:ident),*) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub struct $name(pub i64);
    )*};
}
ids!(AccountId, FolderId, MessageId);

impl MessageId {
    /// A mail that was opened from a file. It is in no mailbox.
    pub const fn is_file(self) -> bool {
        self.0 < 0
    }
}

/// Names one `Send`, so that its answer cannot be taken for that of another.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ticket(pub u64);

/// How far back mail is stored on this computer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeepOffline {
    Month,
    #[default]
    Year,
    Everything,
}
