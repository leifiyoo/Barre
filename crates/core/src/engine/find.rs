//! Looking for mail, here and on the servers.

use std::time::Duration;

use barre_net::SearchFor;
use tokio::sync::oneshot;
use tokio::time::{Instant, timeout_at};

use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use crate::protocol::{AccountId, Event, MessageId, View};
use crate::search::{Query, parse_query};
use crate::sync::Job;

/// For all servers together. One that is busy with a large sync answers between
/// two steps of it.
const PATIENCE: Duration = Duration::from_secs(90);

/// What the servers found for one search.
pub(super) struct Elsewhere {
    pub words: String,
    pub found: Vec<MessageId>,
    /// A sentence, if a server gave no answer.
    pub problem: Option<String>,
}

impl<C: Connect> Core<C> {
    pub async fn find(&self, words: String) {
        let asked = words.clone();
        let found = self.views.run(move |views| Ok(views.store().find(&asked)?));
        match found.await {
            Ok(rows) => self.emit(Event::Found(words, rows)),
            Err(error) => self.fail(&error),
        }
    }

    /// Asks all servers at once. A new search ends the one before.
    pub fn search_server(&mut self, words: String) {
        if let Some(before) = self.looking.take() {
            before.abort();
        }
        let wanted = wanted(parse_query(&words));
        let asked = self.running.iter().map(|(id, one)| {
            let (done, answer) = oneshot::channel();
            // If it is not taken, the answer ends at once.
            let _ = one.jobs.try_send(Job::Search(wanted.clone(), done));
            (*id, answer)
        });
        let asked: Vec<_> = asked.collect();
        let (views, reports) = (self.views.clone(), self.reports.clone());
        self.looking = Some(tokio::spawn(async move {
            let end = Instant::now() + PATIENCE;
            let (mut found, mut answered, mut refused) = (Vec::new(), Vec::new(), Vec::new());
            for (id, answer) in asked {
                match timeout_at(end, answer).await {
                    Ok(Ok(Some(some))) => {
                        found.extend(some);
                        answered.push(id);
                    }
                    Ok(Ok(None)) => refused.push(id),
                    Ok(Err(_)) | Err(_) => {}
                }
            }
            let accounts = views.run(|views| Ok(views.store().accounts()?));
            let accounts = accounts.await.unwrap_or_default();
            let named = |why: &str, wanted: &dyn Fn(&AccountId) -> bool| {
                let names = accounts.iter().filter(|account| wanted(&account.id));
                let names: Vec<_> = names.map(|account| account.name.as_str()).collect();
                let names = (!names.is_empty()).then(|| names.join(", "));
                names.map(|names| format!("Not searched, because {why}: {names}."))
            };
            let silent = named("there is no connection", &|id| {
                !answered.contains(id) && !refused.contains(id)
            });
            let refused = named("the server refused", &|id| refused.contains(id));
            let problems: Vec<_> = silent.into_iter().chain(refused).collect();
            let problem = (!problems.is_empty()).then(|| problems.join(" "));
            // Fails only when the engine is going away.
            let _ = reports.try_send(Report::Searched(Elsewhere {
                words,
                found,
                problem,
            }));
        }));
    }

    pub async fn searched(&mut self, answer: Elsewhere) {
        self.emit(Event::Searched {
            words: answer.words.clone(),
            problem: answer.problem.clone(),
        });
        let shown = self.view == View::Search(answer.words.clone());
        self.elsewhere = Some(answer);
        if shown {
            self.show_rows().await;
        }
    }

    /// What the servers found for the search on screen.
    pub fn found_elsewhere(&self) -> Vec<MessageId> {
        match (&self.view, &self.elsewhere) {
            (View::Search(words), Some(one)) if one.words == *words => one.found.clone(),
            _ => Vec::new(),
        }
    }
}

/// Servers cannot look for attachments.
fn wanted(query: Query) -> SearchFor {
    SearchFor {
        // Servers take these as any text, which finds no less.
        text: query.words.into_iter().chain(query.subject).collect(),
        from: query.from,
        to: query.to,
        before: query.before,
        since: query.after,
    }
}
