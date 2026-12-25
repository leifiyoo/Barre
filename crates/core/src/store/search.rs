use barre_mime::Headers;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use super::line::start;
use crate::search::Query;

/// Hundreds of recipients would only make the search slow.
const LONGEST_RECIPIENTS: usize = 2_000;

/// The subject alone. It also counts for what only the server found.
pub(super) fn subject_of(query: &Query) -> Option<String> {
    let all = query.subject.iter().filter_map(|text| phrase(text));
    let all: Vec<_> = all.map(|text| format!("subject : {text}")).collect();
    (!all.is_empty()).then(|| all.join(" AND "))
}

/// The query for SQLite: everything has to be there, and the last letters of
/// each may be missing. `None` without any text.
///
/// Each text stands between quotes. Otherwise `AND`, `*` or `-` would be read as
/// operators, or be an error.
pub(super) fn match_of(query: &Query) -> Option<String> {
    let all = [
        ("", &query.words),
        ("sender : ", &query.from),
        ("recipients : ", &query.to),
    ];
    let all = all
        .into_iter()
        .flat_map(|(column, texts)| texts.iter().map(move |text| (column, text)));
    let all: Vec<_> = all
        .filter_map(|(column, text)| Some(format!("{column}{}", phrase(text)?)))
        .collect();
    (!all.is_empty()).then(|| all.join(" AND "))
}

fn phrase(text: &str) -> Option<String> {
    let words = text.split(|c: char| !c.is_alphanumeric());
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    (!words.is_empty()).then(|| format!("\"{}\"*", words.join(" ")))
}

/// When a day starts here, in seconds since 1970.
pub(super) fn start_of(day: Date) -> Option<i64> {
    let start = day.to_zoned_datetime(TimeZone::system()).ok()?;
    Some(start.timestamp().as_second())
}

/// The recipients as the search knows them.
pub(super) fn recipients_of(headers: &Headers) -> String {
    let all = headers.to.iter().chain(&headers.cc).chain(&headers.bcc);
    let mut text = String::new();
    for one in all {
        if text.len() > LONGEST_RECIPIENTS {
            break;
        }
        text.push_str(one.name.as_deref().unwrap_or_default());
        text.push(' ');
        text.push_str(&one.email);
        text.push(' ');
    }
    start(text.trim_end(), LONGEST_RECIPIENTS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::parse_query;

    #[test]
    fn operators_of_the_database_are_only_words() {
        let made = |text| match_of(&parse_query(text));
        assert_eq!(
            made("rent AND May* NEAR(a)").as_deref(),
            Some("\"rent\"* AND \"AND\"* AND \"May\"* AND \"NEAR a\"*")
        );
        assert_eq!(
            made("from:mia@example.com to:jon sender:x").as_deref(),
            Some("\"sender x\"* AND sender : \"mia example com\"* AND recipients : \"jon\"*")
        );
        assert_eq!(made(" \" - "), None);
        assert_eq!(made("has:attachment"), None);
    }
}
