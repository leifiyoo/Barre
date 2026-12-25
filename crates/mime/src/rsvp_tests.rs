use super::*;
use crate::{Address, Draft, ParseOptions, build, parse};

fn invite(method: &str, organizer: &str, more: &str) -> Option<Rsvp> {
    let mail = format!(
        "From: a@example.com\r\nContent-Type: text/calendar; charset=utf-8\r\n\r\n\
         BEGIN:VCALENDAR\r\nMETHOD:{method}\r\nBEGIN:VEVENT\r\nUID:x1\r\nSEQUENCE:2\r\n\
         {organizer}\r\nDTSTART:20261231T140000Z\r\n{more}END:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let parsed = parse(mail.as_bytes(), &ParseOptions::default()).unwrap();
    parsed.invite.unwrap().rsvp
}

#[test]
fn only_a_request_of_an_organizer_can_be_answered() {
    let organizer = "ORGANIZER;CN=Mia:MAILTO:mia@example.com";
    let found = invite("REQUEST", organizer, "").unwrap();
    assert_eq!(found.organizer, "mia@example.com");
    assert_eq!((found.uid.as_str(), found.sequence), ("x1", 2));
    assert_eq!(invite("PUBLISH", organizer, ""), None);
    assert_eq!(invite("CANCEL", organizer, ""), None);
    assert_eq!(invite("REQUEST", "X:1", ""), None);
    for bad in [
        "ORGANIZER:http://x@y",
        "ORGANIZER:mailto:a b@c.d",
        "ORGANIZER:mailto:a@b@c",
    ] {
        assert_eq!(invite("REQUEST", bad, ""), None, "{bad}");
    }
    // One date of a series needs its own name, which Barre does not repeat.
    let one = "RECURRENCE-ID:20261231T140000Z\r\n";
    assert_eq!(invite("REQUEST", organizer, one), None);
}

#[test]
fn the_answer_goes_out_as_a_calendar_reply() {
    let rsvp = Rsvp::new("mailto:mia@example.com", &"u".repeat(100), "0").unwrap();
    let title = "Lunch, then; talk\r\nMETHOD:CANCEL";
    let file = reply_file(&rsvp, "me@example.com\r\nX:1", Answer::Decline, title, 0);
    let text = String::from_utf8(file.bytes.clone()).unwrap();
    assert!(
        text.contains("PARTSTAT=DECLINED:mailto:me@example.comX:1"),
        "{text}"
    );
    assert!(
        text.contains("SUMMARY:Lunch\\, then\\; talkMETHOD:CANCEL"),
        "{text}"
    );
    assert!(text.lines().all(|line| line.len() <= 75));
    let address = |email: &str| Address {
        name: None,
        email: email.into(),
    };
    let draft = Draft {
        from: address("me@example.com"),
        to: vec![address("mia@example.com")],
        subject: "Declined".into(),
        text: "No.".into(),
        files: vec![file],
        ..Draft::default()
    };
    let raw = String::from_utf8(build(&draft).unwrap()).unwrap();
    assert!(raw.contains("text/calendar; method=REPLY"), "{raw}");
}
