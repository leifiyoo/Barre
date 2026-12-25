//! Waits for the browser to come back from the page of the provider.

use std::time::Duration;

use secrecy::SecretString;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::timeout;
use zeroize::Zeroizing;

use super::OAuthError;

/// A code and the rest of the request line. Browsers send some headers too.
const LONGEST: usize = 16 * 1024;
/// For one visitor. A browser may open a connection and say nothing.
const PATIENCE: Duration = Duration::from_secs(10);
/// More at once are closed without an answer.
const MOST: usize = 16;

/// What the browser brings along.
pub(crate) struct Back {
    pub code: SecretString,
    /// The name that ChatGPT gives Barre on this computer.
    pub client_id: Option<String>,
}

pub(crate) struct Listener {
    socket: TcpListener,
    port: u16,
}

impl Listener {
    /// Other computers cannot reach it.
    #[allow(clippy::disallowed_methods, reason = "the browser comes back to it")]
    pub async fn open() -> Result<Self, OAuthError> {
        let socket = TcpListener::bind(("127.0.0.1", 0)).await;
        let socket = socket.map_err(|_| OAuthError::NoPort)?;
        let port = socket.local_addr().map_err(|_| OAuthError::NoPort)?.port();
        Ok(Self { socket, port })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// What the first visitor to `path` brings who knows `state`. Any program on
    /// this computer can call here, so the others are sent away and the wait goes
    /// on. The port closes at the end.
    pub async fn back(
        self,
        path: &'static str,
        state: &str,
        longest: Duration,
    ) -> Result<Back, OAuthError> {
        let visits = async {
            let mut open = JoinSet::new();
            loop {
                tokio::select! {
                    visitor = self.socket.accept() => {
                        if let Ok((visitor, _)) = visitor
                            && open.len() < MOST
                        {
                            open.spawn(answer(visitor, path, state.to_owned()));
                        }
                    }
                    Some(Ok(Some(found))) = open.join_next() => return found,
                }
            }
        };
        timeout(longest, visits)
            .await
            .unwrap_or(Err(OAuthError::TimedOut))
    }
}

type Found = Result<Back, OAuthError>;

/// `None` if it was somebody else.
async fn answer(mut visitor: TcpStream, path: &str, state: String) -> Option<Found> {
    let request = timeout(PATIENCE, read(&mut visitor)).await.ok()??;
    let found = understand(&request, path, &state);
    let (status, text) = match &found {
        Some(Ok(_)) => ("200 OK", "Go back to Barre. You can close this page."),
        Some(Err(_)) => ("200 OK", "You are not signed in. Go back to Barre."),
        None => ("404 Not Found", "There is nothing here."),
    };
    // The code counts even if the browser does not wait for the page.
    let _ = timeout(PATIENCE, say(&mut visitor, status, text)).await;
    found
}

/// Everything up to the empty line.
async fn read(visitor: &mut TcpStream) -> Option<Zeroizing<Vec<u8>>> {
    // In one piece, or growing would leave copies of the code behind.
    let mut request = Zeroizing::new(Vec::with_capacity(LONGEST));
    while !request.windows(4).any(|end| end == b"\r\n\r\n") {
        let room = u64::try_from(LONGEST - request.len()).ok()?;
        let size = (&mut *visitor)
            .take(room)
            .read_buf(&mut *request)
            .await
            .ok()?;
        if size == 0 {
            return None;
        }
    }
    Some(request)
}

fn understand(request: &[u8], path: &str, state: &str) -> Option<Found> {
    let line = request.split(|byte| *byte == b'\r').next()?;
    let mut words = std::str::from_utf8(line).ok()?.split(' ');
    let (method, target) = (words.next()?, words.next()?);
    let query = target.strip_prefix(path)?.strip_prefix('?')?;
    if method != "GET" {
        return None;
    }
    let value = |name: &str| {
        let mut pairs = url::form_urlencoded::parse(query.as_bytes());
        pairs.find(|(key, _)| key == name).map(|(_, value)| value)
    };
    if value("state")? != state {
        return None;
    }
    if let Some(code) = value("code") {
        return Some(Ok(Back {
            code: SecretString::from(code.into_owned()),
            client_id: value("client_id").map(|id| id.into_owned()),
        }));
    }
    Some(Err(match value("error")?.as_ref() {
        "access_denied" => OAuthError::Denied,
        _ => OAuthError::Refused,
    }))
}

async fn say(visitor: &mut TcpStream, status: &str, text: &str) -> std::io::Result<()> {
    let page = format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\">\
         <meta name=\"color-scheme\" content=\"light dark\"><title>Barre</title>\
         <body style=\"font:17px system-ui;text-align:center;margin-top:30vh\">{text}"
    );
    let size = page.len();
    // The address of this page holds the code. It must not travel any further.
    let answer = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {size}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\n\
         Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\n\
         X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{page}"
    );
    visitor.write_all(answer.as_bytes()).await?;
    visitor.shutdown().await
}
