use rusqlite::{OptionalExtension, params};

use super::{Store, StoreError};
use crate::protocol::{AccountId, MessageId};

const DAY: i64 = 24 * 60 * 60;
/// Companies rarely change their sign.
const FRESH: i64 = 30 * DAY;
/// A site without a picture may get one.
const NOTHING_FOR: i64 = 7 * DAY;
/// 18 MB. The one that was asked for the longest ago goes first.
const MOST_FACES: usize = 500;

/// What is known about the picture of a site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Face {
    /// Nobody asked yet, or it is long ago.
    Unknown,
    /// The site has none.
    None,
    /// Pixels of a square with `FACE` per side.
    Picture(Vec<u8>),
    /// The same, but the site should be asked again.
    Old(Vec<u8>),
}

impl Store {
    pub fn face(&self, site: &str, now: i64) -> Result<Face, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT picture, asked FROM face WHERE site = ?1")?;
        let found: Option<(Option<Vec<u8>>, i64)> = one
            .query_row([site], |row| Ok((row.get(0)?, row.get(1)?)))
            .optional()?;
        // A clock that was wrong once must not keep it forever.
        let age = |asked: i64| (now - asked).unsigned_abs();
        Ok(match found {
            Some((Some(picture), asked)) if age(asked) < FRESH as u64 => Face::Picture(picture),
            Some((Some(picture), _)) => Face::Old(picture),
            Some((None, asked)) if age(asked) < NOTHING_FOR as u64 => Face::None,
            _ => Face::Unknown,
        })
    }

    /// Notes what a site answered.
    pub fn set_face(&self, site: &str, picture: Option<&[u8]>, now: i64) -> Result<(), StoreError> {
        self.db
            .prepare_cached(
                "INSERT OR REPLACE INTO face(site, picture, asked) VALUES (?1, ?2, ?3)",
            )?
            .execute(params![site, picture, now])?;
        self.db
            .prepare_cached(
                "DELETE FROM face WHERE site NOT IN
                    (SELECT site FROM face ORDER BY asked DESC LIMIT ?1)",
            )?
            .execute([MOST_FACES])?;
        Ok(())
    }

    /// The user does not want them any more.
    pub fn forget_faces(&self) -> Result<(), StoreError> {
        self.db.execute("DELETE FROM face", [])?;
        Ok(())
    }

    /// Stored messages of an account whose sender nobody has checked yet, newest
    /// first.
    pub fn unproven(&self, account: AccountId, limit: usize) -> Result<Vec<MessageId>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT id FROM message WHERE account = ?1 AND proven IS NULL
                AND id IN (SELECT message FROM body WHERE problem IS NULL)
            ORDER BY date DESC LIMIT ?2",
        )?;
        let all = all.query_map(params![account.0, limit], |row| Ok(MessageId(row.get(0)?)))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    pub fn set_proven(&self, id: MessageId, proven: bool) -> Result<(), StoreError> {
        self.db
            .prepare_cached("UPDATE message SET proven = ?2 WHERE id = ?1")?
            .execute(params![id.0, proven])?;
        Ok(())
    }
}

#[cfg(test)]
impl Store {
    pub fn forget_proof(&self, id: MessageId) {
        let sql = "UPDATE message SET proven = NULL WHERE id = ?1";
        self.db.execute(sql, [id.0]).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::DbKey;

    #[test]
    fn a_picture_is_kept_and_asked_for_again_after_a_while() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("mail.db"), &DbKey::from_bytes(&[1; 32])).unwrap();
        let now = 1_800_000_000;
        assert_eq!(store.face("shop.example", now).unwrap(), Face::Unknown);
        store.set_face("shop.example", Some(&[7; 4]), now).unwrap();
        store.set_face("plain.example", None, now).unwrap();
        for (site, later, face) in [
            ("shop.example", 29 * DAY, Face::Picture(vec![7; 4])),
            ("shop.example", 31 * DAY, Face::Old(vec![7; 4])),
            ("plain.example", 6 * DAY, Face::None),
            ("plain.example", 8 * DAY, Face::Unknown),
            ("plain.example", -40 * DAY, Face::Unknown),
        ] {
            assert_eq!(
                store.face(site, now + later).unwrap(),
                face,
                "{site} {later}"
            );
        }
        for number in 0..MOST_FACES {
            store
                .set_face(&format!("{number}.example"), None, now + 1)
                .unwrap();
        }
        assert_eq!(store.face("shop.example", now).unwrap(), Face::Unknown);
        assert_eq!(store.face("9.example", now).unwrap(), Face::None);
    }
}
