use std::time::Duration;

use oauth2::{AuthorizationCode, CsrfToken, PkceCodeChallenge, RedirectUrl, Scope};
use secrecy::ExposeSecret;

use super::listener::Listener;
use super::tokens::{Tokens, ask, client};
use super::{OAuthError, OAuthProvider};

pub(crate) const PATIENCE: Duration = Duration::from_secs(5 * 60);

/// Signs in on the page of the provider. `open` gets the address for the
/// browser. Dropping the future ends the wait and closes the port.
pub async fn authorize(
    provider: &OAuthProvider,
    address: &str,
    open: impl FnOnce(String),
) -> Result<Tokens, OAuthError> {
    authorize_within(PATIENCE, provider, address, open).await
}

pub(super) async fn authorize_within(
    patience: Duration,
    provider: &OAuthProvider,
    address: &str,
    open: impl FnOnce(String),
) -> Result<Tokens, OAuthError> {
    let listener = Listener::open().await?;
    let back = format!("{}:{}", provider.back_to, listener.port());
    let back = RedirectUrl::new(back).map_err(|_| OAuthError::Refused)?;
    let client = client(provider)?.set_redirect_uri(back);
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let scopes = provider.mail_scopes.iter().chain(provider.other_scopes);
    let (page, state) = client
        .authorize_url(CsrfToken::new_random)
        .add_scopes(scopes.map(|scope| Scope::new((*scope).into())))
        .set_pkce_challenge(challenge)
        // The page then offers this account first.
        .add_extra_param("login_hint", address)
        .url();
    open(page.into());
    let back = listener.back("/", state.secret(), patience).await?;
    let code = AuthorizationCode::new(back.code.expose_secret().to_owned());
    let agent = provider.agent.clone();
    let answer = ask(move || {
        client
            .exchange_code(code)
            .set_pkce_verifier(verifier)
            .request(&super::tokens::web(&agent))
    });
    let tokens = answer.await.map_err(|error| match error {
        // The code is seconds old, so this is not about an old sign-in.
        OAuthError::Expired => OAuthError::Refused,
        error => error,
    })?;
    if !provider.grants_mail(tokens.scopes.as_deref()) {
        // Not revoked: Google would end every sign-in of this person in Barre,
        // also those that work.
        return Err(OAuthError::NoMailAccess);
    }
    match tokens.tokens.refresh {
        Some(_) => Ok(tokens.tokens),
        // It would end within the hour.
        None => Err(OAuthError::Refused),
    }
}
