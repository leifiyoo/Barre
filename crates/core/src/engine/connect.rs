use std::sync::{Arc, RwLock};

use barre_net::{
    Ai, AiAccess, AiConnection, AiError, AiProvider, ChatGptApp, Discovered, ImapSession, Login,
    MailSession, NetError, OAuthError, OAuthProvider, Question, Security, SendError, Server,
    Service, StrangerError, Strangers, Tokens,
};
use secrecy::SecretString;

use super::tokens::Proof;
use crate::claude_code;
use crate::protocol::{AccountState, AiLogin, ServerAddress, Settings};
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

    /// The app that the user registered at Microsoft, for the sign-ins to come.
    fn use_own_client(&self, id: &str);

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

    /// Gets to an AI. `open` gets the address of a page for the browser, and
    /// `named` the name that ChatGPT gives Barre.
    fn connect_ai(
        &self,
        login: AiLogin,
        app: ChatGptApp,
        open: impl FnOnce(String) + Send,
        named: impl FnOnce(ChatGptApp) + Send,
    ) -> impl Future<Output = Result<AiConnection, AiError>> + Send;

    fn ask_ai(
        &self,
        access: AiAccess,
        model: String,
        question: Question,
    ) -> impl Future<Output = Result<String, AiError>> + Send;

    fn renew_ai(&self, access: AiAccess) -> impl Future<Output = Result<AiAccess, AiError>> + Send;

    fn revoke_ai(&self, access: AiAccess) -> impl Future<Output = Result<(), AiError>> + Send;
}

#[derive(Clone, Default)]
pub(super) struct OverTls {
    strangers: Strangers,
    ai: Ai,
    /// Shared, so that the accounts that run already learn a new one.
    own_client: Arc<RwLock<String>>,
}

impl OverTls {
    fn oauth(&self, service: Service) -> Result<OAuthProvider, OAuthError> {
        let own = self.own_client.read().map(|own| own.clone());
        OAuthProvider::with_own(service, &own.unwrap_or_default()).ok_or(OAuthError::NotOffered)
    }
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

    fn use_own_client(&self, id: &str) {
        if let Ok(mut own) = self.own_client.write() {
            id.clone_into(&mut own);
        }
    }

    async fn authorize(
        &self,
        service: Service,
        address: String,
        open: impl FnOnce(String) + Send,
    ) -> Result<Tokens, OAuthError> {
        let provider = self.oauth(service)?;
        barre_net::authorize(&provider, &address, open).await
    }

    async fn refresh(&self, service: Service, refresh: SecretString) -> Result<Tokens, OAuthError> {
        let provider = self.oauth(service)?;
        barre_net::refresh(&provider, &refresh).await
    }

    async fn revoke(&self, service: Service, refresh: SecretString) -> Result<(), OAuthError> {
        let provider = self.oauth(service)?;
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

    async fn connect_ai(
        &self,
        login: AiLogin,
        app: ChatGptApp,
        open: impl FnOnce(String) + Send,
        named: impl FnOnce(ChatGptApp) + Send,
    ) -> Result<AiConnection, AiError> {
        let ai = self.ai.clone();
        match login {
            AiLogin::ChatGpt => ai.connect_chatgpt(app, open, named).await,
            AiLogin::OpenRouter => ai.connect_openrouter(open).await,
            AiLogin::ClaudeCode => claude_code::connect().await,
            AiLogin::Ollama => off_thread(move || ai.connect_ollama()).await,
            AiLogin::Key(key) => off_thread(move || ai.connect_key(&key)).await,
        }
    }

    async fn ask_ai(
        &self,
        access: AiAccess,
        model: String,
        question: Question,
    ) -> Result<String, AiError> {
        if access.provider == AiProvider::ClaudeCode {
            return claude_code::ask(&model, &question).await;
        }
        let ai = self.ai.clone();
        off_thread(move || ai.ask(&access, &model, &question)).await
    }

    async fn renew_ai(&self, access: AiAccess) -> Result<AiAccess, AiError> {
        let ai = self.ai.clone();
        off_thread(move || ai.renew(&access)).await
    }

    async fn revoke_ai(&self, access: AiAccess) -> Result<(), AiError> {
        let ai = self.ai.clone();
        off_thread(move || ai.revoke(&access)).await
    }
}

async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AiError> + Send + 'static,
) -> Result<T, AiError> {
    let done = tokio::task::spawn_blocking(work).await;
    done.unwrap_or(Err(AiError::Unreachable))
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
