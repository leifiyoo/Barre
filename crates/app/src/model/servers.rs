//! Looking for more mail on the servers.

use barre_core::protocol::{Command, View};
use barre_i18n::translate;

use super::Model;

/// How far a search on the servers is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Servers {
    Asked,
    /// With a sentence, if a server gave no answer.
    Answered(Option<String>),
}

impl Model {
    /// Asks the servers for what the list is showing.
    pub fn search_servers(&mut self) {
        let View::Search(words) = self.view.clone() else {
            return;
        };
        if self.servers_searched() == Some(&Servers::Asked) {
            return;
        }
        self.servers = Some((words.clone(), Servers::Asked));
        self.send(Command::SearchServer(words));
    }

    /// For the search on screen.
    pub fn servers_searched(&self) -> Option<&Servers> {
        let (words, servers) = self.servers.as_ref()?;
        matches!(&self.view, View::Search(shown) if shown == words).then_some(servers)
    }

    pub(super) fn servers_answered(&mut self, words: &str, problem: Option<String>) {
        if let Some((asked, servers)) = &mut self.servers
            && asked == words
        {
            *servers = Servers::Answered(problem.map(|problem| translate(&problem).into_owned()));
        }
    }
}
