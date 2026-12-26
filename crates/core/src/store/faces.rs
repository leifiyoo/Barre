use barre_mime::{Headers, Verdict};
use rusqlite::{Connection, OptionalExtension, params};

use super::line::{LONGEST_ADDRESS, address_key};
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

    /// The addresses of checked senders, those who wrote last first. Spam is
    /// left out, as in the list.
    pub fn proven_senders(&self, limit: usize) -> Result<Vec<String>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT from_address FROM message WHERE proven = 1 AND id NOT IN
                (SELECT message FROM placement WHERE deleted = 0
                    AND folder IN (SELECT id FROM folder WHERE role = '\"Spam\"'))
            GROUP BY from_address ORDER BY max(date) DESC LIMIT ?1",
        )?;
        let all = all.query_map([limit], |row| row.get(0))?;
        Ok(all.collect::<Result<_, _>>()?)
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

    /// Notes whether the provider proved the sender. Returns whether it did.
    /// `None` if the message cannot be read.
    pub fn set_proven(&self, id: MessageId, headers: Option<&Headers>) -> Result<bool, StoreError> {
        note_proof(&self.db, id.0, headers)
    }
}

/// The proof is about the address in the whole message. The list shows the one that
/// the server gave with the headers, and only for the same one it counts.
pub(super) fn note_proof(
    db: &Connection,
    id: i64,
    headers: Option<&Headers>,
) -> Result<bool, StoreError> {
    // Many senders sign their mail but publish no DMARC rule. A good signature of
    // the sender's own domain proves as much. A failed rule always counts.
    let passed = headers.filter(|headers| match headers.auth.dmarc {
        Verdict::Pass => true,
        Verdict::Unknown => headers.auth.dkim == Verdict::Pass,
        Verdict::Fail => false,
    });
    let address = match passed.map(|headers| headers.from.as_slice()) {
        // The list shows a longer one cut off, and it could end like another site.
        Some([only]) if only.email.trim().chars().count() <= LONGEST_ADDRESS => {
            address_key(&only.email)
        }
        _ => String::new(),
    };
    let mut note = db.prepare_cached(
        "UPDATE message SET proven = (?2 <> '' AND from_address = ?2) WHERE id = ?1
        RETURNING proven",
    )?;
    Ok(note
        .query_row(params![id, address], |row| row.get(0))
        .optional()?
        .unwrap_or(false))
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
    use barre_mime::Address;

    use super::*;
    use crate::store::DbKey;
    use crate::store::migrate::migrate;
    use crate::store::schema::VERSIONS;

    #[test]
    fn the_proof_counts_only_for_the_address_that_is_shown() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("mail.db"), &DbKey::from_bytes(&[1; 32])).unwrap();
        let account = "INSERT INTO account(id, address, name, sender_name, signature, aliases,
            keep_offline, notify, servers) VALUES (1, 'a', 'a', '', '', '[]', '', 0, '{}')";
        let message = "INSERT INTO message(account, key, thread, from_name, from_address,
            subject, date, size) VALUES (1, x'00', 1, '', 'news@shop.example', '', 0, 0)";
        store.db.execute(account, []).unwrap();
        store.db.execute(message, []).unwrap();
        let headers = |addresses: &[&str]| {
            let from = addresses.iter().map(|email| Address {
                name: None,
                email: (*email).into(),
            });
            let mut headers = Headers {
                from: from.collect(),
                ..Headers::default()
            };
            headers.auth.dmarc = Verdict::Pass;
            headers
        };
        let proven = |headers: Option<&Headers>| store.set_proven(MessageId(1), headers).unwrap();
        assert!(proven(Some(&headers(&["News@Shop.example"]))));
        assert!(!proven(Some(&headers(&["news@other.example"]))));
        assert!(!proven(Some(&headers(&[
            "news@shop.example",
            "news@other.example"
        ]))));
        let cut = format!("{}@shop.example", "a".repeat(LONGEST_ADDRESS - 13));
        let change = "UPDATE message SET from_address = ?1";
        store.db.execute(change, [&cut]).unwrap();
        assert!(proven(Some(&headers(&[&cut]))));
        assert!(!proven(Some(&headers(&[&format!("{cut}.other.example")]))));
        assert!(!proven(Some(&headers(&[]))));
        assert!(!proven(None));
        // Without a rule of the domain, its own signature counts.
        let signed = |dmarc| {
            let mut headers = headers(&[&cut]);
            (headers.auth.dmarc, headers.auth.dkim) = (dmarc, Verdict::Pass);
            headers
        };
        assert!(proven(Some(&signed(Verdict::Unknown))));
        assert!(!proven(Some(&signed(Verdict::Fail))));
    }

    /// What counts as proof grew, so mail without one is looked at once more.
    #[test]
    fn mail_without_proof_is_checked_again_after_an_update() {
        let mut db = Connection::open_in_memory().unwrap();
        migrate(&mut db, &VERSIONS[..15]).unwrap();
        db.execute_batch(
            "INSERT INTO account(id, address, name, sender_name, signature, aliases,
                keep_offline, notify, servers) VALUES (1, '', '', '', '', '', '', 1, '');
            INSERT INTO message(id, account, key, thread, from_name, from_address, subject,
                date, size, proven) VALUES (1, 1, x'00', 1, '', '', '', 0, 0, 0),
                (2, 1, x'01', 2, '', '', '', 0, 0, 1),
                (3, 1, x'02', 3, '', 'a_at_b_example_q7rtz2m4_9f3a21bc@icloud.com', '', 0, 0, 1);",
        )
        .unwrap();
        migrate(&mut db, VERSIONS).unwrap();
        let sql = "SELECT group_concat(coalesce(proven, '-')) FROM message";
        let proven: String = db.query_row(sql, [], |row| row.get(0)).unwrap();
        assert_eq!(proven, "-,1,-");
    }

    /// A step that was published stays, or databases that took it miss the next.
    #[test]
    fn a_database_from_between_two_updates_is_checked_again_too() {
        let mut db = Connection::open_in_memory().unwrap();
        migrate(&mut db, &VERSIONS[..16]).unwrap();
        db.execute_batch(
            "INSERT INTO account(id, address, name, sender_name, signature, aliases,
                keep_offline, notify, servers) VALUES (1, '', '', '', '', '', '', 1, '');
            INSERT INTO message(id, account, key, thread, from_name, from_address, subject,
                date, size, proven) VALUES (1, 1, x'00', 1, '',
                'a_at_b_example_q7rtz2m4_9f3a21bc@icloud.com', '', 0, 0, 1);",
        )
        .unwrap();
        migrate(&mut db, VERSIONS).unwrap();
        let sql = "SELECT proven FROM message";
        let proven: Option<bool> = db.query_row(sql, [], |row| row.get(0)).unwrap();
        assert_eq!(proven, None);
    }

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
