use barre_net::{
    Discovered, ImapSession, Login, MailSession, NetError, Security, SendError, Server,
};

use crate::protocol::{AccountState, ServerAddress, Settings};
use crate::store::StoredLogin;

/// Makes connections to mail servers. Tests use a mailbox in memory.
pub(super) trait Connect: Clone + Send + Sync + 'static {
    type Session: MailSession + 'static;

    fn imap(
        &self,
        server: Server,
        login: Login,
    ) -> impl Future<Output = Result<Self::Session, NetError>> + Send;

    /// `begin` runs before the server gets the text.
    fn smtp(
        &self,
        server: &Server,
        login: &Login,
        from: &str,
        to: &[String],
        raw: &[u8],
        begin: impl Future<Output = bool> + Send,
    ) -> impl Future<Output = Result<(), SendError>> + Send;

    /// Signs in to the server for sending and leaves.
    fn check_smtp(
        &self,
        server: &Server,
        login: &Login,
    ) -> impl Future<Output = Result<(), SendError>> + Send;

    /// Asks the internet for the mail servers of a domain.
    fn discover(&self, domain: String) -> impl Future<Output = Option<Discovered>> + Send;
}

#[derive(Clone)]
pub(super) struct OverTls;

impl Connect for OverTls {
    type Session = ImapSession;

    async fn imap(&self, server: Server, login: Login) -> Result<ImapSession, NetError> {
        barre_net::connect(&server, &login).await
    }

    async fn smtp(
        &self,
        server: &Server,
        login: &Login,
        from: &str,
        to: &[String],
        raw: &[u8],
        begin: impl Future<Output = bool> + Send,
    ) -> Result<(), SendError> {
        barre_net::send(server, login, from, to, raw, begin).await
    }

    async fn check_smtp(&self, server: &Server, login: &Login) -> Result<(), SendError> {
        barre_net::check_smtp(server, login).await
    }

    async fn discover(&self, domain: String) -> Option<Discovered> {
        let asked = move || barre_net::discover(&domain, &barre_net::Web::new());
        tokio::task::spawn_blocking(asked).await.ok().flatten()
    }
}

/// With the certificate that the user confirmed for this server, if there is one.
pub(super) fn server(address: &ServerAddress, settings: &Settings) -> Server {
    let pinned = settings
        .pinned_certificates
        .iter()
        .find(|pinned| pinned.is_for(&address.host, address.port));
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

/// With the name that this server wants, if that is not the usual one.
pub(super) fn login_at(address: &ServerAddress, login: &StoredLogin) -> Login {
    let StoredLogin::Password { user, password } = login;
    Login::Password {
        user: address.user.as_ref().unwrap_or(user).clone(),
        password: password.clone(),
    }
}

/// The account has to wait for the user, who compares both certificates.
pub(super) fn changed_certificate(server: &Server, new: [u8; 32]) -> AccountState {
    AccountState::CertificateChanged {
        host: server.host.clone(),
        port: server.port,
        old: server.pinned.unwrap_or_default(),
        new,
    }
}
