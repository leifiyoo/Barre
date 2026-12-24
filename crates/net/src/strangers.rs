//! Requests to addresses that a stranger wrote into a mail.
//!
//! They go out only after a click, or for senders that the user trusts. They
//! must not reach anything in the user's own network, and they tell the other
//! side nothing that the connection itself does not.

use std::fmt::{self, Debug, Formatter};
use std::io::Read;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::aws_lc_rs;
use ureq::config::Config;
use ureq::http::Uri;
use ureq::tls::{RootCerts, TlsConfig};
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, Error};
use url::Url;

use crate::public::is_public;

pub const LARGEST_PICTURE: u64 = 10 * 1024 * 1024;
/// For everything together, redirects as well.
const PATIENCE: Duration = Duration::from_secs(20);
const REDIRECTS: u32 = 5;
/// Says nothing about the app or this computer. Some servers want a browser.
const USER_AGENT: &str = "Mozilla/5.0";
const PORT: u16 = 443;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StrangerError {
    #[error("The address is not allowed, because it is not encrypted or not on the internet.")]
    NotAllowed,
    #[error("The server cannot be reached.")]
    Unreachable,
    #[error("The server refused the request.")]
    Refused,
    #[error("The connection broke off.")]
    Broken,
    #[error("The answer is too large.")]
    TooLarge,
}

/// It blocks. Clones share their connections.
#[derive(Clone)]
pub struct Strangers(Agent);

impl Strangers {
    pub fn new() -> Self {
        Self::with(RootCerts::PlatformVerifier, Names::System)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "what the user clicked in a mail, and pictures of trusted senders"
    )]
    fn with(roots: RootCerts, names: Names) -> Self {
        let tls = TlsConfig::builder()
            .root_certs(roots)
            .unversioned_rustls_crypto_provider(Arc::new(aws_lc_rs::default_provider()))
            .build();
        let config = Agent::config_builder()
            .https_only(true)
            .max_redirects(REDIRECTS)
            // A proxy would look up the names itself, past our check.
            .proxy(None)
            .timeout_global(Some(PATIENCE))
            .user_agent(USER_AGENT)
            .tls_config(tls)
            .build();
        Self(Agent::with_parts(
            config,
            DefaultConnector::new(),
            OnlyPublic(names),
        ))
    }

    /// The file behind an address. Whether it is a picture shows when the
    /// sandbox decodes it.
    pub fn picture(&self, url: &str) -> Result<Vec<u8>, StrangerError> {
        let url = allowed(url)?;
        let answer = self.0.get(&url).header("Accept", "image/*").call();
        let mut answer = answer.map_err(reason)?;
        let mut bytes = Vec::new();
        let read = answer.body_mut().as_reader().take(LARGEST_PICTURE + 1);
        let mut read = read;
        read.read_to_end(&mut bytes)
            .map_err(|_| StrangerError::Broken)?;
        match bytes.len() as u64 > LARGEST_PICTURE {
            true => Err(StrangerError::TooLarge),
            false => Ok(bytes),
        }
    }

    /// Leaves a mailing list after RFC 8058. The list must answer at this
    /// address. A redirect could turn the request into another one.
    pub fn one_click(&self, url: &str) -> Result<(), StrangerError> {
        let url = allowed(url)?;
        let request = self.0.post(&url).config().max_redirects(0).build();
        let answer = request
            .content_type("application/x-www-form-urlencoded")
            .send("List-Unsubscribe=One-Click")
            .map_err(reason)?;
        match answer.status().is_success() {
            true => Ok(()),
            false => Err(StrangerError::Refused),
        }
    }
}

impl Default for Strangers {
    fn default() -> Self {
        Self::new()
    }
}

fn allowed(url: &str) -> Result<String, StrangerError> {
    let mut url = Url::parse(url).map_err(|_| StrangerError::NotAllowed)?;
    let named = url.username().is_empty() && url.password().is_none();
    if url.scheme() != "https" || url.port_or_known_default() != Some(PORT) || !named {
        return Err(StrangerError::NotAllowed);
    }
    url.set_fragment(None);
    Ok(url.into())
}

fn reason(error: Error) -> StrangerError {
    match error {
        Error::BadUri(_) | Error::RequireHttpsOnly(_) => StrangerError::NotAllowed,
        // Only `OnlyPublic` says so.
        Error::Other(error) if error.is::<StrangerError>() => StrangerError::NotAllowed,
        Error::StatusCode(_) | Error::TooManyRedirects => StrangerError::Refused,
        _ => StrangerError::Unreachable,
    }
}

/// Where the addresses of a name come from.
enum Names {
    System,
    #[cfg(test)]
    Test(tests::Net),
}

/// Asked for every connection, so also after a redirect. The connection goes to
/// the address that was checked, whatever the name leads to a moment later.
struct OnlyPublic(Names);

impl Debug for OnlyPublic {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("OnlyPublic")
    }
}

impl Resolver for OnlyPublic {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, Error> {
        let refused = || Error::Other(Box::new(StrangerError::NotAllowed));
        let web = uri.scheme_str() == Some("https") && matches!(uri.port_u16(), None | Some(PORT));
        if !web {
            return Err(refused());
        }
        let found = match &self.0 {
            Names::System => DefaultResolver::default().resolve(uri, config, timeout)?,
            #[cfg(test)]
            Names::Test(net) => net.resolve(uri, self.empty())?,
        };
        // One that is not public speaks against the others.
        let public = |address: &SocketAddr| is_public(address.ip());
        if found.is_empty() || !found.iter().all(public) {
            return Err(refused());
        }
        #[cfg(test)]
        if let Names::Test(net) = &self.0 {
            return Ok(net.door(self.empty()));
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests;
