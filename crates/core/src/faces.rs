//! Whose site has a picture for a sender.

use std::sync::LazyLock;

use barre_mime::relayed_domain;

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
    // Behind Apple's relay, the site of who wrote counts.
    if let Some(domain) = relayed_domain(address) {
        return site_of(&format!("x@{domain}"));
    }
    let (_, domain) = address.rsplit_once('@')?;
    let domain = domain.trim().to_lowercase();
    if domain_of(address) != domain || Provider::of(address) != Provider::Other {
        return None;
    }
    let letters = |one: char| one.is_ascii_alphanumeric() || matches!(one, '-' | '.');
    if domain.len() > 253 || !domain.chars().all(letters) {
        return None;
    }
    // Anyone can get a name such as `someone.github.io`, even one for each mail.
    if psl::suffix(domain.as_bytes())?.typ() == Some(psl::Type::Private) {
        return None;
    }
    let site = psl::domain_str(&domain)?;
    (!FOR_PEOPLE.contains(&site)).then(|| site.to_owned())
}

static WELL_KNOWN: LazyLock<Vec<&str>> = LazyLock::new(|| {
    include_str!("../data/well-known-sites.txt")
        .lines()
        .collect()
});

/// Sites that so many others point to that hardly anybody gets on the list just to
/// learn who reads their mail. The others could be made for a single mail.
pub fn is_well_known(site: &str) -> bool {
    WELL_KNOWN.binary_search(&site).is_ok()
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
            (
                "news_at_mail_shop_co_uk_q7rtz2m4kd_9f3a21bc@icloud.com",
                Some("shop.co.uk"),
            ),
            ("mia_at_gmail_com_q7rtz2m4kd_9f3a21bc@icloud.com", None),
            ("mia@gmail.com", None),
            ("mia@icloud.com", None),
            ("mia@proton.me", None),
            ("mia@co.uk", None),
            ("mia@shop.github.io", None),
            ("mia@localhost", None),
            ("mia@192.168.0.1/x", None),
            ("mia@shop.example/..", None),
            ("no address", None),
            ("", None),
        ] {
            assert_eq!(site_of(address).as_deref(), site, "{address}");
        }
    }

    #[test]
    fn the_list_is_sorted_and_knows_everyday_companies() {
        assert!(WELL_KNOWN.is_sorted() && WELL_KNOWN.len() > 150_000);
        for site in [
            "amazon.de",
            "apple.com",
            "dhl.de",
            "paypal.com",
            "zalando.de",
        ] {
            assert!(is_well_known(site), "{site}");
        }
        assert!(!is_well_known("made-for-one-mail.com") && !is_well_known(""));
    }
}
