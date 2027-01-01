use std::collections::{HashMap, HashSet};

use rusqlite::{OptionalExtension, ToSql, params, params_from_iter};

use super::accounts::to_json;
use super::followup::REMINDED;
use super::search::{match_of, start_of, subject_of};
use super::{Store, StoreError};
use crate::protocol::{AccountId, FolderId, MessageId, Role, Row, View};
use crate::search::{Query, parse_query};

/// Best and newest for the command search.
const MOST_FOUND: usize = 20;
/// Of a conversation, the newest. A mailing list can go on for years.
const MOST_TOGETHER: usize = 200;
/// The folders of mail that was thrown away.
const GONE: &str = "SELECT id FROM folder WHERE role IN ('\"Trash\"', '\"Spam\"')";
/// Whether the sender is who it says. In spam nobody gets that honor.
const PROVEN: &str = "coalesce(m.proven, 0) AND m.id NOT IN (SELECT message FROM placement
    WHERE deleted = 0 AND folder IN (SELECT id FROM folder WHERE role = '\"Spam\"'))";
/// Whether the conversation is muted.
const MUTED: &str = "m.thread IN (SELECT thread FROM muted)";

impl Store {
    /// A part of a view, newest first, but in inboxes and folders flagged mail
    /// comes before all other: flagging pins it to the top. A message that is
    /// in the view twice, as with Gmail's labels, is returned once, so the part can be a bit shorter.
    pub fn rows(&self, view: &View, limit: usize, offset: usize) -> Result<Vec<Row>, StoreError> {
        self.rows_and(view, &[], limit, offset)
    }

    /// As `rows`, but with one line for each conversation. Drafts, flagged mail
    /// and what a search finds stay single: each of them was meant.
    pub fn conversations(&self, view: &View, limit: usize) -> Result<Vec<Row>, StoreError> {
        let single = match view {
            View::Folder(id) => {
                let role: Option<String> = self
                    .db
                    .prepare_cached("SELECT role FROM folder WHERE id = ?1")?
                    .query_row([id.0], |row| row.get(0))
                    .optional()?
                    .flatten();
                role == Some(to_json(&Role::Drafts)?)
            }
            View::AllInboxes
            | View::AllSent
            | View::AllArchived
            | View::AllTrash
            | View::Snoozed => false,
            View::AllDrafts | View::Flagged | View::Outbox | View::Search(_) => true,
            View::Attachments => true,
        };
        let lines = self.lines(view, &[], !single, limit, 0)?;
        if single {
            return Ok(lines.into_iter().map(|(row, _)| row).collect());
        }
        let mut places: HashMap<i64, usize> = HashMap::new();
        let mut rows: Vec<Row> = Vec::new();
        for (row, thread) in lines {
            match places.get(&thread).and_then(|place| rows.get_mut(*place)) {
                Some(newest) => {
                    newest.others.push(row.id);
                    newest.flagged |= row.flagged;
                    newest.unanswered |= row.unanswered;
                    newest.attachments |= row.attachments;
                    if row.unread {
                        // They come newest first, so the last one is the oldest.
                        newest.unread = true;
                        newest.opens = row.id;
                    }
                }
                None => {
                    places.insert(thread, rows.len());
                    rows.push(row);
                }
            }
        }
        Ok(rows)
    }

    /// The conversation of a message, oldest first, whatever folders it is in.
    /// Mail that was thrown away is left out, but not the message itself.
    pub fn conversation(&self, id: MessageId) -> Result<Vec<Row>, StoreError> {
        let mut all = self.db.prepare_cached(&format!(
            "SELECT m.id, m.from_name, m.from_address, m.subject, m.preview, max(p.date),
                min(p.seen), max(p.flagged), m.attachments, 1, {PROVEN}, {MUTED}, m.account,
                EXISTS (SELECT 1 FROM placement d JOIN folder f ON f.id = d.folder
                    WHERE d.message = m.id AND d.deleted = 0 AND f.role = ?3),
                CASE WHEN m.summarized IS NOT NULL THEN m.summary END
            FROM message m JOIN placement p ON p.message = m.id
            WHERE m.thread = (SELECT thread FROM message WHERE id = ?1)
                AND p.deleted = 0 AND (m.id = ?1 OR p.folder NOT IN ({GONE}))
            GROUP BY m.id ORDER BY max(p.date) DESC, m.id DESC LIMIT ?2"
        ))?;
        let drafts = to_json(&Role::Drafts)?;
        let summarize = self.settings()?.list_summaries;
        let rows = all.query_map(params![id.0, MOST_TOGETHER, drafts], |row| {
            let draft = row.get(13)?;
            line(row, summarize).map(|line| Row { draft, ..line })
        })?;
        let mut rows = rows.collect::<Result<Vec<_>, _>>()?;
        rows.reverse();
        self.drop_copies(&mut rows, id)?;
        self.set_unanswered(rows.iter_mut())?;
        Ok(rows)
    }

    /// A mail to yourself is in the inbox and in "Sent", and some providers keep
    /// a copy of what was sent beside the one that Barre uploaded. They differ
    /// in lines that servers add, but one is enough to read: the `asked` one, or
    /// else an unread one.
    fn drop_copies(&self, rows: &mut Vec<Row>, asked: MessageId) -> Result<(), StoreError> {
        // A sender cannot hide an older mail by repeating its `Message-ID`: it
        // would need the same sender, subject and second too.
        let mut name = self.db.prepare_cached(
            "SELECT message_id, from_address, subject, date FROM message
            WHERE id = ?1 AND message_id IS NOT NULL",
        )?;
        let mut names = Vec::with_capacity(rows.len());
        for row in rows.iter() {
            let found = name.query_row([row.id.0], |found| {
                let id: String = found.get(0)?;
                let from: String = found.get(1)?;
                let subject: String = found.get(2)?;
                Ok((id, from, subject, found.get::<_, i64>(3)?))
            });
            names.push(found.optional()?);
        }
        let rank = |row: &Row| (row.id != asked, !row.unread);
        let mut best: HashMap<&_, (bool, bool, MessageId)> = HashMap::new();
        for (row, name) in rows.iter().zip(&names) {
            let Some(name) = name else { continue };
            let (other, read) = rank(row);
            let kept = best.entry(name).or_insert((other, read, row.id));
            if (other, read) < (kept.0, kept.1) {
                *kept = (other, read, row.id);
            }
        }
        let mut names = names.iter();
        rows.retain(|row| match names.next().and_then(Option::as_ref) {
            Some(name) => best.get(name).is_some_and(|kept| kept.2 == row.id),
            None => true,
        });
        Ok(())
    }

    /// As `rows`. A search also shows `elsewhere`: what the server found in text
    /// that is not on this computer.
    pub fn rows_and(
        &self,
        view: &View,
        elsewhere: &[MessageId],
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Row>, StoreError> {
        let lines = self.lines(view, elsewhere, false, limit, offset)?;
        Ok(lines.into_iter().map(|(row, _)| row).collect())
    }

    pub(super) fn is_inbox(&self, folder: FolderId) -> Result<bool, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT 1 FROM folder WHERE id = ?1 AND role = ?2")?;
        Ok(one.exists(params![folder.0, to_json(&Role::Inbox)?])?)
    }

    /// Each with the number of its conversation. With `together`, one flagged
    /// message pins its whole conversation, so that its line keeps the newest.
    fn lines(
        &self,
        view: &View,
        elsewhere: &[MessageId],
        together: bool,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<(Row, i64)>, StoreError> {
        // A draft whose mail is in the outbox would be a second copy to send.
        const HERE: &str = "SELECT message, date, seen, flagged, date AS sort FROM placement
            WHERE deleted = 0
            AND message NOT IN (SELECT replaces FROM outgoing WHERE replaces IS NOT NULL)";
        const AWAKE: &str = "AND message NOT IN (SELECT message FROM snooze WHERE woke IS NULL)";
        const BY_ROLE: &str = "AND folder IN (SELECT id FROM folder WHERE role = ?3)";
        type Part = (String, Vec<Box<dyn ToSql>>);
        let by_role = |role: Role| -> Result<Part, StoreError> {
            Ok((format!("{HERE} {BY_ROLE}"), vec![Box::new(to_json(&role)?)]))
        };
        // What woke up is at the top. Looking that up for each mail costs time,
        // so it is done only if something did.
        let woken = self.any_woken()?;
        let inbox = |(from, values): Part| -> Part {
            let from = match woken {
                true => from.replacen(
                    "date AS sort",
                    "coalesce((SELECT woke FROM snooze s WHERE s.message = placement.message),
                        date) AS sort",
                    1,
                ),
                false => from,
            };
            (format!("{from} {AWAKE}"), values)
        };
        // Sent mail that nobody answered comes back to the inbox.
        let reminded = |(from, values): Part, only: &str| -> Part {
            (format!("{from} UNION ALL {REMINDED} {only}"), values)
        };
        let (from, values): Part = match view {
            View::AllInboxes => reminded(inbox(by_role(Role::Inbox)?), ""),
            View::Snoozed => {
                let (from, values) = by_role(Role::Inbox)?;
                // The one that wakes first comes first.
                let from = from.replacen(
                    "date AS sort",
                    "-(SELECT due FROM snooze s WHERE s.message = placement.message) AS sort",
                    1,
                );
                let asleep = "AND message IN (SELECT message FROM snooze WHERE woke IS NULL)";
                (format!("{from} {asleep}"), values)
            }
            View::AllDrafts => by_role(Role::Drafts)?,
            View::AllSent => by_role(Role::Sent)?,
            View::AllTrash => by_role(Role::Trash)?,
            // Gmail has no archive. There it is all mail without the other folders.
            View::AllArchived => (
                format!(
                    "{HERE} AND folder IN (SELECT id FROM folder WHERE role IN (?3, '\"All\"'))
                    AND message NOT IN (SELECT message FROM placement WHERE deleted = 0
                        AND folder IN (SELECT id FROM folder
                            WHERE role IN ('\"Inbox\"', '\"Sent\"', '\"Drafts\"')))"
                ),
                vec![Box::new(to_json(&Role::Archive)?)],
            ),
            // Mail that was thrown away is found only in its folder.
            View::Flagged => (
                format!("{HERE} AND flagged = 1 AND folder NOT IN ({GONE})"),
                Vec::new(),
            ),
            View::Folder(id) => {
                let part: Part = (format!("{HERE} AND folder = ?3"), vec![Box::new(id.0)]);
                match self.is_inbox(*id)? {
                    true => reminded(
                        inbox(part),
                        "AND d.account = (SELECT account FROM folder WHERE id = ?3)",
                    ),
                    false => part,
                }
            }
            View::Search(text) => {
                let query = parse_query(text);
                if query.is_empty() {
                    return Ok(Vec::new());
                }
                let (only, values) = matching(&query, elsewhere);
                (format!("{HERE} AND folder NOT IN ({GONE}){only}"), values)
            }
            // Its lines are files, see `attachments`.
            View::Attachments => return Ok(Vec::new()),
            View::Outbox => (
                "SELECT o.message, iif(o.planned > 0, o.planned, m.date) AS date, 1 AS seen,
                    0 AS flagged, iif(o.planned > 0, o.planned, m.date) AS sort
                FROM outgoing o JOIN message m ON m.id = o.message"
                    .into(),
                Vec::new(),
            ),
        };
        let pinned = match view {
            View::AllInboxes | View::Folder(_) if together => format!(
                "message IN (SELECT id FROM message WHERE thread IN (SELECT thread FROM message
                    WHERE id IN (SELECT message FROM ({from}) WHERE flagged = 1)))"
            ),
            View::AllInboxes | View::Folder(_) => "flagged".into(),
            _ => "0".into(),
        };
        let mut all = self.db.prepare_cached(&format!(
            "SELECT m.id, m.from_name, m.from_address, m.subject, m.preview, p.date, p.seen,
                p.flagged, m.attachments,
                max(1, (SELECT count(DISTINCT coalesce(
                        o.message_id || o.from_address || o.date || o.subject, o.id))
                    FROM message o WHERE o.thread = m.thread
                    AND EXISTS (SELECT 1 FROM placement WHERE message = o.id AND deleted = 0
                        AND folder NOT IN ({GONE})))),
                {PROVEN}, {MUTED}, m.account, m.thread,
                CASE WHEN m.summarized IS NOT NULL THEN m.summary END
            FROM (SELECT *, {pinned} AS pinned FROM ({from})
                ORDER BY pinned DESC, sort DESC, message DESC LIMIT ?1 OFFSET ?2) p
            JOIN message m ON m.id = p.message
            ORDER BY p.pinned DESC, p.sort DESC, m.id DESC"
        ))?;
        let edges: [Box<dyn ToSql>; 2] = [Box::new(limit), Box::new(offset)];
        let summarize = self.settings()?.list_summaries;
        let rows = all.query_map(params_from_iter(edges.into_iter().chain(values)), |row| {
            Ok((line(row, summarize)?, row.get(13)?))
        })?;
        let mut rows: Vec<(Row, i64)> = rows.collect::<Result<_, _>>()?;
        let mut seen = HashSet::new();
        rows.retain(|(row, _)| seen.insert(row.id));
        self.set_unanswered(rows.iter_mut().map(|(row, _)| row))?;
        if *view == View::Snoozed {
            self.set_wake_times(rows.iter_mut().map(|(row, _)| row))?;
        }
        Ok(rows)
    }

    /// For the command search.
    pub fn find(&self, text: &str) -> Result<Vec<Row>, StoreError> {
        self.rows(&View::Search(text.to_owned()), MOST_FOUND, 0)
    }

    /// Those of the messages that the user should hear of: unread, in an inbox,
    /// of an account that announces its mail, and not in a muted conversation. A
    /// `reminder` that the user asked for comes even then.
    pub fn worth_announcing(
        &self,
        ids: &[MessageId],
        reminder: bool,
    ) -> Result<Vec<Row>, StoreError> {
        let mut one = self.db.prepare_cached(
            "SELECT m.id, m.from_name, m.from_address, m.subject, m.preview, p.date, p.seen,
                p.flagged, m.attachments, 1, 0, 0, m.account
            FROM placement p JOIN message m ON m.id = p.message
                JOIN folder f ON f.id = p.folder JOIN account a ON a.id = f.account
            WHERE p.message = ?1 AND p.deleted = 0 AND p.seen = 0 AND a.notify = 1
                AND f.role = ?2 AND (?3 OR m.thread NOT IN (SELECT thread FROM muted)) LIMIT 1",
        )?;
        let inbox = to_json(&Role::Inbox)?;
        let mut rows = Vec::new();
        for id in ids {
            rows.extend(
                one.query_row(params![id.0, inbox, reminder], |row| line(row, false))
                    .optional()?,
            );
        }
        Ok(rows)
    }
}

fn line(row: &rusqlite::Row<'_>, summarize: bool) -> rusqlite::Result<Row> {
    let id = MessageId(row.get(0)?);
    // Only list and conversation queries include this column. Notifications
    // use the actual preview; they never fetch the summary.
    let summary: Option<String> = if summarize { row.get(14)? } else { None };
    let summarized = summary.is_some();
    let preview = match summary {
        Some(text) => text,
        None => row.get(4)?,
    };
    Ok(Row {
        id,
        account: AccountId(row.get(12)?),
        from: row.get(1)?,
        address: row.get(2)?,
        subject: row.get(3)?,
        preview,
        date: row.get(5)?,
        unread: !row.get::<_, bool>(6)?,
        flagged: row.get(7)?,
        attachments: row.get(8)?,
        count: row.get(9)?,
        proven: row.get(10)?,
        muted: row.get(11)?,
        others: Vec::new(),
        opens: id,
        wakes: None,
        unanswered: false,
        draft: false,
        summarized,
    })
}

/// The conditions of a search, and the text to look for as `?3`.
fn matching(query: &Query, elsewhere: &[MessageId]) -> (String, Vec<Box<dyn ToSql>>) {
    let mut only = String::new();
    let mut values: Vec<Box<dyn ToSql>> = Vec::new();
    let ids: Vec<_> = elsewhere.iter().map(|id| id.0.to_string()).collect();
    let ids = ids.join(",");
    if let Some(words) = match_of(query) {
        values.push(Box::new(words));
        only.push_str(&format!(
            " AND (message IN (SELECT rowid FROM message_search WHERE message_search MATCH ?3)
                OR message IN ({ids}))"
        ));
    }
    if let Some(subject) = subject_of(query) {
        // After `?1` and `?2`, the limit and the offset.
        let place = values.len() + 3;
        values.push(Box::new(subject));
        only.push_str(&format!(
            " AND message IN (SELECT rowid FROM message_search WHERE message_search MATCH ?{place})"
        ));
    }
    if query.unread {
        only.push_str(
            " AND message IN (SELECT message FROM placement WHERE deleted = 0 AND seen = 0)",
        );
    }
    if query.pinned {
        only.push_str(
            " AND message IN (SELECT message FROM placement WHERE deleted = 0 AND flagged = 1)",
        );
    }
    if let Some(larger) = query.larger {
        let larger = i64::try_from(larger).unwrap_or(i64::MAX);
        only.push_str(&format!(
            " AND message IN (SELECT id FROM message WHERE size > {larger})"
        ));
    }
    if query.attachment {
        // Nobody knows it of a message that is not here yet, and the server
        // cannot tell.
        only.push_str(&format!(
            " AND message IN (SELECT id FROM message WHERE attachments = 1
                OR (id IN ({ids}) AND id NOT IN (SELECT message FROM body)))"
        ));
    }
    if let Some(start) = query.after.and_then(start_of) {
        only.push_str(&format!(" AND date >= {start}"));
    }
    if let Some(end) = query.before.and_then(start_of) {
        only.push_str(&format!(" AND date < {end}"));
    }
    (only, values)
}
