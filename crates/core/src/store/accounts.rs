use rusqlite::types::Type;
use rusqlite::{OptionalExtension, Row, params};
use secrecy::{ExposeSecret, SecretString};
use serde::Serialize;
use serde::de::DeserializeOwned;
use zeroize::Zeroizing;

use super::{Store, StoreError};
use crate::protocol::{Account, AccountId, AccountState, KeepOffline, Servers};

/// What is known when an account is added.
pub struct NewStoredAccount {
    pub address: String,
    /// The name in the sidebar.
    pub name: String,
    pub servers: Servers,
    pub login: StoredLogin,
}

/// How to sign in without asking. No `Debug`: it holds secrets.
#[derive(Clone)]
pub enum StoredLogin {
    Password {
        user: String,
        password: SecretString,
    },
}

impl Store {
    pub fn add_account(&mut self, new: &NewStoredAccount) -> Result<AccountId, StoreError> {
        let StoredLogin::Password { user, .. } = &new.login;
        let step = self.db.transaction()?;
        step.execute(
            "INSERT INTO account(
                address, name, sender_name, signature, aliases, keep_offline, notify, servers, user
            ) VALUES (?1, ?5, '', '', '[]', ?2, 1, ?3, ?4)",
            params![
                new.address,
                to_json(&KeepOffline::default())?,
                to_json(&new.servers)?,
                user,
                new.name
            ],
        )?;
        let id = AccountId(step.last_insert_rowid());
        step.commit()?;
        self.set_login(id, Some(&new.login))?;
        Ok(id)
    }

    /// In the order they were added. The store does not know how an account is
    /// doing right now, only whether its first sync is over.
    pub fn accounts(&self) -> Result<Vec<Account>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT id, address, name, sender_name, signature, aliases, keep_offline, notify,
                synced,
                (SELECT count(*) FROM message m WHERE m.account = account.id
                    AND (m.id IN (SELECT message FROM outgoing)
                        OR (m.id IN (SELECT message FROM action WHERE kind = 'Append')
                            AND NOT EXISTS (SELECT 1 FROM placement
                                WHERE message = m.id AND uid > 0)
                            -- A draft whose mail is in the outbox.
                            AND m.id NOT IN (SELECT replaces FROM outgoing
                                WHERE replaces IS NOT NULL))))
            FROM account ORDER BY id",
        )?;
        let all = all.query_map([], |row| {
            Ok(Account {
                id: AccountId(row.get(0)?),
                address: row.get(1)?,
                name: row.get(2)?,
                sender_name: row.get(3)?,
                signature: row.get(4)?,
                aliases: from_json(row, 5)?,
                keep_offline: from_json(row, 6)?,
                notify: row.get(7)?,
                only_here: row.get(9)?,
                state: match row.get(8)? {
                    true => AccountState::Ready,
                    false => AccountState::FirstSync,
                },
            })
        })?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// Everything but the address and the state, which nobody can set.
    pub fn update_account(&self, account: &Account) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE account SET name = ?2, sender_name = ?3, signature = ?4, aliases = ?5,
                keep_offline = ?6, notify = ?7
            WHERE id = ?1",
            params![
                account.id.0,
                account.name,
                account.sender_name,
                account.signature,
                to_json(&account.aliases)?,
                to_json(&account.keep_offline)?,
                account.notify,
            ],
        )?;
        Ok(())
    }

    /// Deletes some messages of an account that is being removed. False if none
    /// are left. All at once would keep the other connection waiting too long.
    pub fn remove_some_messages(&self, id: AccountId) -> Result<bool, StoreError> {
        let some = "DELETE FROM message WHERE id IN
            (SELECT id FROM message WHERE account = ?1 LIMIT 500)";
        Ok(self.db.prepare_cached(some)?.execute([id.0])? > 0)
    }

    /// Deletes everything of the account from the database. Its files are
    /// deleted by `MailFiles::sweep`.
    pub fn remove_account(&self, id: AccountId) -> Result<(), StoreError> {
        self.db
            .execute("DELETE FROM account WHERE id = ?1", [id.0])?;
        Ok(())
    }

    /// Notes that the first sync is over.
    pub fn set_synced(&self, id: AccountId) -> Result<(), StoreError> {
        self.db
            .execute("UPDATE account SET synced = 1 WHERE id = ?1", [id.0])?;
        Ok(())
    }

    pub fn is_synced(&self, id: AccountId) -> Result<bool, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT 1 FROM account WHERE id = ?1 AND synced = 1")?;
        Ok(one.exists([id.0])?)
    }

    pub fn servers(&self, id: AccountId) -> Result<Option<Servers>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT servers FROM account WHERE id = ?1")?;
        Ok(one.query_row([id.0], |row| from_json(row, 0)).optional()?)
    }

    /// How the user is called at the provider. Often it is the address.
    pub fn user_name(&self, id: AccountId) -> Result<Option<String>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT user FROM account WHERE id = ?1")?;
        Ok(one.query_row([id.0], |row| row.get(0)).optional()?)
    }

    /// `None` signs the account out.
    pub fn set_login(&self, id: AccountId, login: Option<&StoredLogin>) -> Result<(), StoreError> {
        let Some(StoredLogin::Password { user, password }) = login else {
            self.db
                .execute("DELETE FROM login WHERE account = ?1", [id.0])?;
            return Ok(());
        };
        self.db.execute(
            "INSERT INTO login(account, kind, user, secret) VALUES (?1, 'password', ?2, ?3)
            ON CONFLICT(account) DO UPDATE
                SET kind = excluded.kind, user = excluded.user, secret = excluded.secret",
            params![id.0, user, password.expose_secret().as_bytes()],
        )?;
        Ok(())
    }

    pub fn login(&self, id: AccountId) -> Result<Option<StoredLogin>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT user, secret FROM login WHERE account = ?1")?;
        let found = one.query_row([id.0], |row| {
            let secret = Zeroizing::new(row.get::<_, Vec<u8>>(1)?);
            let password = std::str::from_utf8(&secret)
                .map_err(|error| rusqlite::Error::Utf8Error(1, error))?;
            Ok(StoredLogin::Password {
                user: row.get(0)?,
                password: SecretString::from(password),
            })
        });
        Ok(found.optional()?)
    }
}

pub(super) fn to_json(value: &impl Serialize) -> Result<String, StoreError> {
    serde_json::to_string(value)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)).into())
}

pub(super) fn from_json<T: DeserializeOwned>(row: &Row<'_>, column: usize) -> rusqlite::Result<T> {
    let text: String = row.get(column)?;
    serde_json::from_str(&text).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(column, Type::Text, error.into())
    })
}
