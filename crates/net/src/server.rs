use secrecy::SecretString;

/// Where a mail server is and how to talk to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub security: Security,
    /// SHA-256 of the one certificate the user confirmed. Without it, the
    /// certificates of the system decide.
    pub pinned: Option<[u8; 32]>,
}

/// There is no choice without encryption.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Security {
    /// Encrypted from the first byte.
    Tls,
    /// Starts in clear text and switches to TLS before the sign-in.
    StartTls,
}

#[derive(Debug, Clone)]
pub enum Login {
    Password {
        user: String,
        password: SecretString,
    },
    OAuth {
        user: String,
        token: SecretString,
    },
}
