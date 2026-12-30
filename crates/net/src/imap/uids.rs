//! Obtains a complete, ordered snapshot before the local index is reconciled.

use async_imap::imap_proto::Response;

use super::ImapSession;
use super::command::Limit;
use super::fetch::take_uids;
use crate::NetError;

/// So many UIDs fit in one line without trouble.
const PART: u32 = 100_000;

pub(super) async fn all(session: &mut ImapSession) -> Result<Vec<u32>, NetError> {
    let folder = session.folder;
    if folder.exists <= PART || folder.uid_next == 0 {
        return found(session, "UID SEARCH ALL", false).await;
    }
    if folder.uid_next / 8 > folder.exists {
        // Deleted messages leave holes in UID space. A once-busy mailbox
        // can have billions of missing UIDs but only a few pages of mail.
        let mut all = sparse(session, folder.exists).await?;
        tail(session, folder.uid_next, &mut all).await?;
        return Ok(all);
    }
    let mut all = Vec::new();
    let mut first = 1_u32;
    while first < folder.uid_next {
        let last = first.saturating_add(PART - 1);
        let mut part = found(session, &format!("UID SEARCH UID {first}:{last}"), false).await?;
        // More would only fill the memory.
        part.retain(|uid| (first..=last).contains(uid));
        all.append(&mut part);
        first = last.saturating_add(1);
    }
    tail(session, folder.uid_next, &mut all).await?;
    Ok(all)
}

/// Page by message number rather than iterating over large runs of deleted
/// UIDs. Numbers can move after an expunge: never return a partial snapshot.
async fn sparse(session: &mut ImapSession, count: u32) -> Result<Vec<u32>, NetError> {
    let mut all = Vec::new();
    let mut first = 1;
    while first <= count {
        let last = count.min(first.saturating_add(PART - 1));
        let query = format!("UID SEARCH {first}:{last}");
        let mut page = found(session, &query, true).await?;
        if page.len() != (last - first + 1) as usize
            || page
                .first()
                .is_none_or(|uid| *uid <= all.last().copied().unwrap_or(0))
        {
            return Err(NetError::Busy);
        }
        all.append(&mut page);
        if last == count {
            break;
        }
        first = last + 1;
    }
    Ok(all)
}

async fn tail(session: &mut ImapSession, next: u32, all: &mut Vec<u32>) -> Result<(), NetError> {
    // IMAP lo:* can include an older UID if nothing has arrived. Do not
    // accept it as new; the previous pages are authoritative for that range.
    let mut new = found(session, &format!("UID SEARCH UID {next}:*"), false).await?;
    new.retain(|uid| *uid >= next && all.last().is_none_or(|last| uid > last));
    all.append(&mut new);
    Ok(())
}

async fn found(
    session: &mut ImapSession,
    command: &str,
    stable: bool,
) -> Result<Vec<u32>, NetError> {
    let mut found = Vec::new();
    let mut shifted = false;
    let mut answered = false;
    session
        .run(command, Limit::LIST, &mut |answer| {
            answered |= take_uids(answer, &mut found);
            shifted |= matches!(answer, Response::Expunge(_) | Response::Vanished { .. });
        })
        .await?;
    if stable && shifted {
        return Err(NetError::Busy);
    }
    if !answered && !session.empty {
        // Most servers send an empty list for an empty folder. From others, silence
        // counts only if they said before that nothing is in it.
        return Err(NetError::Odd("search: no list".into()));
    }
    found.sort_unstable();
    found.dedup();
    Ok(found)
}
