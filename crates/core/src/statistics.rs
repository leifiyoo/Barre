//! What Barre tells to be counted, and only after a yes. No identifier leaves the
//! computer. Instead each report says whether it is the first one ever, of its
//! week and of its month, so that the sums count people.

use barre_net::Http;
use jiff::civil::Date;
use jiff::tz::TimeZone;

/// Where reports go. Only builds that were told an address offer them, so that
/// forks and builds from source send nothing to the makers.
pub fn address() -> Option<&'static str> {
    option_env!("BARRE_STATS_URL").filter(|address| address.starts_with("https://"))
}

/// The day in UTC, in which the counter keeps its days too.
pub fn today() -> Date {
    jiff::Timestamp::now()
        .to_zoned_datetime(TimeZone::UTC)
        .date()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Due {
    first: bool,
    week: bool,
    month: bool,
}

/// `None` if `sent`, the day of the last report, is today.
pub fn due(sent: &str, today: Date) -> Option<Due> {
    let Ok(sent) = sent.parse::<Date>() else {
        return Some(Due {
            first: true,
            week: true,
            month: true,
        });
    };
    let week = |day: Date| (day.iso_week_date().year(), day.iso_week_date().week());
    (sent != today).then(|| Due {
        first: false,
        week: week(sent) != week(today),
        month: (sent.year(), sent.month()) != (today.year(), today.month()),
    })
}

/// The version as a release names it, without the `v`.
fn version() -> &'static str {
    let release = option_env!("BARRE_RELEASE").and_then(|tag| tag.strip_prefix('v'));
    release.unwrap_or(env!("CARGO_PKG_VERSION"))
}

/// True if the counter took the report. `language` is what Barre speaks.
pub fn send(web: &dyn Http, address: &str, language: &str, due: Due) -> bool {
    let flag = u8::from;
    let url = format!(
        "{address}?v={}&os={}&lang={language}&first={}&week={}&month={}",
        version(),
        std::env::consts::OS,
        flag(due.first),
        flag(due.week),
        flag(due.month),
    );
    web.get(&url).is_some()
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    fn flags(sent: &str, today: &str) -> Option<(bool, bool, bool)> {
        due(sent, day(today)).map(|due| (due.first, due.week, due.month))
    }

    #[test]
    fn a_day_is_reported_once() {
        assert_eq!(flags("2026-12-29", "2026-12-29"), None);
    }

    #[test]
    fn the_flags_say_what_begins() {
        assert_eq!(flags("", "2026-12-29"), Some((true, true, true)));
        assert_eq!(flags("not a day", "2026-12-29"), Some((true, true, true)));
        // Monday after Sunday.
        assert_eq!(
            flags("2026-12-27", "2026-12-28"),
            Some((false, true, false))
        );
        assert_eq!(
            flags("2026-12-28", "2026-12-29"),
            Some((false, false, false))
        );
        // The same week of the year reaches into January.
        assert_eq!(
            flags("2026-12-31", "2027-01-01"),
            Some((false, false, true))
        );
        // The same month a year later.
        assert_eq!(flags("2025-12-29", "2026-12-29"), Some((false, true, true)));
    }

    struct Seen(Mutex<Vec<String>>);

    impl Http for Seen {
        fn get(&self, url: &str) -> Option<Vec<u8>> {
            self.0.lock().unwrap().push(url.to_owned());
            Some(Vec::new())
        }
    }

    #[test]
    fn a_report_holds_nothing_about_the_user() {
        let web = Seen(Mutex::default());
        let due = due("", day("2026-12-29")).unwrap();
        assert!(send(&web, "https://count.example/ping", "de", due));
        let asked = web.0.lock().unwrap().join("");
        let expected = format!(
            "https://count.example/ping?v={}&os={}&lang=de&first=1&week=1&month=1",
            version(),
            std::env::consts::OS
        );
        assert_eq!(asked, expected);
    }
}
