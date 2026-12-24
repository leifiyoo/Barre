//! Tries a sign-in at both servers of an account.

use barre_net::{Discovered, Found, NetError, Security, SendError, Server, UserName};

use super::add::Checked;
use super::connect::{Connect, changed_certificate, login_at, server};
use crate::protocol::{
    AccountState, NotAdded, PinnedCertificate, ServerAddress, Servers, Settings,
};
use crate::providers::{Provider, domain_of};
use crate::store::{NewStoredAccount, StoredLogin};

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
}

impl<C: Connect> Check<C> {
    pub async fn new_account(
        mut self,
        address: String,
        login: StoredLogin,
        typed: Option<Servers>,
        pins: Vec<PinnedCertificate>,
    ) -> Result<Checked, NotAdded> {
        let servers = match (typed, self.provider.servers(&address)) {
            (Some(servers), _) => servers,
            (None, Some(servers)) => {
                // A large provider has a good certificate. Another one means
                // that somebody is in between.
                self.may_pin = false;
                servers
            }
            (None, None) => self.look_up(&address).await?,
        };
        self.both(&servers, &login).await?;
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
    pub async fn both(&self, servers: &Servers, login: &StoredLogin) -> Result<(), Refusal> {
        let at = server(&servers.imap, &self.settings);
        let login_here = login_at(&servers.imap, login);
        let session = self.connect.imap(at.clone(), login_here).await;
        drop(session.map_err(|error| self.refusal(&at, &error.into()))?);
        let at = server(&servers.smtp, &self.settings);
        let login_here = login_at(&servers.smtp, login);
        let checked = self.connect.check_smtp(&at, &login_here).await;
        checked.map_err(|error| self.refusal(&at, &error))
    }

    fn refusal(&self, at: &Server, error: &SendError) -> Refusal {
        match error {
            SendError::Net(NetError::SignInRejected) => {
                Refusal::Reason(self.provider.password_refused())
            }
            SendError::Net(NetError::BadCertificate { fingerprint }) if self.may_pin => {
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
