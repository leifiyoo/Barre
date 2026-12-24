//! What the list shows of a message, cut to a sane length.

use barre_mime::{Address, Headers};

/// Strangers choose these texts, so each has an end.
const LONGEST_SUBJECT: usize = 1_000;
pub(super) const LONGEST_NAME: usize = 200;
pub(super) const LONGEST_ADDRESS: usize = 320;

/// What the list shows: name, address and subject.
pub(super) fn line_of(headers: &Headers) -> (String, String, String) {
    let from = headers.from.first();
    (
        start(from.map_or("", Address::label), LONGEST_NAME),
        from.map_or(String::new(), |from| address_key(&from.email)),
        start(&headers.subject, LONGEST_SUBJECT),
    )
}

/// Two ways to write one address compare as equal.
pub(super) fn address_key(address: &str) -> String {
    start(address.trim(), LONGEST_ADDRESS).to_lowercase()
}

pub(super) fn start(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

/// The sender chooses the date in the mail, so a mail could sit on top of the
/// list for years. The time of arrival counts then. It is wrong only for mail
/// that was copied from another provider, and there the date is much older.
pub(super) fn date_of(written: Option<i64>, received: i64) -> i64 {
    const WEEK: i64 = 7 * 24 * 60 * 60;
    match written {
        Some(written) if received <= 0 || written < received - WEEK => written,
        _ => received,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mail_from_the_future_does_not_stay_on_top() {
        let now = 1_800_000_000;
        assert_eq!(date_of(Some(now + 90_000), now), now);
        assert_eq!(date_of(Some(now - 60), now), now);
        assert_eq!(date_of(None, now), now);
        // Copied from another provider.
        assert_eq!(date_of(Some(now - 90_000_000), now), now - 90_000_000);
        // A server without dates.
        assert_eq!(date_of(Some(now), 0), now);
    }
}
