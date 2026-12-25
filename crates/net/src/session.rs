use std::time::Duration;

use jiff::civil::Date;

use crate::NetError;

/// A signed-in connection to a mailbox. `core` syncs through this, so its tests
/// need no server.
pub trait MailSession: Send {
    fn folders(&mut self) -> impl Future<Output = Result<Vec<RemoteFolder>, NetError>> + Send;
    fn create_folder(&mut self, name: &str) -> impl Future<Output = Result<(), NetError>> + Send;
    /// Gives the folder a new name where it is. Returns its new path.
    fn rename_folder(
        &mut self,
        path: &str,
        name: &str,
    ) -> impl Future<Output = Result<String, NetError>> + Send;
    /// With the mail in it.
    fn delete_folder(&mut self, path: &str) -> impl Future<Output = Result<(), NetError>> + Send;
    /// Opens a folder. Everything below works on the open one.
    fn select(&mut self, path: &str) -> impl Future<Output = Result<FolderState, NetError>> + Send;
    /// All messages of the folder, in ascending order.
    fn uids(&mut self) -> impl Future<Output = Result<Vec<u32>, NetError>> + Send;
    fn headers(
        &mut self,
        uids: UidRange,
    ) -> impl Future<Output = Result<Vec<RemoteHeader>, NetError>> + Send;
    /// With `changed_since`, only messages that changed after that state.
    fn flags(
        &mut self,
        uids: UidRange,
        changed_since: Option<u64>,
    ) -> impl Future<Output = Result<Vec<(u32, Flags)>, NetError>> + Send;
    /// `length` bytes of a message from `start` on. A large message takes long,
    /// and between two parts the connection is free for something else.
    fn body_part(
        &mut self,
        uid: u32,
        start: u32,
        length: u32,
    ) -> impl Future<Output = Result<BodyPart, NetError>> + Send;
    /// Adds the set flags, or removes them. The others stay.
    fn set_flags(
        &mut self,
        uids: &[u32],
        flags: Flags,
        on: bool,
    ) -> impl Future<Output = Result<(), NetError>> + Send;
    fn move_to(
        &mut self,
        uids: &[u32],
        path: &str,
    ) -> impl Future<Output = Result<(), NetError>> + Send;
    /// Deletes for good.
    fn expunge(&mut self, uids: &[u32]) -> impl Future<Output = Result<(), NetError>> + Send;
    fn append(
        &mut self,
        path: &str,
        raw: &[u8],
        flags: Flags,
    ) -> impl Future<Output = Result<(), NetError>> + Send;
    /// Waits until something in the folder changes.
    fn idle(
        &mut self,
        timeout: Duration,
    ) -> impl Future<Output = Result<IdleEvent, NetError>> + Send;
    /// In ascending order.
    fn search(
        &mut self,
        wanted: &SearchFor,
    ) -> impl Future<Output = Result<Vec<u32>, NetError>> + Send;
}

/// What to look for in the open folder. Everything has to be true.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchFor {
    /// Anywhere in the message.
    pub text: Vec<String>,
    pub from: Vec<String>,
    pub to: Vec<String>,
    /// Arrived before this day.
    pub before: Option<Date>,
    /// Arrived on this day or later.
    pub since: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UidRange {
    /// This one and all newer ones.
    From(u32),
    List(Vec<u32>),
}

/// What a folder is for, whatever the server calls it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Inbox,
    Sent,
    Drafts,
    Archive,
    Trash,
    Spam,
    All,
    Flagged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteFolder {
    /// As the server wrote it. Every command needs it in this form.
    pub path: String,
    /// For people.
    pub name: String,
    pub role: Option<Role>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FolderState {
    /// If it changes, all UIDs of the folder mean other messages.
    pub uid_validity: u32,
    pub uid_next: u32,
    /// Grows with every change. `None` if the server does not count.
    pub highest_modseq: Option<u64>,
    pub exists: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags {
    pub seen: bool,
    pub flagged: bool,
    pub answered: bool,
    pub draft: bool,
    pub deleted: bool,
}

/// What the list needs of a message.
#[derive(Clone, PartialEq, Eq)]
pub struct RemoteHeader {
    pub uid: u32,
    pub flags: Flags,
    /// Of the whole message, in bytes.
    pub size: u32,
    /// Seconds since 1970.
    pub received: i64,
    /// Some of the header lines, as they are. Only the worker reads them.
    pub raw: Vec<u8>,
    /// The same in every folder. Only Gmail has it.
    pub gmail_id: Option<u64>,
    /// The conversation. Only Gmail has it.
    pub gmail_thread: Option<u64>,
}

/// No `Debug`: it holds mail.
#[derive(Clone, PartialEq, Eq)]
pub struct BodyPart {
    pub bytes: Vec<u8>,
    /// Nothing comes after it.
    pub last: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleEvent {
    Changed,
    TimedOut,
}
