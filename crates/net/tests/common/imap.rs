//! A small IMAP server that answers from a script and writes down what it got.

use std::sync::{Arc, Mutex};

use barre_net::{Login, Security, Server};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufStream};

use super::{Certificate, listen, server};

const CAPABILITIES: &str = "IMAP4rev1 AUTH=PLAIN AUTH=XOAUTH2 IDLE MOVE UIDPLUS CONDSTORE";

/// What the server does with one command.
#[derive(Clone)]
enum Answer {
    Text(String),
    /// Sends the first part and closes the connection.
    Drop(String),
}

/// Answers by the start of a command. `{tag}` stands for the tag of the
/// command. The rule that was added last wins.
#[derive(Clone)]
pub struct Script {
    rules: Vec<(String, Answer)>,
    capabilities: String,
}

impl Script {
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
            capabilities: CAPABILITIES.into(),
        }
    }

    pub fn capabilities(mut self, names: &str) -> Self {
        self.capabilities = names.into();
        self
    }

    pub fn on(mut self, command: &str, answer: &str) -> Self {
        let answer = Answer::Text(answer.replace('\n', "\r\n"));
        self.rules.push((command.into(), answer));
        self
    }

    pub fn drop_on(mut self, command: &str, answer: &str) -> Self {
        let answer = Answer::Drop(answer.replace('\n', "\r\n"));
        self.rules.push((command.into(), answer));
        self
    }

    fn answer(&self, tag: &str, command: &str) -> Answer {
        let fits = |start: &str| {
            let start_of_command = command.get(..start.len());
            start_of_command.is_some_and(|part| part.eq_ignore_ascii_case(start))
        };
        let rule = self.rules.iter().rev().find(|(start, _)| fits(start));
        let answer = match rule {
            Some((_, answer)) => answer.clone(),
            None if fits("CAPABILITY") => Answer::Text(format!(
                "* CAPABILITY {}\r\n{{tag}} OK done\r\n",
                self.capabilities
            )),
            None if fits("SELECT") => Answer::Text(
                "* 0 EXISTS\r\n* OK [UIDVALIDITY 1] ok\r\n* OK [UIDNEXT 1] ok\r\n{tag} OK done\r\n"
                    .into(),
            ),
            None => Answer::Text("{tag} OK done\r\n".into()),
        };
        match answer {
            Answer::Text(text) => Answer::Text(text.replace("{tag}", tag)),
            Answer::Drop(text) => Answer::Drop(text.replace("{tag}", tag)),
        }
    }

    /// A server can refuse before it takes the content.
    fn takes_literal(&self, tag: &str, command: &str) -> bool {
        match self.answer(tag, command) {
            Answer::Text(answer) => !answer.starts_with(&format!("{tag} NO")),
            Answer::Drop(_) => false,
        }
    }
}

pub struct FakeImap {
    pub server: Server,
    seen: Arc<Mutex<Vec<String>>>,
}

impl FakeImap {
    pub async fn start(script: Script) -> Self {
        let certificate = Certificate::new();
        let (listener, port) = listen().await;
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (acceptor, log) = (certificate.acceptor.clone(), seen.clone());
        tokio::spawn(async move {
            loop {
                let (client, _) = listener.accept().await.unwrap();
                let (acceptor, script, log) = (acceptor.clone(), script.clone(), log.clone());
                tokio::spawn(async move {
                    let Ok(mut client) = acceptor.accept(client).await else {
                        return;
                    };
                    let _ = client.write_all(b"* OK ready\r\n").await;
                    // Fails when the client is gone.
                    let _ = talk(client, &script, &log).await;
                });
            }
        });
        Self {
            server: server(port, Security::Tls, Some(certificate.fingerprint)),
            seen,
        }
    }

    /// The commands so far, without their tags. A literal follows its command.
    pub fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    pub fn saw(&self, command: &str) -> bool {
        self.seen().iter().any(|line| line.contains(command))
    }
}

/// The size of the content that follows this line.
fn literal(command: &str) -> Option<usize> {
    let (_, size) = command.strip_suffix('}')?.rsplit_once('{')?;
    size.parse().ok()
}

pub async fn talk(
    client: impl AsyncRead + AsyncWrite + Unpin,
    script: &Script,
    log: &Mutex<Vec<String>>,
) -> std::io::Result<()> {
    let mut client = BufStream::new(client);
    client.flush().await?;
    let mut idle = String::new();
    loop {
        let mut line = String::new();
        if client.read_line(&mut line).await? == 0 {
            return Ok(());
        }
        let line = line.trim_end();
        if line == "DONE" {
            // What the server still has to say. Nothing without a rule.
            let news = match script.answer("", "DONE") {
                Answer::Text(news) if news.starts_with('*') => news,
                _ => String::new(),
            };
            client
                .write_all(format!("{news}{idle} OK done\r\n").as_bytes())
                .await?;
            client.flush().await?;
            continue;
        }
        let (tag, command) = line.split_once(' ').unwrap_or((line, ""));
        let mut command = command.to_owned();
        if command == "IDLE" {
            idle = tag.to_owned();
        }
        while let Some(size) = literal(&command)
            && script.takes_literal(tag, &command)
        {
            client.write_all(b"+ go on\r\n").await?;
            client.flush().await?;
            let mut content = vec![0; size];
            client.read_exact(&mut content).await?;
            command.push_str(&String::from_utf8_lossy(&content));
            let mut rest = String::new();
            client.read_line(&mut rest).await?;
            command.push_str(rest.trim_end_matches(['\r', '\n']));
            if rest.trim_end().is_empty() {
                break;
            }
        }
        log.lock().unwrap().push(command.clone());
        match script.answer(tag, &command) {
            Answer::Text(answer) => {
                client.write_all(answer.as_bytes()).await?;
                client.flush().await?;
            }
            Answer::Drop(answer) => {
                client.write_all(answer.as_bytes()).await?;
                client.flush().await?;
                return Ok(());
            }
        }
    }
}

pub fn password() -> Login {
    Login::Password {
        user: "mia@example.com".into(),
        password: "right-password".into(),
    }
}
