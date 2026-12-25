//! What the engine shows: accounts, folders and the list.

use super::connect::Connect;
use super::run::Core;
use crate::notify::announcements;
use crate::protocol::{Event, MessageId, Row, View};
use crate::sync::{SyncError, Vault};

/// More than fits on a screen. A long list takes a moment to read, so its start
/// comes first.
const FIRST: usize = 200;
/// SQLite counts with a sign.
const ALL: usize = usize::MAX >> 1;

impl<C: Connect> Core<C> {
    pub async fn show_accounts(&mut self) {
        let read = self.views.run(|views| {
            let store = views.store();
            let accounts = store.accounts()?;
            let folders = accounts.iter().map(|account| store.folders(account.id));
            let folders = folders.collect::<Result<Vec<_>, _>>()?;
            Ok((accounts, folders))
        });
        match read.await {
            Ok((mut accounts, folders)) => {
                for account in &mut accounts {
                    if let Some(problem) = self.problems.get(&account.id) {
                        account.state = problem.clone();
                    }
                }
                let ids: Vec<_> = accounts.iter().map(|account| account.id).collect();
                self.emit(Event::Accounts(accounts));
                for (id, folders) in ids.into_iter().zip(folders) {
                    self.emit(Event::Folders(id, folders));
                }
            }
            Err(error) => self.fail(&error),
        }
    }

    /// Another view was chosen.
    pub async fn show(&mut self, view: View) {
        self.view = view;
        if self.view == View::Attachments {
            self.show_files().await;
            return self.list_older_files();
        }
        match self.read_rows(FIRST).await {
            Ok(rows) => {
                self.emit(Event::Rows(self.view.clone(), rows.clone()));
                // A message counts once for each folder it is in, so a short
                // answer does not mean that this was all.
                match self.read_rows(ALL).await {
                    Ok(all) if all != rows => {
                        self.emit(Event::Rows(self.view.clone(), all));
                    }
                    Ok(_) => {}
                    Err(error) => self.fail(&error),
                }
            }
            Err(error) => self.fail(&error),
        }
    }

    pub async fn suggest(&self, words: String) {
        let asked = words.clone();
        let found = self
            .views
            .run(move |views| Ok(views.store().people_like(&words)?));
        match found.await {
            Ok(people) => self.emit(Event::Suggested(asked, people)),
            Err(error) => self.fail(&error),
        }
    }

    pub async fn show_failures(&mut self) {
        match self.views.run(|views| Ok(views.store().failures()?)).await {
            Ok(failures) if failures != self.failures => {
                self.failures.clone_from(&failures);
                self.emit(Event::Failures(failures));
            }
            Ok(_) => {}
            Err(error) => self.fail(&error),
        }
    }

    pub async fn show_scheduled(&mut self) {
        match self.views.run(|views| Ok(views.store().planned()?)).await {
            Ok(planned) if planned != self.scheduled => {
                self.scheduled.clone_from(&planned);
                self.emit(Event::Scheduled(planned));
            }
            Ok(_) => {}
            Err(error) => self.fail(&error),
        }
    }

    /// The whole view.
    pub async fn show_rows(&self) {
        if self.view == View::Attachments {
            return self.show_files().await;
        }
        match self.read_rows(ALL).await {
            Ok(rows) => self.emit(Event::Rows(self.view.clone(), rows)),
            Err(error) => self.fail(&error),
        }
    }

    async fn read_rows(&self, limit: usize) -> Result<Vec<Row>, SyncError> {
        let (view, elsewhere) = (self.view.clone(), self.found_elsewhere());
        let together = self.settings.conversations;
        let read = move |views: &Vault| {
            let store = views.store();
            if together && !matches!(view, View::Search(_)) {
                return Ok(store.conversations(&view, limit)?);
            }
            let mut rows = store.rows_and(&view, &elsewhere, limit, 0)?;
            if !together {
                rows.iter_mut().for_each(|row| row.count = 1);
            }
            Ok(rows)
        };
        self.views.run(read).await
    }

    /// The other mails around the open one.
    pub async fn show_conversation(&self) {
        let Some(id) = self.open.filter(|_| self.settings.conversations) else {
            return;
        };
        let read = self
            .views
            .run(move |views| Ok(views.store().conversation(id)?));
        match read.await {
            Ok(rows) => self.emit(Event::Conversation(id, rows)),
            Err(error) => self.fail(&error),
        }
    }

    pub async fn announce(&self, new: Vec<MessageId>, reminder: bool) {
        let rows = self
            .views
            .run(move |views| Ok(views.store().worth_announcing(&new, reminder)?));
        match rows.await {
            Ok(rows) if rows.is_empty() => {}
            Ok(rows) => self.emit(Event::NewMail(announcements(
                &rows,
                self.settings.notification_details,
            ))),
            Err(error) => self.fail(&error),
        }
    }
}
