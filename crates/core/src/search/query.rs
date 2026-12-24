use jiff::civil::Date;

/// More only cost time.
const MOST_WORDS: usize = 20;

/// What the user looks for. Everything has to be true for a message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query {
    /// Each is a word, or several that stand next to each other.
    pub words: Vec<String>,
    pub from: Vec<String>,
    pub to: Vec<String>,
    /// Only messages with attachments.
    pub attachment: bool,
    /// Not on this day any more.
    pub before: Option<Date>,
    /// On this day or later.
    pub after: Option<Date>,
}

impl Query {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Reads `from:`, `to:`, `has:attachment`, `before:` and `after:`. Anything else
/// is text to look for, also what only looks like one of them.
pub fn parse_query(text: &str) -> Query {
    let mut query = Query::default();
    let mut parts = split(text).into_iter().take(MOST_WORDS).peekable();
    while let Some(part) = parts.next() {
        let Some((name, value)) = part.split_once(':') else {
            add(&mut query.words, &part);
            continue;
        };
        let name = name.to_lowercase();
        if !["from", "to", "has", "before", "after"].contains(&name.as_str()) {
            add(&mut query.words, &part);
            continue;
        }
        // With a space after the colon, the next word is meant.
        let value = match value {
            "" => parts
                .next_if(|next| !next.contains(':'))
                .unwrap_or_default(),
            value => value.to_owned(),
        };
        let value = value.trim();
        match (name.as_str(), day(value)) {
            _ if value.is_empty() => {}
            ("from", _) => add(&mut query.from, value),
            ("to", _) => add(&mut query.to, value),
            ("before", Some(day)) => query.before = Some(day),
            ("after", Some(day)) => query.after = Some(day),
            ("has", _) if is_attachment(value) => query.attachment = true,
            _ => {
                add(&mut query.words, &name);
                add(&mut query.words, value);
            }
        }
    }
    query
}

fn is_attachment(value: &str) -> bool {
    ["attachment", "attachments"]
        .iter()
        .any(|name| value.eq_ignore_ascii_case(name))
}

/// Keeps only what has something to look for.
fn add(list: &mut Vec<String>, value: &str) {
    if value.chars().any(char::is_alphanumeric) {
        list.push(value.to_owned());
    }
}

/// At spaces, except between quotes. The quotes themselves go.
fn split(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut quoted = false;
    for letter in text.chars() {
        match letter {
            '"' | '“' | '”' | '„' => quoted = !quoted,
            letter if letter.is_whitespace() && !quoted => parts.push(std::mem::take(&mut part)),
            letter if letter.is_control() => part.push(' '),
            letter => part.push(letter),
        }
    }
    parts.push(part);
    parts.retain(|part| !part.trim().is_empty());
    parts
}

/// `2026-12-24`, or the first day of `2026-12` or `2026`.
fn day(text: &str) -> Option<Date> {
    let mut parts = text.split('-');
    let year = parts.next().filter(|year| year.len() == 4)?.parse().ok()?;
    let mut next = || parts.next().map_or(Ok(1), str::parse);
    let (month, day) = (next().ok()?, next().ok()?);
    if parts.next().is_some() {
        return None;
    }
    Date::new(year, month, day).ok()
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    fn words(all: &[&str]) -> Vec<String> {
        all.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn each_operator_is_read() {
        let query = parse_query(
            "rent FROM:mia@example.com to:\"Jon Doe\" has:attachment after:2026-03 before:2026-12-24",
        );
        assert_eq!(
            query,
            Query {
                words: words(&["rent"]),
                from: words(&["mia@example.com"]),
                to: words(&["Jon Doe"]),
                attachment: true,
                before: Some(date(2026, 12, 24)),
                after: Some(date(2026, 3, 1)),
            }
        );
        assert_eq!(parse_query("after:2026").after, Some(date(2026, 1, 1)));
    }

    #[test]
    fn a_space_after_the_colon_does_no_harm() {
        assert_eq!(parse_query("from: mia rent").from, words(&["mia"]));
        assert!(parse_query("from:").is_empty());
        assert!(parse_query("from:\"\" to:").is_empty());
    }

    #[test]
    fn what_only_looks_like_an_operator_is_text() {
        let found = |text| parse_query(text).words;
        assert_eq!(found("Re:rent 10:30"), words(&["Re:rent", "10:30"]));
        assert_eq!(found("before:soon"), words(&["before", "soon"]));
        assert_eq!(found("has:cake"), words(&["has", "cake"]));
        assert_eq!(
            found("after:2026-13-01 before:2026-1-2-3"),
            words(&["after", "2026-13-01", "before", "2026-1-2-3"])
        );
    }

    #[test]
    fn quotes_keep_words_together_and_need_no_end() {
        let found = |text| parse_query(text).words;
        assert_eq!(
            found("\"studio visit\" now"),
            words(&["studio visit", "now"])
        );
        assert_eq!(found("one \"two three"), words(&["one", "two three"]));
        assert!(parse_query(" \" - * ").is_empty());
    }

    #[test]
    fn a_very_long_search_has_an_end() {
        let query = parse_query(&"word ".repeat(10_000));
        assert_eq!(query.words.len(), MOST_WORDS);
    }
}
