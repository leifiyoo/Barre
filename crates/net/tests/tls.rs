mod common;

use std::time::{Duration, Instant};

use barre_net::{NetError, Security, open, open_within};
use common::{Certificate, once, server};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn start(certificate: &Certificate) -> u16 {
    let acceptor = certificate.acceptor.clone();
    once(async move |client| {
        if let Ok(mut client) = acceptor.accept(client).await {
            let _ = client.write_all(b"hello").await;
            let _ = client.flush().await;
            let _ = client.read(&mut [0]).await;
        }
    })
    .await
}

#[tokio::test]
async fn an_unknown_certificate_is_refused_with_its_fingerprint() {
    let certificate = Certificate::new();
    let port = start(&certificate).await;
    let error = open(&server(port, Security::Tls, None)).await.unwrap_err();
    let fingerprint = certificate.fingerprint;
    assert_eq!(error, NetError::BadCertificate { fingerprint });
}

#[tokio::test]
async fn a_pinned_certificate_connects() {
    let certificate = Certificate::new();
    let port = start(&certificate).await;
    let server = server(port, Security::Tls, Some(certificate.fingerprint));
    let mut stream = open(&server).await.unwrap();
    let mut text = [0; 5];
    stream.read_exact(&mut text).await.unwrap();
    assert_eq!(&text, b"hello");
}

#[tokio::test]
async fn a_changed_certificate_is_refused() {
    let certificate = Certificate::new();
    let port = start(&certificate).await;
    let old = Certificate::new().fingerprint;
    let error = open(&server(port, Security::Tls, Some(old)))
        .await
        .unwrap_err();
    let fingerprint = certificate.fingerprint;
    assert_eq!(error, NetError::CertificateChanged { fingerprint });
}

/// The answer of a server that knows nothing newer than TLS 1.1.
#[tokio::test]
async fn old_tls_is_refused() {
    let port = once(async |mut client| {
        let mut hello = vec![2, 0, 0, 38, 3, 2];
        hello.extend([7; 32]);
        hello.extend([0, 0, 0x2F, 0]);
        let mut record = vec![22, 3, 2, 0, hello.len() as u8];
        record.extend(hello);
        let _ = client.read(&mut [0; 4096]).await;
        let _ = client.write_all(&record).await;
        let _ = client.read(&mut [0; 4096]).await;
    })
    .await;
    let error = open(&server(port, Security::Tls, Some([0; 32]))).await;
    assert_eq!(error.unwrap_err(), NetError::NoEncryption);
}

#[tokio::test]
async fn a_server_without_tls_is_refused() {
    let port = once(async |mut client| {
        let _ = client
            .write_all(b"* OK ready, no encryption here\r\n")
            .await;
        let _ = client.read(&mut [0; 4096]).await;
    })
    .await;
    let error = open(&server(port, Security::Tls, None)).await;
    assert_eq!(error.unwrap_err(), NetError::NoEncryption);
}

#[tokio::test]
async fn a_silent_server_times_out() {
    let port = once(async |_client| tokio::time::sleep(Duration::from_secs(60)).await).await;
    let start = Instant::now();
    let server = server(port, Security::Tls, None);
    let error = open_within(&server, Duration::from_millis(200)).await;
    assert_eq!(error.unwrap_err(), NetError::Timeout);
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn a_closed_port_cannot_be_reached() {
    let (listener, port) = common::listen().await;
    drop(listener);
    let error = open(&server(port, Security::Tls, None)).await;
    assert_eq!(error.unwrap_err(), NetError::Unreachable);
}
