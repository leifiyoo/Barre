//! Changes accounts that are here already.

use super::connect::Connect;
use super::run::Core;
use crate::protocol::{Account, AccountId, AccountState, NewLogin, PinnedCertificate};
use crate::store::StoredLogin;

impl<C: Connect> Core<C> {
    pub async fn update_account(&mut self, account: Account) {
        let id = account.id;
        if self
            .write(move |views| Ok(views.store().update_account(&account)?))
            .await
        {
            // How far back mail is kept can be another now. An account that
            // waits for the user stays as it is.
            if self.running.contains_key(&id) {
                self.start(id).await;
            }
            self.show_accounts().await;
        }
    }

    pub async fn remove_account(&mut self, id: AccountId) {
        self.stop(id);
        self.problems.remove(&id);
        self.write(move |views| {
            // If Barre ends in between, the account stays signed out.
            views.store().set_login(id, None)?;
            while views.store().remove_some_messages(id)? {}
            views.store().remove_account(id)?;
            Ok(views.sweep_files()?)
        })
        .await;
        self.tell_offline();
        self.show_accounts().await;
        self.show_rows().await;
    }

    pub async fn sign_in(&mut self, id: AccountId, login: NewLogin) {
        let NewLogin::Password(password) = login else {
            self.say("Barre cannot sign in with the browser yet.");
            return;
        };
        let done = self.write(move |views| {
            let store = views.store();
            // It can differ from the address.
            let Some(user) = store.user_name(id)? else {
                return Ok(());
            };
            Ok(store.set_login(id, Some(&StoredLogin::Password { user, password }))?)
        });
        if done.await {
            self.start(id).await;
            self.show_accounts().await;
        }
    }

    pub async fn sign_out(&mut self, id: AccountId) {
        self.stop(id);
        self.write(move |views| Ok(views.store().set_login(id, None)?))
            .await;
        self.problems.insert(id, AccountState::SignInExpired);
        self.tell_offline();
        self.show_accounts().await;
    }

    /// Accepts the certificate that the user saw, and no other.
    pub async fn trust_certificate(&mut self, id: AccountId, sha256: [u8; 32]) {
        let asked = match self.problems.get(&id) {
            Some(AccountState::CertificateChanged { new, .. }) => *new == sha256,
            _ => false,
        };
        let servers = self.views.run(move |views| Ok(views.store().servers(id)?));
        let servers = match servers.await {
            Ok(Some(servers)) if asked => servers,
            Ok(_) => return,
            Err(error) => return self.fail(&error),
        };
        let host = servers.imap.host;
        let mut settings = self.settings.clone();
        let pins = &mut settings.pinned_certificates;
        pins.retain(|pin| !pin.host.eq_ignore_ascii_case(&host));
        pins.push(PinnedCertificate { host, sha256 });
        self.set_settings(settings).await;
        self.start(id).await;
        self.show_accounts().await;
    }
}
