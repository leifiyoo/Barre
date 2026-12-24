use super::ImapSession;
use super::command::{Limit, quoted, set};
use crate::{Flags, NetError, UidRange};

pub(super) async fn set_flags(
    session: &mut ImapSession,
    uids: &[u32],
    flags: Flags,
    on: bool,
) -> Result<(), NetError> {
    let sign = if on { '+' } else { '-' };
    let uids = set(&UidRange::List(uids.to_vec()));
    let command = format!("UID STORE {uids} {sign}FLAGS.SILENT {}", names(flags));
    session.run(&command, Limit::SMALL, &mut |_| {}).await
}

pub(super) async fn move_to(
    session: &mut ImapSession,
    uids: &[u32],
    path: &str,
) -> Result<(), NetError> {
    let list = set(&UidRange::List(uids.to_vec()));
    let path = quoted(path)?;
    if session.abilities.moves {
        let command = format!("UID MOVE {list} {path}");
        return session.run(&command, Limit::SMALL, &mut |_| {}).await;
    }
    let command = format!("UID COPY {list} {path}");
    session.run(&command, Limit::SMALL, &mut |_| {}).await?;
    expunge(session, uids).await
}

pub(super) async fn expunge(session: &mut ImapSession, uids: &[u32]) -> Result<(), NetError> {
    let deleted = Flags {
        deleted: true,
        ..Flags::default()
    };
    set_flags(session, uids, deleted, true).await?;
    if !session.abilities.uidplus {
        // `EXPUNGE` would also remove what another program marked. Barre hides
        // marked messages, and the server removes them some day.
        return Ok(());
    }
    let command = format!("UID EXPUNGE {}", set(&UidRange::List(uids.to_vec())));
    session.run(&command, Limit::SMALL, &mut |_| {}).await
}

pub(super) async fn append(
    session: &mut ImapSession,
    path: &str,
    raw: &[u8],
    flags: Flags,
) -> Result<(), NetError> {
    let command = format!("APPEND {} {}", quoted(path)?, names(flags));
    session
        .run_with(&[(&command, raw)], Limit::UPLOAD, &mut |_| {})
        .await
}

fn names(flags: Flags) -> String {
    let all = [
        (flags.seen, "\\Seen"),
        (flags.flagged, "\\Flagged"),
        (flags.answered, "\\Answered"),
        (flags.draft, "\\Draft"),
        (flags.deleted, "\\Deleted"),
    ];
    let set = all.iter().filter(|(on, _)| *on).map(|(_, name)| *name);
    format!("({})", set.collect::<Vec<_>>().join(" "))
}
