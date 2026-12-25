//! Answers to invitations (iMIP, RFC 6047): a small calendar file that goes
//! back to who invited.

#[cfg(test)]
#[path = "rsvp_tests.rs"]
mod tests;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::DraftFile;

/// The content type of the answer. Calendars need the method on it.
pub(crate) const REPLY_KIND: &str = "text/calendar; method=REPLY";

/// Longer names are no real ones.
const LONGEST: usize = 500;

/// What an answer has to repeat from the invitation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rsvp {
    /// Where the answer goes.
    pub organizer: String,
    uid: String,
    sequence: u32,
}

impl Rsvp {
    /// `None` if the values can not be answered.
    pub fn new(organizer: &str, uid: &str, sequence: &str) -> Option<Self> {
        // `mailto:`, in any case.
        let (scheme, address) = organizer.split_once(':')?;
        let fine = scheme.eq_ignore_ascii_case("mailto")
            && address.len() <= LONGEST
            && address.split_once('@').is_some_and(|(name, site)| {
                !name.is_empty() && !site.is_empty() && !site.contains('@')
            })
            && !address
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || "<>,;:\"".contains(c));
        let uid = uid.trim();
        let uid_fine =
            !uid.is_empty() && uid.len() <= LONGEST && !uid.chars().any(char::is_control);
        (fine && uid_fine).then(|| Self {
            organizer: address.to_owned(),
            uid: uid.to_owned(),
            sequence: sequence.trim().parse().unwrap_or(0),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Accept,
    Maybe,
    Decline,
}

impl Answer {
    fn status(self) -> &'static str {
        match self {
            Self::Accept => "ACCEPTED",
            Self::Maybe => "TENTATIVE",
            Self::Decline => "DECLINED",
        }
    }

    /// What the answer is called, as in a subject line.
    pub fn word(self) -> &'static str {
        match self {
            Self::Accept => "Accepted",
            Self::Maybe => "Tentative",
            Self::Decline => "Declined",
        }
    }
}

/// The file that tells the organizer. `attendee` is the user's own address.
pub fn reply_file(rsvp: &Rsvp, attendee: &str, answer: Answer, title: &str, now: i64) -> DraftFile {
    let stamp = Timestamp::from_second(now).unwrap_or(Timestamp::UNIX_EPOCH);
    let lines = [
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".into(),
        "PRODID:-//Barre//Mail//EN".into(),
        "METHOD:REPLY".into(),
        "BEGIN:VEVENT".into(),
        format!("UID:{}", rsvp.uid),
        format!("SEQUENCE:{}", rsvp.sequence),
        format!("DTSTAMP:{}", stamp.strftime("%Y%m%dT%H%M%SZ")),
        format!("ORGANIZER:mailto:{}", rsvp.organizer),
        format!(
            "ATTENDEE;PARTSTAT={}:mailto:{}",
            answer.status(),
            one_line(attendee)
        ),
        format!("SUMMARY:{}", escape(title)),
        "END:VEVENT".into(),
        "END:VCALENDAR".into(),
    ];
    let mut text = String::new();
    for line in lines {
        fold(&line, &mut text);
    }
    DraftFile {
        name: "reply.ics".into(),
        mime: REPLY_KIND.into(),
        bytes: text.into_bytes(),
    }
}

fn one_line(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

fn escape(text: &str) -> String {
    let text = one_line(text);
    let text = text.replace('\\', "\\\\").replace(';', "\\;");
    text.replace(',', "\\,")
}

/// Lines have at most 75 bytes, further ones start with a space.
fn fold(line: &str, into: &mut String) {
    let mut length = 0;
    for c in line.chars() {
        if length + c.len_utf8() > 75 {
            into.push_str("\r\n ");
            length = 1;
        }
        length += c.len_utf8();
        into.push(c);
    }
    into.push_str("\r\n");
}
