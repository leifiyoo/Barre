use std::collections::HashSet;

use rusqlite::{ToSql, params_from_iter};

use super::accounts::to_json;
use super::search::{match_of, start_of};
use super::{Store, StoreError};
use crate::protocol::{MessageId, Role, Row, View};
use crate::search::{Query, parse_query};

/// Best and newest for the command search.
const MOST_FOUND: usize = 20;

impl Store {
    /// A part of a view, newest first. A message that is in the view twice, as
    /// with Gmail's labels, is returned once, so the part can be a bit shorter.
    pub fn rows(&self, view: &View, limit: usize, offset: usize) -> Result<Vec<Row>, StoreError> {
        self.rows_and(view, &[], limit, offset)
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
        // A draft whose mail is in the outbox would be a second copy to send.
        const HERE: &str = "SELECT message, date, seen, flagged FROM placement WHERE deleted = 0
            AND message NOT IN (SELECT replaces FROM outgoing WHERE replaces IS NOT NULL)";
        const BY_ROLE: &str = "AND folder IN (SELECT id FROM folder WHERE role = ?3)";
        // Mail that was thrown away is found only in its folder.
        const KEPT: &str =
            "AND folder NOT IN (SELECT id FROM folder WHERE role IN ('\"Trash\"', '\"Spam\"'))";
        let (from, values): (String, Vec<Box<dyn ToSql>>) = match view {
            View::AllInboxes => (
                format!("{HERE} {BY_ROLE}"),
                vec![Box::new(to_json(&Role::Inbox)?)],
            ),
            View::AllSent => (
                format!("{HERE} {BY_ROLE}"),
                vec![Box::new(to_json(&Role::Sent)?)],
            ),
            View::Flagged => (format!("{HERE} AND flagged = 1 {KEPT}"), Vec::new()),
            View::Folder(id) => (format!("{HERE} AND folder = ?3"), vec![Box::new(id.0)]),
            View::Search(text) => {
                let query = parse_query(text);
                if query.is_empty() {
                    return Ok(Vec::new());
                }
                let (only, values) = matching(&query, elsewhere);
                (format!("{HERE} {KEPT}{only}"), values)
            }
            View::Outbox => (
                "SELECT o.message, m.date, 1 AS seen, 0 AS flagged
                FROM outgoing o JOIN message m ON m.id = o.message"
                    .into(),
                Vec::new(),
            ),
        };
        let mut all = self.db.prepare_cached(&format!(
            "SELECT m.id, m.from_name, m.from_address, m.subject, m.preview, p.date, p.seen,
                p.flagged, m.attachments,
                (SELECT count(*) FROM message WHERE thread = m.thread)
            FROM ({from} ORDER BY date DESC, message DESC LIMIT ?1 OFFSET ?2) p
            JOIN message m ON m.id = p.message
            ORDER BY p.date DESC, m.id DESC"
        ))?;
        let edges: [Box<dyn ToSql>; 2] = [Box::new(limit), Box::new(offset)];
        let rows = all.query_map(params_from_iter(edges.into_iter().chain(values)), |row| {
            Ok(Row {
                id: MessageId(row.get(0)?),
                from: row.get(1)?,
                address: row.get(2)?,
                subject: row.get(3)?,
                preview: row.get(4)?,
                date: row.get(5)?,
                unread: !row.get::<_, bool>(6)?,
                flagged: row.get(7)?,
                attachments: row.get(8)?,
                count: row.get(9)?,
            })
        })?;
        let mut rows: Vec<Row> = rows.collect::<Result<_, _>>()?;
        let mut seen = HashSet::new();
        rows.retain(|row| seen.insert(row.id));
        Ok(rows)
    }

    /// For the command search.
    pub fn find(&self, text: &str) -> Result<Vec<Row>, StoreError> {
        self.rows(&View::Search(text.to_owned()), MOST_FOUND, 0)
    }

    /// The lines of some messages, for notifications.
    pub fn rows_of(&self, ids: &[MessageId]) -> Result<Vec<Row>, StoreError> {
        let ids: HashSet<_> = ids.iter().collect();
        let mut rows = self.rows(&View::AllInboxes, 200, 0)?;
        rows.retain(|row| ids.contains(&row.id));
        Ok(rows)
    }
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
