//! Cuts a text into the words to check.

use std::ops::Range;

/// The words of `text`. Addresses, links, numbers and single letters are left
/// out.
pub fn in_text(text: &str) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    for chunk in text.split_whitespace() {
        let skipped = chunk.contains(['@', '/', '\\', '_'])
            || chunk.starts_with("www.")
            || chunk.chars().any(|one| one.is_ascii_digit());
        if skipped {
            continue;
        }
        // Where the chunk lies in the text, which it is a part of.
        let from = chunk.as_ptr().addr() - text.as_ptr().addr();
        let parts = chunk.split(|one: char| !one.is_alphabetic() && !"'’".contains(one));
        for part in parts {
            let word = part.trim_matches(['\'', '’']);
            if word.chars().nth(1).is_some() {
                let start = from + (word.as_ptr().addr() - chunk.as_ptr().addr());
                words.push(start..start + word.len());
            }
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_and_addresses_are_no_words() {
        let text = "„Grüße“, z.B. 'so' (E-Mail) a1 me@host.de";
        let words: Vec<_> = in_text(text)
            .into_iter()
            .map(|range| text.get(range).unwrap())
            .collect();
        assert_eq!(words, ["Grüße", "so", "Mail"]);
    }
}
