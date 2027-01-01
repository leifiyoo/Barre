use barre_net::Service;
use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row, params};
use secrecy::{ExposeSecret, SecretString};
use serde::Serialize;
use serde::de::DeserializeOwned;
use zeroize::Zeroizing;

use super::{Store, StoreError};
use crate::protocol::{Account, AccountId, AccountState, KeepOffline, Servers};
use crate::providers::service_of;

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
    /// Signed in on the page of the service.
    Browser {
        user: String,
        service: Service,
        /// Gets the token for the next hour.
        refresh: SecretString,
    },
}

impl StoredLogin {
    pub fn user(&self) -> &str {
        match self {
            Self::Password { user, .. } | Self::Browser { user, .. } => user,
        }
    }
}

const PASSWORD: &str = "password";

fn kind(service: Service) -> &'static str {
    match service {
        Service::Google => "google",
        Service::Microsoft => "microsoft",
    }
}

impl Store {
    pub fn add_account(&mut self, new: &NewStoredAccount) -> Result<AccountId, StoreError> {
        let user = new.login.user();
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
        save_login(&step, id, &new.login)?;
        step.commit()?;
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
                                WHERE replaces IS NOT NULL)))),
                servers, logo, logo_width
            FROM account ORDER BY id",
        )?;
        let all = all.query_map([], |row| {
            Ok(Account {
                id: AccountId(row.get(0)?),
                address: row.get(1)?,
                name: row.get(2)?,
                sender_name: row.get(3)?,
                signature: row.get(4)?,
                logo: row.get(11)?,
                logo_width: row.get(12)?,
                aliases: from_json(row, 5)?,
                keep_offline: from_json(row, 6)?,
                notify: row.get(7)?,
                only_here: row.get(9)?,
                service: service_of(&from_json(row, 10)?),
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
                keep_offline = ?6, notify = ?7, logo = ?8, logo_width = ?9
            WHERE id = ?1",
            params![
                account.id.0,
                account.name,
                account.sender_name,
                account.signature,
                to_json(&account.aliases)?,
                to_json(&account.keep_offline)?,
                account.notify,
                account.logo,
                account.logo_width,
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
        match login {
            Some(login) => save_login(&self.db, id, login),
            None => {
                self.db
                    .execute("DELETE FROM login WHERE account = ?1", [id.0])?;
                Ok(())
            }
        }
    }

    /// Keeps a newer refresh token. Does nothing if the user signed out or in
    /// again meanwhile.
    pub fn renew_login(
        &self,
        id: AccountId,
        old: &SecretString,
        new: &SecretString,
    ) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE login SET secret = ?3 WHERE account = ?1 AND secret = ?2",
            params![
                id.0,
                old.expose_secret().as_bytes(),
                new.expose_secret().as_bytes()
            ],
        )?;
        Ok(())
    }

    pub fn login(&self, id: AccountId) -> Result<Option<StoredLogin>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT user, secret, kind FROM login WHERE account = ?1")?;
        let found = one.query_row([id.0], |row| {
            let secret = Zeroizing::new(row.get::<_, Vec<u8>>(1)?);
            let secret = std::str::from_utf8(&secret)
                .map_err(|error| rusqlite::Error::Utf8Error(1, error))?;
            let (user, secret) = (row.get(0)?, SecretString::from(secret));
            let name: String = row.get(2)?;
            let service = Service::ALL.into_iter().find(|one| kind(*one) == name);
            Ok(match service {
                Some(service) => StoredLogin::Browser {
                    user,
                    service,
                    refresh: secret,
                },
                None if name == PASSWORD => StoredLogin::Password {
                    user,
                    password: secret,
                },
                None => {
                    return Err(rusqlite::Error::FromSqlConversionFailure(
                        2,
                        Type::Text,
                        "unknown stored login method".into(),
                    ));
                }
            })
        });
        Ok(found.optional()?)
    }
}

fn save_login(db: &Connection, id: AccountId, login: &StoredLogin) -> Result<(), StoreError> {
    let (kind, user, secret) = match login {
        StoredLogin::Password { user, password } => (PASSWORD, user, password),
        StoredLogin::Browser {
            user,
            service,
            refresh,
        } => (kind(*service), user, refresh),
    };
    db.execute(
        "INSERT INTO login(account, kind, user, secret) VALUES (?1, ?2, ?3, ?4)
        ON CONFLICT(account) DO UPDATE
            SET kind = excluded.kind, user = excluded.user, secret = excluded.secret",
        params![id.0, kind, user, secret.expose_secret().as_bytes()],
    )?;
    Ok(())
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
