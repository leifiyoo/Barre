//! A sign-in service on this computer, and a browser that visits Barre.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rcgen::{CertifiedKey, generate_simple_self_signed};
use rustls::ServerConfig;
use rustls::crypto::aws_lc_rs;
use rustls::pki_types::PrivateKeyDer;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsAcceptor;
use ureq::tls::{Certificate, RootCerts};

use crate::http::agent_for_sign_in;
use crate::oauth::OAuthProvider;

pub type Fields = HashMap<String, String>;

/// Every request the service got: the path and the form.
pub type Seen = Arc<Mutex<Vec<(String, Fields)>>>;

pub fn fields(form: &str) -> Fields {
    url::form_urlencoded::parse(form.as_bytes())
        .into_owned()
        .collect()
}

/// The provider, but at a service that gives these answers in turn, and the
/// last one again and again.
pub async fn at_service(provider: OAuthProvider, answers: &[(u16, &str)]) -> (OAuthProvider, Seen) {
    let CertifiedKey { cert, signing_key } =
        generate_simple_self_signed(["127.0.0.1".to_owned()]).unwrap();
    let key = PrivateKeyDer::Pkcs8(signing_key.serialize_der().into());
    let config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.der().clone()], key)
        .unwrap();
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Seen::default();
    let log = seen.clone();
    let mut answers: Vec<(u16, String)> = answers
        .iter()
        .map(|(status, body)| (*status, (*body).to_owned()))
        .collect();
    tokio::spawn(async move {
        while let Ok((client, _)) = listener.accept().await {
            let Ok(mut client) = acceptor.accept(client).await else {
                continue;
            };
            let (head, body) = read(&mut client).await;
            let path = head.split(' ').nth(1).unwrap_or_default().to_owned();
            log.lock().unwrap().push((path, fields(&body)));
            let (status, body) = match answers.len() {
                1 => answers[0].clone(),
                _ => answers.remove(0),
            };
            let size = body.len();
            let answer = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n\
                 Content-Length: {size}\r\nConnection: close\r\n\r\n{body}"
            );
            let _ = client.write_all(answer.as_bytes()).await;
            let _ = client.shutdown().await;
        }
    });
    let root = Certificate::from_der(cert.der()).to_owned();
    let page = |name| format!("https://127.0.0.1:{port}/{name}");
    let provider = OAuthProvider {
        token_url: page("token"),
        revoke_url: provider.revoke_url.map(|_| page("revoke")),
        agent: agent_for_sign_in(RootCerts::new_with_certs(&[root])),
        ..provider
    };
    (provider, seen)
}

async fn read(client: &mut (impl AsyncRead + Unpin)) -> (String, String) {
    let mut all = Vec::new();
    loop {
        let text = String::from_utf8_lossy(&all).into_owned();
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let size = head
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .map_or(0, |(_, size)| size.trim().parse().unwrap());
            if body.len() >= size {
                return (head.to_owned(), body.to_owned());
            }
        }
        let mut part = [0; 4096];
        let size = client.read(&mut part).await.unwrap_or(0);
        if size == 0 {
            return (text, String::new());
        }
        all.extend_from_slice(&part[..size]);
    }
}

/// Says something to the port and returns the answer.
pub async fn visit(port: u16, request: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let _ = stream.write_all(request.as_bytes()).await;
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer).await;
    String::from_utf8_lossy(&answer).into_owned()
}

pub async fn get(port: u16, target: &str) -> String {
    visit(
        port,
        &format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n"),
    )
    .await
}
