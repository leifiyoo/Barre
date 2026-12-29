use std::time::Duration;

use async_imap::imap_proto::{Capability, Response, Status};
use async_imap::types::UnsolicitedResponse;
use async_imap::{Authenticator, Client, Session};
use secrecy::{ExposeSecret, SecretString};
use tokio::time::timeout;
use zeroize::Zeroizing;

use super::command::{Limit, convert, guarded};
use super::{Abilities, ImapSession, Stream};
use crate::metered::Metered;
use crate::{FolderState, Login, NetError, Security, Server, open};

const LIMIT: Limit = Limit {
    bytes: 256 * 1024,
    time: Duration::from_secs(45),
};
/// Some servers wait this long after a wrong password.
const PATIENCE: Duration = Duration::from_secs(30);

/// Connects, encrypts and signs in.
pub async fn connect(server: &Server, login: &Login) -> Result<ImapSession, NetError> {
    let stream = open(server).await?;
    let mut client = Client::new(Metered::new(stream, LIMIT.bytes, PATIENCE));
    let signing_in = async {
        // With STARTTLS the greeting came before the encryption.
        if server.security == Security::Tls {
            greeting(&mut client).await?;
        }
        let names = capabilities(&mut client).await?;
        let session = sign_in(client, login, &names).await?;
        let mut session = ImapSession {
            session,
            abilities: Abilities::default(),
            folder: FolderState::default(),
            empty: false,
            broken: false,
        };
        // Most servers offer more after the sign-in.
        let mut names = Vec::new();
        session
            .run("CAPABILITY", LIMIT, &mut |answer| {
                take_names(answer, &mut names);
            })
            .await?;
        session.abilities = abilities(&names);
        if wants_a_name(&server.host) {
            session
                .run("ID (\"name\" \"Barre\")", LIMIT, &mut |_| ())
                .await?;
        }
        Ok(session)
    };
    timeout(LIMIT.time, signing_in)
        .await
        .map_err(|_| NetError::Timeout)?
}

/// NetEase opens no folder ("Unsafe Login") before the app has said its name.
/// Others are not told it.
fn wants_a_name(host: &str) -> bool {
    ["imap.163.com", "imap.126.com", "imap.yeah.net"]
        .iter()
        .any(|theirs| theirs.eq_ignore_ascii_case(host))
}

async fn greeting(client: &mut Client<Stream>) -> Result<(), NetError> {
    let answer = guarded(client.read_response()).await?;
    match answer.parsed() {
        Response::Data { status, .. } if *status == Status::Ok => Ok(()),
        Response::Data { status, .. } if *status == Status::Bye => Err(NetError::Unreachable),
        _ => Err(NetError::Protocol),
    }
}

async fn capabilities(client: &mut Client<Stream>) -> Result<Vec<String>, NetError> {
    // Before the sign-in this is the only way to see answers.
    let (sender, answers) = async_channel::bounded(16);
    client
        .run_command_and_check_ok("CAPABILITY", Some(sender))
        .await
        .map_err(convert)?;
    let mut names = Vec::new();
    while let Ok(answer) = answers.try_recv() {
        if let UnsolicitedResponse::Other(answer) = answer {
            take_names(answer.parsed(), &mut names);
        }
    }
    Ok(names)
}

fn take_names(answer: &Response<'_>, names: &mut Vec<String>) {
    let Response::Capabilities(list) = answer else {
        return;
    };
    names.extend(list.iter().map(|one| match one {
        Capability::Imap4rev1 => "IMAP4REV1".to_owned(),
        Capability::Auth(name) => format!("AUTH={}", name.to_ascii_uppercase()),
        Capability::Atom(name) => name.to_ascii_uppercase(),
    }));
}

fn abilities(names: &[String]) -> Abilities {
    let has = |name: &str| names.iter().any(|one| one == name);
    Abilities {
        moves: has("MOVE"),
        uidplus: has("UIDPLUS"),
        condstore: has("CONDSTORE") || has("QRESYNC"),
        idle: has("IDLE"),
        gmail: has("X-GM-EXT-1"),
    }
}

async fn sign_in(
    client: Client<Stream>,
    login: &Login,
    names: &[String],
) -> Result<Session<Stream>, NetError> {
    let has = |name: &str| names.iter().any(|one| one == name);
    let done = match login {
        Login::OAuth { user, token } => {
            let once = Once::new(oauth_answer(user, token)?);
            client.authenticate("XOAUTH2", once).await
        }
        Login::Password { user, password } if has("AUTH=PLAIN") => {
            let once = Once::new(plain_answer(user, password)?);
            client.authenticate("PLAIN", once).await
        }
        Login::Password { .. } if has("LOGINDISABLED") => return Err(NetError::Protocol),
        Login::Password { user, password } => client.login(user, password.expose_secret()).await,
    };
    done.map_err(|(error, _)| match error {
        async_imap::error::Error::No(text) if is_busy(&text) => NetError::Busy,
        async_imap::error::Error::No(_) | async_imap::error::Error::Bad(_) => match login {
            Login::OAuth { .. } => NetError::SignInExpired,
            Login::Password { .. } => NetError::SignInRejected,
        },
        other => convert(other),
    })
}

/// The server has a problem of its own. The codes are from RFC 5530, but Gmail
/// and others only say it in words.
fn is_busy(text: &str) -> bool {
    const FINAL: [&str; 3] = [
        "[authenticationfailed]",
        "[authorizationfailed]",
        "[expired]",
    ];
    const BUSY: [&str; 9] = [
        "[unavailable]",
        "[inuse]",
        "[serverbug]",
        "[limit]",
        "too many",
        "bandwidth",
        "rate limit",
        "temporar",
        "try again later",
    ];
    let text = text.to_ascii_lowercase();
    let says = |words: &[&str]| words.iter().any(|one| text.contains(one));
    !says(&FINAL) && says(&BUSY)
}

/// Control characters separate the parts, so none may hold one.
fn part(text: &str) -> Result<&str, NetError> {
    match text.chars().any(char::is_control) {
        true => Err(NetError::SignInRejected),
        false => Ok(text),
    }
}

pub(crate) fn plain_answer(user: &str, password: &SecretString) -> Result<String, NetError> {
    let (user, password) = (part(user)?, part(password.expose_secret())?);
    Ok(format!("\0{user}\0{password}"))
}

pub(crate) fn oauth_answer(user: &str, token: &SecretString) -> Result<String, NetError> {
    let (user, token) = (part(user)?, part(token.expose_secret())?);
    Ok(format!("user={user}\u{1}auth=Bearer {token}\u{1}\u{1}"))
}

/// Answers the first question with the secret and all others with nothing. A
/// server asks again after a wrong token, to tell why.
struct Once(Zeroizing<Vec<u8>>);

impl Once {
    fn new(answer: String) -> Self {
        Self(Zeroizing::new(answer.into_bytes()))
    }
}

impl Authenticator for Once {
    type Response = Zeroizing<Vec<u8>>;

    fn process(&mut self, _: &[u8]) -> Self::Response {
        std::mem::take(&mut self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_netease_learns_the_name_of_the_app() {
        assert!(wants_a_name("IMAP.163.com"));
        assert!(!wants_a_name("imap.gmail.com"));
        assert!(!wants_a_name("imap.163.com.example.net"));
    }
}
