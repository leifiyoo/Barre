//! Senders of newsletters, and which of them the user left.

use barre_mime::Unsubscribe;
use rusqlite::{Connection, params};

use super::accounts::to_json;
use super::{Store, StoreError, important};
use crate::protocol::{AccountId, MailingList, MessageId};

/// More than anybody goes through.
const MOST: usize = 500;
/// A sender may take this long to stop. Later mail means that it did not work.
const PATIENCE: i64 = 10 * 24 * 60 * 60;

impl Store {
    /// The latest stored mail of each sender of whom no mail was looked at.
    /// Those are older than this list.
    pub fn unlisted(&self) -> Result<Vec<MessageId>, StoreError> {
        let mut all = self.db.prepare_cached(&format!(
            "SELECT m.id, max(m.date) FROM message m
            JOIN body b ON b.message = m.id AND b.problem IS NULL
            WHERE m.from_address <> '' AND (m.account, m.from_address) NOT IN
                (SELECT account, from_address FROM message WHERE list IS NOT NULL)
            GROUP BY m.account, m.from_address ORDER BY 2 DESC LIMIT {MOST}"
        ))?;
        let all = all.query_map([], |row| Ok(MessageId(row.get(0)?)))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    pub fn set_list(&self, id: MessageId, way: Option<&Unsubscribe>) -> Result<(), StoreError> {
        note_list(&self.db, id.0, way)
    }

    /// Spam is left out: asking to be taken off tells its sender who reads it.
    /// So are senders of mail that matters.
    pub fn mailing_lists(&self) -> Result<Vec<MailingList>, StoreError> {
        // With `max`, the other columns are those of the latest mail. The mails
        // are counted only for the senders that are shown, and by their address:
        // `+` keeps SQLite from going through the whole account for each.
        let mut all = self.db.prepare_cached(&format!(
            "SELECT g.id, g.account, g.from_name, g.from_address,
                (SELECT count(*) FROM message n
                    WHERE n.from_address = g.from_address AND +n.account = g.account),
                g.latest, g.list,
                (SELECT at FROM left_list l
                    WHERE l.account = g.account AND l.address = lower(g.from_address))
            FROM (SELECT m.id, m.account, m.from_name, m.from_address,
                    max(m.date) AS latest, m.list
                FROM message m
                WHERE m.list <> '' AND EXISTS (SELECT 1 FROM placement p
                    JOIN folder f ON f.id = p.folder
                    WHERE p.message = m.id AND p.deleted = 0 AND f.role IS NOT '\"Spam\"')
                GROUP BY m.account, lower(m.from_address)
                ORDER BY latest DESC LIMIT {MOST}) g
            ORDER BY g.latest DESC"
        ))?;
        let mut rows = all.query([])?;
        let mut lists = Vec::new();
        while let Some(row) = rows.next()? {
            // One that cannot be read is from another version of Barre.
            let Ok(way) = serde_json::from_str(&row.get::<_, String>(6)?) else {
                continue;
            };
            let address: String = row.get(3)?;
            if important::matters(&self.db, &address)? {
                continue;
            }
            let latest: i64 = row.get(5)?;
            let left: Option<i64> = row.get(7)?;
            lists.push(MailingList {
                id: MessageId(row.get(0)?),
                account: AccountId(row.get(1)?),
                name: row.get(2)?,
                address,
                mails: row.get(4)?,
                latest,
                way,
                left: left.is_some_and(|at| latest <= at.saturating_add(PATIENCE)),
                ignored: left.is_some_and(|at| latest > at.saturating_add(PATIENCE)),
            });
        }
        Ok(lists)
    }

    /// The user asked this sender to stop.
    pub fn set_left(&self, account: AccountId, address: &str, at: i64) -> Result<(), StoreError> {
        // A mail can carry a later time than this computer has. It was there
        // before the click, so it does not count as one that came after.
        self.db.execute(
            "INSERT OR REPLACE INTO left_list(account, address, at)
            SELECT ?1, lower(?2), max(?3, coalesce(max(date), 0)) FROM message
            WHERE account = ?1 AND lower(from_address) = lower(?2)",
            params![account.0, address, at],
        )?;
        Ok(())
    }
}

pub(super) fn note_list(
    db: &Connection,
    id: i64,
    way: Option<&Unsubscribe>,
) -> Result<(), StoreError> {
    let way = way.map(to_json).transpose()?.unwrap_or_default();
    db.prepare_cached("UPDATE message SET list = ?2 WHERE id = ?1")?
        .execute(params![id, way])?;
    Ok(())
}
