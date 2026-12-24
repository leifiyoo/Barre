use std::io::Cursor;

use minisign::{KeyAlgorithm, KeyPair};

/// Signs like the maker of a release, with a new key each time.
pub struct Signer {
    pair: KeyPair,
    /// As it is built into Barre.
    pub key: String,
}

impl Signer {
    pub fn new() -> Self {
        let pair = KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519).unwrap();
        let key = pair.pk.to_base64();
        Self { pair, key }
    }

    pub fn sign(&self, text: &str) -> String {
        let signed = minisign::sign(None, &self.pair.sk, Cursor::new(text), None, None);
        signed.unwrap().into_string()
    }
}
