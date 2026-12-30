//! Greeting and sign-in. `lettre` would leave copies of the password in memory.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use secrecy::ExposeSecret;
use zeroize::Zeroizing;

use super::SendError;
use crate::imap::{oauth_answer, plain_answer, reason};
use crate::talk::{HELLO, Reply, Talk};
use crate::{Login, NetError, Security, Server, TlsStream};

/// Signs in. Returns the largest mail that the server takes, if it says so.
pub(super) async fn sign_in(
    stream: &mut TlsStream,
    server: &Server,
    login: &Login,
) -> Result<Option<u64>, SendError> {
    let mut talk = Talk::new(stream);
    // With STARTTLS the greeting came before the encryption.
    if server.security == Security::Tls {
        let greeting = talk.reply().await?;
        if greeting.code != 220 {
            return Err(refused(&greeting));
        }
    }
    talk.say(HELLO).await?;
    let hello = talk.reply().await?;
    if hello.code != 250 {
        return Err(refused(&hello));
    }
    let answer = authenticate(&mut talk, login, &hello).await?;
    match (answer.code, login) {
        (235, _) => {}
        // The reply follows credentials. It can repeat them; never copy
        // its text into a failure that the app keeps or shows.
        (400..500, _) => return Err(NetError::Busy.into()),
        (_, Login::OAuth { .. }) => return Err(NetError::SignInExpired.into()),
        (_, Login::Password { .. }) => return Err(NetError::SignInRejected.into()),
    }
    talk.expect_silence()?;
    let size = hello.lines.iter().find_map(|line| {
        let mut words = line.split_ascii_whitespace();
        let is_size = words.next()?.eq_ignore_ascii_case("SIZE");
        words.next().filter(|_| is_size)?.parse().ok()
    });
    // 0 means that there is a limit, but not which.
    Ok(size.filter(|size| *size > 0))
}

async fn authenticate(
    talk: &mut Talk<'_, TlsStream>,
    login: &Login,
    hello: &Reply,
) -> Result<Reply, NetError> {
    let offers = |name: &str| {
        hello.lines.iter().any(|line| {
            let mut words = line.split_ascii_whitespace();
            words
                .next()
                .is_some_and(|word| word.eq_ignore_ascii_case("AUTH"))
                && words.any(|word| word.eq_ignore_ascii_case(name))
        })
    };
    match login {
        Login::OAuth { user, token } => {
            let answer = Zeroizing::new(oauth_answer(user, token)?);
            say_secret(talk, "AUTH XOAUTH2 ", &answer).await?;
            let mut reply = talk.reply().await?;
            if reply.code == 334 {
                // The server tells why it refuses, and waits for an empty line.
                talk.say("\r\n").await?;
                reply = talk.reply().await?;
            }
            Ok(reply)
        }
        Login::Password { user, password } if offers("PLAIN") || !offers("LOGIN") => {
            let answer = Zeroizing::new(plain_answer(user, password)?);
            say_secret(talk, "AUTH PLAIN ", &answer).await?;
            talk.reply().await
        }
        Login::Password { user, password } => {
            talk.say("AUTH LOGIN\r\n").await?;
            for answer in [user.as_str(), password.expose_secret()] {
                let question = talk.reply().await?;
                if question.code != 334 {
                    return Ok(question);
                }
                say_secret(talk, "", answer).await?;
            }
            talk.reply().await
        }
    }
}

async fn say_secret(
    talk: &mut Talk<'_, TlsStream>,
    command: &str,
    secret: &str,
) -> Result<(), NetError> {
    // As large as it gets, so that growing leaves no copy behind.
    let mut line = Zeroizing::new(String::with_capacity(command.len() + secret.len() * 2 + 8));
    line.push_str(command);
    STANDARD.encode_string(secret, &mut line);
    line.push_str("\r\n");
    talk.say(&line).await
}

fn refused(reply: &Reply) -> SendError {
    let reason = reason(&reply.lines.join(" "));
    match reply.code {
        400..500 => SendError::Later(reason),
        _ => SendError::Refused(reason),
    }
}
