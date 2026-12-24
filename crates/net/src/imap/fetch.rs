use async_imap::imap_proto::{AttributeValue, MailboxDatum, MessageSection, Response, SectionPath};

use super::ImapSession;
use super::command::{Limit, set};
use crate::{BodyPart, Flags, NetError, RemoteHeader, UidRange};

/// What the list and the conversations need. All headers of a message are often
/// ten times as long.
const LINES: &str = "DATE FROM TO CC BCC SUBJECT MESSAGE-ID IN-REPLY-TO REFERENCES";

/// Bytes of these lines for one message. A sender could write megabytes, and
/// then the headers of 200 messages would not fit in one answer.
const LONGEST: u32 = 64 * 1024;

/// So many UIDs fit in one line without trouble.
const PART: u32 = 100_000;

pub(super) async fn all_uids(session: &mut ImapSession) -> Result<Vec<u32>, NetError> {
    let folder = session.folder;
    if folder.exists <= PART || folder.uid_next == 0 {
        return uids(session, "UID SEARCH ALL").await;
    }
    let mut all = Vec::new();
    let mut first = 1_u32;
    while first < folder.uid_next {
        let last = first.saturating_add(PART - 1);
        let mut part = uids(session, &format!("UID SEARCH UID {first}:{last}")).await?;
        // More would only fill the memory.
        part.retain(|uid| (first..=last).contains(uid));
        all.append(&mut part);
        first = last.saturating_add(1);
    }
    // What arrived since the folder was opened.
    let mut new = uids(session, &format!("UID SEARCH UID {}:*", folder.uid_next)).await?;
    new.retain(|uid| all.last().is_none_or(|last| uid > last));
    all.append(&mut new);
    Ok(all)
}

async fn uids(session: &mut ImapSession, command: &str) -> Result<Vec<u32>, NetError> {
    let mut found = Vec::new();
    let mut answered = false;
    session
        .run(command, Limit::LIST, &mut |answer| {
            answered |= take_uids(answer, &mut found);
        })
        .await?;
    if !answered && !session.empty {
        // Most servers send an empty list for an empty folder. From others, silence
        // counts only if they said before that nothing is in it.
        return Err(NetError::Odd("search: no list".into()));
    }
    found.sort_unstable();
    found.dedup();
    Ok(found)
}

/// True if this was the list of a search.
pub(super) fn take_uids(answer: &Response<'_>, found: &mut Vec<u32>) -> bool {
    match answer {
        Response::MailboxData(MailboxDatum::Search(uids)) => {
            found.extend(uids);
            true
        }
        _ => false,
    }
}

pub(super) async fn headers(
    session: &mut ImapSession,
    uids: &UidRange,
) -> Result<Vec<RemoteHeader>, NetError> {
    let gmail = match session.abilities.gmail {
        true => " X-GM-MSGID X-GM-THRID",
        false => "",
    };
    let command = format!(
        "UID FETCH {} (UID FLAGS RFC822.SIZE INTERNALDATE{gmail} BODY.PEEK[HEADER.FIELDS ({LINES})]<0.{LONGEST}>)",
        set(uids)
    );
    let mut found = Vec::new();
    session
        .run(&command, Limit::LIST, &mut |answer| {
            found.extend(header(answer).filter(|header| wanted(uids, header.uid)));
        })
        .await?;
    Ok(found)
}

pub(super) async fn flags(
    session: &mut ImapSession,
    uids: &UidRange,
    changed_since: Option<u64>,
) -> Result<Vec<(u32, Flags)>, NetError> {
    let since = match changed_since.filter(|_| session.abilities.condstore) {
        Some(state) => format!(" (CHANGEDSINCE {state})"),
        None => String::new(),
    };
    let mut found = Vec::new();
    for uids in in_parts(uids) {
        let command = format!("UID FETCH {} (UID FLAGS){since}", set(&uids));
        session
            .run(&command, Limit::LIST, &mut |answer| {
                let Response::Fetch(_, values) = answer else {
                    return;
                };
                let flags = values.iter().find_map(|value| match value {
                    AttributeValue::Flags(names) => Some(read_flags(names)),
                    _ => None,
                });
                let one = uid(values).zip(flags);
                found.extend(one.filter(|(uid, _)| wanted(&uids, *uid)));
            })
            .await?;
    }
    Ok(found)
}

/// Some servers refuse a line of more than 8,000 characters.
fn in_parts(uids: &UidRange) -> Vec<UidRange> {
    const MOST: usize = 300;
    match uids {
        UidRange::From(_) => vec![uids.clone()],
        UidRange::List(list) => {
            let parts = list.chunks(MOST).map(|part| UidRange::List(part.to_vec()));
            parts.collect()
        }
    }
}

pub(super) async fn body_part(
    session: &mut ImapSession,
    wanted: u32,
    start: u32,
    length: u32,
) -> Result<BodyPart, NetError> {
    let command = format!("UID FETCH {wanted} (UID BODY.PEEK[]<{start}.{length}>)");
    let mut found = None;
    session
        .run(&command, Limit::MESSAGE, &mut |answer| {
            let Response::Fetch(_, values) = answer else {
                return;
            };
            if uid(values) != Some(wanted) {
                return;
            }
            let part = values.iter().find_map(|value| match value {
                AttributeValue::BodySection {
                    section: None,
                    index,
                    data,
                } => Some((*index, data.as_deref().map(<[u8]>::to_vec))),
                _ => None,
            });
            found = part.or(found.take());
        })
        .await?;
    let (index, bytes) = found.ok_or(NetError::Gone)?;
    let bytes = match bytes {
        Some(bytes) => bytes,
        // Behind the end there is nothing.
        None if start > 0 => Vec::new(),
        None => return Err(NetError::Gone),
    };
    let whole = index.is_none() && start == 0;
    let fits = index.is_none_or(|index| index == start) && bytes.len() <= length as usize;
    if !whole && !fits {
        return Err(NetError::Odd("a message: another part".into()));
    }
    Ok(BodyPart {
        last: whole || bytes.len() < length as usize,
        bytes,
    })
}

/// `9:*` always returns the last message, even if it is older. And a server can
/// send what nobody asked for.
fn wanted(uids: &UidRange, uid: u32) -> bool {
    match uids {
        UidRange::From(first) => uid >= *first,
        UidRange::List(list) => list.contains(&uid),
    }
}

fn uid(values: &[AttributeValue<'_>]) -> Option<u32> {
    values.iter().find_map(|value| match value {
        AttributeValue::Uid(uid) => Some(*uid),
        _ => None,
    })
}

fn header(answer: &Response<'_>) -> Option<RemoteHeader> {
    let Response::Fetch(_, values) = answer else {
        return None;
    };
    let mut header = RemoteHeader {
        uid: uid(values)?,
        flags: Flags::default(),
        size: 0,
        received: 0,
        raw: Vec::new(),
        gmail_id: None,
        gmail_thread: None,
    };
    let mut whole = false;
    for value in values {
        match value {
            AttributeValue::Flags(names) => header.flags = read_flags(names),
            AttributeValue::Rfc822Size(size) => header.size = *size,
            AttributeValue::InternalDate(date) => header.received = read_date(date).unwrap_or(0),
            AttributeValue::GmailMsgId(id) => header.gmail_id = Some(*id),
            AttributeValue::GmailThrId(id) => header.gmail_thread = Some(*id),
            AttributeValue::BodySection {
                section: Some(SectionPath::Full(MessageSection::Header)),
                data,
                ..
            } => {
                whole = true;
                header.raw = whole_lines(data.as_deref().unwrap_or_default()).to_vec();
            }
            _ => {}
        }
    }
    // Without them it is only news about flags.
    whole.then_some(header)
}

/// Without the last header if the end was cut off. Half an address is the address
/// of somebody else.
fn whole_lines(raw: &[u8]) -> &[u8] {
    if raw.len() < LONGEST as usize {
        return raw;
    }
    // A line that starts with a space belongs to the one before.
    let starts = raw.windows(2).rposition(|pair| {
        pair.first() == Some(&b'\n') && !matches!(pair.last(), Some(b' ' | b'\t'))
    });
    starts.and_then(|at| raw.get(..=at)).unwrap_or_default()
}

fn read_flags(names: &[impl AsRef<str>]) -> Flags {
    let has = |wanted: &str| {
        let mut names = names.iter().map(AsRef::as_ref);
        names.any(|name| name.eq_ignore_ascii_case(wanted))
    };
    Flags {
        seen: has("\\Seen"),
        flagged: has("\\Flagged"),
        answered: has("\\Answered"),
        draft: has("\\Draft"),
        deleted: has("\\Deleted"),
    }
}

fn read_date(date: &str) -> Option<i64> {
    let parts = jiff::fmt::strtime::parse("%d-%b-%Y %H:%M:%S %z", date.trim()).ok()?;
    Some(parts.to_timestamp().ok()?.as_second())
}
