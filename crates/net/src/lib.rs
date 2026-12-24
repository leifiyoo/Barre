//! Every connection that Barre makes goes through this crate.

mod error;
mod imap;
mod metered;
mod server;
mod session;
mod smtp;
mod starttls;
mod stream;
mod talk;
mod tls;

pub use error::NetError;
pub use imap::{ImapSession, connect};
pub use server::{Login, Security, Server};
pub use session::{
    BodyPart, Flags, FolderState, IdleEvent, MailSession, RemoteFolder, RemoteHeader, Role,
    UidRange,
};
pub use smtp::{SendError, check_smtp, send};
pub use stream::{TlsStream, open, open_within};
pub use tls::tls_config;
