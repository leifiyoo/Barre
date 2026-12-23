//! A small SMTP server that answers from a script and writes down what it got.

use std::sync::{Arc, Mutex};

use barre_net::{Security, Server};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufStream};

use super::{Certificate, listen, server};

/// Answers by the start of a command. An empty answer closes the connection.
/// The content of a mail counts as the command `.`.
#[derive(Clone, Default)]
pub struct Script {
    rules: Vec<(&'static str, &'static str)>,
}

impl Script {
    pub fn on(mut self, command: &'static str, answer: &'static str) -> Self {
        self.rules.push((command, answer));
        self
    }

    fn answer(&self, command: &str) -> &'static str {
        let mut rules = self.rules.iter().rev();
        if let Some((_, answer)) = rules.find(|(start, _)| command.starts_with(start)) {
            return answer;
        }
        match command.split(' ').next() {
            Some("EHLO") => {
                "250-fake\r\n250-SIZE 25000000\r\n250-8BITMIME\r\n250 AUTH PLAIN LOGIN XOAUTH2\r\n"
            }
            Some("AUTH") => "235 welcome\r\n",
            Some("DATA") => "354 go on\r\n",
            _ => "250 ok\r\n",
        }
    }
}

pub struct FakeSmtp {
    pub server: Server,
    seen: Arc<Mutex<Vec<String>>>,
}

impl FakeSmtp {
    pub async fn start(script: Script, security: Security) -> Self {
        let certificate = Certificate::new();
        let (listener, port) = listen().await;
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (acceptor, log) = (certificate.acceptor.clone(), seen.clone());
        tokio::spawn(async move {
            while let Ok((mut client, _)) = listener.accept().await {
                if security == Security::StartTls {
                    let mut lines = BufStream::new(client);
                    let _ = lines.write_all(b"220-fake\r\n220 ready\r\n").await;
                    let _ = lines.flush().await;
                    if !ask_for_tls(&mut lines).await {
                        continue;
                    }
                    client = lines.into_inner();
                }
                let Ok(mut client) = acceptor.accept(client).await else {
                    continue;
                };
                if security == Security::Tls {
                    let _ = client.write_all(b"220 ready\r\n").await;
                }
                // Fails when the client is gone.
                let _ = talk(client, &script, &log).await;
            }
        });
        Self {
            server: server(port, security, Some(certificate.fingerprint)),
            seen,
        }
    }

    /// The commands inside the encryption so far. A mail is one entry.
    pub fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    pub fn saw(&self, start: &str) -> bool {
        self.seen().iter().any(|line| line.starts_with(start))
    }
}

async fn ask_for_tls(client: &mut (impl AsyncRead + AsyncWrite + AsyncBufReadExt + Unpin)) -> bool {
    let mut line = String::new();
    while client.read_line(&mut line).await.unwrap_or(0) > 0 {
        let (answer, done): (&[u8], _) = match line.trim_end() {
            "STARTTLS" => (b"220 go\r\n", true),
            _ => (b"250-fake\r\n250 STARTTLS\r\n", false),
        };
        let _ = client.write_all(answer).await;
        let _ = client.flush().await;
        if done {
            return true;
        }
        line.clear();
    }
    false
}

async fn talk(
    client: impl AsyncRead + AsyncWrite + Unpin,
    script: &Script,
    log: &Mutex<Vec<String>>,
) -> std::io::Result<()> {
    let mut client = BufStream::new(client);
    client.flush().await?;
    let mut in_mail = false;
    let mut mail = String::from(".");
    loop {
        let mut line = String::new();
        if client.read_line(&mut line).await? == 0 {
            return Ok(());
        }
        let command = match (in_mail, line.as_str()) {
            (true, ".\r\n") => std::mem::replace(&mut mail, String::from(".")),
            (true, line) => {
                mail.push_str(line);
                continue;
            }
            (false, line) => line.trim_end().to_owned(),
        };
        in_mail = false;
        log.lock().unwrap().push(command.clone());
        let answer = script.answer(&command);
        if answer.is_empty() {
            return Ok(());
        }
        in_mail |= command == "DATA" && answer.starts_with('3');
        client.write_all(answer.as_bytes()).await?;
        client.flush().await?;
    }
}
