//! Signing in on the page of the provider, in the user's own browser. Barre
//! never sees the password.

mod flow;
mod landing;
mod listener;
mod providers;
#[cfg(test)]
pub(crate) mod tests;
mod tokens;

pub(crate) use flow::PATIENCE;
pub use flow::authorize;
pub(crate) use listener::Listener;
pub use providers::{OAuthProvider, Service};
pub use tokens::{Tokens, refresh, revoke};

/// Why there is no token. The sentences are for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum OAuthError {
    #[error("The sign-in was cancelled in the browser.")]
    Denied,
    #[error("Barre needs access to your mail. Sign in again and leave the box for mail ticked.")]
    NoMailAccess,
    /// The user has to sign in again.
    #[error("The sign-in has expired.")]
    Expired,
    #[error("Nobody finished the sign-in in the browser within 5 minutes.")]
    TimedOut,
    #[error("The sign-in service cannot be reached.")]
    Unreachable,
    #[error("The sign-in service did not accept the request.")]
    Refused,
    #[error("This build of Barre has no sign-in for this service.")]
    NotOffered,
    #[error("This computer does not let Barre wait for the browser.")]
    NoPort,
}
