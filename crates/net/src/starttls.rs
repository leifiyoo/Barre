//! The short talk in clear text before TLS starts. Someone on the network can
//! read and change it, so nothing of it is kept.

use tokio::net::TcpStream;

use crate::NetError;
use crate::talk::{HELLO, Talk};

/// Asks an IMAP server to start TLS. After this the next bytes belong to the
/// handshake.
pub(crate) async fn imap(stream: &mut TcpStream) -> Result<(), NetError> {
    let mut talk = Talk::new(stream);
    if !talk.line().await?.starts_with("* OK") {
        return Err(NetError::Protocol);
    }
    talk.say("a CAPABILITY\r\n").await?;
    let mut offered = false;
    loop {
        let line = talk.line().await?;
        if line.starts_with("a ") {
            break;
        }
        let mut words = line.split_ascii_whitespace();
        offered |= words.any(|word| word.eq_ignore_ascii_case("STARTTLS"));
    }
    if !offered {
        return Err(NetError::NoEncryption);
    }
    talk.say("b STARTTLS\r\n").await?;
    let answer = loop {
        let line = talk.line().await?;
        if line.starts_with("b ") {
            break line;
        }
    };
    if !answer.to_ascii_uppercase().starts_with("B OK") {
        return Err(NetError::NoEncryption);
    }
    talk.expect_silence()
}

/// The same for an SMTP server.
pub(crate) async fn smtp(stream: &mut TcpStream) -> Result<(), NetError> {
    let mut talk = Talk::new(stream);
    match talk.reply().await?.code {
        220 => {}
        400..500 => return Err(NetError::Busy),
        _ => return Err(NetError::Protocol),
    }
    talk.say(HELLO).await?;
    let offered = talk.reply().await?;
    let offered = offered.code == 250
        && offered
            .lines
            .iter()
            .any(|line| line.trim().eq_ignore_ascii_case("STARTTLS"));
    if !offered {
        return Err(NetError::NoEncryption);
    }
    talk.say("STARTTLS\r\n").await?;
    if talk.reply().await?.code != 220 {
        return Err(NetError::NoEncryption);
    }
    talk.expect_silence()
}
