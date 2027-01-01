//! Servers and sign-in services in memory.

use std::collections::{BTreeSet, HashMap};
use std::time::SystemTime;

use barre_net::{
    AiAccess, AiConnection, AiError, AiModel, AiProvider, ChatGptApp, OAuthError, Question,
    Renewal, Service, StrangerError, Tokens,
};

use crate::protocol::AiLogin;
use secrecy::{ExposeSecret, SecretString};

use super::*;

/// Signs in to the mailbox in memory.
#[derive(Clone)]
pub struct ToFake {
    pub fake: Fake,
    /// The client that the user registered, as the engine passed it on.
    pub own_client: Arc<Mutex<String>>,
    /// What a sign-in is answered with instead.
    pub refuse: Arc<Mutex<Option<NetError>>>,
    /// Certificates that were accepted.
    pub pins: Arc<Mutex<Vec<Option<[u8; 32]>>>>,
    pub open: Arc<AtomicUsize>,
    /// How many connections the server accepts at a time.
    pub most: usize,
    pub users: Arc<Mutex<Vec<String>>>,
    /// The only password it takes, if there is one.
    pub password: Arc<Mutex<Option<String>>>,
    /// Names that it does not know.
    pub strangers: Arc<Mutex<Vec<String>>>,
    pub outbox: Arc<Mutex<Outbox>>,
    /// What the internet knows about a domain, and which ones were asked for.
    pub found: Arc<Mutex<Option<Discovered>>>,
    pub asked: Arc<Mutex<Vec<String>>>,
    pub page: Arc<Mutex<Page>>,
    pub web: Arc<Mutex<Web>>,
    pub ai: Arc<Mutex<Ai>>,
    /// Every host that anything was sent to.
    pub visited: Arc<Mutex<BTreeSet<String>>>,
}

impl ToFake {
    /// One mailbox that holds `count` mails.
    pub fn with_mail(count: u32) -> Self {
        let fake = Fake::new();
        for n in 1..=count {
            fake.deliver("INBOX", raw(n));
        }
        Self {
            own_client: Arc::default(),
            fake,
            refuse: Arc::default(),
            pins: Arc::default(),
            open: Arc::default(),
            most: usize::MAX,
            users: Arc::default(),
            password: Arc::default(),
            strangers: Arc::default(),
            outbox: Arc::default(),
            found: Arc::default(),
            asked: Arc::default(),
            page: Arc::default(),
            web: Arc::default(),
            ai: Arc::default(),
            visited: Arc::default(),
        }
    }

    fn knows(&self, login: &Login) -> bool {
        let Login::Password { user, password } = login else {
            return true;
        };
        let wanted = self.password.lock().unwrap();
        let right = wanted
            .as_ref()
            .is_none_or(|one| one == password.expose_secret());
        right && !self.strangers.lock().unwrap().contains(user)
    }

    fn visit(&self, host: &str) {
        self.visited.lock().unwrap().insert(host.to_owned());
    }

    fn visit_page(&self, url: &str) {
        let host = url.split('/').nth(2).unwrap_or(url);
        self.visit(host);
    }
}

/// Opened by this secret. With an end, it is a sign-in that has to be renewed.
pub fn an_ai(secret: &str, expires_at: u64) -> AiConnection {
    let model = |id: &str| AiModel {
        id: id.into(),
        name: id.into(),
    };
    let access = AiAccess {
        provider: match expires_at {
            0 => AiProvider::Claude,
            _ => AiProvider::ChatGpt,
        },
        secret: Some(secret.into()),
        renewal: (expires_at > 0).then(|| Renewal {
            client_id: "named".into(),
            token: secret.into(),
            expires_at,
        }),
        account: None,
    };
    AiConnection::new(access, vec![model("one"), model("two")]).unwrap()
}

/// Takes the key `right`.
#[derive(Default)]
pub struct Ai {
    /// The texts that it got.
    pub asked: Vec<String>,
    /// It never answers.
    pub silent: bool,
    /// It refuses a text with these words.
    pub refuses: Option<&'static str>,
    /// When the sign-ins ended that were renewed.
    pub renewed: Vec<u64>,
    pub revoked: usize,
}

/// Servers that mails name.
#[derive(Default)]
pub struct Web {
    pub pictures: HashMap<String, Vec<u8>>,
    pub asked: Vec<String>,
    /// Every other picture is larger than Barre takes.
    pub floods: bool,
    /// Every request to leave a list is refused.
    pub stays: bool,
    pub left: Vec<String>,
}

#[derive(Default)]
pub struct Outbox {
    /// What the server took, with everybody who gets it.
    pub sent: Vec<(Vec<String>, Vec<u8>)>,
    /// What it answers instead.
    pub refuse: Option<SendError>,
    /// It keeps a copy even if the answer gets lost.
    pub keeps: bool,
    /// How long it takes until it wants the text, and until it answers.
    pub slow: [Duration; 2],
    pub users: Vec<String>,
    pub pins: Vec<Option<[u8; 32]>>,
    /// Servers that were only checked.
    pub checked: Vec<Server>,
}

/// The sign-in service. Its tokens are `access-1` and `refresh-1`, then
/// `access-2` and so on.
#[derive(Default)]
pub struct Page {
    /// Who signed in, as the service says.
    pub email: Option<String>,
    /// Nobody answers in the browser.
    pub silent: bool,
    /// What it answers instead.
    pub refuse: Option<OAuthError>,
    pub given: u32,
    pub life: Option<Duration>,
    /// Tokens that the mail servers no longer take.
    pub ended: Vec<String>,
    /// Refresh tokens that were used, and those that were revoked.
    pub renewed: Vec<String>,
    pub revoked: Vec<(Service, String)>,
    /// How many people wait for an answer in the browser.
    pub waiting: Arc<AtomicUsize>,
}

impl Page {
    fn tokens(&mut self) -> Tokens {
        self.given += 1;
        let life = self.life.unwrap_or(Duration::from_secs(3600));
        Tokens {
            access: format!("access-{}", self.given).into(),
            refresh: Some(format!("refresh-{}", self.given).into()),
            expires_at: SystemTime::now() + life,
            email: self.email.clone(),
        }
    }

    fn takes(&self, login: &Login) -> bool {
        match login {
            Login::Password { .. } => true,
            Login::OAuth { token, .. } => {
                !self.ended.iter().any(|one| one == token.expose_secret())
            }
        }
    }
}

/// Counts the connections that are open.
struct Counted(Arc<AtomicUsize>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Connect for ToFake {
    type Session = Fake;

    async fn imap(&self, server: Server, login: Login) -> Result<Fake, NetError> {
        self.visit(&server.host);
        self.pins.lock().unwrap().push(server.pinned);
        if let Some(error) = self.refuse.lock().unwrap().clone() {
            return Err(error);
        }
        if self.open.load(Ordering::SeqCst) >= self.most {
            return Err(NetError::Unreachable);
        }
        if !self.page.lock().unwrap().takes(&login) {
            return Err(NetError::SignInExpired);
        }
        if !self.knows(&login) {
            return Err(NetError::SignInRejected);
        }
        let (Login::Password { user, .. } | Login::OAuth { user, .. }) = login;
        self.users.lock().unwrap().push(user);
        self.open.fetch_add(1, Ordering::SeqCst);
        Ok(self.fake.counted(Arc::new(Counted(self.open.clone()))))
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
        self.visit(&server.host);
        assert_eq!(from, "me@example.com");
        if !self.page.lock().unwrap().takes(login) {
            return Err(NetError::SignInExpired.into());
        }
        let (Login::Password { user, .. } | Login::OAuth { user, .. }) = login;
        self.outbox.lock().unwrap().users.push(user.clone());
        let refuse = {
            let mut outbox = self.outbox.lock().unwrap();
            outbox.pins.push(server.pinned);
            outbox.refuse.clone()
        };
        // Such an answer comes before the server gets anything.
        if let Some(SendError::Net(NetError::CertificateChanged { .. })) = &refuse {
            return refuse.map_or(Ok(()), Err);
        }
        let [before, after] = self.outbox.lock().unwrap().slow;
        tokio::time::sleep(before).await;
        assert!(begin.await);
        tokio::time::sleep(after).await;
        let mut outbox = self.outbox.lock().unwrap();
        if let Some(error) = outbox.refuse.clone() {
            if outbox.keeps {
                self.fake.deliver("Sent", raw.to_vec());
            }
            outbox
                .sent
                .extend((error == SendError::Unsure).then(|| (to.to_vec(), raw.to_vec())));
            return Err(error);
        }
        outbox.sent.push((to.to_vec(), raw.to_vec()));
        Ok(())
    }

    async fn check_smtp(&self, server: &Server, _: &Login) -> Result<(), SendError> {
        self.visit(&server.host);
        let [slow, _] = self.outbox.lock().unwrap().slow;
        tokio::time::sleep(slow).await;
        let mut outbox = self.outbox.lock().unwrap();
        outbox.checked.push(server.clone());
        outbox.refuse.clone().map_or(Ok(()), Err)
    }

    async fn discover(&self, domain: String) -> Option<Discovered> {
        // The real one asks these two.
        self.visit(&domain);
        self.visit("autoconfig.thunderbird.net");
        self.asked.lock().unwrap().push(domain);
        self.found.lock().unwrap().clone()
    }

    fn use_own_client(&self, id: &str) {
        id.clone_into(&mut self.own_client.lock().unwrap());
    }

    async fn authorize(
        &self,
        service: Service,
        address: String,
        open: impl FnOnce(String) + Send,
    ) -> Result<Tokens, OAuthError> {
        self.visit(service.name());
        open(format!("https://{}.example/{address}", service.name()));
        let (silent, waiting) = {
            let page = self.page.lock().unwrap();
            (page.silent, page.waiting.clone())
        };
        if silent {
            waiting.fetch_add(1, Ordering::SeqCst);
            let _waits = Counted(waiting);
            std::future::pending::<()>().await;
        }
        let mut page = self.page.lock().unwrap();
        page.refuse.map_or(Ok(()), Err)?;
        Ok(page.tokens())
    }

    async fn refresh(&self, service: Service, refresh: SecretString) -> Result<Tokens, OAuthError> {
        self.visit(service.name());
        // Long enough for two connections to ask at once.
        tokio::time::sleep(Duration::from_millis(20)).await;
        let mut page = self.page.lock().unwrap();
        page.renewed.push(refresh.expose_secret().to_owned());
        page.refuse.map_or(Ok(()), Err)?;
        Ok(page.tokens())
    }

    async fn revoke(&self, service: Service, refresh: SecretString) -> Result<(), OAuthError> {
        self.visit(service.name());
        let mut page = self.page.lock().unwrap();
        page.revoked
            .push((service, refresh.expose_secret().to_owned()));
        page.refuse.map_or(Ok(()), Err)
    }

    async fn picture(&self, url: String) -> Result<Vec<u8>, StrangerError> {
        let mut web = self.web.lock().unwrap();
        self.visit_page(&url);
        let picture = web.pictures.get(&url).cloned();
        web.asked.push(url);
        picture.ok_or(match web.floods {
            true => StrangerError::TooLarge,
            false => StrangerError::Unreachable,
        })
    }

    async fn site_file(&self, url: String) -> Result<Vec<u8>, StrangerError> {
        self.picture(url).await
    }

    async fn one_click(&self, url: String) -> Result<(), StrangerError> {
        let mut web = self.web.lock().unwrap();
        self.visit_page(&url);
        web.left.push(url);
        match web.stays {
            true => Err(StrangerError::Refused),
            false => Ok(()),
        }
    }

    async fn connect_ai(
        &self,
        login: AiLogin,
        app: ChatGptApp,
        open: impl FnOnce(String) + Send,
        named: impl FnOnce(ChatGptApp) + Send,
    ) -> Result<AiConnection, AiError> {
        self.visit("ai.example");
        match login {
            AiLogin::Key(key) if key.expose_secret() == "right" => Ok(an_ai("right", 0)),
            AiLogin::ChatGpt => {
                open(format!("https://ai.example/{}", app.host_id));
                let name = app.client_id.clone().unwrap_or("named".into());
                named(ChatGptApp {
                    client_id: Some(name),
                    ..app
                });
                if self.ai.lock().unwrap().silent {
                    std::future::pending::<()>().await;
                }
                Ok(an_ai("old", 1))
            }
            _ => Err(AiError::Key),
        }
    }

    async fn ask_ai(
        &self,
        access: AiAccess,
        model: String,
        question: Question,
    ) -> Result<String, AiError> {
        self.visit("ai.example");
        let (silent, refused) = {
            let mut ai = self.ai.lock().unwrap();
            let refused = ai
                .refuses
                .is_some_and(|words| question.text.contains(words));
            ai.asked.push(question.text);
            (ai.silent, refused)
        };
        if refused {
            return Err(AiError::Key);
        }
        if silent {
            std::future::pending::<()>().await;
        }
        let secret = access.secret.unwrap();
        Ok(format!("{} says {model}.", secret.expose_secret()))
    }

    async fn renew_ai(&self, access: AiAccess) -> Result<AiAccess, AiError> {
        let mut ai = self.ai.lock().unwrap();
        ai.renewed.push(access.renewal.unwrap().expires_at);
        Ok(an_ai("new", u64::MAX).access)
    }

    async fn revoke_ai(&self, _: AiAccess) -> Result<(), AiError> {
        self.ai.lock().unwrap().revoked += 1;
        Ok(())
    }
}
