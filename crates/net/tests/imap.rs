#![allow(clippy::unwrap_used, reason = "only tests use it")]

mod common;

use barre_net::{ImapSession, Login, NetError, connect};
use common::imap::{FakeImap, Script, password};

async fn session(script: Script) -> (FakeImap, ImapSession) {
    let fake = FakeImap::start(script).await;
    let session = connect(&fake.server, &password()).await.unwrap();
    (fake, session)
}

#[tokio::test]
async fn a_password_signs_in() {
    let (fake, _session) = session(Script::new()).await;
    // Base64 of "\0mia@example.com\0right-password".
    assert!(fake.saw("AUTHENTICATE PLAIN"));
    let old = Script::new().capabilities("IMAP4rev1");
    let (fake, _session) = session(old).await;
    assert!(fake.saw(r#"LOGIN "mia@example.com" "right-password""#));
}

#[tokio::test]
async fn a_wrong_password_is_rejected() {
    for capabilities in ["IMAP4rev1", "IMAP4rev1 AUTH=PLAIN"] {
        let script = Script::new()
            .capabilities(capabilities)
            .on("LOGIN", "{tag} NO [AUTHENTICATIONFAILED] no\n")
            .on("AUTHENTICATE", "{tag} NO [AUTHENTICATIONFAILED] no\n");
        let fake = FakeImap::start(script).await;
        let error = connect(&fake.server, &password()).await.unwrap_err();
        assert_eq!(error, NetError::SignInRejected);
    }
}

/// Saying "wrong password" while a server has a problem would make people change
/// a password that is right.
#[tokio::test]
async fn a_server_with_a_problem_is_no_wrong_password() {
    let script = Script::new().on("AUTHENTICATE", "{tag} NO [UNAVAILABLE] later\n");
    let fake = FakeImap::start(script).await;
    let error = connect(&fake.server, &password()).await.unwrap_err();
    assert_eq!(error, NetError::Unreachable);
}

#[tokio::test]
async fn a_token_signs_in_and_can_expire() {
    let login = Login::OAuth {
        user: "mia@example.com".into(),
        token: "t0ken".into(),
    };
    let fake = FakeImap::start(Script::new()).await;
    connect(&fake.server, &login).await.unwrap();
    assert!(fake.saw("AUTHENTICATE XOAUTH2"));
    let expired = Script::new().on("AUTHENTICATE", "{tag} NO expired\n");
    let fake = FakeImap::start(expired).await;
    let error = connect(&fake.server, &login).await.unwrap_err();
    assert_eq!(error, NetError::SignInExpired);
}

const LIST: &str = r#"* LIST (\HasNoChildren) "/" "INBOX"
* LIST (\HasChildren \NoSelect) "/" "[Gmail]"
* LIST (\All \HasNoChildren) "/" "[Gmail]/All Mail"
* LIST (\HasNoChildren \Junk) "/" "[Gmail]/Spam"
* LIST (\HasNoChildren \Sent) "/" "[Gmail]/Sent Mail"
* LIST (\HasNoChildren) "/" "Sent"
* LIST (\HasNoChildren) "/" "B&APw-cher/K&APY-ln"
{tag} OK done
"#;
