//! Apple's Hide My Email shows the sender under an address of Apple that names
//! the real one: `news_at_shop_example_q7rtz2m4kd_9f3a21bc@icloud.com`.

/// Where Apple puts such addresses.
const RELAYS: [&str; 2] = ["icloud.com", "privaterelay.appleid.com"];
/// Apple ends each with two random parts. A name that a person can choose at
/// iCloud has at most 20 letters, which is too short for them.
const RANDOM: usize = 8;

/// The domain that wrote, if `address` is one of Apple's relay.
pub fn relayed_domain(address: &str) -> Option<String> {
    let (local, relay) = address.trim().rsplit_once('@')?;
    if !RELAYS.iter().any(|one| one.eq_ignore_ascii_case(relay)) {
        return None;
    }
    let local = local.to_ascii_lowercase();
    let (_, named) = local.rsplit_once("_at_")?;
    let mut parts: Vec<&str> = named.split('_').collect();
    for _ in 0..2 {
        let random = parts.pop()?;
        if random.len() < RANDOM || !random.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return None;
        }
    }
    (parts.len() >= 2 && parts.iter().all(|part| !part.is_empty())).then(|| parts.join("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relay_address_names_who_wrote() {
        for (address, domain) in [
            (
                "news_at_shop_example_q7rtz2m4kd_9f3a21bc@icloud.com",
                Some("shop.example"),
            ),
            (
                "No_Reply_At_Mail_Shop_Co_UK_Q7RTZ2M4KD99_9F3A21BC@PrivateRelay.AppleID.com",
                Some("mail.shop.co.uk"),
            ),
            (
                "me_at_home_at_shop-24_example_q7rtz2m4kd_9f3a21bc@icloud.com",
                Some("shop-24.example"),
            ),
            // Only Apple's relay speaks this way.
            ("news_at_shop_example_q7rtz2m4kd_9f3a21bc@gmail.com", None),
            // Names that a person can choose.
            ("mia_at_shop_de_1_2@icloud.com", None),
            ("mia_at_home@icloud.com", None),
            ("mia@icloud.com", None),
            ("news_at_example_q7rtz2m4kd_9f3a21bc@icloud.com", None),
            ("news_at__example_q7rtz2m4kd_9f3a21bc@icloud.com", None),
            ("_at_@icloud.com", None),
            ("no address", None),
        ] {
            assert_eq!(relayed_domain(address).as_deref(), domain, "{address}");
        }
    }
}
