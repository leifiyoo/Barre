use super::*;
use crate::{ParseOptions, parse};

/// 14:00 on 31 December 2026 in UTC.
const NOON: i64 = 1_798_725_600;
const HOUR: i64 = 60 * 60;

fn invite(calendar: &str) -> Option<Invite> {
    let mail = format!(
        "From: a@example.com\r\nContent-Type: text/calendar; charset=utf-8\r\n\r\n{calendar}"
    );
    parse(mail.as_bytes(), &ParseOptions::default())
        .unwrap()
        .invite
}

fn event(lines: &str) -> String {
    format!("BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\n{lines}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n")
}

#[test]
fn title_time_and_place_are_read() {
    let found = invite(&event(
        "SUMMARY:Studio\\, visit\\nand lunch with a very lo\r\n ng name\r\n\
         LOCATION;LANGUAGE=en:Room 2\r\nDTSTART:20261231T140000Z\r\n\
         DTEND:20261231T153000Z\r\nBEGIN:VALARM\r\nSUMMARY:Alarm\r\nEND:VALARM",
    ))
    .unwrap();
    assert_eq!(found.title, "Studio, visit and lunch with a very long name");
    assert_eq!(found.location, "Room 2");
    assert_eq!(found.start, When::At(NOON));
    assert_eq!(found.end, Some(When::At(NOON + HOUR + HOUR / 2)));
    assert!(!found.cancelled && !found.repeats);
}

#[test]
fn a_known_zone_and_a_zone_of_the_file_give_the_same_moment() {
    let google = invite(&event("DTSTART;TZID=Europe/Berlin:20261231T150000")).unwrap();
    assert_eq!(google.start, When::At(NOON));
    let outlook = "BEGIN:VCALENDAR\nMETHOD:REQUEST\nBEGIN:VTIMEZONE\n\
        TZID:W. Europe Standard Time\nBEGIN:STANDARD\nDTSTART:16010101T030000\n\
        TZOFFSETTO:+0100\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10\nEND:STANDARD\n\
        BEGIN:DAYLIGHT\nDTSTART:16010101T020000\nTZOFFSETTO:+0200\n\
        RRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=3\nEND:DAYLIGHT\nEND:VTIMEZONE\n\
        BEGIN:VEVENT\nDTSTART;TZID=\"W. Europe Standard Time\":20261231T150000\n\
        DURATION:PT1H\nEND:VEVENT\nEND:VCALENDAR\n";
    let found = invite(outlook).unwrap();
    assert_eq!(found.start, When::At(NOON));
    assert_eq!(found.end, Some(When::At(NOON + HOUR)));
    // In summer the clock is one hour further.
    let summer = invite(&outlook.replace("20261231", "20260701")).unwrap();
    let berlin = invite(&event("DTSTART;TZID=Europe/Berlin:20260701T150000")).unwrap();
    assert_eq!(summer.start, berlin.start);
}

#[test]
fn a_time_in_an_unknown_zone_stays_as_written() {
    let found = invite(&event("DTSTART;TZID=Mars/Base:20261231T140000")).unwrap();
    assert_eq!(found.start, When::Wall(NOON));
    assert_eq!(found.zone, "Mars/Base");
}

#[test]
fn whole_days_end_on_the_last_one() {
    let found = invite(&event(
        "DTSTART;VALUE=DATE:20261231\r\nDTEND;VALUE=DATE:20270103\r\nRRULE:FREQ=YEARLY",
    ))
    .unwrap();
    let midnight = NOON - 14 * HOUR;
    assert_eq!(found.start, When::Day(midnight));
    assert_eq!(found.end, Some(When::Day(midnight + 48 * HOUR)));
    assert!(found.repeats);
}

#[test]
fn a_cancelled_one_says_so() {
    let status = invite(&event("DTSTART:20261231T140000Z\r\nSTATUS:CANCELLED"));
    assert!(status.unwrap().cancelled);
    let method = event("DTSTART:20261231T140000Z");
    let method = method.replace("BEGIN:VEVENT", "METHOD:CANCEL\r\nBEGIN:VEVENT");
    assert!(invite(&method).unwrap().cancelled);
}

#[test]
fn a_hostile_file_gives_nothing_or_clean_text() {
    for lines in [
        "",
        "DTSTART:",
        "DTSTART:99999999T999999Z",
        "DTSTART:2026ü231T14000Z",
        "DTSTART:20261231T140000Z\r\nDTEND:00000000",
        "DTSTART;TZID=\"x:20261231T140000",
    ] {
        let found = invite(&event(lines));
        assert!(found.is_none_or(|found| found.end.is_none()), "{lines}");
    }
    assert_eq!(invite("END:VEVENT\nBEGIN:VEVENT"), None);
    let many = "BEGIN:VEVENT\n".repeat(100_000);
    assert_eq!(invite(&many), None);
    let found = invite(&event(&format!(
        "DTSTART:20261231T140000Z\r\nDURATION:P99999999999999999999D\r\n\
         SUMMARY:a\u{202E}b{}",
        "x".repeat(5_000)
    )))
    .unwrap();
    assert!(found.title.starts_with("abx") && found.title.chars().count() <= 1_001);
    assert_eq!(found.end, None);
}

#[test]
fn an_attached_file_is_found_by_its_name() {
    let mail = "Content-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\n\r\nHello\r\n--b\r\n\
        Content-Type: application/octet-stream\r\n\
        Content-Disposition: attachment; filename=Meeting.ICS\r\n\r\n\
        BEGIN:VEVENT\r\nDTSTART:20261231T140000Z\r\nEND:VEVENT\r\n--b--\r\n";
    let message = parse(mail.as_bytes(), &ParseOptions::default()).unwrap();
    assert_eq!(message.invite.map(|one| one.start), Some(When::At(NOON)));
}

#[test]
fn only_a_real_leap_second_rounds_down() {
    let last = invite(&event("DTSTART:20261231T235959Z")).unwrap();
    let leap = invite(&event("DTSTART:20261231T235960Z")).unwrap();
    assert_eq!(last.start, leap.start);
    assert_eq!(invite(&event("DTSTART:20261231T235961Z")), None);
}

#[test]
fn an_oversized_calendar_stays_an_attachment_not_a_partial_invitation() {
    let mut calendar = event("DTSTART:20261231T140000Z");
    calendar.push_str(&" ".repeat(MOST_FILE));
    assert_eq!(invite(&calendar), None);
}
