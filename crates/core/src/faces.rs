//! Whose site has a picture for a sender.

use crate::providers::{Provider, domain_of};

/// Mail from here is written by a person, and the sign of the provider would say
/// nothing about them. `Provider` knows some more.
const FOR_PEOPLE: &[&str] = &[
    "126.com",
    "163.com",
    "duck.com",
    "free.fr",
    "freenet.de",
    "hey.com",
    "laposte.net",
    "libero.it",
    "mail.com",
    "mail.ru",
    "mailbox.org",
    "naver.com",
    "orange.fr",
    "pm.me",
    "posteo.de",
    "proton.me",
    "protonmail.com",
    "qq.com",
    "t-online.de",
    "tuta.com",
    "tutanota.com",
    "yandex.ru",
    "zoho.com",
];

/// The site behind an address: `news@mail.shop.co.uk` belongs to `shop.co.uk`.
/// `None` for a person at a mail provider, and for what is no domain.
pub fn site_of(address: &str) -> Option<String> {
    let (_, domain) = address.rsplit_once('@')?;
    let domain = domain.trim().to_lowercase();
    if domain_of(address) != domain || Provider::of(address) != Provider::Other {
        return None;
    }
    let letters = |one: char| one.is_ascii_alphanumeric() || matches!(one, '-' | '.');
    if domain.len() > 253 || !domain.chars().all(letters) {
        return None;
    }
    let site = psl::domain_str(&domain)?;
    (!FOR_PEOPLE.contains(&site)).then(|| site.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sender_belongs_to_the_site_of_its_company() {
        for (address, site) in [
            ("no-reply@email.apple.com", Some("apple.com")),
            ("News@Mail.Shop.CO.UK", Some("shop.co.uk")),
            ("a@shop.example", Some("shop.example")),
            ("mia@gmail.com", None),
            ("mia@icloud.com", None),
            ("mia@proton.me", None),
            ("mia@co.uk", None),
            ("mia@localhost", None),
            ("mia@192.168.0.1/x", None),
            ("mia@shop.example/..", None),
            ("no address", None),
            ("", None),
        ] {
            assert_eq!(site_of(address).as_deref(), site, "{address}");
        }
    }
}
