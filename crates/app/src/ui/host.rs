//! Names of servers. The end says whose they are, so only the start is cut.

use barre_core::mime::is_bidi_control;

/// Fits next to other text even in the smallest window.
const MOST: usize = 28;

/// `login.bank.example.evil.example` becomes `…example.evil.example`.
pub fn short_host(host: &str) -> String {
    let clean = |c: &char| !c.is_control() && !is_bidi_control(*c);
    let length = host.chars().filter(clean).count();
    let mut short = String::new();
    if length > MOST {
        short.push('…');
    }
    let cut = match length {
        0..=MOST => 0,
        _ => length - (MOST - 1),
    };
    short.extend(host.chars().filter(clean).skip(cut));
    short
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_owner_of_a_long_host_stays_visible() {
        assert_eq!(short_host("example.com"), "example.com");
        let host = format!("accounts.bank.example.{}.evil.example", "a".repeat(400));
        let short = short_host(&host);
        assert_eq!(short.chars().count(), MOST);
        assert!(short.starts_with('…') && short.ends_with(".evil.example"));
        assert_eq!(short_host("moc.\u{202E}example"), "moc.example");
        assert_eq!(short_host(&"ü".repeat(40)).chars().count(), MOST);
    }
}
