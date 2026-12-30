use barre_net::Service;
use std::path::PathBuf;
use std::sync::Arc;

use barre_mime::{Answer, Bitmap, Draft, Slice};
use barre_worker::Look;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use super::event::{Account, Flag, View};
use super::{AccountId, FolderId, MessageId, PinnedCertificate, Settings, Ticket};
use crate::sandbox::Files;

/// Something the user wants done. It has no `Debug`: it can hold passwords and
/// mail text, and neither may end up in a log.
#[derive(Clone)]
pub enum Command {
    Show(View),
    Open(MessageId),
    /// The user wants to answer this mail: is there a draft that does already?
    /// Answered by `Event::DraftFound`.
    FindDraft(MessageId),
    /// Shows a mail from a file. Answered by `Event::Opened` with a number for
    /// which `MessageId::is_file` is true.
    OpenMail(PathBuf),
    LoadImages(MessageId),
    /// Asks for the picture of a site, as `site_of` names it. Only for mail on
    /// screen whose sender is proven.
    Face(String),
    /// How large designed mails are drawn. Counts until the next one.
    PageSize(PageSize),
    Set {
        ids: Vec<MessageId>,
        flag: Flag,
        on: bool,
    },
    Move {
        ids: Vec<MessageId>,
        to: FolderId,
    },
    /// Turns notifications of whole conversations off or on again.
    Mute {
        ids: Vec<MessageId>,
        on: bool,
    },
    /// Marks all unread mail in these folders as read.
    ReadAll(Vec<FolderId>),
    Archive(Vec<MessageId>),
    Delete(Vec<MessageId>),
    /// Into the trash, and never further.
    Trash(Vec<MessageId>),
    /// Creates, renames or deletes a folder on the server.
    ChangeFolder(AccountId, FolderChange),
    /// Deletes all mail in this trash or spam folder for good.
    EmptyTrash(FolderId),
    Spam(Vec<MessageId>),
    /// Puts inbox mail away until the time, in seconds since 1970.
    Snooze {
        ids: Vec<MessageId>,
        until: i64,
    },
    /// Brings snoozed mail back now.
    Unsnooze(Vec<MessageId>),
    /// No more reminding that nobody answered these.
    DismissReminder(Vec<MessageId>),
    /// Takes back the last move, archive, delete, spam or send.
    Undo,
    /// Answered by `Notice::Sent` or `Notice::NotSent` with the same ticket.
    Send(Ticket, Outgoing),
    /// Sends a message from the outbox again.
    Retry(MessageId),
    /// Takes a mail that waits for its time out of the outbox and into the
    /// drafts. Answered by `Notice::Unscheduled`.
    Unschedule(MessageId),
    SaveDraft(Outgoing),
    /// Deletes the draft of a mail that the user gave up.
    DiscardDraft {
        writing: Option<Ticket>,
        replaces: Option<MessageId>,
    },
    /// The whole mail as an `.eml` file.
    SaveMail {
        id: MessageId,
        to: PathBuf,
    },
    SaveAttachment {
        id: MessageId,
        part: u32,
        to: PathBuf,
    },
    /// Several files into one folder. A file that is there stays.
    SaveAttachments {
        id: MessageId,
        parts: Vec<u32>,
        folder: PathBuf,
    },
    /// Answered by `Event::OpenFile`.
    OpenAttachment {
        id: MessageId,
        part: u32,
    },
    /// The pages of a document after the first. Answered by `Event::Sheet`.
    ShowPages {
        id: MessageId,
        part: u32,
    },
    /// A small view of a picture that is being attached to a mail. Answered by
    /// `Event::Thumbnail` with the same ticket.
    Thumbnail(Ticket, Vec<u8>),
    /// Draws the open message on paper. Answered through `Printing::done`.
    Print(Printing),
    /// Answered through `Saving::done`.
    SavePdf(Saving),
    Unsubscribe(MessageId),
    /// Tells who invited whether the user comes.
    AnswerInvite {
        id: MessageId,
        answer: Answer,
        /// One receipt when the reply is saved in the outbox, not when it reaches the organizer.
        queued: async_channel::Sender<()>,
    },
    /// Answered by `Event::Lists`, again whenever more old mail was looked at.
    ShowLists,
    /// Answered by the new account, or by `Notice::NotAdded`.
    AddAccount(NewAccount),
    /// Ends what `AddAccount` or `SignIn` started, if it still runs.
    StopAdding,
    UpdateAccount(Account),
    RemoveAccount(AccountId),
    /// Signs in again after the sign-in expired. A refusal is answered by
    /// `Notice::NotAdded`.
    SignIn(AccountId, NewLogin),
    /// Revokes and deletes the sign-in but keeps the account and its mail.
    SignOut(AccountId),
    /// Looks for new mail in all accounts. Answered by `Event::Refreshed`.
    Refresh,
    SetSettings(Box<Settings>),
    /// Turns the app lock on.
    SetPassphrase(SecretString),
    /// Turns it off, with the passphrase. A wrong one is answered by
    /// `Notice::UnlockFailed`.
    RemovePassphrase(SecretString),
    Lock,
    Unlock(SecretString),
    /// Tries once more after `CannotOpen`.
    OpenAgain,
    DeleteAllData,
    Block(String),
    Trust(String),
    /// Asks for the best few messages, for the command search. The list stays
    /// as it is.
    Find(String),
    /// People the user wrote to before, for the start of a name or an address.
    Suggest(String),
    SearchServer(String),
    TrustCertificate(AccountId, [u8; 32]),
    /// Answered by `Event::Settings`, or by `Event::AiRefused`.
    ConnectAi(AiLogin),
    /// The user does not want to wait for the browser any more.
    StopConnectingAi,
    DisconnectAi,
    /// The `id` of one of the models of the connected AI.
    SetAiModel(String),
    /// Asks the AI. Answered by `Event::Answer`.
    Ask(Question),
    /// The answer is not wanted any more.
    StopAsking(Asked),
}

/// Only folders without a role can be renamed or deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderChange {
    Create(String),
    Rename(FolderId, String),
    /// The mail that is only in it is deleted on the server.
    Delete(FolderId),
}

/// What goes on paper.
#[derive(Clone)]
pub struct Printing {
    pub id: MessageId,
    /// Above the mail, a name and a value each. The one without a name is the
    /// title.
    pub head: Vec<(String, String)>,
    /// Printed if the mail has no design, or the reader shows its text.
    pub text: String,
    /// The reader shows the design.
    pub designed: bool,
    /// Gets the pictures from top to bottom, or a sentence about why not.
    pub done: async_channel::Sender<Result<Printed, String>>,
}

/// A message drawn for paper.
pub struct Printed {
    pub pictures: Vec<Bitmap>,
    /// What the pictures were drawn from, for a PDF with the same pages.
    pub paper: Arc<Paper>,
}

/// The pages of a message, each with its pictures, and how they are drawn.
pub struct Paper {
    pub(crate) parts: Vec<(String, Files)>,
    pub(crate) look: Look,
}

impl Paper {
    /// Nothing on it, for a test of the preview.
    pub fn blank() -> Self {
        let look = Look {
            width: 0.0,
            scale: 1.0,
            strip_tracking: true,
        };
        Self {
            parts: Vec::new(),
            look,
        }
    }
}

/// A PDF of what was drawn for paper.
#[derive(Clone)]
pub struct Saving {
    pub paper: Arc<Paper>,
    /// Of a sheet, in the units of the slices.
    pub width: u32,
    /// The sheets that the user wants.
    pub sheets: Vec<Vec<Slice>>,
    /// Gets the file, or a sentence about why not.
    pub done: async_channel::Sender<Result<Vec<u8>, String>>,
}

/// How the user gets to an AI.
#[derive(Clone)]
pub enum AiLogin {
    /// In the browser.
    ChatGpt,
    /// In the browser.
    OpenRouter,
    /// With the program that the user installed.
    ClaudeCode,
    /// On this computer.
    Ollama,
    /// The key says itself whose it is.
    Key(SecretString),
}

/// What the AI gets to see. Only sent after a click.
#[derive(Clone)]
pub enum Question {
    Summary {
        id: MessageId,
        /// Without the address.
        from: String,
        subject: String,
        text: String,
    },
    /// Something else about a mail that has a summary.
    More {
        id: MessageId,
        from: String,
        subject: String,
        text: String,
        summary: String,
        /// What was asked before, with the answers.
        before: Vec<(String, String)>,
        question: String,
    },
    Text {
        /// The number of the question.
        ticket: Ticket,
        /// What the user wants to say or change.
        wish: String,
        /// What is written so far.
        text: String,
        /// The mail that is answered, or empty.
        original: String,
    },
}

/// Which question an answer belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Summary(MessageId),
    More(MessageId),
    Text(Ticket),
}

impl Question {
    pub const fn asked(&self) -> Asked {
        match self {
            Self::Summary { id, .. } => Asked::Summary(*id),
            Self::More { id, .. } => Asked::More(*id),
            Self::Text { ticket, .. } => Asked::Text(*ticket),
        }
    }
}

/// The space for a designed mail.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    /// In the units of the mail.
    pub width: f32,
    /// Pixels of the screen for one unit.
    pub scale: f32,
}

impl Default for PageSize {
    fn default() -> Self {
        Self {
            width: 640.0,
            scale: 1.0,
        }
    }
}

/// A mail on its way out, or into the drafts.
#[derive(Clone, Default)]
pub struct Outgoing {
    pub draft: Draft,
    /// Attachments of stored messages to take along, by message and part. The
    /// app never holds their content.
    pub parts: Vec<(MessageId, u32)>,
    /// New names that the user gave to some of them.
    pub renamed: Vec<((MessageId, u32), String)>,
    /// The saved draft this one replaces. When sending, it is deleted only once
    /// undo is over.
    pub replaces: Option<MessageId>,
    /// The composer it comes from. Each draft it saves replaces the one before.
    pub writing: Option<Ticket>,
    /// When to send it, in seconds since 1970. `None` sends it now.
    pub at: Option<i64>,
    /// Reminds after so many days if nobody answered.
    pub remind: Option<u16>,
}

#[derive(Clone)]
pub struct NewAccount {
    pub address: String,
    pub login: NewLogin,
    /// Set by hand. `None` means Barre looks them up.
    pub servers: Option<Servers>,
    /// Certificates that the user looked at and accepted.
    pub pins: Vec<PinnedCertificate>,
}

#[derive(Clone)]
pub enum NewLogin {
    Password(SecretString),
    /// Sign in on the page of this service in the system browser. The engine
    /// answers with `Event::OpenBrowser`.
    Browser(Service),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Servers {
    pub imap: ServerAddress,
    pub smtp: ServerAddress,
}

/// There is no choice without encryption.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerAddress {
    pub host: String,
    pub port: u16,
    /// Starts in clear text and switches to TLS before the sign-in. Otherwise
    /// the connection is encrypted from the first byte.
    pub start_tls: bool,
    /// The name to sign in with, if it is not the address.
    #[serde(default)]
    pub user: Option<String>,
}
