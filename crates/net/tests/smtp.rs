#![allow(clippy::unwrap_used, reason = "only tests use it")]

mod common;

use std::future::ready;

use barre_net::{Login, NetError, Security, SendError, check_smtp, send};
use common::imap::password;
use common::smtp::{FakeSmtp, Script};

const MAIL: &[u8] = b"Subject: Hi\r\n\r\nOne\r\n.\r\n..two\r\n";

async fn fake(script: Script) -> FakeSmtp {
    FakeSmtp::start(script, Security::Tls).await
}

async fn send_to(fake: &FakeSmtp, to: &[&str]) -> Result<(), SendError> {
    let to: Vec<_> = to.iter().map(|one| (*one).to_owned()).collect();
    send(
        &fake.server,
        &password(),
        "mia@example.com",
        &to,
        MAIL,
        ready(true),
    )
    .await
}

#[tokio::test]
async fn a_mail_goes_to_everybody_in_the_envelope() {
    for security in [Security::Tls, Security::StartTls] {
        let fake = FakeSmtp::start(Script::default(), security).await;
        // The second one is a blind copy: only the envelope names it.
        send_to(&fake, &["jonas@example.com", "ada@example.com"])
            .await
            .unwrap();
        let seen = fake.seen();
        // NUL, user, NUL, password.
        assert!(fake.saw("AUTH PLAIN AG1pYUBleGFtcGxlLmNvbQByaWdodC1wYXNzd29yZA=="));
        let start = seen.iter().position(|line| line.starts_with("MAIL"));
        let rest = &seen[start.unwrap()..];
        assert!(rest[0].starts_with("MAIL FROM:<mia@example.com>"));
        assert_eq!(rest[1], "RCPT TO:<jonas@example.com>");
        assert_eq!(rest[2], "RCPT TO:<ada@example.com>");
        assert_eq!(rest[3], "DATA");
        // A dot at the start of a line is doubled, or it would end the mail.
        assert_eq!(rest[4], ".Subject: Hi\r\n\r\nOne\r\n..\r\n...two\r\n");
    }
}

/// The name of this computer is nobody's business.
#[tokio::test]
async fn the_greeting_does_not_name_the_computer() {
    let fake = fake(Script::default()).await;
    send_to(&fake, &["jonas@example.com"]).await.unwrap();
    let hello: Vec<_> = fake.seen();
    let mut hello = hello.iter().filter(|line| line.starts_with("EHLO"));
    assert!(hello.all(|line| line == "EHLO [127.0.0.1]"));
}

#[tokio::test]
async fn a_token_and_an_old_server_sign_in_too() {
    let token = Login::OAuth {
        user: "mia@example.com".into(),
        token: "abc".into(),
    };
    let to = ["jonas@example.com".to_owned()];
    let one = fake(Script::default()).await;
    send(
        &one.server,
        &token,
        "mia@example.com",
        &to,
        MAIL,
        ready(true),
    )
    .await
    .unwrap();
    // user=mia@example.com^Aauth=Bearer abc^A^A
    let sign_in = "AUTH XOAUTH2 dXNlcj1taWFAZXhhbXBsZS5jb20BYXV0aD1CZWFyZXIgYWJjAQE=";
    assert!(one.saw(sign_in));

    let old = Script::default()
        .on("EHLO", "250-fake\r\n250 AUTH LOGIN\r\n")
        .on("AUTH LOGIN", "334 VXNlcm5hbWU6\r\n")
        .on("bWlhQGV4YW1wbGUuY29t", "334 UGFzc3dvcmQ6\r\n")
        .on("cmlnaHQtcGFzc3dvcmQ=", "235 welcome\r\n");
    send_to(&fake(old).await, &["jonas@example.com"])
        .await
        .unwrap();
}

#[tokio::test]
async fn a_wrong_password_is_not_a_broken_network() {
    let wrong = Script::default().on("AUTH", "535 5.7.8 wrong\r\n");
    let result = send_to(&fake(wrong).await, &["jonas@example.com"]).await;
    assert_eq!(result, Err(SendError::Net(NetError::SignInRejected)));

    let busy = Script::default().on("AUTH", "454 4.7.0 internal login details\r\n");
    let result = send_to(&fake(busy).await, &["jonas@example.com"]).await;
    assert_eq!(result, Err(SendError::Net(NetError::Busy)));

    // The server tells why in a question and expects an empty answer.
    let expired = Script::default()
        .on("", "535 5.7.8 expired\r\n")
        .on("EHLO", "250-fake\r\n250 AUTH XOAUTH2\r\n")
        .on("AUTH XOAUTH2", "334 eyJzdGF0dXMiOiI0MDAifQ==\r\n");
    let token = Login::OAuth {
        user: "mia@example.com".into(),
        token: "abc".into(),
    };
    let one = fake(expired).await;
    let to = ["jonas@example.com".to_owned()];
    let result = send(
        &one.server,
        &token,
        "mia@example.com",
        &to,
        MAIL,
        ready(true),
    )
    .await;
    assert_eq!(result, Err(SendError::Net(NetError::SignInExpired)));
}

#[tokio::test]
async fn a_mail_that_is_too_large_is_not_uploaded() {
    let fake = fake(Script::default().on("EHLO", "250-fake\r\n250-AUTH PLAIN\r\n250 SIZE 20\r\n"));
    let fake = fake.await;
    let result = send_to(&fake, &["jonas@example.com"]).await;
    let size = MAIL.len() as u64;
    assert_eq!(result, Err(SendError::TooLarge { size, limit: 20 }));
    assert!(!fake.saw("MAIL") && !fake.saw("DATA"));
}

#[tokio::test]
async fn one_refused_recipient_stops_the_mail_and_is_named() {
    let script = Script::default().on("RCPT TO:<ada", "550 5.1.1 No such\r\n");
    let fake = fake(script).await;
    let result = send_to(&fake, &["jonas@example.com", "ada@example.com"]).await;
    let address = "ada@example.com".into();
    let reason = "5.1.1 No such".into();
    assert_eq!(result, Err(SendError::Recipient { address, reason }));
    assert!(!fake.saw("DATA"));
}

#[tokio::test]
async fn the_envelope_must_be_accepted_before_the_mail_is_sent() {
    for command in ["MAIL", "RCPT"] {
        let fake = fake(Script::default().on(command, "354 continue\r\n")).await;
        assert_eq!(
            send_to(&fake, &["jonas@example.com"]).await,
            Err(SendError::Net(NetError::Protocol))
        );
        assert!(!fake.saw("DATA"));
    }
    for accepted in ["251 forwarded\r\n", "252 accepted\r\n"] {
        let fake = fake(Script::default().on("RCPT", accepted)).await;
        send_to(&fake, &["jonas@example.com"]).await.unwrap();
    }
}

#[tokio::test]
async fn a_refusal_says_whether_to_try_again() {
    let full = Script::default().on(".", "452 4.3.1 disk full\r\n");
    let result = send_to(&fake(full).await, &["jonas@example.com"]).await;
    assert_eq!(result, Err(SendError::Later("4.3.1 disk full".into())));

    let greylisted = Script::default().on("RCPT", "451 4.7.1 later\r\n");
    let result = send_to(&fake(greylisted).await, &["jonas@example.com"]).await;
    assert_eq!(result, Err(SendError::Later("4.7.1 later".into())));

    let spam = Script::default().on(".", "554 5.7.1 looks like\r\n");
    let result = send_to(&fake(spam).await, &["jonas@example.com"]).await;
    assert_eq!(result, Err(SendError::Refused("5.7.1 looks like".into())));
}

/// Only in the last case the server may have the mail already.
#[tokio::test]
async fn a_lost_connection_is_unsure_only_after_the_content() {
    for step in ["MAIL", "RCPT", "DATA"] {
        let fake = fake(Script::default().on(step, "")).await;
        let result = send_to(&fake, &["jonas@example.com"]).await;
        assert_eq!(result, Err(SendError::Net(NetError::Unreachable)), "{step}");
    }
    let fake = fake(Script::default().on(".", "")).await;
    let result = send_to(&fake, &["jonas@example.com"]).await;
    assert_eq!(result, Err(SendError::Unsure));
}

#[tokio::test]
async fn an_address_cannot_carry_a_second_command() {
    let fake = fake(Script::default()).await;
    let evil = "jonas@example.com>\r\nRCPT TO:<eve@example.com";
    let result = send_to(&fake, &[evil]).await;
    assert!(matches!(result, Err(SendError::Recipient { .. })));
    assert!(!fake.saw("RCPT"));
}

/// Whoever sends writes down first that the mail may be with the server.
#[tokio::test]
async fn the_server_gets_no_text_before_the_caller_is_ready() {
    let fake = fake(Script::default()).await;
    let to = ["jonas@example.com".to_owned()];
    let seen = std::sync::Mutex::new(Vec::new());
    let begin = async {
        *seen.lock().unwrap() = fake.seen();
        false
    };
    let result = send(
        &fake.server,
        &password(),
        "mia@example.com",
        &to,
        MAIL,
        begin,
    )
    .await;
    assert_eq!(result, Err(SendError::Stopped));
    let seen = seen.into_inner().unwrap();
    assert!(seen.last().unwrap().starts_with("RCPT"), "{seen:?}");
    assert!(!fake.saw("DATA"));
}

/// Such a server greets with a reason to come back later, before any encryption.
#[tokio::test]
async fn a_busy_server_is_not_a_broken_one() {
    for (greeting, error) in [
        ("421 4.3.2 too many connections\r\n", NetError::Busy),
        ("554 5.7.1 go away\r\n", NetError::Protocol),
    ] {
        let port = common::once(async move |mut client| {
            use tokio::io::AsyncWriteExt;
            client.write_all(greeting.as_bytes()).await.unwrap();
        })
        .await;
        let server = common::server(port, Security::StartTls, None);
        let to = ["jonas@example.com".to_owned()];
        let result = send(
            &server,
            &password(),
            "mia@example.com",
            &to,
            MAIL,
            ready(true),
        )
        .await;
        assert_eq!(result, Err(SendError::Net(error)));
    }
}

#[tokio::test]
async fn a_check_signs_in_and_sends_nothing() {
    for security in [Security::Tls, Security::StartTls] {
        let fake = FakeSmtp::start(Script::default(), security).await;
        check_smtp(&fake.server, &password()).await.unwrap();
        assert!(fake.saw("AUTH PLAIN") && !fake.saw("MAIL"));
    }
    let wrong = fake(Script::default().on("AUTH", "535 no\r\n")).await;
    let checked = check_smtp(&wrong.server, &password()).await;
    assert_eq!(checked, Err(NetError::SignInRejected.into()));
}
