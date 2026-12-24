//! Links that start a mail. A web page or a sender wrote them.

use url::Url;

use crate::Address;
use crate::name::is_bidi_control;
use crate::text::one_line;

const LONGEST: usize = 32 * 1024;
const MOST_PEOPLE: usize = 100;

/// What a link may put into a new mail. Everything else in it is ignored, above
/// all hidden recipients and files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mailto {
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub subject: String,
    pub text: String,
}

/// `None` if it is no such link.
pub fn mailto(link: &str) -> Option<Mailto> {
    if link.len() > LONGEST {
        return None;
    }
    let url = Url::parse(link).ok()?;
    if url.scheme() != "mailto" {
        return None;
    }
    let mut mail = Mailto {
        to: people(&decoded(url.path())),
        ..Mailto::default()
    };
    for pair in url.query().unwrap_or_default().split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = decoded(value);
        match key.to_ascii_lowercase().as_str() {
            "to" => mail.to.extend(people(&value)),
            "cc" => mail.cc.extend(people(&value)),
            "subject" => mail.subject = one_line(&value),
            "body" => mail.text = text(&value),
            _ => {}
        }
    }
    mail.to.truncate(MOST_PEOPLE);
    mail.cc.truncate(MOST_PEOPLE);
    Some(mail)
}

/// A plus is a plus here. Only forms use it for a space.
fn decoded(value: &str) -> String {
    let value = value.replace('+', "%2B").replace('&', "%26");
    let mut pairs = url::form_urlencoded::parse(value.as_bytes());
    // An equals sign splits it, though it belongs to the value.
    pairs
        .next()
        .map_or_else(String::new, |(start, rest)| match value.contains('=') {
            true => format!("{start}={rest}"),
            false => start.into_owned(),
        })
}

fn people(list: &str) -> Vec<Address> {
    let odd = |c: char| c.is_whitespace() || c.is_control() || is_bidi_control(c);
    let addresses = list.split(',').map(str::trim);
    addresses
        .filter(|one| one.contains('@') && !one.contains(odd))
        .map(|email| Address {
            name: None,
            email: email.to_owned(),
        })
        .collect()
}

fn text(value: &str) -> String {
    let lines = value.replace("\r\n", "\n").replace('\r', "\n");
    let hidden = |c: char| (c.is_control() && !matches!(c, '\n' | '\t')) || is_bidi_control(c);
    lines.replace(hidden, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emails(people: &[Address]) -> Vec<&str> {
        people.iter().map(|one| one.email.as_str()).collect()
    }

    #[test]
    fn it_reads_people_subject_and_text() {
        let mail = mailto(
            "MAILTO:mia@example.com,jon%2Bwork@example.com?to=ada@example.com&CC=bo@example.com\
             &subject=1+1%20%3D%202&body=Hi%0D%0Athere=you%26me",
        )
        .unwrap();
        let to = ["mia@example.com", "jon+work@example.com", "ada@example.com"];
        assert_eq!(emails(&mail.to), to);
        assert_eq!(emails(&mail.cc), ["bo@example.com"]);
        assert_eq!(mail.subject, "1+1 = 2");
        assert_eq!(mail.text, "Hi\nthere=you&me");
        assert_eq!(mailto("mailto:").unwrap(), Mailto::default());
    }

    #[test]
    fn nothing_else_gets_into_the_mail() {
        let mail = mailto(
            "mailto:a@b.example?bcc=spy@x.example&attach=C:%5Csecret.txt&attachment=a&from=c@d.example\
             &subject=a%0D%0ABcc:%20spy@x.example&body=a%00b%E2%80%AEc&x",
        )
        .unwrap();
        assert_eq!(emails(&mail.to), ["a@b.example"]);
        assert!(mail.cc.is_empty());
        assert!(!mail.subject.contains(['\r', '\n']));
        assert_eq!(mail.text, "abc");
        let odd = mailto("mailto:a%0D%0Abcc:x@y.example,nobody,ok@z.example").unwrap();
        assert_eq!(emails(&odd.to), ["ok@z.example"]);
    }

    #[test]
    fn other_addresses_are_none() {
        let long = format!("mailto:a@b.example?body={}", "a".repeat(LONGEST));
        for bad in [
            "",
            "a@b.example",
            "https://example.com",
            "file:///c:/a",
            &long,
        ] {
            assert_eq!(mailto(bad), None);
        }
        let many = format!("mailto:{}", "a@b.example,".repeat(500));
        assert_eq!(mailto(&many).unwrap().to.len(), MOST_PEOPLE);
    }
}
