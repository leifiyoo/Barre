//! One command and its answer.
//!
//! The ready-made commands of `async-imap` return streams that end the same way
//! after a good answer, a refusal and a lost connection. Here every command ends
//! with the verdict of the server or with an error.

use std::future::poll_fn;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::pin;
use std::task::Poll;
use std::time::Duration;

use async_imap::imap_proto::{Outcome, RequestId, Response, ResponseCode, Status};
use tokio::io::AsyncWriteExt;
use tokio::time::timeout;

use super::ImapSession;
use super::shape::at_step;
use crate::{NetError, UidRange};

/// How much the server may send and how long it may take.
#[derive(Debug, Clone, Copy)]
pub(super) struct Limit {
    pub bytes: usize,
    pub time: Duration,
}

/// For the server to stay silent in the middle of an answer.
pub(super) const SILENCE: Duration = Duration::from_secs(60);

impl Limit {
    pub(super) const SMALL: Self = Self {
        bytes: 16 * 1024 * 1024,
        time: Duration::from_secs(120),
    };
    /// A batch of 200 headers, or the flags of a whole folder.
    pub(super) const LIST: Self = Self {
        bytes: 64 * 1024 * 1024,
        time: Duration::from_secs(300),
    };
    /// A part of a message. A server that does not know parts sends all of it,
    /// up to 50 MB and the words around it.
    pub(super) const MESSAGE: Self = Self {
        bytes: 50 * 1024 * 1024 + 64 * 1024,
        time: Duration::from_secs(600),
    };
    /// 50 MB go up in 20 minutes at 350 kbit/s. The answer is a line.
    pub(super) const UPLOAD: Self = Self {
        bytes: 1024 * 1024,
        time: Duration::from_secs(1200),
    };
}

pub(super) type Reader<'a> = &'a mut (dyn FnMut(&Response<'_>) + Send);

impl ImapSession {
    /// Sends a command and passes everything the server says about it to `each`.
    pub(super) async fn run(
        &mut self,
        command: &str,
        limit: Limit,
        each: Reader<'_>,
    ) -> Result<(), NetError> {
        self.start(limit)?;
        let talk = async {
            let tag = self.session.run_command(command).await.map_err(convert)?;
            self.finish(&tag, each).await
        };
        let done = timeout(limit.time, talk).await;
        let done = done.unwrap_or(Err(NetError::Timeout));
        self.end(done.map_err(|error| at_step(command, error)))
    }

    /// Sends a command in which each part ends with some content. The server gets
    /// its length first, so nothing in it can be taken for a command.
    pub(super) async fn run_with(
        &mut self,
        parts: &[(&str, &[u8])],
        limit: Limit,
        each: Reader<'_>,
    ) -> Result<(), NetError> {
        self.start(limit)?;
        let line = |(command, content): &(&str, &[u8])| format!("{command} {{{}}}", content.len());
        let talk = async {
            let Some((first, rest)) = parts.split_first() else {
                return Err(NetError::Protocol);
            };
            let mut content = first.1;
            let command = line(first);
            let tag = self.session.run_command(&command).await.map_err(convert)?;
            for next in rest.iter().map(Some).chain([None]) {
                if let Some(refused) = self.wait_for_go(&tag, each).await? {
                    return Err(refused);
                }
                let stream = self.session.get_mut();
                stream.write_all(content).await?;
                if let Some(next) = next {
                    stream.write_all(b" ").await?;
                    stream.write_all(line(next).as_bytes()).await?;
                    content = next.1;
                }
                stream.write_all(b"\r\n").await?;
                stream.flush().await?;
            }
            self.finish(&tag, each).await
        };
        let done = timeout(limit.time, talk).await;
        self.end(done.unwrap_or(Err(NetError::Timeout)))
    }

    pub(super) fn start(&mut self, limit: Limit) -> Result<(), NetError> {
        if self.broken {
            return Err(NetError::Unreachable);
        }
        // Stays so if the caller drops the future halfway.
        self.broken = true;
        self.session.get_mut().allow(limit.bytes, SILENCE);
        Ok(())
    }

    /// After a refusal the connection is fine. After any other error nobody knows
    /// what arrives next.
    pub(super) fn end<T>(&mut self, result: Result<T, NetError>) -> Result<T, NetError> {
        let whole = matches!(
            result,
            Ok(_) | Err(NetError::Refused(_) | NetError::MailboxFull(_))
        );
        self.broken = !whole;
        result
    }

    /// Reads until the server says how the command ended.
    pub(super) async fn finish(
        &mut self,
        tag: &RequestId,
        each: Reader<'_>,
    ) -> Result<(), NetError> {
        loop {
            let answer = guarded(self.session.read_response()).await?;
            match answer.parsed() {
                Response::Done {
                    tag: done,
                    status,
                    outcome,
                } if done == tag => return verdict(status, outcome),
                Response::Data {
                    status: Status::Bye,
                    ..
                } => return Err(NetError::Unreachable),
                other => each(other),
            }
        }
    }

    /// Waits for the `+` before a literal. The inner value is the refusal of a
    /// server that does not want it.
    pub(super) async fn wait_for_go(
        &mut self,
        tag: &RequestId,
        each: Reader<'_>,
    ) -> Result<Option<NetError>, NetError> {
        loop {
            let answer = guarded(self.session.read_response()).await?;
            match answer.parsed() {
                Response::Continue(_) => return Ok(None),
                Response::Done {
                    tag: done,
                    status,
                    outcome,
                } if done == tag => {
                    let refusal = verdict(status, outcome).err();
                    return Ok(Some(refusal.unwrap_or(NetError::Protocol)));
                }
                other => each(other),
            }
        }
    }
}

/// Waits for the next answer. The parser panics on some that no good server
/// gives, and that must end only this connection.
pub(super) async fn guarded<T>(
    reading: impl Future<Output = io::Result<Option<T>>>,
) -> Result<T, NetError> {
    let mut reading = pin!(reading);
    let answer = poll_fn(|context| {
        let step = AssertUnwindSafe(|| reading.as_mut().poll(context));
        catch_unwind(step).unwrap_or_else(|_| {
            let broken = io::ErrorKind::InvalidData;
            Poll::Ready(Err(broken.into()))
        })
    });
    answer.await?.ok_or(NetError::Unreachable)
}

fn verdict(status: &Status, outcome: &Outcome<'_>) -> Result<(), NetError> {
    match status {
        Status::Ok => Ok(()),
        Status::No | Status::Bad => Err(refusal(outcome)),
        Status::PreAuth | Status::Bye => Err(NetError::Unreachable),
    }
}

fn refusal(outcome: &Outcome<'_>) -> NetError {
    let text = outcome.information.as_deref().unwrap_or_default();
    let full = text.to_ascii_uppercase().contains("[OVERQUOTA]");
    let reason = if matches!(outcome.code, Some(ResponseCode::TryCreate)) && text.is_empty() {
        "the folder does not exist".into()
    } else {
        reason(text)
    };
    if full {
        NetError::MailboxFull(reason)
    } else {
        NetError::Refused(reason)
    }
}

/// The words of a server as one short line for the user.
pub(crate) fn reason(text: &str) -> String {
    const LONGEST: usize = 200;
    // `[LIMIT] too many` holds a code for programs in front.
    let text = match text.trim_start().strip_prefix('[') {
        Some(rest) => rest.split_once(']').map_or(rest, |(_, rest)| rest),
        None => text,
    };
    let words = text.split(|c: char| c.is_whitespace() || c.is_control());
    let words = words.filter(|word| !word.is_empty());
    let chars = words
        .enumerate()
        .flat_map(|(index, word)| (index > 0).then_some(' ').into_iter().chain(word.chars()));
    let line: String = chars.take(LONGEST).collect();
    match line.as_str() {
        "" => "no reason given".into(),
        _ => line,
    }
}

pub(super) fn convert(error: async_imap::error::Error) -> NetError {
    use async_imap::error::Error;
    match error {
        Error::Io(error) => error.into(),
        Error::ConnectionLost => NetError::Unreachable,
        Error::No(_) | Error::Bad(_) => NetError::Refused("no reason given".into()),
        _ => NetError::Protocol,
    }
}

/// A name between quotes. `None` if it cannot be written that way.
pub(super) fn quoted(text: &str) -> Result<String, NetError> {
    if text.contains(['\r', '\n', '\0']) {
        return Err(NetError::Protocol);
    }
    let text = text.replace('\\', "\\\\").replace('"', "\\\"");
    Ok(format!("\"{text}\""))
}

/// `1,2,3,7` becomes `1:3,7`.
pub(super) fn set(uids: &UidRange) -> String {
    let mut list = match uids {
        UidRange::From(first) => return format!("{first}:*"),
        UidRange::List(list) => list.clone(),
    };
    list.sort_unstable();
    list.dedup();
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for uid in list {
        match runs.last_mut() {
            Some((_, last)) if last.checked_add(1) == Some(uid) => *last = uid,
            _ => runs.push((uid, uid)),
        }
    }
    let runs = runs.iter().map(|(first, last)| match first == last {
        true => first.to_string(),
        false => format!("{first}:{last}"),
    });
    runs.collect::<Vec<_>>().join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_become_ranges() {
        let list = |uids: &[u32]| set(&UidRange::List(uids.to_vec()));
        assert_eq!(list(&[7, 1, 3, 2, 3]), "1:3,7");
        assert_eq!(list(&[u32::MAX, u32::MAX - 1]), "4294967294:4294967295");
        assert_eq!(set(&UidRange::From(5)), "5:*");
    }

    #[test]
    fn a_name_cannot_end_the_command() {
        assert_eq!(quoted(r#"a"b\c"#).unwrap(), r#""a\"b\\c""#);
        assert!(quoted("a\r\nb DELETE INBOX").is_err());
    }

    #[test]
    fn a_reason_is_one_short_line() {
        assert_eq!(reason("[LIMIT] too\r\n many"), "too many");
        assert_eq!(reason("[broken"), "broken");
        assert_eq!(reason(" "), "no reason given");
        assert_eq!(reason(&"ü".repeat(900)).chars().count(), 200);
    }
}
