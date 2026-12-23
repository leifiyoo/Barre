/// Turns what the user typed into a query: every word has to be there, and the
/// last letters of each may be missing. `None` without any word.
///
/// Each word stands between quotes. Otherwise `AND`, `*` or `-` would be read
/// as operators, or be an error.
pub(super) fn words_of(text: &str) -> Option<String> {
    const MOST_WORDS: usize = 20;
    let words = text.split(|c: char| !c.is_alphanumeric());
    let words = words.filter(|word| !word.is_empty()).take(MOST_WORDS);
    let words: Vec<_> = words.map(|word| format!("\"{word}\"*")).collect();
    (!words.is_empty()).then(|| words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operators_are_only_words() {
        assert_eq!(
            words_of("rent AND \"May\"*").as_deref(),
            Some("\"rent\"* \"AND\"* \"May\"*")
        );
        assert_eq!(
            words_of("mia@example.com").as_deref(),
            Some("\"mia\"* \"example\"* \"com\"*")
        );
        assert_eq!(words_of(" \" - "), None);
    }
}
