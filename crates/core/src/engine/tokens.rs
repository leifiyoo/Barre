//! What an account shows to its servers. After a sign-in in the browser that is
//! a token for about an hour, and Barre gets the next one by itself.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use barre_net::{Login, NetError, OAuthError, Service};
use secrecy::{ExposeSecret, SecretString};
use tokio::sync::Mutex;

use super::connect::{Connect, login_at};
use crate::log;
use crate::protocol::{AccountId, ServerAddress};
use crate::store::StoredLogin;
use crate::sync::Vault;

/// A token is renewed this long before it ends, so that it does not end on the
/// way.
const EARLY: Duration = Duration::from_secs(5 * 60);

/// What proves who the user is. No `Debug`: it holds secrets.
#[derive(Clone)]
pub(super) enum Proof {
    Password(SecretString),
    Token(Service, SecretString),
}

/// The sign-in of one account, for all its connections.
pub(super) struct SignIn<C> {
    user: String,
    kind: Kind<C>,
}

enum Kind<C> {
    Password(SecretString),
    Browser(Arc<Tokens<C>>),
}

impl<C: Connect> SignIn<C> {
    pub fn new(id: AccountId, login: StoredLogin, vault: Arc<Vault>, connect: C) -> Arc<Self> {
        let (user, kind) = match login {
            StoredLogin::Password { user, password } => (user, Kind::Password(password)),
            StoredLogin::Browser {
                user,
                service,
                refresh,
            } => {
                let held = Mutex::new(Held {
                    refresh,
                    access: None,
                });
                let tokens = Tokens {
                    id,
                    service,
                    vault,
                    connect,
                    held,
                };
                (user, Kind::Browser(Arc::new(tokens)))
            }
        };
        Arc::new(Self { user, kind })
    }

    /// Asks the service for a token if there is none that still works.
    pub async fn login(&self, at: &ServerAddress) -> Result<Login, NetError> {
        let proof = match &self.kind {
            Kind::Password(password) => Proof::Password(password.clone()),
            Kind::Browser(tokens) => Proof::Token(tokens.service, tokens.access(None).await?),
        };
        login_at(at, &self.user, &proof)
    }

    /// After a server refused `login`: the same with a newer token. A token can
    /// end early, for example after the user changed the password. `None` if
    /// there is nothing else to try.
    pub async fn another(
        &self,
        at: &ServerAddress,
        login: &Login,
    ) -> Result<Option<Login>, NetError> {
        let (Kind::Browser(tokens), Login::OAuth { token, .. }) = (&self.kind, login) else {
            return Ok(None);
        };
        let token = tokens.access(Some(token)).await?;
        login_at(at, &self.user, &Proof::Token(tokens.service, token)).map(Some)
    }
}

/// The tokens of one account. Access tokens are never written to the disk.
struct Tokens<C> {
    id: AccountId,
    service: Service,
    vault: Arc<Vault>,
    connect: C,
    /// Locked while renewing, so that several connections share one request.
    held: Mutex<Held>,
}

struct Held {
    refresh: SecretString,
    access: Option<(SecretString, SystemTime)>,
}

impl<C: Connect> Tokens<C> {
    /// `refused` is a token that a server did not take.
    async fn access(&self, refused: Option<&SecretString>) -> Result<SecretString, NetError> {
        let mut held = self.held.lock().await;
        if let Some((token, end)) = &held.access {
            let old = refused.is_some_and(|one| one.expose_secret() == token.expose_secret());
            if !old && SystemTime::now() + EARLY < *end {
                return Ok(token.clone());
            }
        }
        let asked = self.connect.refresh(self.service, held.refresh.clone());
        let new = asked.await.map_err(|error| {
            log::note(&format!("account {}: {error}", self.id.0));
            match error {
                OAuthError::Expired => NetError::SignInExpired,
                OAuthError::Refused | OAuthError::NotOffered => {
                    NetError::NoToken(error.to_string())
                }
                _ => NetError::Unreachable,
            }
        })?;
        if let Some(refresh) = new.refresh {
            let old = std::mem::replace(&mut held.refresh, refresh.clone());
            let id = self.id;
            let stored = self
                .vault
                .run(move |vault| Ok(vault.store().renew_login(id, &old, &refresh)?));
            // It works until Barre ends, and the old one may work after that.
            if let Err(error) = stored.await {
                log::note(&log::describe(&error));
            }
        }
        held.access = Some((new.access.clone(), new.expires_at));
        Ok(new.access)
    }
}
