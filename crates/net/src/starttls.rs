//! The short talk in clear text before TLS starts. Someone on the network can
//! read and change it, so nothing of it is kept.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::NetError;

/// For everything the server says in clear text.
const MOST: usize = 16 * 1024;

/// Asks an IMAP server to start TLS. After this the next bytes belong to the
/// handshake.
pub(crate) async fn imap(stream: &mut TcpStream) -> Result<(), NetError> {
    let mut talk = Talk {
        stream,
        unread: Vec::new(),
        total: 0,
    };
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
    if !talk.unread.is_empty() {
        // They would be taken for the first bytes inside the encryption.
        return Err(NetError::Protocol);
    }
    Ok(())
}

struct Talk<'a> {
    stream: &'a mut TcpStream,
    unread: Vec<u8>,
    total: usize,
}

impl Talk<'_> {
    async fn say(&mut self, line: &str) -> Result<(), NetError> {
        Ok(self.stream.write_all(line.as_bytes()).await?)
    }

    async fn line(&mut self) -> Result<String, NetError> {
        loop {
            if let Some(end) = self.unread.iter().position(|byte| *byte == b'\n') {
                let line: Vec<u8> = self.unread.drain(..=end).collect();
                return Ok(String::from_utf8_lossy(&line).trim_end().to_owned());
            }
            if self.total > MOST {
                return Err(NetError::TooLarge);
            }
            let mut chunk = [0; 1024];
            let count = self.stream.read(&mut chunk).await?;
            if count == 0 {
                return Err(NetError::Unreachable);
            }
            self.total += count;
            self.unread.extend(chunk.iter().take(count));
        }
    }
}
