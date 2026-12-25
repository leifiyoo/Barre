//! Tries a sign-in at both servers of an account.

use async_channel::Sender;
use barre_net::{Discovered, Found, NetError, Security, SendError, Server, UserName};

use super::add::Checked;
use super::browser::Visitor;
use super::connect::{Connect, changed_certificate, login_at, server};
use super::tokens::Proof;
use crate::log;
use crate::protocol::{
    AccountState, Event, NewLogin, NotAdded, PinnedCertificate, ServerAddress, Servers, Service,
    Settings,
};
use crate::providers::{
    NO_PASSWORDS_AT_MICROSOFT, Provider, domain_of, is_theirs, servers_of, service_of,
};
use crate::store::NewStoredAccount;

pub(super) const CHANGED: &str = "The certificate of the mail server has changed.";

pub(super) enum Refusal {
    Reason(String),
    Unknown(PinnedCertificate),
    Changed(AccountState),
}

impl From<Refusal> for NotAdded {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Reason(reason) => Self::Reason(reason),
            Refusal::Unknown(pin) => Self::Certificate(pin),
            Refusal::Changed(_) => Self::Reason(CHANGED.into()),
        }
    }
}

pub(super) struct Check<C> {
    pub connect: C,
    /// With the certificates that the user just confirmed.
    pub settings: Settings,
    pub provider: Provider,
    /// The user may accept a certificate that the system does not trust.
    pub may_pin: bool,
    pub events: Sender<Event>,
    /// Set once somebody signed in with the browser.
    pub visitor: Option<Visitor>,
}

impl<C: Connect> Check<C> {
    pub async fn new_account(
        mut self,
        address: String,
        login: NewLogin,
        typed: Option<Servers>,
        pins: Vec<PinnedCertificate>,
    ) -> Result<Checked, NotAdded> {
        let known = match &login {
            // A token goes to the servers of its service and nowhere else.
            NewLogin::Browser(service) => Some(servers_of(*service, &address)),
            NewLogin::Password(_) => typed.or_else(|| self.provider.servers(&address)),
        };
        let mut servers = match known {
            Some(servers) => servers,
            None => self.look_up(&address).await?,
        };
        // Company domains get here with servers that the user typed.
        if matches!(login, NewLogin::Password(_))
            && service_of(&servers) == Some(Service::Microsoft)
        {
            return Err(NotAdded::Reason(NO_PASSWORDS_AT_MICROSOFT.into()));
        }
        let (login, proof) = self.prove(address.clone(), login).await?;
        let mut received = self.receive(&servers.imap, &address, &proof).await;
        // Apple says to try the name first and then the whole address.
        if self.provider == Provider::ICloud
            && servers.imap.user.is_some()
            && matches!(received, Err(NetError::SignInRejected))
        {
            let whole = ServerAddress {
                user: None,
                ..servers.imap.clone()
            };
            received = self.receive(&whole, &address, &proof).await;
            if received.is_ok() {
                servers.imap = whole;
            }
        }
        self.refused_at(&servers.imap, &address, received)?;
        self.send(&servers.smtp, &address, &proof).await?;
        let new = NewStoredAccount {
            name: self.provider.name().unwrap_or(&address).to_owned(),
            address,
            servers,
            login,
        };
        Ok(Checked::New(new, pins))
    }

    async fn look_up(&self, address: &str) -> Result<Servers, NotAdded> {
        let domain = domain_of(address);
        match self.connect.discover(domain.clone()).await {
            Some(found) => Ok(servers(found, address)),
            None => Err(NotAdded::NoServers(domain)),
        }
    }

    /// One after the other: a wrong password then counts as one try, not two.
    pub async fn both(&self, servers: &Servers, user: &str, proof: &Proof) -> Result<(), Refusal> {
        let received = self.receive(&servers.imap, user, proof).await;
        self.refused_at(&servers.imap, user, received)?;
        self.send(&servers.smtp, user, proof).await
    }

    async fn receive(
        &self,
        address: &ServerAddress,
        user: &str,
        proof: &Proof,
    ) -> Result<(), NetError> {
        let login = login_at(address, user, proof)?;
        let session = self.connect.imap(server(address, &self.settings), login);
        session.await.map(drop)
    }

    fn refused_at(
        &self,
        address: &ServerAddress,
        user: &str,
        received: Result<(), NetError>,
    ) -> Result<(), Refusal> {
        received.map_err(|error| {
            log::note("checking a sign-in: the server for receiving did not let Barre in");
            self.refusal(&server(address, &self.settings), user, &error.into())
        })
    }

    async fn send(
        &self,
        address: &ServerAddress,
        user: &str,
        proof: &Proof,
    ) -> Result<(), Refusal> {
        let at = server(address, &self.settings);
        let login = login_at(address, user, proof)
            .map_err(|error| self.refusal(&at, user, &error.into()))?;
        self.connect.check_smtp(&at, &login).await.map_err(|error| {
            log::note("checking a sign-in: the server for sending did not let Barre in");
            // Receiving comes first, so the password itself is right.
            match error {
                SendError::Net(NetError::SignInRejected) => {
                    Refusal::Reason(self.provider.refused_for_sending(&at.host))
                }
                error => self.refusal(&at, user, &error),
            }
        })
    }

    fn refusal(&self, at: &Server, user: &str, error: &SendError) -> Refusal {
        match error {
            SendError::Net(NetError::SignInRejected) => {
                Refusal::Reason(self.provider.password_refused())
            }
            SendError::Net(NetError::SignInExpired) => Refusal::Reason(self.token_refused(user)),
            // At a large provider, another certificate means that somebody is in
            // between.
            SendError::Net(NetError::BadCertificate { fingerprint })
                if self.may_pin && !is_theirs(&at.host) =>
            {
                Refusal::Unknown(PinnedCertificate {
                    host: at.host.clone(),
                    port: at.port,
                    sha256: *fingerprint,
                })
            }
            SendError::Net(NetError::CertificateChanged { fingerprint }) => {
                Refusal::Changed(changed_certificate(at, *fingerprint))
            }
            _ => Refusal::Reason(format!("{}: {error}", at.host)),
        }
    }
}

fn servers(found: Discovered, address: &str) -> Servers {
    let name = address.rsplit_once('@').map(|(name, _)| name);
    let one = |found: Found| ServerAddress {
        host: found.host,
        port: found.port,
        start_tls: found.security == Security::StartTls,
        user: match found.user {
            UserName::Address => None,
            UserName::LocalPart => name.map(ToOwned::to_owned),
        },
    };
    Servers {
        imap: one(found.imap),
        smtp: one(found.smtp),
    }
}
