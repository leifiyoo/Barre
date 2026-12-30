//! The appointment that a mail invites to. Barre only shows it, there is no
//! calendar.

use mail_parser::{MessagePart, PartKind};
use serde::{Deserialize, Serialize};

use crate::charset;
use crate::ics::{Calendar, Event};
use crate::rsvp::Rsvp;
use crate::text::one_line;

/// An honest invitation has a few kilobytes.
const MOST_FILE: usize = 512 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invite {
    pub title: String,
    pub location: String,
    pub start: When,
    /// For whole days the last one.
    pub end: Option<When>,
    /// The name of the time zone of a [`When::Wall`] that nobody could place.
    pub zone: String,
    pub cancelled: bool,
    /// Only the first date is known.
    pub repeats: bool,
    /// Set if the sender asks for an answer.
    #[serde(default)]
    pub rsvp: Option<Rsvp>,
}

/// Seconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum When {
    /// A moment, shown in the time of the reader.
    At(i64),
    /// What a clock shows somewhere, counted as if it were UTC.
    Wall(i64),
    /// A whole day, counted from its midnight in UTC.
    Day(i64),
}

/// The first event of the first part that holds one.
pub fn find(mail: &mail_parser::Message<'_>) -> Option<Invite> {
    let mut files = mail.parts().filter(|part| is_calendar(part));
    files.find_map(|part| {
        if part.decoded_len() > MOST_FILE {
            return None;
        }
        let text = match (part.kind(), charset::text(&part)) {
            (PartKind::Text | PartKind::Html, Some(text)) => text,
            _ => String::from_utf8_lossy(&part.decoded()).into_owned().into(),
        };
        let end = text.floor_char_boundary(MOST_FILE);
        read(&Calendar::read(text.get(..end)?))
    })
}

fn is_calendar(part: &MessagePart<'_>) -> bool {
    let kind = part.content_type().is_some_and(|kind| {
        let sub = kind.subtype().unwrap_or_default();
        kind.ctype().eq_ignore_ascii_case("text") && sub.eq_ignore_ascii_case("calendar")
            || sub.eq_ignore_ascii_case("ics")
    });
    let name = part.attachment_name().unwrap_or_default();
    kind || name.to_ascii_lowercase().ends_with(".ics")
}

fn read(calendar: &Calendar) -> Option<Invite> {
    let event: &Event = calendar.event.as_ref()?;
    let value = |name| event.get(name).map(|one| one.value.as_str());
    let text = |name| one_line(&unescape(value(name).unwrap_or_default()));
    let start = event.get("DTSTART")?;
    let (start, zone) = calendar.when(start)?;
    let end = event.get("DTEND").and_then(|end| calendar.when(end));
    let end = end.map(|(end, _)| end).or_else(|| {
        let seconds = duration(value("DURATION")?)?;
        start.after(seconds)
    });
    // The end of whole days is the day after the last one.
    let end = match end {
        Some(When::Day(end)) => Some(When::Day(end.saturating_sub(24 * 60 * 60))),
        end => end,
    };
    let is = |wanted: &str, found: Option<&str>| {
        found.is_some_and(|found| found.eq_ignore_ascii_case(wanted))
    };
    Some(Invite {
        title: text("SUMMARY"),
        location: text("LOCATION"),
        start,
        end: end.filter(|end| end.seconds() > start.seconds()),
        zone,
        cancelled: is("CANCEL", calendar.method.as_deref()) || is("CANCELLED", value("STATUS")),
        rsvp: rsvp(calendar, event),
        repeats: ["RRULE", "RDATE", "RECURRENCE-ID"]
            .iter()
            .any(|name| event.get(name).is_some()),
    })
}

fn rsvp(calendar: &Calendar, event: &Event) -> Option<Rsvp> {
    let value = |name| event.get(name).map(|one| one.value.as_str());
    let asked = calendar.method.as_deref()?.eq_ignore_ascii_case("REQUEST");
    let cancelled = value("STATUS").is_some_and(|one| one.eq_ignore_ascii_case("CANCELLED"));
    if !asked || cancelled || value("RECURRENCE-ID").is_some() {
        return None;
    }
    let sequence = value("SEQUENCE").unwrap_or("0");
    Rsvp::new(value("ORGANIZER")?, value("UID")?, sequence)
}

impl When {
    pub fn seconds(self) -> i64 {
        match self {
            Self::At(seconds) | Self::Wall(seconds) | Self::Day(seconds) => seconds,
        }
    }

    fn after(self, more: i64) -> Option<Self> {
        let seconds = self.seconds().checked_add(more)?;
        Some(match self {
            Self::At(_) => Self::At(seconds),
            Self::Wall(_) => Self::Wall(seconds),
            Self::Day(_) => Self::Day(seconds),
        })
    }
}

/// `P1W`, `P2D` or `PT1H30M`, in seconds.
fn duration(text: &str) -> Option<i64> {
    let text = text.strip_prefix('+').unwrap_or(text).strip_prefix('P')?;
    let mut total: i64 = 0;
    let mut number: i64 = 0;
    for c in text.chars() {
        let unit = match c {
            '0'..='9' => {
                number = number
                    .checked_mul(10)?
                    .checked_add(i64::from(c.to_digit(10)?))?;
                continue;
            }
            'T' => continue,
            'W' => 7 * 24 * 60 * 60,
            'D' => 24 * 60 * 60,
            'H' => 60 * 60,
            'M' => 60,
            'S' => 1,
            _ => return None,
        };
        total = total.checked_add(number.checked_mul(unit)?)?;
        number = 0;
    }
    Some(total)
}

/// Text values write line breaks and commas with a backslash.
fn unescape(value: &str) -> String {
    let mut text = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n' | 'N') => text.push('\n'),
                Some(other) => text.push(other),
                None => {}
            },
            c => text.push(c),
        }
    }
    text
}

#[cfg(test)]
#[path = "invite_tests.rs"]
mod tests;
