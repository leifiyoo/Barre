//! A server on this computer with a certificate that nobody trusts.
#![allow(dead_code, reason = "each test file uses a part")]
#![allow(clippy::unwrap_used, reason = "only tests use it")]
#![allow(clippy::disallowed_methods, reason = "servers on this computer")]

pub mod imap;
pub mod smtp;

use std::sync::Arc;

use barre_net::{Security, Server};
use rcgen::{CertifiedKey, generate_simple_self_signed};
use rustls::ServerConfig;
use rustls::pki_types::PrivateKeyDer;
use sha2::{Digest, Sha256};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsAcceptor;

#[derive(Clone)]
pub struct Certificate {
    pub acceptor: TlsAcceptor,
    pub fingerprint: [u8; 32],
}

impl Certificate {
    pub fn new() -> Self {
        let CertifiedKey { cert, signing_key } =
            generate_simple_self_signed(["localhost".to_owned()]).unwrap();
        let key = PrivateKeyDer::Pkcs8(signing_key.serialize_der().into());
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.der().clone()], key)
            .unwrap();
        Self {
            acceptor: TlsAcceptor::from(Arc::new(config)),
            fingerprint: Sha256::digest(cert.der()).into(),
        }
    }
}

pub async fn listen() -> (TcpListener, u16) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

pub fn server(port: u16, security: Security, pinned: Option<[u8; 32]>) -> Server {
    Server {
        host: "127.0.0.1".into(),
        port,
        security,
        pinned,
    }
}

/// Runs `serve` for the first client.
pub async fn once<F, R>(serve: F) -> u16
where
    F: FnOnce(TcpStream) -> R + Send + 'static,
    R: Future<Output = ()> + Send,
{
    let (listener, port) = listen().await;
    tokio::spawn(async move {
        let (client, _) = listener.accept().await.unwrap();
        serve(client).await;
    });
    port
}
