//! Signing in on the page of Google or Microsoft, and signing out there.

use barre_net::Service;
use secrecy::{ExposeSecret, SecretString};

use super::check::{Check, Refusal};
use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use super::tokens::Proof;
use crate::log;
use crate::protocol::{AccountId, Event, NewLogin};
use crate::providers::Provider;
use crate::store::StoredLogin;

/// Who signed in with the browser.
pub(super) struct Visitor {
    service: Service,
    /// As the service says. It can be another account than the user typed.
    email: Option<String>,
}

/// An app password has no spaces of its own. Some pages show them between its
/// parts, and a pasted one often brings some along that nobody sees.
fn without_spaces(password: &SecretString) -> SecretString {
    let invisible = |c: char| matches!(c, '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{feff}');
    let kept = password.expose_secret().chars();
    let kept = kept.filter(|c| !c.is_whitespace() && !c.is_control() && !invisible(*c));
    // Grows only at the end, so no copies of the start stay in memory.
    let mut text = String::with_capacity(password.expose_secret().len());
    text.extend(kept);
    text.into()
}

impl<C: Connect> Check<C> {
    /// What to store and what to show to the servers. With a browser this takes
    /// as long as the user does.
    pub async fn prove(
        &mut self,
        user: String,
        login: NewLogin,
    ) -> Result<(StoredLogin, Proof), Refusal> {
        let service = match login {
            NewLogin::Password(password) => {
                let password = match self.provider.password_name() {
                    "App password" => without_spaces(&password),
                    _ => password,
                };
                let proof = Proof::Password(password.clone());
                return Ok((StoredLogin::Password { user, password }, proof));
            }
            NewLogin::Browser(service) => service,
        };
        let events = self.events.clone();
        let open = move |page| {
            // Fails only when the window is gone.
            let _ = events.try_send(Event::OpenBrowser(page));
        };
        let asked = self.connect.authorize(service, user.clone(), open).await;
        let tokens = asked.map_err(|error| {
            log::note(&format!("sign-in with the browser: {error}"));
            Refusal::Reason(error.to_string())
        })?;
        let Some(refresh) = tokens.refresh else {
            return Err(Refusal::Reason(
                "The sign-in would end within the hour. Try again.".into(),
            ));
        };
        self.visitor = Some(Visitor {
            service,
            email: tokens.email,
        });
        let login = StoredLogin::Browser {
            user,
            service,
            refresh,
        };
        Ok((login, Proof::Token(service, tokens.access)))
    }

    /// Why a mail server does not take a token that is a minute old.
    pub(super) fn token_refused(&self, user: &str) -> String {
        let Some(Visitor { service, email }) = &self.visitor else {
            return "The sign-in has expired.".into();
        };
        match email {
            Some(email) if !email.eq_ignore_ascii_case(user) => {
                format!("You signed in as {email}. Try again and choose {user} in the browser.")
            }
            // Outlook.com has IMAP switched off until the user turns it on.
            _ if Provider::of(user) == Provider::Microsoft => {
                "Microsoft let you in, but its mail server did not. On outlook.com, open \
                 Settings, Mail, Forwarding and IMAP, and switch on IMAP."
                    .into()
            }
            _ => format!(
                "{} let you in, but its mail server did not. IMAP or SMTP may be switched off \
                 for this account.",
                service.name()
            ),
        }
    }
}

impl<C: Connect> Core<C> {
    /// Tells the service that Barre no longer uses the sign-in of an account.
    /// The account does not wait for it.
    pub async fn revoke(&self, id: AccountId) {
        let login = self.views.run(move |views| Ok(views.store().login(id)?));
        let Ok(Some(StoredLogin::Browser {
            service, refresh, ..
        })) = login.await
        else {
            return;
        };
        let (connect, reports) = (self.connect.clone(), self.reports.clone());
        let busy = self.busy.clone();
        // It ends by itself: a request takes 20 seconds at most.
        tokio::spawn(async move {
            if let Err(error) = connect.revoke(service, refresh).await {
                log::note(&format!("signing out at the service: {error}"));
                let sentence = format!(
                    "{} could not be told that you signed out. You can remove Barre in the \
                     settings of your account there.",
                    service.name()
                );
                // Fails only when the engine is going away.
                let _ = reports.try_send(Report::Refused(sentence));
            }
            drop(busy);
        });
    }
}
