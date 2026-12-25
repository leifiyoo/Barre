//! Every connection that Barre makes goes through this crate.
#![cfg_attr(
    test,
    allow(clippy::disallowed_methods, reason = "servers on this computer")
)]

mod ai;
mod autoconfig;
mod error;
mod http;
mod imap;
mod metered;
mod oauth;
mod public;
mod server;
mod session;
mod smtp;
mod starttls;
mod strangers;
mod stream;
mod talk;
mod tls;

pub use ai::{
    Ai, AiAccess, AiConnection, AiError, AiModel, AiProvider, ChatGptApp, Effort, Question, Renewal,
};
pub use autoconfig::{Discovered, Found, UserName, discover};
pub use error::NetError;
pub use http::{Download, Http, Web};
pub use imap::{ImapSession, connect};
pub use oauth::{OAuthError, OAuthProvider, Service, Tokens, authorize, refresh, revoke};
pub use server::{Login, Security, Server};
pub use session::{
    BodyPart, Flags, FolderState, IdleEvent, MailSession, RemoteFolder, RemoteHeader, Role,
    SearchFor, UidRange,
};
pub use smtp::{SendError, check_smtp, send};
pub use strangers::{LARGEST_PICTURE, StrangerError, Strangers, on_page};
pub use stream::{TlsStream, open, open_within};
pub use tls::tls_config;
