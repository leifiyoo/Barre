//! Every connection that Barre makes goes through this crate.

mod error;
mod imap;
mod metered;
mod server;
mod starttls;
mod stream;
mod tls;

pub use error::NetError;
pub use imap::{ImapSession, connect};
pub use server::{Login, Security, Server};
pub use stream::{TlsStream, open, open_within};
pub use tls::tls_config;
