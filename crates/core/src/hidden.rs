//! Addresses for one shop each: `robin+shop-4f2k@gmail.com` reaches the same mailbox.
//! The real address can still be read in it, but mail shows who passed it on.

use crate::protocol::Account;
use crate::providers::Provider;

/// Whether the mailbox takes mail with a tag behind a plus sign.
pub fn takes_tags(account: &Account) -> bool {
    let known = matches!(
        Provider::of(&account.address),
        Provider::Gmail | Provider::Microsoft | Provider::ICloud | Provider::Fastmail
    );
    // Own domains at Google and Microsoft take them too.
    known || account.service.is_some()
}

/// Without look-alikes, for reading it to somebody.
const LETTERS: &[u8; 32] = b"abcdefghjkmnpqrstuvwxyz234567899";
const LONGEST_NAME: usize = 16;

/// Four random letters, so that nobody can guess the address for another shop.
pub fn random_end() -> Option<String> {
    let mut bytes = [0_u8; 4];
    getrandom::fill(&mut bytes).ok()?;
    let letters = bytes.iter().map(|byte| LETTERS[usize::from(byte % 32)]);
    Some(letters.map(char::from).collect())
}

/// The address with the name of the shop and an end from [`random_end`].
pub fn tagged(address: &str, label: &str, end: &str) -> Option<String> {
    let (name, domain) = address.rsplit_once('@')?;
    // Only one tag counts.
    let name = name.split('+').next()?;
    let label = label.to_lowercase();
    let label = label.chars().filter(char::is_ascii_alphanumeric);
    let label: String = label.take(LONGEST_NAME).collect();
    let dash = if label.is_empty() { "" } else { "-" };
    Some(format!("{name}+{label}{dash}{end}@{domain}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_names_the_shop() {
        let made = |address, label| tagged(address, label, "4f2k").unwrap();
        assert_eq!(
            made("robin@example.com", "Alder & Pine"),
            "robin+alderpine-4f2k@example.com"
        );
        assert_eq!(made("robin+a@example.com", "書"), "robin+4f2k@example.com");
        assert_eq!(tagged("robin", "Shop", "4f2k"), None);
    }

    #[test]
    fn the_end_is_random_and_easy_to_read() {
        let ends: Vec<_> = (0..20).filter_map(|_| random_end()).collect();
        assert!(ends.iter().any(|end| *end != ends[0]));
        let plain = |end: &String| end.bytes().all(|letter| LETTERS.contains(&letter));
        assert!(ends.iter().all(|end| end.len() == 4 && plain(end)));
    }
}
