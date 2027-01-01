//! The lines of a calendar file (RFC 5545), and its times.

use jiff::civil::DateTime;
use jiff::tz::TimeZone;

use crate::invite::When;
use crate::text::one_line;

/// No honest file describes more.
const MOST_ZONES: usize = 20;
const MOST_PROPERTIES: usize = 200;

#[derive(Debug, Default)]
pub struct Property {
    pub name: String,
    pub params: Vec<(String, String)>,
    pub value: String,
}

impl Property {
    /// Without the quotes around it.
    fn param(&self, name: &str) -> Option<&str> {
        let mut params = self.params.iter();
        let found = params.find(|(one, _)| one.eq_ignore_ascii_case(name));
        found.map(|(_, value)| value.as_str())
    }
}

/// The properties of one component.
#[derive(Debug, Default)]
pub struct Event(Vec<Property>);

impl Event {
    pub fn get(&self, name: &str) -> Option<&Property> {
        self.0.iter().find(|one| one.name == name)
    }

    fn add(&mut self, property: Property) {
        if self.0.len() < MOST_PROPERTIES {
            self.0.push(property);
        }
    }
}

/// How a time zone of the file moves its clocks.
#[derive(Debug, Default)]
struct Zone {
    id: String,
    standard: Event,
    daylight: Event,
}

#[derive(Debug, Default)]
pub struct Calendar {
    pub method: Option<String>,
    /// The first one.
    pub event: Option<Event>,
    zones: Vec<Zone>,
}

impl Calendar {
    pub fn read(text: &str) -> Self {
        let mut calendar = Self::default();
        // The components around the line. Alarms have titles of their own.
        let mut open: Vec<String> = Vec::new();
        let mut event = Event::default();
        let mut zone = Zone::default();
        let mut rules = Event::default();
        for line in unfold(text) {
            let Some(property) = property(&line) else {
                continue;
            };
            let value = property.value.to_ascii_uppercase();
            match property.name.as_str() {
                "BEGIN" if open.len() < 8 => open.push(value),
                "END" => {
                    if open.pop().as_deref() != Some(value.as_str()) {
                        break;
                    }
                    match value.as_str() {
                        "VEVENT" if calendar.event.is_none() => {
                            calendar.event = Some(std::mem::take(&mut event));
                        }
                        // The file can list past rules before the current one.
                        "STANDARD" => keep_newest(&mut zone.standard, &mut rules),
                        "DAYLIGHT" => keep_newest(&mut zone.daylight, &mut rules),
                        "VTIMEZONE" if calendar.zones.len() < MOST_ZONES => {
                            calendar.zones.push(std::mem::take(&mut zone));
                        }
                        _ => {}
                    }
                }
                name => match open.last().map(String::as_str) {
                    Some("VCALENDAR") if name == "METHOD" => calendar.method = Some(value),
                    Some("VEVENT") if calendar.event.is_none() => event.add(property),
                    Some("VTIMEZONE") if name == "TZID" => zone.id = property.value,
                    Some("STANDARD" | "DAYLIGHT") => rules.add(property),
                    _ => {}
                },
            }
        }
        calendar
    }

    /// The time that a property names, and the zone if nobody knows it.
    pub fn when(&self, property: &Property) -> Option<(When, String)> {
        let value = property.value.as_str();
        let known = |when| Some((when, String::new()));
        if value.len() == 8 {
            let day = date_time(&format!("{value}T000000"))?;
            return known(When::Day(seconds(day, &TimeZone::UTC)?));
        }
        if let Some(utc) = value.strip_suffix('Z') {
            return known(When::At(seconds(date_time(utc)?, &TimeZone::UTC)?));
        }
        let time = date_time(value)?;
        let name = property.param("TZID").unwrap_or_default();
        let zone = TimeZone::get(name.trim_start_matches('/')).ok();
        // Outlook uses names of Windows, and describes them in the file.
        let zone = zone.or_else(|| {
            let zone = self.zones.iter().find(|zone| zone.id == name)?;
            TimeZone::posix(&posix(zone)?).ok()
        });
        match zone {
            Some(zone) => known(When::At(seconds(time, &zone)?)),
            None => Some((When::Wall(seconds(time, &TimeZone::UTC)?), one_line(name))),
        }
    }
}

fn seconds(time: DateTime, zone: &TimeZone) -> Option<i64> {
    Some(zone.to_timestamp(time).ok()?.as_second())
}

/// `20261231T140000`
fn date_time(text: &str) -> Option<DateTime> {
    let digits = |from, to| text.get(from..to)?.parse::<u16>().ok();
    if text.len() != 15 || text.get(8..9) != Some("T") || !text.is_ascii() {
        return None;
    }
    let small = |from| i8::try_from(digits(from, from + 2)?).ok();
    let seconds = match small(13)? {
        60 => 59, // The nearest representable time for a leap second.
        seconds @ 0..=59 => seconds,
        _ => return None,
    };
    DateTime::new(
        i16::try_from(digits(0, 4)?).ok()?,
        small(4)?,
        small(6)?,
        small(9)?,
        small(11)?,
        seconds,
        0,
    )
    .ok()
}

fn keep_newest(kept: &mut Event, next: &mut Event) {
    let from = |rules: &Event| rules.get("DTSTART").map(|one| one.value.clone());
    let next = std::mem::take(next);
    if from(&next) >= from(kept) {
        *kept = next;
    }
}

/// The rules of a zone the way `TZ` writes them, such as
/// `<S>-1<D>-2,M3.5.0/2,M10.5.0/3`.
fn posix(zone: &Zone) -> Option<String> {
    let standard = offset(&zone.standard.get("TZOFFSETTO")?.value)?;
    let daylight = zone.daylight.get("TZOFFSETTO");
    let daylight = daylight.and_then(|one| offset(&one.value));
    match (daylight, change(&zone.daylight), change(&zone.standard)) {
        (Some(daylight), Some(begin), Some(end)) => {
            Some(format!("<STD>{standard}<DST>{daylight},{begin},{end}"))
        }
        _ => Some(format!("<STD>{standard}")),
    }
}

/// `+0100` as `-1:00`. `TZ` counts the other way round.
fn offset(text: &str) -> Option<String> {
    let (sign, rest) = match text.split_at_checked(1)? {
        ("+", rest) => ("-", rest),
        ("-", rest) => ("+", rest),
        _ => return None,
    };
    let hours: u8 = rest.get(0..2)?.parse().ok()?;
    let minutes: u8 = rest.get(2..4)?.parse().ok()?;
    Some(format!("{sign}{hours}:{minutes:02}"))
}

/// `FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU` as `M3.5.0/2:00`.
fn change(rules: &Event) -> Option<String> {
    let rule = &rules.get("RRULE")?.value;
    let part = |wanted| {
        let mut parts = rule.split(';').filter_map(|part| part.split_once('='));
        parts.find_map(|(name, value)| (name == wanted).then_some(value))
    };
    let month: u8 = part("BYMONTH")?.parse().ok()?;
    let day = part("BYDAY")?;
    let (week, day) = day.split_at_checked(day.len().checked_sub(2)?)?;
    let day = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"]
        .iter()
        .position(|one| *one == day)?;
    let week = match week {
        "-1" => 5,
        week => week.trim_start_matches('+').parse::<u8>().ok()?,
    };
    let start = date_time(&rules.get("DTSTART")?.value)?;
    let (hour, minute) = (start.hour(), start.minute());
    Some(format!("M{month}.{week}.{day}/{hour}:{minute:02}"))
}

/// Long lines go on in the next one, after a space or a tab.
fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        match (line.strip_prefix([' ', '\t']), lines.last_mut()) {
            (Some(rest), Some(last)) => last.push_str(rest),
            _ => lines.push(line.to_owned()),
        }
    }
    lines
}

/// `NAME;PARAM=value;PARAM="quoted":value`
fn property(line: &str) -> Option<Property> {
    let mut quoted = false;
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut value = None;
    for (at, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' | ':' if !quoted => {
                pieces.push(line.get(start..at)?);
                start = at + 1;
                if c == ':' {
                    value = line.get(start..);
                    break;
                }
            }
            _ => {}
        }
    }
    let mut pieces = pieces.into_iter();
    let name = pieces.next()?.to_ascii_uppercase();
    let params = pieces
        .filter_map(|piece| piece.split_once('='))
        .map(|(name, value)| (name.to_owned(), value.trim_matches('"').to_owned()))
        .collect();
    Some(Property {
        name,
        params,
        value: value?.to_owned(),
    })
}
