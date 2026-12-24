use barre_net::{
    Claude, ClaudeError, Discovered, ImapSession, Login, MailSession, NetError, OAuthError,
    OAuthProvider, Question, Security, SendError, Server, Service, StrangerError, Strangers,
    Tokens,
};
use secrecy::SecretString;

use super::tokens::Proof;
use crate::protocol::{AccountState, ServerAddress, Settings};
use crate::providers::takes_token;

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

    /// Signs in with the browser. `open` gets the address of the page.
    fn authorize(
        &self,
        service: Service,
        address: String,
        open: impl FnOnce(String) + Send,
    ) -> impl Future<Output = Result<Tokens, OAuthError>> + Send;

    fn refresh(
        &self,
        service: Service,
        refresh: SecretString,
    ) -> impl Future<Output = Result<Tokens, OAuthError>> + Send;

    fn revoke(
        &self,
        service: Service,
        refresh: SecretString,
    ) -> impl Future<Output = Result<(), OAuthError>> + Send;

    /// Gets a picture that a mail names.
    fn picture(&self, url: String) -> impl Future<Output = Result<Vec<u8>, StrangerError>> + Send;

    /// Gets the start page or an icon of the site of a sender.
    fn site_file(&self, url: String)
    -> impl Future<Output = Result<Vec<u8>, StrangerError>> + Send;

    /// Leaves a mailing list at an address that a mail names.
    fn one_click(&self, url: String) -> impl Future<Output = Result<(), StrangerError>> + Send;

    /// Whether Claude takes this key.
    fn check_claude(
        &self,
        key: SecretString,
    ) -> impl Future<Output = Result<(), ClaudeError>> + Send;

    fn ask_claude(
        &self,
        key: SecretString,
        question: Question,
    ) -> impl Future<Output = Result<String, ClaudeError>> + Send;
}

#[derive(Clone, Default)]
pub(super) struct OverTls {
    strangers: Strangers,
    claude: Claude,
}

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

    async fn authorize(
        &self,
        service: Service,
        address: String,
        open: impl FnOnce(String) + Send,
    ) -> Result<Tokens, OAuthError> {
        let provider = OAuthProvider::of(service).ok_or(OAuthError::NotOffered)?;
        barre_net::authorize(&provider, &address, open).await
    }

    async fn refresh(&self, service: Service, refresh: SecretString) -> Result<Tokens, OAuthError> {
        let provider = OAuthProvider::of(service).ok_or(OAuthError::NotOffered)?;
        barre_net::refresh(&provider, &refresh).await
    }

    async fn revoke(&self, service: Service, refresh: SecretString) -> Result<(), OAuthError> {
        let provider = OAuthProvider::of(service).ok_or(OAuthError::NotOffered)?;
        barre_net::revoke(&provider, &refresh).await
    }

    async fn picture(&self, url: String) -> Result<Vec<u8>, StrangerError> {
        let web = self.strangers.clone();
        let got = tokio::task::spawn_blocking(move || web.picture(&url)).await;
        got.unwrap_or(Err(StrangerError::Unreachable))
    }

    async fn site_file(&self, url: String) -> Result<Vec<u8>, StrangerError> {
        let web = self.strangers.clone();
        let got = tokio::task::spawn_blocking(move || web.site_file(&url)).await;
        got.unwrap_or(Err(StrangerError::Unreachable))
    }

    async fn one_click(&self, url: String) -> Result<(), StrangerError> {
        let web = self.strangers.clone();
        let done = tokio::task::spawn_blocking(move || web.one_click(&url)).await;
        done.unwrap_or(Err(StrangerError::Unreachable))
    }

    async fn check_claude(&self, key: SecretString) -> Result<(), ClaudeError> {
        let claude = self.claude.clone();
        let done = tokio::task::spawn_blocking(move || claude.check(&key)).await;
        done.unwrap_or(Err(ClaudeError::Unreachable))
    }

    async fn ask_claude(
        &self,
        key: SecretString,
        question: Question,
    ) -> Result<String, ClaudeError> {
        let claude = self.claude.clone();
        let done = tokio::task::spawn_blocking(move || claude.ask(&key, &question)).await;
        done.unwrap_or(Err(ClaudeError::Unreachable))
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
pub(super) fn login_at(
    address: &ServerAddress,
    user: &str,
    proof: &Proof,
) -> Result<Login, NetError> {
    let user = address.user.as_deref().unwrap_or(user).to_owned();
    match proof {
        Proof::Password(password) => Ok(Login::Password {
            user,
            password: password.clone(),
        }),
        Proof::Token(service, token) if takes_token(*service, &address.host) => Ok(Login::OAuth {
            user,
            token: token.clone(),
        }),
        // Callers check this before. A token must not leak if one forgets it.
        Proof::Token(service, _) => Err(NetError::Refused(format!(
            "it does not belong to {}",
            service.name()
        ))),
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
