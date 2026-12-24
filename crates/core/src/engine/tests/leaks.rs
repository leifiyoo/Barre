//! Nothing secret gets into the log or into `Debug` output.
//!
//! `log::note` ends the test program when a line looks like mail or a secret, so
//! every other test here also checks the log.

use super::*;

const SECRET: &str = "Pa55word-that-nobody-may-see";

/// Does not compile for a type with `Debug`, because then both match.
macro_rules! has_no_debug {
    ($($kind:ty),+) => {$({
        trait Check<Which> {
            fn check() {}
        }
        struct WithDebug;
        impl<T> Check<()> for T {}
        impl<T: std::fmt::Debug> Check<WithDebug> for T {}
        <$kind as Check<_>>::check();
    })+};
}

#[test]
fn what_holds_secrets_does_not_show_them() {
    has_no_debug!(Command, NewLogin, StoredLogin, barre_net::Tokens);
    has_no_debug!(crate::protocol::Question, barre_net::Question);
    let secret = || secrecy::SecretString::from(SECRET);
    let user = || "mia".to_owned();
    let logins = [
        Login::Password {
            user: user(),
            password: secret(),
        },
        Login::OAuth {
            user: user(),
            token: secret(),
        },
    ];
    let text = format!("{logins:?}");
    assert!(text.contains("mia") && !text.contains("Pa55"), "{text}");
    let key = format!("{:?}", crate::store::DbKey::from_bytes(&[0x5a; 32]));
    assert!(!key.contains("5a") && !key.contains("90"), "{key}");
}
