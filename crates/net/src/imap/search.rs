//! Looking for mail on the server.

use async_imap::imap_proto::Response;
use jiff::civil::Date;

use super::ImapSession;
use super::command::Limit;
use super::fetch::take_uids;
use crate::{NetError, SearchFor};

pub(super) async fn search(
    session: &mut ImapSession,
    wanted: &SearchFor,
) -> Result<Vec<u32>, NetError> {
    let mut found = Vec::new();
    let mut each = |answer: &Response<'_>| {
        take_uids(answer, &mut found);
    };
    let texts = [
        ("TEXT", &wanted.text),
        ("FROM", &wanted.from),
        ("TO", &wanted.to),
    ];
    let texts = texts
        .into_iter()
        .flat_map(|(key, all)| all.iter().map(move |text| (key, text.as_str())));
    let texts: Vec<_> = texts.collect();
    let mut start = "UID SEARCH".to_owned();
    // Some servers do not know the word, and plain letters need none.
    if texts.iter().any(|(_, text)| !text.is_ascii()) {
        start.push_str(" CHARSET UTF-8");
    }
    for (key, day) in [("BEFORE", wanted.before), ("SINCE", wanted.since)] {
        if let Some(day) = day {
            start.push_str(&format!(" {key} {}", written(day)));
        }
    }
    let Some(((key, _), _)) = texts.split_first() else {
        if wanted.before.or(wanted.since).is_none() {
            return Ok(found);
        }
        session.run(&start, Limit::SMALL, &mut each).await?;
        found.sort_unstable();
        return Ok(found);
    };
    let start = format!("{start} {key}");
    let parts: Vec<(&str, &[u8])> = texts
        .iter()
        .enumerate()
        .map(|(at, (key, text))| (if at == 0 { start.as_str() } else { *key }, text.as_bytes()))
        .collect();
    session.run_with(&parts, Limit::SMALL, &mut each).await?;
    found.sort_unstable();
    Ok(found)
}

/// `4-Dec-2026`, in English on every computer.
fn written(day: Date) -> String {
    day.strftime("%-d-%b-%Y").to_string()
}
