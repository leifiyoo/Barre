use std::path::PathBuf;
use std::sync::Arc;

use barre_mime::{Address, Bitmap, Message, Page, Sheet, Unsubscribe};
use serde::{Deserialize, Serialize};

use super::{
    AccountId, Asked, FolderId, KeepOffline, MessageId, PinnedCertificate, Service, Settings,
    Ticket,
};
use crate::notify::Announcement;

/// Something the engine reports. No `Debug`, for the same reason as `Command`.
/// So many pages of a document are shown. They stay in memory while the mail is open.
pub const MOST_PAGES: u32 = 20;

#[derive(Clone)]
pub enum Event {
    Accounts(Vec<Account>),
    Folders(AccountId, Vec<Folder>),
    /// The whole content of a view, newest first.
    Rows(View, Vec<Row>),
    /// The answer to `Show(View::Attachments)`, newest first. Comes again while
    /// older messages are read.
    Attachments(Vec<AttachmentRow>),
    /// The answer to `Find`, best first.
    Found(String, Vec<Row>),
    /// The answer to `SearchServer`. The list has the new messages.
    Searched {
        words: String,
        /// A sentence, if a server gave no answer.
        problem: Option<String>,
    },
    /// The answer to `Suggest`, those written to most often first.
    Suggested(String, Vec<Address>),
    Opened(MessageId, Box<Opened>),
    /// The open message and the others of its conversation, oldest first.
    /// Reported again when something changes.
    Conversation(MessageId, Vec<Row>),
    /// The draft that answers the message, with its own number, if there is one.
    DraftFound(MessageId, Option<Box<(MessageId, Opened)>>),
    /// A picture of a message, by its address in the mail.
    Image(MessageId, String, Arc<Bitmap>),
    /// What `Command::Thumbnail` asked for. `None` if the file is no picture
    /// that can be read.
    Thumbnail(Ticket, Option<Arc<Bitmap>>),
    /// The answer to `Face`, if the site has a picture. Always a square.
    Face(String, Arc<Bitmap>),
    /// How many sites have not answered about their logo yet.
    LogosLoading(usize),
    /// A page of an attached document, or why it cannot be shown.
    Sheet {
        id: MessageId,
        part: u32,
        /// Counted from 0.
        number: u32,
        sheet: Result<Arc<Sheet>, String>,
    },
    /// A designed mail as its sender made it. Comes again when pictures arrive or the
    /// size changes. `None` if it cannot be drawn, and only its text is left.
    Page(MessageId, Option<Arc<Page>>),
    /// Unread mail that just arrived, of accounts that announce it.
    NewMail(Vec<Announcement>),
    /// The answer to `Refresh`. The list has the new messages.
    Refreshed,
    /// All mails in the outbox that were not sent, with the reasons. Reported
    /// when that changes.
    Failures(Vec<(MessageId, String)>),
    /// All mails that wait for their time, with that time. Reported when that
    /// changes.
    Scheduled(Vec<(MessageId, i64)>),
    /// The last command can be taken back.
    Undoable {
        /// What it did, such as "Archived".
        what: String,
        /// Set if it sent a mail.
        sent: Option<Ticket>,
    },
    Settings(Box<Settings>),
    /// The senders that can be unsubscribed from, the latest mail first.
    Lists(Vec<MailingList>),
    /// `Command::Unsubscribe` is done, whether it worked or not.
    Left(MessageId),
    /// The sign-in page of a service. The user continues there.
    OpenBrowser(String),
    /// An attachment that the user wants to see. It is no program.
    OpenFile(PathBuf),
    Locked,
    /// With the right passphrase.
    Unlocked,
    /// The stored mail cannot be opened, with the reason. Nothing works until
    /// `OpenAgain` or `DeleteAllData` helped.
    CannotOpen(String),
    /// All data is being deleted, also while locked. Nothing from before may be
    /// shown again: whoever asked for it may not know the passphrase.
    StartedOver,
    Notice(Notice),
    /// The answer to `Ask`, or a sentence about why there is none.
    Answer(Asked, Result<String, String>),
    /// The AI was not connected, with the reason.
    AiRefused(String),
}

/// A sender of newsletters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailingList {
    /// The latest mail that names a way out. `Command::Unsubscribe` takes it.
    pub id: MessageId,
    pub account: AccountId,
    pub name: String,
    pub address: String,
    /// Mails from this sender that are known here.
    pub mails: u32,
    /// When the latest of them came, in seconds since 1970.
    pub latest: i64,
    pub way: Unsubscribe,
    /// The user asked to be taken off, and it may still take a while.
    pub left: bool,
    /// The user asked, and mail came after the time that it may take.
    pub ignored: bool,
}

/// What the list shows.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum View {
    AllInboxes,
    Flagged,
    AllDrafts,
    AllSent,
    AllArchived,
    AllTrash,
    Outbox,
    /// Not messages but their files. Answered by `Event::Attachments`.
    Attachments,
    /// Inbox mail that was put away until later.
    Snoozed,
    Folder(FolderId),
    Search(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flag {
    Seen,
    Flagged,
    Answered,
}

/// One attached file, with the message it came in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentRow {
    pub message: MessageId,
    pub part: u32,
    pub name: String,
    pub mime: String,
    pub size: u64,
    pub from: String,
    pub address: String,
    pub subject: String,
    /// Seconds since 1970.
    pub date: i64,
}

/// One line of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: MessageId,
    /// Whose mail it is: a mail can only move within its account.
    pub account: AccountId,
    pub from: String,
    pub address: String,
    pub subject: String,
    pub preview: String,
    /// Seconds since 1970.
    pub date: i64,
    pub unread: bool,
    pub flagged: bool,
    pub attachments: bool,
    /// The provider found that the sender is who it says, and it is not in spam.
    /// Only then a picture may speak for them.
    pub proven: bool,
    /// The user does not want to hear of new mail in the conversation.
    pub muted: bool,
    /// Messages in the conversation, in all folders.
    pub count: u32,
    /// The older messages of the conversation in this view, if the line stands
    /// for all of them.
    pub others: Vec<MessageId>,
    /// What to open: the first unread message, or else the newest.
    pub opens: MessageId,
    /// When a snoozed message comes back.
    pub wakes: Option<i64>,
    /// The user asked to be reminded, the time is up and nobody answered.
    pub unanswered: bool,
    /// The user's own unfinished mail. Only said of the lines of a conversation.
    pub draft: bool,
    /// The preview is what the AI says about the mail.
    pub summarized: bool,
}

#[derive(Clone)]
pub struct Opened {
    pub account: AccountId,
    pub message: Message,
    /// `Event::Page` follows.
    pub designed: bool,
    /// The user's own unfinished mail.
    pub draft: bool,
    /// The user wrote to this address before or trusts it.
    pub known_sender: bool,
    pub images_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: AccountId,
    pub address: String,
    /// The name in the sidebar.
    pub name: String,
    /// The name other people see.
    pub sender_name: String,
    /// Text with the marks of the composer, or HTML code.
    pub signature: String,
    /// The picture under the signature, as the file of the user.
    pub logo: Option<Vec<u8>>,
    /// How wide the logo is shown, if the user chose it.
    pub logo_width: Option<u32>,
    pub aliases: Vec<String>,
    pub keep_offline: KeepOffline,
    pub notify: bool,
    /// Mails that the server does not have: in the outbox, or drafts that wait.
    pub only_here: u32,
    /// Where the user signs in with the browser, if the servers belong to such a
    /// service.
    pub service: Option<Service>,
    pub state: AccountState,
}

impl Account {
    /// What goes under a new mail. Empty if there is no signature.
    pub fn signature_text(&self) -> String {
        barre_mime::signature_text(&self.signature, self.logo.is_some())
    }

    /// The account as others see it.
    pub fn as_sender(&self) -> Address {
        let name = self.sender_name.trim();
        Address {
            name: (!name.is_empty()).then(|| name.to_owned()),
            email: self.address.clone(),
        }
    }

    /// The account that an address belongs to. It can be the main address of one
    /// and an alias of another: then the first counts.
    pub fn owner<'a>(all: &'a [Self], email: &str) -> Option<&'a Self> {
        let same = |address: &String| address.eq_ignore_ascii_case(email);
        let main = all.iter().find(|one| same(&one.address));
        main.or_else(|| all.iter().find(|one| one.aliases.iter().any(same)))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum AccountState {
    #[default]
    Ready,
    FirstSync,
    SignInExpired,
    /// It was signed in through the browser, and this build of Barre has no client for
    /// its service.
    NotOffered,
    /// With the reason the server gave.
    MailboxFull(String),
    /// Paused until the user decides. SHA-256 of both certificates, and the
    /// server that shows the new one.
    CertificateChanged {
        host: String,
        port: u16,
        old: [u8; 32],
        new: [u8; 32],
    },
}

impl AccountState {
    /// Nothing goes on until the user signs in.
    pub fn needs_sign_in(&self) -> bool {
        matches!(self, Self::SignInExpired | Self::NotOffered)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub id: FolderId,
    pub name: String,
    pub role: Option<Role>,
    pub unread: u32,
}

/// What a folder is for, whatever the server calls it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
pub enum Notice {
    Offline,
    Online,
    /// A mail was taken over for sending. Without a ticket after `Retry`.
    Sent(Option<Ticket>),
    /// The mail was not taken over and is stored nowhere.
    NotSent {
        ticket: Ticket,
        reason: String,
    },
    /// `Undo` stopped a mail. It is stored nowhere, except for its draft.
    TakenBack(Ticket),
    /// `Unschedule` moved the mail to the drafts.
    Unscheduled(MessageId),
    /// The answer to `SaveDraft`, with the number of its composer.
    Saved(Ticket),
    /// The draft is not stored, or only as it was before.
    NotSaved {
        ticket: Ticket,
        reason: String,
    },
    /// The answer to `AddAccount` or `SignIn`. Nothing was stored.
    NotAdded(NotAdded),
    /// The passphrase was wrong.
    UnlockFailed {
        /// False if it came too early. It may have been the right one.
        checked: bool,
        /// Seconds until the next try.
        wait: u64,
    },
    /// The passphrase could not be looked at.
    CannotUnlock(String),
    /// The message could not be opened. A sentence why, and the reader keeps
    /// it until the user tries again.
    NotOpened {
        id: MessageId,
        reason: String,
    },
    /// A sentence for the user.
    Error(String),
    /// The same about something that worked.
    Done(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotAdded {
    /// A sentence for the user.
    Reason(String),
    /// Nobody knows the mail servers of this domain. The user has to.
    NoServers(String),
    /// The system does not trust this server. The user can compare the
    /// certificate and send `AddAccount` again with it.
    Certificate(PinnedCertificate),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(id: i64, address: &str, aliases: &[&str]) -> Account {
        Account {
            id: AccountId(id),
            address: address.into(),
            name: String::new(),
            sender_name: String::new(),
            signature: String::new(),
            logo: None,
            logo_width: None,
            aliases: aliases.iter().map(|&alias| alias.to_owned()).collect(),
            keep_offline: KeepOffline::Month,
            notify: true,
            only_here: 0,
            service: None,
            state: AccountState::Ready,
        }
    }

    #[test]
    fn a_main_address_counts_more_than_an_alias() {
        let all = [
            account(
                1,
                "mia@home.example",
                &["mia@work.example", "m@home.example"],
            ),
            account(2, "mia@work.example", &[]),
        ];
        let owner = |email| Account::owner(&all, email).map(|one| one.id.0);
        assert_eq!(owner("Mia@Work.example"), Some(2));
        assert_eq!(owner("m@home.example"), Some(1));
        assert_eq!(owner("jon@home.example"), None);
    }
}
