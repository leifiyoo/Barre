//! The AI: how it is connected, what it was asked, and what it said.

use barre_core::protocol::{AiLogin, Asked, Command, Question};

use super::Model;

/// About the open message, so there is one at most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Summary {
    Coming,
    Here(String),
    Failed(String),
}

/// One of the ways to an AI, as the settings list them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiWay {
    ChatGpt,
    ClaudeCode,
    OpenRouter,
    Ollama,
    Key,
}

impl AiWay {
    fn of(login: &AiLogin) -> Self {
        match login {
            AiLogin::ChatGpt => Self::ChatGpt,
            AiLogin::ClaudeCode => Self::ClaudeCode,
            AiLogin::OpenRouter => Self::OpenRouter,
            AiLogin::Ollama => Self::Ollama,
            AiLogin::Key(_) => Self::Key,
        }
    }

    /// The user finishes it there.
    pub fn is_in_browser(self) -> bool {
        matches!(self, Self::ChatGpt | Self::OpenRouter)
    }
}

/// The AI that the user wants to connect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connecting {
    pub way: AiWay,
    /// Why it did not work. `None` while it is tried.
    pub refused: Option<String>,
}

impl Model {
    /// Sends the open message to the AI. Only a click may lead here.
    pub fn summarize(&mut self) {
        let (Some(id), Some(opened)) = (self.open, &self.opened) else {
            return;
        };
        let message = &opened.message;
        let from = message.headers.from.first();
        self.send(Command::Ask(Question::Summary {
            id,
            from: from.and_then(|from| from.name.clone()).unwrap_or_default(),
            subject: message.headers.subject.clone(),
            text: message.text.clone(),
        }));
        self.summary = Some(Summary::Coming);
    }

    pub fn close_summary(&mut self) {
        let waits = self.summary.take() == Some(Summary::Coming);
        if let (true, Some(id)) = (waits, self.open) {
            self.send(Command::StopAsking(Asked::Summary(id)));
        }
    }

    pub(super) fn answered(&mut self, asked: Asked, answer: Result<String, String>) {
        // The composer takes its own. Without a summary on screen, the user
        // closed it already.
        if self.open.map(Asked::Summary) == Some(asked) && self.summary.is_some() {
            self.summary = Some(match answer {
                Ok(text) => Summary::Here(text),
                Err(reason) => Summary::Failed(reason),
            });
        }
    }

    pub fn connect_ai(&mut self, login: AiLogin) {
        self.connecting = Some(Connecting {
            way: AiWay::of(&login),
            refused: None,
        });
        self.send(Command::ConnectAi(login));
    }

    pub fn stop_connecting(&mut self) {
        self.connecting = None;
        self.send(Command::StopConnectingAi);
    }

    /// To connect an AI there.
    pub fn waits_for_browser(&self) -> bool {
        let connecting = self.connecting.as_ref();
        connecting.is_some_and(|one| one.way.is_in_browser() && one.refused.is_none())
    }

    pub(super) fn ai_refused(&mut self, reason: String) {
        if let Some(connecting) = &mut self.connecting {
            connecting.refused = Some(reason);
        }
    }
}
