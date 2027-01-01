//! Small files from the web, such as the server names of a provider.

use std::io::{self, Write};
use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::aws_lc_rs;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig};

/// More than any list of servers needs.
const LARGEST: u64 = 256 * 1024;
/// For everything together, redirects as well.
const PATIENCE: Duration = Duration::from_secs(8);
const REDIRECTS: u32 = 3;
/// 50 MB at 1 Mbit/s.
const DOWNLOAD_PATIENCE: Duration = Duration::from_secs(10 * 60);
const SIGN_IN_PATIENCE: Duration = Duration::from_secs(20);
const AI_PATIENCE: Duration = Duration::from_secs(180);
const LOCAL_PATIENCE: Duration = Duration::from_secs(10 * 60);

/// Gets a file from the web. Tests answer from memory.
pub trait Http: Send + Sync {
    /// `None` if there is no such file, or if it cannot be had safely.
    fn get(&self, url: &str) -> Option<Vec<u8>>;
}

/// Gets large files as well.
pub trait Download: Http {
    /// Writes a large file to `to`. False if it did not arrive whole or has more
    /// than `most` bytes. Then `to` holds a part of it.
    fn save(&self, url: &str, to: &mut dyn Write, most: u64) -> bool;
}

/// Over HTTPS only, also after a redirect, and with the certificates of the
/// system. It blocks, and it tells nothing about the user or this computer.
pub struct Web(Agent);

impl Web {
    pub fn new() -> Self {
        Self::trusting(RootCerts::PlatformVerifier)
    }

    fn trusting(roots: RootCerts) -> Self {
        Self(agent(roots, REDIRECTS, PATIENCE, true))
    }
}

/// For the sign-in services. Their answers count whatever the status is, and a
/// redirect could take a secret elsewhere.
pub(crate) fn agent_for_sign_in(roots: RootCerts) -> Agent {
    agent(roots, 0, SIGN_IN_PATIENCE, false)
}

/// The same for an AI, which thinks before it answers.
pub(crate) fn agent_for_ai(roots: RootCerts) -> Agent {
    agent(roots, 0, AI_PATIENCE, false)
}

/// For an AI on this computer, which is slower and has no certificate. Nothing
/// else may use it: it does not encrypt.
#[expect(clippy::disallowed_methods, reason = "asks only 127.0.0.1")]
pub(crate) fn agent_for_this_computer() -> Agent {
    let config = Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .proxy(None)
        .timeout_global(Some(LOCAL_PATIENCE))
        .user_agent("Barre")
        .build();
    config.new_agent()
}

#[expect(
    clippy::disallowed_methods,
    reason = "sign-in services, lists of mail servers and AI services"
)]
fn agent(roots: RootCerts, redirects: u32, patience: Duration, status_is_error: bool) -> Agent {
    let tls = TlsConfig::builder()
        .root_certs(roots)
        .unversioned_rustls_crypto_provider(Arc::new(aws_lc_rs::default_provider()))
        .build();
    let config = Agent::config_builder()
        .https_only(true)
        .max_redirects(redirects)
        .http_status_as_error(status_is_error)
        // The environment could name one, and then it would see the domain.
        .proxy(None)
        .timeout_global(Some(patience))
        .user_agent("Barre")
        .tls_config(tls)
        .build();
    config.new_agent()
}

impl Default for Web {
    fn default() -> Self {
        Self::new()
    }
}

impl Http for Web {
    fn get(&self, url: &str) -> Option<Vec<u8>> {
        let mut answer = self.0.get(url).call().ok()?;
        if answer.status().as_u16() != 200 {
            return None;
        }
        let body = answer.body_mut().with_config().limit(LARGEST);
        body.read_to_vec().ok()
    }
}

impl Download for Web {
    fn save(&self, url: &str, to: &mut dyn Write, most: u64) -> bool {
        let request = self.0.get(url).config();
        let request = request.timeout_global(Some(DOWNLOAD_PATIENCE)).build();
        let Ok(mut answer) = request.call() else {
            return false;
        };
        // We did not ask for a byte range. A complete HTTP reply carrying
        // only part of the file is not a complete download.
        if answer.status().as_u16() != 200 {
            return false;
        }
        let body = answer.body_mut().with_config().limit(most);
        io::copy(&mut body.reader(), to).is_ok()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use rcgen::{CertifiedKey, generate_simple_self_signed};
    use rustls::ServerConfig;
    use rustls::pki_types::PrivateKeyDer;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;
    use ureq::tls::Certificate;

    use super::*;

    async fn serve(
        answer: impl Fn(&str, u16) -> String + Send + 'static,
    ) -> (Web, u16, Arc<Mutex<Vec<String>>>) {
        let (roots, port, seen) = serve_with(answer).await;
        (Web::trusting(roots), port, seen)
    }

    /// The whole request, also if its body comes later.
    async fn request(client: &mut (impl AsyncReadExt + Unpin)) -> String {
        let mut request = Vec::new();
        loop {
            let size = client.read_buf(&mut request).await.unwrap_or(0);
            let text = String::from_utf8_lossy(&request).into_owned();
            let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                let head = head.to_lowercase();
                let length = head.split("content-length: ").nth(1);
                let length = length.and_then(|rest| rest.lines().next()?.parse().ok());
                body.len() >= length.unwrap_or(0)
            });
            if whole || size == 0 {
                return text;
            }
        }
    }

    /// Answers each request with what `answer` makes of its first line. Also
    /// gives the certificate to trust, the port and what was asked.
    pub(crate) async fn serve_with(
        answer: impl Fn(&str, u16) -> String + Send + 'static,
    ) -> (RootCerts, u16, Arc<Mutex<Vec<String>>>) {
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
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                let Ok(mut client) = acceptor.accept(client).await else {
                    continue;
                };
                let request = request(&mut client).await;
                let answer = answer(request.lines().next().unwrap_or_default(), port);
                log.lock().unwrap().push(request);
                let _ = client.write_all(answer.as_bytes()).await;
                let _ = client.shutdown().await;
            }
        });
        let root = Certificate::from_der(cert.der()).to_owned();
        (RootCerts::new_with_certs(&[root]), port, seen)
    }

    async fn get(web: Web, url: String) -> Option<Vec<u8>> {
        let got = tokio::task::spawn_blocking(move || web.get(&url));
        got.await.unwrap()
    }

    fn file(content: &str) -> String {
        let size = content.len();
        format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n{content}")
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_file_arrives_and_nothing_about_the_user_leaves() {
        let (web, port, seen) = serve(|_, _| file("hello")).await;
        let got = get(web, format!("https://127.0.0.1:{port}/a")).await;
        assert_eq!(got.as_deref(), Some(b"hello".as_slice()));
        let seen = seen.lock().unwrap().join("").to_lowercase();
        let headers = seen.lines().skip(1).filter(|line| !line.is_empty());
        for line in headers {
            let name = line.split(':').next().unwrap();
            assert!(
                ["host", "accept", "user-agent", "accept-encoding"].contains(&name),
                "{line}"
            );
        }
        assert!(seen.contains("user-agent: barre\r\n"));
    }

    /// Answers without encryption and counts who came.
    async fn serve_plain() -> (u16, Arc<AtomicUsize>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let came = Arc::new(AtomicUsize::new(0));
        let count = came.clone();
        tokio::spawn(async move {
            while let Ok((mut client, _)) = listener.accept().await {
                count.fetch_add(1, Ordering::SeqCst);
                let mut request = vec![0; 4096];
                let _ = client.read(&mut request).await;
                let _ = client.write_all(file("plain").as_bytes()).await;
            }
        });
        (port, came)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn only_encrypted_addresses_are_asked() {
        let (plain, came) = serve_plain().await;
        let (web, port, seen) = serve(move |_, _| {
            format!(
                "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{plain}/a\r\n\
                 Content-Length: 0\r\nConnection: close\r\n\r\n"
            )
        })
        .await;
        let after_redirect = get(web, format!("https://127.0.0.1:{port}/a")).await;
        assert_eq!(after_redirect, None);
        assert_eq!(seen.lock().unwrap().len(), 1);
        let at_once = get(Web::new(), format!("http://127.0.0.1:{plain}/a")).await;
        assert_eq!(at_once, None);
        assert_eq!(came.load(Ordering::SeqCst), 0);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_redirect_that_stays_encrypted_is_followed() {
        let (web, port, _) = serve(|line, port| match line.contains("/start") {
            true => format!(
                "HTTP/1.1 301 Moved\r\nLocation: https://127.0.0.1:{port}/end\r\n\
                 Content-Length: 0\r\nConnection: close\r\n\r\n"
            ),
            false => file("end"),
        })
        .await;
        let got = get(web, format!("https://127.0.0.1:{port}/start")).await;
        assert_eq!(got.as_deref(), Some(b"end".as_slice()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_file_that_is_too_large_or_missing_is_refused() {
        for answer in [
            (|_: &str, _: u16| file(&"a".repeat(300 * 1024))) as fn(&str, u16) -> String,
            |_, _| "HTTP/1.1 404 Not Found\r\nContent-Length: 1\r\n\r\nx".into(),
            |_, _| {
                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-0/5\r\nContent-Length: 1\r\n\r\nx".into()
            },
        ] {
            let (web, port, _) = serve(answer).await;
            assert_eq!(get(web, format!("https://127.0.0.1:{port}/a")).await, None);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_large_file_is_saved_only_whole() {
        let whole = "a".repeat(400 * 1024);
        let cut_off = "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\nhalf";
        let missing = "HTTP/1.1 404 Not Found\r\nContent-Length: 1\r\n\r\nx";
        for (answer, most, arrives) in [
            (file(&whole), 400 * 1024, true),
            (file(&whole), 400 * 1024 - 1, false),
            (cut_off.to_owned(), 100, false),
            (
                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-3/9\r\nContent-Length: 4\r\nConnection: close\r\n\r\nhalf".into(),
                100,
                false,
            ),
            (missing.to_owned(), 100, false),
        ] {
            let (web, port, _) = serve(move |_, _| answer.clone()).await;
            let url = format!("https://127.0.0.1:{port}/a");
            let saved = tokio::task::spawn_blocking(move || {
                let mut to = Vec::new();
                web.save(&url, &mut to, most).then_some(to.len())
            });
            assert_eq!(saved.await.unwrap(), arrives.then_some(whole.len()));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn an_untrusted_certificate_is_refused() {
        let (_, port, seen) = serve(|_, _| file("hello")).await;
        assert_eq!(
            get(Web::new(), format!("https://127.0.0.1:{port}/a")).await,
            None
        );
        assert!(seen.lock().unwrap().is_empty());
    }
}
