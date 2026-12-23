use std::path::PathBuf;

use barre_mime::Draft;
use secrecy::SecretString;

use super::event::{Account, Flag, View};
use super::{AccountId, FolderId, MessageId, Settings};

/// Something the user wants done. It has no `Debug`: it can hold passwords and
/// mail text, and neither may end up in a log.
#[derive(Clone)]
pub enum Command {
    Show(View),
    Open(MessageId),
    LoadImages(MessageId),
    Set {
        ids: Vec<MessageId>,
        flag: Flag,
        on: bool,
    },
    Move {
        ids: Vec<MessageId>,
        to: FolderId,
    },
    Archive(Vec<MessageId>),
    Delete(Vec<MessageId>),
    Spam(Vec<MessageId>),
    /// Takes back the last move, archive, delete, spam or send.
    Undo,
    Send(Draft),
    /// Sends a message from the outbox again.
    Retry(MessageId),
    SaveDraft(Draft),
    SaveAttachment {
        id: MessageId,
        part: u32,
        to: PathBuf,
    },
    Unsubscribe(MessageId),
    AddAccount(NewAccount),
    UpdateAccount(Account),
    RemoveAccount(AccountId),
    /// Signs in again after the sign-in expired.
    SignIn(AccountId, NewLogin),
    /// Revokes and deletes the sign-in but keeps the account and its mail.
    SignOut(AccountId),
    Sync(AccountId),
    SetSettings(Box<Settings>),
    /// Turns the app lock on, or off with `None`.
    SetPassphrase(Option<SecretString>),
    Lock,
    Unlock(SecretString),
    DeleteAllData,
    Block(String),
    Trust(String),
    SearchServer(String),
    TrustCertificate(AccountId, [u8; 32]),
}

#[derive(Clone)]
pub struct NewAccount {
    pub address: String,
    pub login: NewLogin,
    /// Set by hand. `None` means Barre looks them up.
    pub servers: Option<Servers>,
}

#[derive(Clone)]
pub enum NewLogin {
    Password(SecretString),
    /// Sign in on the provider's page in the system browser.
    Browser,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Servers {
    pub imap: ServerAddress,
    pub smtp: ServerAddress,
}

/// There is no choice without encryption.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerAddress {
    pub host: String,
    pub port: u16,
    /// Starts in clear text and switches to TLS before the sign-in. Otherwise
    /// the connection is encrypted from the first byte.
    pub start_tls: bool,
}
