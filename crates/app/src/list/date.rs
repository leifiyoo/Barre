use barre_i18n::{key, t};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

/// A date as short as it can be: `9:12` today, `Mon` this week, `3 Mar` this
/// year, `3 Mar 2025` before that. Empty if the number is not a date.
pub fn short_date(unix: i64, now: i64, zone: &TimeZone) -> String {
    let (Some(date), Some(now)) = (zoned(unix, zone), zoned(now, zone)) else {
        return String::new();
    };
    let days = (now.date() - date.date()).get_days();
    let format = match days {
        0 => "%-H:%M",
        1..=6 => key("%a"),
        _ if date.year() == now.year() => key("%-d %b"),
        _ => key("%-d %b %Y"),
    };
    write(format, &date)
}

/// When a snoozed mail wakes: `18:00` today, else `Sat 8:00`.
pub fn wake_date(unix: i64, now: i64, zone: &TimeZone) -> String {
    let (Some(date), Some(now)) = (zoned(unix, zone), zoned(now, zone)) else {
        return String::new();
    };
    let format = if date.date() == now.date() {
        "%-H:%M"
    } else {
        key("%a %-H:%M")
    };
    write(format, &date)
}

/// Date and time for the head of a message: `Wed, 23 Dec 2026, 9:12`.
pub fn long_date(unix: i64, zone: &TimeZone) -> String {
    zoned(unix, zone).map_or_else(String::new, |date| {
        write(key("%a, %-d %b %Y, %-H:%M"), &date)
    })
}

const DAYS: [&str; 7] = [
    key("Mon"),
    key("Tue"),
    key("Wed"),
    key("Thu"),
    key("Fri"),
    key("Sat"),
    key("Sun"),
];

const MONTHS: [&str; 12] = [
    key("Jan"),
    key("Feb"),
    key("Mar"),
    key("Apr"),
    key("May"),
    key("Jun"),
    key("Jul"),
    key("Aug"),
    key("Sep"),
    key("Oct"),
    key("Nov"),
    key("Dec"),
];

/// A date in the order of the language, with its names of days and months.
/// jiff knows only the English ones, so they are put in before it formats.
pub fn write(format: &'static str, date: &ZonedDateTime) -> String {
    let day = usize::from(date.weekday().to_monday_zero_offset().unsigned_abs());
    let month = usize::from(date.month().unsigned_abs()).saturating_sub(1);
    let name = |all: &[&'static str], at: usize| all.get(at).map_or("", |name| t(name));
    let named = t(format)
        .replace("%a", name(&DAYS, day))
        .replace("%b", name(&MONTHS, month));
    // A format that does not work shows nothing rather than stop Barre.
    jiff::fmt::strtime::format(named, date).unwrap_or_default()
}

fn zoned(unix: i64, zone: &TimeZone) -> Option<ZonedDateTime> {
    Some(
        Timestamp::from_second(unix)
            .ok()?
            .to_zoned_datetime(zone.clone()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wednesday, 23 December 2026, 14:00 in UTC.
    const NOW: i64 = 1_798_034_400;
    const DAY: i64 = 86_400;

    fn short(unix: i64) -> String {
        short_date(unix, NOW, &TimeZone::UTC)
    }

    #[test]
    fn a_date_is_as_short_as_it_can_be() {
        assert_eq!(short(NOW - 4 * 3600 - 48 * 60), "9:12");
        assert_eq!(short(NOW - 2 * DAY), "Mon");
        assert_eq!(short(NOW - 6 * DAY), "Thu");
        assert_eq!(short(NOW - 7 * DAY), "16 Dec");
        assert_eq!(short(NOW - 295 * DAY), "3 Mar");
        assert_eq!(short(NOW - 660 * DAY), "3 Mar 2025");
    }

    #[test]
    fn yesterday_evening_is_not_today() {
        assert_eq!(short(NOW - 15 * 3600), "Tue");
    }

    #[test]
    fn a_wrong_clock_does_not_hide_the_date() {
        assert_eq!(short(NOW + 40 * DAY), "1 Feb 2027");
        assert_eq!(short(NOW + 2 * DAY), "25 Dec");
        assert_eq!(short(i64::MAX), "");
        assert_eq!(short(i64::MIN), "");
    }

    #[test]
    fn the_zone_decides_what_today_is() {
        let tokyo = TimeZone::fixed(jiff::tz::offset(9));
        assert_eq!(short_date(NOW - 3600 * 14, NOW, &tokyo), "9:00");
        assert_eq!(short_date(NOW + 3600 * 2, NOW, &tokyo), "24 Dec");
    }

    #[test]
    fn a_wake_time_names_the_day_unless_it_is_today() {
        let wake = |unix| wake_date(unix, NOW, &TimeZone::UTC);
        assert_eq!(wake(NOW + 4 * 3600), "18:00");
        assert_eq!(wake(NOW + DAY - 6 * 3600), "Thu 8:00");
    }

    #[test]
    fn the_long_date_names_day_and_time() {
        assert_eq!(long_date(NOW, &TimeZone::UTC), "Wed, 23 Dec 2026, 14:00");
    }
}
