use std::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use super::StoreError;

/// The raw 256-bit database key. It is wiped from memory when dropped.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct DbKey([u8; 32]);

impl DbKey {
    /// Takes a reference, so no unwiped copy stays with the caller.
    pub fn from_bytes(bytes: &[u8; 32]) -> Self {
        let mut key = Self([0; 32]);
        key.0.copy_from_slice(bytes);
        key
    }

    pub fn generate() -> Result<Self, StoreError> {
        let mut key = Self([0; 32]);
        getrandom::fill(&mut key.0).map_err(|_| StoreError::Random)?;
        Ok(key)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The form SQLCipher takes as a raw key, which skips its password hashing.
    pub(super) fn pragma(&self) -> Zeroizing<String> {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        // Reserved up front: growing would leave copies of the key behind.
        let mut text = Zeroizing::new(String::with_capacity(96));
        text.push_str("PRAGMA key = \"x'");
        for byte in &self.0 {
            text.push(char::from(HEX[usize::from(byte >> 4)]));
            text.push(char::from(HEX[usize::from(byte & 15)]));
        }
        text.push_str("'\"");
        text
    }
}

impl fmt::Debug for DbKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DbKey(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_keys_differ() {
        let (a, b) = (DbKey::generate().unwrap(), DbKey::generate().unwrap());
        assert_ne!(a.as_bytes(), b.as_bytes());
        assert_ne!(a.as_bytes(), &[0; 32]);
    }

    #[test]
    fn debug_output_hides_the_bytes() {
        let shown = format!("{:?}", DbKey::from_bytes(&[0xAB; 32]));
        assert_eq!(shown, "DbKey(..)");
    }

    #[test]
    fn the_pragma_holds_the_key_as_hex() {
        let mut bytes = [0; 32];
        bytes[0] = 0x0F;
        bytes[31] = 0xA0;
        let zeros = "00".repeat(30);
        assert_eq!(
            *DbKey::from_bytes(&bytes).pragma(),
            format!("PRAGMA key = \"x'0f{zeros}a0'\"")
        );
    }
}
