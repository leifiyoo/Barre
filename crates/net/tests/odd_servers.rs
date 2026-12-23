//! Servers that are busy, broken or say things at an unusual moment.
#![allow(clippy::unwrap_used, reason = "only tests use it")]

mod common;

use barre_net::{ImapSession, NetError, connect};
use common::imap::{FakeImap, Script, password};

async fn session(script: Script) -> (FakeImap, ImapSession) {
    let fake = FakeImap::start(script).await;
    let session = connect(&fake.server, &password()).await.unwrap();
    (fake, session)
}

/// Barre would ask for a new password although the old one is right.
#[tokio::test]
async fn a_busy_provider_is_no_wrong_password() {
    for busy in [
        "[ALERT] Too many simultaneous connections. (Failure)",
        "[ALERT] Account exceeded command or bandwidth limits. (Failure)",
        "[LIMIT] Too many connections",
        "Temporary authentication failure",
        "Login rate limit reached, try again later",
    ] {
        let script = Script::new().on("AUTHENTICATE", &format!("{{tag}} NO {busy}\n"));
        let fake = FakeImap::start(script).await;
        let error = connect(&fake.server, &password()).await.unwrap_err();
        assert_eq!(error, NetError::Busy, "{busy}");
    }
    // The code says what it is, whatever the words are.
    let wrong = "{tag} NO [AUTHENTICATIONFAILED] Invalid credentials, try again later\n";
    let fake = FakeImap::start(Script::new().on("AUTHENTICATE", wrong)).await;
    let error = connect(&fake.server, &password()).await.unwrap_err();
    assert_eq!(error, NetError::SignInRejected);
}
