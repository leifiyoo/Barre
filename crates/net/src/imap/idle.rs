use std::time::Duration;

use async_imap::imap_proto::{MailboxDatum, Response, Status};
use tokio::time::{Instant, sleep, timeout_at};

use super::ImapSession;
use super::command::{Limit, SILENCE, convert};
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
    let tag = session.session.run_command("IDLE").await.map_err(convert)?;
    if let Some(refused) = session.wait_for_go(&tag).await? {
        return Err(refused);
    }
    let left = end.saturating_duration_since(Instant::now());
    let stream = session.session.get_mut();
    stream.allow(Limit::SMALL.bytes, left + SILENCE);
    let event = loop {
        let Ok(answer) = timeout_at(end, session.session.read_response()).await else {
            break IdleEvent::TimedOut;
        };
        let answer = answer?.ok_or(NetError::Unreachable)?;
        match answer.parsed() {
            Response::Data {
                status: Status::Bye,
                ..
            }
            | Response::Done { .. } => return Err(NetError::Unreachable),
            other if is_change(other) => break IdleEvent::Changed,
            _ => {}
        }
    };
    let stream = session.session.get_mut();
    stream.allow(Limit::SMALL.bytes, SILENCE);
    let leave = session.session.run_command_untagged("DONE").await;
    leave.map_err(convert)?;
    session.finish(&tag, &mut |_| {}).await?;
    Ok(event)
}

async fn ask(session: &mut ImapSession, end: Instant) -> Result<IdleEvent, NetError> {
    while Instant::now() < end {
        let left = end.saturating_duration_since(Instant::now());
        sleep(ASK_EVERY.min(left)).await;
        let mut changed = false;
        session
            .run("NOOP", Limit::SMALL, &mut |answer| {
                changed |= is_change(answer);
            })
            .await?;
        if changed {
            return Ok(IdleEvent::Changed);
        }
    }
    Ok(IdleEvent::TimedOut)
}

fn is_change(answer: &Response<'_>) -> bool {
    matches!(
        answer,
        Response::MailboxData(MailboxDatum::Exists(_))
            | Response::Expunge(_)
            | Response::Vanished { .. }
            | Response::Fetch(..)
    )
}
