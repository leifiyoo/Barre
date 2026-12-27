use barre_core::mime::{Address, is_bidi_control};
use barre_i18n::tf;

/// Reads what the user typed into "To": addresses with or without a name, with
/// commas, semicolons or line breaks between them. An entry that is no address
/// is handed back as it is.
pub fn parse_recipients(text: &str) -> Vec<Result<Address, String>> {
    split(text)
        .into_iter()
        .map(|entry| entry.trim().to_owned())
        .filter(|entry| !entry.is_empty())
        .map(|entry| parse(&entry))
        .collect()
}

/// Writes addresses so that `parse_recipients` reads the same ones back.
pub fn format_recipients(people: &[Address]) -> String {
    let all: Vec<_> = people
        .iter()
        .map(|person| match &person.name {
            Some(name) if !name.trim().is_empty() => {
                let name = name.replace(['"', '\\'], "");
                // Marks only where the name could be taken for something else.
                let plain = |c: char| c.is_alphanumeric() || " .'’-".contains(c);
                match name.chars().all(plain) {
                    true => format!("{name} <{}>", person.email),
                    false => format!("\"{name}\" <{}>", person.email),
                }
            }
            _ => person.email.clone(),
        })
        .collect();
    all.join(", ")
}

/// The entry that is being typed: where it starts, and its words.
pub(super) fn last_entry(text: &str) -> (usize, &str) {
    let (mut start, mut quoted, mut bracketed) = (0, false, false);
    for (at, c) in text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '<' if !quoted => bracketed = true,
            '>' if !quoted => bracketed = false,
            ',' | ';' if !quoted && !bracketed => start = at + 1,
            _ => {}
        }
    }
    let entry = text.get(start..).unwrap_or_default();
    let spaces = entry.len() - entry.trim_start().len();
    (start + spaces, entry.trim())
}

/// Splits at separators, but not inside quotes or angle brackets.
fn split(text: &str) -> Vec<String> {
    let mut entries = vec![String::new()];
    let (mut quoted, mut bracketed) = (false, false);
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '<' if !quoted => bracketed = true,
            '>' if !quoted => bracketed = false,
            _ => {}
        }
        let separates = matches!(c, ',' | ';') && !quoted && !bracketed;
        if separates || matches!(c, '\n' | '\r') {
            // A line break ends an entry even if a quote was left open.
            (quoted, bracketed) = (false, false);
            entries.push(String::new());
        } else if !c.is_control()
            && !is_bidi_control(c)
            && let Some(entry) = entries.last_mut()
        {
            entry.push(c);
        }
    }
    entries
}

/// What to say about an entry that is no address.
pub fn not_an_address(entry: &str) -> String {
    tf("\"{entry}\" is not a mail address.", &[("entry", entry)])
}

fn parse(entry: &str) -> Result<Address, String> {
    let error = || entry.to_owned();
    let (name, email) = match entry.split_once('<') {
        Some((name, rest)) => {
            let email = rest.trim().strip_suffix('>').ok_or_else(error)?;
            (name.trim().trim_matches('"').trim(), email.trim())
        }
        None => ("", entry),
    };
    if !is_address(email) {
        return Err(error());
    }
    Ok(Address {
        name: (!name.is_empty()).then(|| name.to_owned()),
        email: email.to_owned(),
    })
}

/// Loose on purpose: only the receiving server knows which names exist. It
/// stops typing mistakes and everything that could break out of a header or an
/// SMTP command.
pub fn is_address(email: &str) -> bool {
    let Some((local, domain)) = email.rsplit_once('@') else {
        return false;
    };
    let odd = |c: char| c.is_whitespace() || c.is_control() || r#"<>(),;:"\@[]"#.contains(c);
    let labels = || domain.split('.');
    !local.is_empty()
        && email.len() <= 254
        && !local.contains(odd)
        && !domain.contains(odd)
        && labels().count() > 1
        && labels()
            .all(|label| !label.is_empty() && !label.starts_with('-') && !label.ends_with('-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(name: Option<&str>, email: &str) -> Address {
        Address {
            name: name.map(str::to_owned),
            email: email.into(),
        }
    }

    #[test]
    fn a_comma_inside_a_name_does_not_split() {
        assert_eq!(
            parse_recipients(r#"a@x.com, "Berger, Mia" <m@x.com>"#),
            [
                Ok(person(None, "a@x.com")),
                Ok(person(Some("Berger, Mia"), "m@x.com"))
            ]
        );
    }

    #[test]
    fn the_last_entry_is_the_one_being_typed() {
        assert_eq!(last_entry("mia"), (0, "mia"));
        assert_eq!(last_entry("ü@x.com;  Mi a "), (11, "Mi a"));
        assert_eq!(last_entry("a@x.com, "), (9, ""));
        assert_eq!(last_entry("\"Berger, M"), (0, "\"Berger, M"));
    }

    #[test]
    fn other_separators_and_empty_places_are_fine() {
        let found = parse_recipients(" a@x.com;; b@x.com\r\n Mia <c@x.com> , ");
        let emails: Vec<_> = found.into_iter().map(|one| one.unwrap().email).collect();
        assert_eq!(emails, ["a@x.com", "b@x.com", "c@x.com"]);
        assert!(parse_recipients("  ").is_empty());
    }

    #[test]
    fn a_word_that_is_no_address_is_named() {
        let found = parse_recipients("a@x.com, mia");
        assert_eq!(found[1], Err("mia".into()));
        for wrong in [
            "@x.com",
            "a@",
            "a@x",
            "a@.com",
            "a@x..com",
            "a b@x.com",
            "Mia <a@x.com",
            "a@b@x.com",
            "a@-x.com",
            "a@x.com>",
            "<>",
            "a@x.com (Mia)",
        ] {
            assert!(parse_recipients(wrong)[0].is_err(), "{wrong}");
        }
    }

    #[test]
    fn nothing_breaks_out_into_another_header() {
        for text in ["a@x.com\r\nBcc: b@x.com", "\"a\r\nBcc: x\" <a@x.com>"] {
            for one in parse_recipients(text).into_iter().flatten() {
                assert!(!one.email.contains(['\r', '\n', ' ']));
                assert!(!one.name.unwrap_or_default().contains(['\r', '\n']));
            }
        }
    }

    #[test]
    fn written_addresses_are_read_back() {
        let people = [
            person(Some("Berger, Mia"), "m@x.com"),
            person(None, "jürgen@müller.example"),
        ];
        let read: Vec<_> = parse_recipients(&format_recipients(&people))
            .into_iter()
            .map(Result::unwrap)
            .collect();
        assert_eq!(read, people);
    }
}
