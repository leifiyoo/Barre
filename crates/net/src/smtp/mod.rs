//! Hands a mail to the server of the sender.

mod login;
mod stream;

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use lettre::Address;
use lettre::transport::smtp::Error;
use lettre::transport::smtp::client::AsyncSmtpConnection;
use lettre::transport::smtp::commands::{Data, Mail, Rcpt};
use lettre::transport::smtp::extension::ClientId;
use thiserror::Error as ThisError;
use tokio::io::AsyncWriteExt;
use tokio::time::timeout;

use crate::imap::reason;
use crate::stream::open_smtp;
use crate::{Login, NetError, Server, TlsStream};
use stream::Prepared;

/// For the greeting and the sign-in. Some servers wait after a wrong password.
const SIGN_IN: Duration = Duration::from_secs(45);
/// For one command. Servers may look up a recipient first.
const STEP: Duration = Duration::from_secs(5 * 60);
/// For the content and the answer to it: 25 MB at 0.5 Mbit/s take 7 minutes.
const CONTENT: Duration = Duration::from_secs(20 * 60);
/// For the goodbye.
const SHORT: Duration = Duration::from_secs(5);

/// Why a mail was not sent. Each message can be shown as it is, but not logged:
/// some name an address.
#[derive(Debug, Clone, PartialEq, Eq, ThisError)]
pub enum SendError {
    #[error(transparent)]
    Net(#[from] NetError),
    /// The server wants us to try again later.
    #[error("The mail server cannot take this mail now: {0}")]
    Later(String),
    #[error("The mail server refused this mail: {0}")]
    Refused(String),
    #[error("The mail server refused the address {address}: {reason}")]
    Recipient { address: String, reason: String },
    #[error("This mail has {}, but the mail server takes only {}.", megabytes(*size), megabytes(*limit))]
    TooLarge { size: u64, limit: u64 },
    /// The connection ended after the whole mail was written and before the
    /// server answered.
    #[error("The connection was lost at the last moment. The mail may have been sent.")]
    Unsure,
    /// The caller did not want it to go on.
    #[error("Barre stopped before this mail was sent.")]
    Stopped,
}

fn megabytes(bytes: u64) -> String {
    let tenths = bytes.div_ceil(100_000);
    format!("{}.{} MB", tenths / 10, tenths % 10)
}

/// Sends a finished mail to everybody in `to`, or to nobody. Blind copies are
/// only in `to`.
///
/// `begin` runs before the server gets the text. If the caller stops after that,
/// nobody knows whether the mail was sent. If it returns false, it is not sent.
pub async fn send(
    server: &Server,
    login: &Login,
    from: &str,
    to: &[String],
    raw: &[u8],
    begin: impl Future<Output = bool>,
) -> Result<(), SendError> {
    let recipients: Vec<_> = to.iter().map(|to| address(to)).collect::<Result<_, _>>()?;
    let from = address(from)?;
    let (stream, limit) = sign_in(server, login).await?;
    let size = raw.len() as u64;
    if let Some(limit) = limit.filter(|limit| size > *limit) {
        return Err(SendError::TooLarge { size, limit });
    }
    let ended = Arc::new(AtomicBool::new(false));
    let stream = Box::new(Prepared::new(stream, ended.clone()));
    let name = ClientId::Ipv4(Ipv4Addr::LOCALHOST);
    let connection = AsyncSmtpConnection::connect_with_transport(stream, &name);
    let mut connection = step(STEP, connection).await?;
    let envelope = step(STEP, connection.command(Mail::new(Some(from), Vec::new()))).await?;
    if !envelope.has_code(250) {
        return Err(NetError::Protocol.into());
    }
    for to in recipients {
        let name = to.to_string();
        let asked = step(STEP, connection.command(Rcpt::new(to, Vec::new()))).await;
        let accepted = asked.map_err(|error| match error {
            SendError::Refused(reason) => SendError::Recipient {
                address: name,
                reason,
            },
            other => other,
        })?;
        // A continuation is not acceptance of this recipient.
        if ![250, 251, 252]
            .into_iter()
            .any(|code| accepted.has_code(code))
        {
            return Err(NetError::Protocol.into());
        }
    }
    if !begin.await {
        return Err(SendError::Stopped);
    }
    let ready = step(STEP, connection.command(Data)).await?;
    if !ready.has_code(354) {
        return Err(NetError::Protocol.into());
    }
    let answer = step(CONTENT, connection.message(raw)).await;
    match answer {
        Ok(answer) if answer.has_code(250) => {}
        // Any other answer than a clear refusal leaves it open.
        Ok(_) => return Err(SendError::Unsure),
        Err(SendError::Net(_)) if ended.load(Ordering::Relaxed) => return Err(SendError::Unsure),
        Err(error) => return Err(error),
    }
    // The mail is sent, so nobody waits for the goodbye.
    let _ = timeout(SHORT, connection.quit()).await;
    Ok(())
}

/// The connection, and the largest mail that the server takes.
async fn sign_in(server: &Server, login: &Login) -> Result<(TlsStream, Option<u64>), SendError> {
    let mut stream = open_smtp(server).await?;
    let limit = timeout(SIGN_IN, login::sign_in(&mut stream, server, login))
        .await
        .map_err(|_| NetError::Timeout)??;
    Ok((stream, limit))
}

/// Signs in and leaves, to see whether a mail could be sent.
pub async fn check_smtp(server: &Server, login: &Login) -> Result<(), SendError> {
    let (mut stream, _) = sign_in(server, login).await?;
    // The answer is here already, so nobody waits for the goodbye.
    let _ = timeout(SHORT, stream.write_all(b"QUIT\r\n")).await;
    let _ = timeout(SHORT, stream.shutdown()).await;
    Ok(())
}

async fn step<T>(
    patience: Duration,
    work: impl Future<Output = Result<T, Error>>,
) -> Result<T, SendError> {
    let done = timeout(patience, work).await;
    done.map_err(|_| NetError::Timeout)?.map_err(convert)
}

fn convert(error: Error) -> SendError {
    let text = || {
        let source = std::error::Error::source(&error);
        reason(&source.map_or_else(String::new, ToString::to_string))
    };
    if error.is_transient() {
        SendError::Later(text())
    } else if error.is_permanent() {
        SendError::Refused(text())
    } else if error.is_response() && !text().contains("incomplete") {
        NetError::Protocol.into()
    } else {
        NetError::Unreachable.into()
    }
}

fn address(text: &str) -> Result<Address, SendError> {
    text.parse().map_err(|_| SendError::Recipient {
        address: text.split_whitespace().collect::<Vec<_>>().join(" "),
        reason: "this is not a mail address".into(),
    })
}
