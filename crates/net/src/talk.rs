//! Speaks to a server line by line, for the few words before a library takes
//! over.

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::NetError;

/// The real name of the computer is nobody's business.
pub(crate) const HELLO: &str = "EHLO [127.0.0.1]\r\n";

/// For everything the server says in one talk.
const MOST: usize = 16 * 1024;

pub(crate) struct Talk<'a, S> {
    stream: &'a mut S,
    unread: Vec<u8>,
    total: usize,
}

/// An answer of an SMTP server, without the code in front of each line.
pub(crate) struct Reply {
    pub code: u16,
    pub lines: Vec<String>,
}

impl<'a, S: AsyncRead + AsyncWrite + Unpin> Talk<'a, S> {
    pub fn new(stream: &'a mut S) -> Self {
        Self {
            stream,
            unread: Vec::new(),
            total: 0,
        }
    }

    pub async fn say(&mut self, line: &str) -> Result<(), NetError> {
        self.stream.write_all(line.as_bytes()).await?;
        Ok(self.stream.flush().await?)
    }

    pub async fn line(&mut self) -> Result<String, NetError> {
        loop {
            if let Some(end) = self.unread.iter().position(|byte| *byte == b'\n') {
                let line: Vec<u8> = self.unread.drain(..=end).collect();
                return Ok(String::from_utf8_lossy(&line).trim_end().to_owned());
            }
            let left = MOST - self.total;
            if left == 0 {
                return Err(NetError::TooLarge);
            }
            let mut chunk = [0; 1024];
            let fits = left.min(chunk.len());
            let count = self.stream.read(&mut chunk[..fits]).await?;
            if count == 0 {
                return Err(NetError::Unreachable);
            }
            self.total += count;
            self.unread.extend(chunk.iter().take(count));
        }
    }

    /// Reads up to the line that has no `-` after its code.
    pub async fn reply(&mut self) -> Result<Reply, NetError> {
        let mut lines = Vec::new();
        let mut first = None;
        loop {
            let line = self.line().await?;
            let (digits, rest) = line.split_at_checked(3).ok_or(NetError::Protocol)?;
            if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(NetError::Protocol);
            }
            let code = digits.parse().map_err(|_| NetError::Protocol)?;
            if first.replace(code).is_some_and(|previous| previous != code) {
                return Err(NetError::Protocol);
            }
            if let Some(text) = rest.strip_prefix('-') {
                lines.push(text.to_owned());
            } else {
                let text = match rest {
                    "" => "",
                    _ => rest.strip_prefix(' ').ok_or(NetError::Protocol)?,
                };
                lines.push(text.to_owned());
                return Ok(Reply { code, lines });
            }
        }
    }

    /// Bytes that nobody asked for would be taken for the next answer, after
    /// the encryption or the library has started.
    pub fn expect_silence(self) -> Result<(), NetError> {
        match self.unread.is_empty() {
            true => Ok(()),
            false => Err(NetError::Protocol),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::duplex;

    #[tokio::test]
    async fn a_multiline_reply_has_one_code_and_valid_separators() {
        for (text, works) in [
            ("250-server\r\n250 SIZE 20\r\n", true),
            ("220\r\n", true),
            ("250-server\r\n220 ready\r\n", false),
            ("220xready\r\n", false),
            ("+20 no\r\n", false),
        ] {
            let (mut client, mut server) = duplex(128);
            server.write_all(text.as_bytes()).await.unwrap();
            server.shutdown().await.unwrap();
            assert_eq!(Talk::new(&mut client).reply().await.is_ok(), works);
        }
    }
}
