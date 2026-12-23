use std::time::Duration;

use async_imap::imap_proto::{MailboxDatum, Response, Status};
use tokio::time::{Instant, sleep, timeout_at};

use super::ImapSession;
use super::command::{Limit, SILENCE, convert, guarded};
use crate::{IdleEvent, NetError};

/// How often a server that cannot tell by itself is asked.
const ASK_EVERY: Duration = Duration::from_secs(60);

pub(super) async fn wait(session: &mut ImapSession, time: Duration) -> Result<IdleEvent, NetError> {
    let end = Instant::now() + time;
    if !session.abilities.idle {
        return ask(session, end).await;
    }
    session.start(Limit {
        bytes: Limit::SMALL.bytes,
        time,
    })?;
    let done = listen(session, end).await;
    session.end(done)
}

/// Written with the plain commands of `async-imap`: its own version panics when
/// a server refuses without a text.
async fn listen(session: &mut ImapSession, end: Instant) -> Result<IdleEvent, NetError> {
    let mut news = News::since(session);
    let tag = session.session.run_command("IDLE").await.map_err(convert)?;
    // Something can also arrive just before the server waits, and just after
    // it stopped.
    let refused = session
        .wait_for_go(&tag, &mut |answer| news.hear(answer))
        .await?;
    if let Some(refused) = refused {
        return Err(refused);
    }
    let left = end.saturating_duration_since(Instant::now());
    let stream = session.session.get_mut();
    stream.allow(Limit::SMALL.bytes, left + SILENCE);
    while !news.any {
        let Ok(answer) = timeout_at(end, guarded(session.session.read_response())).await else {
            break;
        };
        match answer?.parsed() {
            Response::Data {
                status: Status::Bye,
                ..
            }
            | Response::Done { .. } => return Err(NetError::Unreachable),
            other => news.hear(other),
        }
    }
    let stream = session.session.get_mut();
    stream.allow(Limit::SMALL.bytes, SILENCE);
    let leave = session.session.run_command_untagged("DONE").await;
    leave.map_err(convert)?;
    session
        .finish(&tag, &mut |answer| news.hear(answer))
        .await?;
    Ok(news.tell(session))
}

async fn ask(session: &mut ImapSession, end: Instant) -> Result<IdleEvent, NetError> {
    while Instant::now() < end {
        let left = end.saturating_duration_since(Instant::now());
        sleep(ASK_EVERY.min(left)).await;
        let mut news = News::since(session);
        session
            .run("NOOP", Limit::SMALL, &mut |answer| news.hear(answer))
            .await?;
        if news.tell(session) == IdleEvent::Changed {
            return Ok(IdleEvent::Changed);
        }
    }
    Ok(IdleEvent::TimedOut)
}

/// What the server said about the open folder.
struct News {
    any: bool,
    /// How many messages there are. Some servers repeat it with every command.
    exists: u32,
}

impl News {
    fn since(session: &ImapSession) -> Self {
        Self {
            any: false,
            exists: session.folder.exists,
        }
    }

    fn hear(&mut self, answer: &Response<'_>) {
        match answer {
            Response::MailboxData(MailboxDatum::Exists(count)) => {
                self.any |= *count != self.exists;
                self.exists = *count;
            }
            Response::Expunge(_) => {
                self.any = true;
                self.exists = self.exists.saturating_sub(1);
            }
            Response::Vanished { .. } | Response::Fetch(..) => self.any = true,
            _ => {}
        }
    }

    fn tell(self, session: &mut ImapSession) -> IdleEvent {
        session.folder.exists = self.exists;
        match self.any {
            true => IdleEvent::Changed,
            false => IdleEvent::TimedOut,
        }
    }
}
