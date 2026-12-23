use barre_net::{ImapSession, Login, MailSession, NetError, Security, Server};

use crate::protocol::{ServerAddress, Settings};
use crate::store::StoredLogin;

/// Makes connections to mail servers. Tests use a mailbox in memory.
pub(super) trait Connect: Clone + Send + Sync + 'static {
    type Session: MailSession + 'static;

    fn imap(
        &self,
        server: Server,
        login: Login,
    ) -> impl Future<Output = Result<Self::Session, NetError>> + Send;
}

#[derive(Clone)]
pub(super) struct OverTls;

impl Connect for OverTls {
    type Session = ImapSession;

    async fn imap(&self, server: Server, login: Login) -> Result<ImapSession, NetError> {
        barre_net::connect(&server, &login).await
    }
}

/// With the certificate that the user confirmed for this host, if there is one.
pub(super) fn server(address: &ServerAddress, settings: &Settings) -> Server {
    let pinned = settings
        .pinned_certificates
        .iter()
        .find(|pinned| pinned.host.eq_ignore_ascii_case(&address.host));
    Server {
        host: address.host.clone(),
        port: address.port,
        security: match address.start_tls {
            true => Security::StartTls,
            false => Security::Tls,
        },
        pinned: pinned.map(|pinned| pinned.sha256),
    }
}

impl From<StoredLogin> for Login {
    fn from(login: StoredLogin) -> Self {
        match login {
            StoredLogin::Password { user, password } => Self::Password { user, password },
        }
    }
}
