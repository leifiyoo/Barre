//! The short talk in clear text before TLS starts. Someone on the network can
//! read and change it, so nothing of it is kept.

use tokio::net::TcpStream;

use crate::NetError;
use crate::talk::{HELLO, Talk};

/// Asks an IMAP server to start TLS. After this the next bytes belong to the
/// handshake.
pub(crate) async fn imap(stream: &mut TcpStream) -> Result<(), NetError> {
    let mut talk = Talk::new(stream);
    if !reply_is(&talk.line().await?, "*", "OK") {
        return Err(NetError::Protocol);
    }
    talk.say("a CAPABILITY\r\n").await?;
    let mut offered = false;
    loop {
        let line = talk.line().await?;
        let mut words = line.split_ascii_whitespace();
        match words.next() {
            Some("a") if reply_is(&line, "a", "OK") => break,
            Some("a") => return Err(NetError::NoEncryption),
            Some("*")
                if words
                    .next()
                    .is_some_and(|s| s.eq_ignore_ascii_case("CAPABILITY")) =>
            {
                offered |= words.any(|word| word.eq_ignore_ascii_case("STARTTLS"));
            }
            _ => {}
        }
    }
    if !offered {
        return Err(NetError::NoEncryption);
    }
    talk.say("b STARTTLS\r\n").await?;
    loop {
        let line = talk.line().await?;
        if line.split_ascii_whitespace().next() == Some("b") {
            if !reply_is(&line, "b", "OK") {
                return Err(NetError::NoEncryption);
            }
            break;
        }
    }
    talk.expect_silence()
}

fn reply_is(line: &str, tag: &str, status: &str) -> bool {
    let mut words = line.split_ascii_whitespace();
    words.next() == Some(tag)
        && words
            .next()
            .is_some_and(|word| word.eq_ignore_ascii_case(status))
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
