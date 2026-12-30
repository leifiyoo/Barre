#![allow(clippy::unwrap_used, reason = "only tests use it")]

mod common;

use barre_net::{NetError, Security, open};
use common::{Certificate, once, server};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

/// Greets, answers `CAPABILITY` with `capabilities` and `STARTTLS` with
/// `answer`. Encrypts after that.
async fn start(certificate: &Certificate, capabilities: &str, answer: &'static [u8]) -> u16 {
    let acceptor = certificate.acceptor.clone();
    let capabilities = capabilities.to_owned();
    once(async move |mut client| {
        client.write_all(b"* OK ready\r\n").await.unwrap();
        let mut lines = BufReader::new(client);
        let mut line = String::new();
        while lines.read_line(&mut line).await.unwrap_or(0) > 0 {
            let (tag, command) = line.trim_end().split_once(' ').unwrap();
            if command == "STARTTLS" {
                lines.get_mut().write_all(tag.as_bytes()).await.unwrap();
                lines.get_mut().write_all(answer).await.unwrap();
                break;
            }
            let answer = format!("* CAPABILITY {capabilities}\r\n{tag} OK done\r\n");
            lines.write_all(answer.as_bytes()).await.unwrap();
            line.clear();
        }
        if let Ok(mut client) = acceptor.accept(lines.into_inner()).await {
            let _ = client.write_all(b"secret").await;
            let _ = client.flush().await;
            let _ = client.read(&mut [0]).await;
        }
    })
    .await
}

#[tokio::test]
async fn starttls_ends_in_an_encrypted_connection() {
    let certificate = Certificate::new();
    let port = start(&certificate, "IMAP4rev1 STARTTLS", b" OK go\r\n").await;
    let server = server(port, Security::StartTls, Some(certificate.fingerprint));
    let mut text = [0; 6];
    let mut stream = open(&server).await.unwrap();
    stream.read_exact(&mut text).await.unwrap();
    assert_eq!(&text, b"secret");
}

#[tokio::test]
async fn a_server_without_starttls_is_refused() {
    let certificate = Certificate::new();
    // Someone on the way can cut the word out or change it.
    for capabilities in ["IMAP4rev1", "IMAP4rev1 XSTARTTLS STARTTLSX"] {
        let port = start(&certificate, capabilities, b" OK go\r\n").await;
        let server = server(port, Security::StartTls, Some(certificate.fingerprint));
        assert_eq!(open(&server).await.unwrap_err(), NetError::NoEncryption);
    }
}

#[tokio::test]
async fn a_server_that_refuses_to_encrypt_is_refused() {
    let certificate = Certificate::new();
    for status in [b" NO not now\r\n".as_slice(), b" OKAY go\r\n"] {
        let port = start(&certificate, "IMAP4rev1 STARTTLS", status).await;
        let server = server(port, Security::StartTls, Some(certificate.fingerprint));
        assert_eq!(open(&server).await.unwrap_err(), NetError::NoEncryption);
    }
}

/// Such bytes would look like the first answer inside the encryption.
#[tokio::test]
async fn bytes_before_the_encryption_are_an_error() {
    let certificate = Certificate::new();
    let answer = b" OK go\r\n* OK [CAPABILITY IMAP4rev1] injected\r\n";
    let port = start(&certificate, "IMAP4rev1 STARTTLS", answer).await;
    let server = server(port, Security::StartTls, Some(certificate.fingerprint));
    assert_eq!(open(&server).await.unwrap_err(), NetError::Protocol);
}

#[tokio::test]
async fn an_endless_greeting_is_cut() {
    let port = once(
        async |mut client| {
            while client.write_all(&[b'a'; 4096]).await.is_ok() {}
        },
    )
    .await;
    let server = server(port, Security::StartTls, None);
    assert_eq!(open(&server).await.unwrap_err(), NetError::TooLarge);
}
