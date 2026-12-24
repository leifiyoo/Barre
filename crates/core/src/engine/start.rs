//! Starts and stops what runs for each account: the sync and the outbox.

use async_channel::{bounded, unbounded};

use super::account::Runner;
use super::connect::{Connect, server};
use super::outbox::{Outbox, copy_at};
use super::report::Report;
use super::restart::keep_running;
use super::run::{Core, Running};
use super::tokens::SignIn;
use crate::log;
use crate::protocol::{AccountId, AccountState};
use crate::sync::changes::now;
use crate::sync::offline_since;

impl<C: Connect> Core<C> {
    pub async fn start_all(&mut self) {
        match self.views.run(|views| Ok(views.store().accounts()?)).await {
            Ok(accounts) => {
                for account in accounts {
                    self.start(account.id).await;
                    self.check_older_senders(account.id);
                }
            }
            Err(error) => self.fail(&error),
        }
    }

    /// Starts the task of an account, or starts it again.
    pub async fn start(&mut self, id: AccountId) {
        self.stop(id);
        self.problems.remove(&id);
        let known = self
            .views
            .run(move |views| {
                let store = views.store();
                let mut accounts = store.accounts()?.into_iter();
                let account = accounts.find(|account| account.id == id);
                Ok((account, store.servers(id)?, store.login(id)?))
            })
            .await;
        let (account, servers, login) = match known {
            Ok((Some(account), Some(servers), login)) => (account, servers, login),
            Ok(_) => return,
            Err(error) => return self.fail(&error),
        };
        let Some(login) = login else {
            self.problems.insert(id, AccountState::SignInExpired);
            return;
        };
        let sign_in = SignIn::new(id, login, self.vault.clone(), self.connect.clone());
        let (jobs, orders) = unbounded();
        let (outbox, wake) = bounded(1);
        self.runs += 1;
        let run = self.runs;
        let sender = Outbox {
            id,
            run,
            server: server(&servers.smtp, &self.settings),
            copy: copy_at(&servers.smtp.host),
            at: servers.smtp,
            sign_in: sign_in.clone(),
            vault: self.vault.clone(),
            connect: self.connect.clone(),
            wake,
            jobs: jobs.clone(),
            reports: self.reports.clone(),
        };
        // It ends by itself after `outbox` is dropped.
        let busy = self.busy.clone();
        let sending = tokio::spawn(async move {
            let broke = || log::note("the outbox ended unexpectedly, starting it again");
            keep_running(move || sender.clone().run(), broke).await;
            drop(busy);
        });
        self.sending.retain(|task| !task.is_finished());
        self.sending.push(sending.abort_handle());
        let runner = Runner {
            id,
            run,
            server: server(&servers.imap, &self.settings),
            at: servers.imap,
            sign_in,
            since: offline_since(account.keep_offline, now()),
            vault: self.vault.clone(),
            connect: self.connect.clone(),
            jobs: orders,
            reports: self.reports.clone(),
        };
        let reports = self.reports.clone();
        let task = tokio::spawn(keep_running(
            move || runner.clone().run(),
            move || {
                log::note("an account task ended unexpectedly, starting it again");
                let _ = reports.try_send(Report::Offline(id, None));
            },
        ));
        self.running.insert(
            id,
            Running {
                task,
                jobs,
                outbox,
                run,
            },
        );
    }

    /// Something new is in the outbox.
    pub fn wake_outboxes(&self) {
        for one in self.running.values() {
            // Full means that it is about to look anyway.
            let _ = one.outbox.try_send(());
        }
    }

    pub fn stop(&mut self, id: AccountId) {
        self.running.remove(&id);
        self.offline.remove(&id);
    }
}
