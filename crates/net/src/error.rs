use std::io;

use thiserror::Error;

use crate::imap::of_refused;

/// Why the talk with a server ended. Each message can be shown as it is, and
/// none holds an address, a password or a part of a mail.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NetError {
    #[error("The mail server cannot be reached.")]
    Unreachable,
    /// The system does not trust it. SHA-256 of the certificate.
    #[error("The certificate of the mail server is not trusted.")]
    BadCertificate { fingerprint: [u8; 32] },
    /// It is not the one that the user confirmed before.
    #[error("The certificate of the mail server has changed.")]
    CertificateChanged { fingerprint: [u8; 32] },
    #[error("The mail server does not offer a secure connection.")]
    NoEncryption,
    #[error("The mail server did not accept the user name or password.")]
    SignInRejected,
    /// It says nothing about the password.
    #[error("The mail server is busy and accepts no more connections right now.")]
    Busy,
    #[error("The sign-in has expired. Sign in again.")]
    SignInExpired,
    /// The sign-in service gives no token for another reason. Trying again
    /// helps once somebody changed something there or in Barre.
    #[error("{0}")]
    NoToken(String),
    #[error("This version of Barre cannot sign in to this service.")]
    NotOffered,
    #[error("The mail server sent something that Barre does not understand.")]
    Protocol,
    /// The same to the user. The text is for the log: the step and the shape of the
    /// answer, never a word of it.
    #[error("The mail server sent something that Barre does not understand.")]
    Odd(String),
    #[error("This message is too large.")]
    TooLarge,
    #[error("The mail server did not answer in time.")]
    Timeout,
    /// With the reason the server gave, as one short line.
    #[error("The mail server refused: {0}")]
    Refused(String),
    #[error("The mailbox is full: {0}")]
    MailboxFull(String),
    #[error("This message is no longer on the server.")]
    Gone,
}

impl From<io::Error> for NetError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::TimedOut => Self::Timeout,
            // Set by our own limit on what a server may send.
            io::ErrorKind::FileTooLarge => Self::TooLarge,
            // How `async-imap` reports text that is no IMAP.
            io::ErrorKind::Other => Self::Odd(of_refused(&error.to_string())),
            io::ErrorKind::InvalidData => Self::Protocol,
            _ => Self::Unreachable,
        }
    }
}
