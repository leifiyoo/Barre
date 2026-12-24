use std::sync::Arc;
use std::time::Duration;

use rustls::pki_types::ServerName;
use socket2::{SockRef, TcpKeepalive};
use tokio::net::{TcpStream, lookup_host};
use tokio::time::timeout;
use tokio_rustls::TlsConnector;

use crate::tls::handshake_error;
use crate::{NetError, Security, Server, starttls, tls_config};

pub type TlsStream = tokio_rustls::client::TlsStream<TcpStream>;

/// For finding the server, connecting and the handshake together.
const PATIENCE: Duration = Duration::from_secs(20);
/// For one address of the server. Many have a second one that works.
const ONE_ADDRESS: Duration = Duration::from_secs(6);

/// Connects and encrypts. Nothing secret was sent yet.
pub async fn open(server: &Server) -> Result<TlsStream, NetError> {
    open_within(server, PATIENCE).await
}

pub async fn open_within(server: &Server, patience: Duration) -> Result<TlsStream, NetError> {
    open_as(server, patience, Language::Imap).await
}

/// What the server speaks before the encryption, with `STARTTLS`.
#[derive(Debug, Clone, Copy)]
enum Language {
    Imap,
    Smtp,
}

/// Connects and encrypts to send mail.
pub(crate) async fn open_smtp(server: &Server) -> Result<TlsStream, NetError> {
    open_as(server, PATIENCE, Language::Smtp).await
}

async fn open_as(
    server: &Server,
    patience: Duration,
    language: Language,
) -> Result<TlsStream, NetError> {
    let opening = async {
        let mut stream = reach(server).await?;
        if server.security == Security::StartTls {
            match language {
                Language::Imap => starttls::imap(&mut stream).await?,
                Language::Smtp => starttls::smtp(&mut stream).await?,
            }
        }
        encrypt(stream, server).await
    };
    timeout(patience, opening)
        .await
        .map_err(|_| NetError::Timeout)?
}

#[allow(clippy::disallowed_methods, reason = "the mail servers of an account")]
async fn reach(server: &Server) -> Result<TcpStream, NetError> {
    let addresses = lookup_host((server.host.as_str(), server.port))
        .await
        .map_err(|_| NetError::Unreachable)?;
    for address in addresses {
        if let Ok(Ok(stream)) = timeout(ONE_ADDRESS, TcpStream::connect(address)).await {
            // Notices a dead network while we only listen.
            let alive = TcpKeepalive::new()
                .with_time(Duration::from_secs(60))
                .with_interval(Duration::from_secs(10));
            // Without it, a dead connection is only noticed later.
            let _ = SockRef::from(&stream).set_tcp_keepalive(&alive);
            let _ = stream.set_nodelay(true);
            return Ok(stream);
        }
    }
    Err(NetError::Unreachable)
}

async fn encrypt(stream: TcpStream, server: &Server) -> Result<TlsStream, NetError> {
    let config = tls_config(server.pinned)?;
    let name = ServerName::try_from(server.host.clone()).map_err(|_| NetError::Unreachable)?;
    TlsConnector::from(Arc::new(config))
        .connect(name, stream)
        .await
        .map_err(|error| handshake_error(&error))
}
