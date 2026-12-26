//! Changes accounts that are here already.

use super::connect::Connect;
use super::run::Core;
use crate::protocol::{Account, AccountId, AccountState, PinnedCertificate, ServerAddress};

impl<C: Connect> Core<C> {
    pub async fn update_account(&mut self, account: Account) {
        let (id, keep) = (account.id, account.keep_offline);
        let kept = self.views.run(move |views| {
            let all = views.store().accounts()?;
            Ok(all
                .into_iter()
                .find(|one| one.id == id)
                .map(|one| one.keep_offline))
        });
        let kept = kept.await.ok().flatten();
        if self
            .write(move |views| Ok(views.store().update_account(&account)?))
            .await
        {
            // Only the sign-in reads how far back mail is kept. Signing in for
            // every letter of a signature gets an account locked. One that
            // waits for the user stays as it is.
            if kept != Some(keep) && self.running.contains_key(&id) {
                self.start(id).await;
            }
            self.show_accounts().await;
        }
    }

    pub async fn remove_account(&mut self, id: AccountId) {
        self.stop(id);
        self.problems.remove(&id);
        self.revoke(id).await;
        self.write(move |views| {
            // If Barre ends in between, the account stays signed out.
            views.store().set_login(id, None)?;
            while views.store().remove_some_messages(id)? {}
            views.store().remove_account(id)?;
            Ok(views.sweep_files()?)
        })
        .await;
        self.forget_certificates().await;
        self.tell_offline();
        self.show_accounts().await;
        self.show_rows().await;
    }

    /// Drops those that no account needs any more. A new account at the same
    /// server asks again.
    async fn forget_certificates(&mut self) {
        let servers = self.views.run(|views| {
            let store = views.store();
            let mut all = Vec::new();
            for account in store.accounts()? {
                all.extend(store.servers(account.id)?);
            }
            Ok(all)
        });
        let servers = match servers.await {
            Ok(servers) => servers,
            Err(error) => return self.fail(&error),
        };
        let mut settings = self.settings.clone();
        settings.pinned_certificates.retain(|pin| {
            let needs = |at: &ServerAddress| pin.is_for(&at.host, at.port);
            servers
                .iter()
                .any(|one| needs(&one.imap) || needs(&one.smtp))
        });
        if settings != self.settings {
            self.set_settings(settings).await;
        }
    }

    pub async fn sign_out(&mut self, id: AccountId) {
        self.stop(id);
        self.revoke(id).await;
        self.write(move |views| Ok(views.store().set_login(id, None)?))
            .await;
        self.problems.insert(id, AccountState::SignInExpired);
        self.tell_offline();
        self.show_accounts().await;
    }

    /// Accepts the certificate that the user saw, and no other.
    pub async fn trust_certificate(&mut self, id: AccountId, sha256: [u8; 32]) {
        let (host, port) = match self.problems.get(&id) {
            Some(AccountState::CertificateChanged {
                host, port, new, ..
            }) if *new == sha256 => (host.clone(), *port),
            _ => return,
        };
        let mut settings = self.settings.clone();
        let pins = &mut settings.pinned_certificates;
        pins.retain(|pin| !pin.is_for(&host, port));
        pins.push(PinnedCertificate { host, port, sha256 });
        self.set_settings(settings).await;
        self.start(id).await;
        self.show_accounts().await;
    }
}
