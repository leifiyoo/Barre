//! The spell checkers of Windows and macOS count in UTF-16, Rust in bytes.

use std::ops::Range;

/// `found` is (start, length), in order and without overlaps.
pub fn byte_ranges(text: &str, found: &[(usize, usize)]) -> Vec<Range<usize>> {
    let mut chars = text.char_indices();
    let (mut units, mut byte) = (0, 0);
    let mut byte_at = |unit: usize| {
        while units < unit {
            let Some((at, char)) = chars.next() else {
                break;
            };
            units += char.len_utf16();
            byte = at + char.len_utf8();
        }
        byte
    };
    found
        .iter()
        .map(|&(start, length)| byte_at(start)..byte_at(start.saturating_add(length)))
        .filter(|range| !range.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umlauts_and_emoji_keep_the_ranges_right() {
        // "Grüße 🎉 fehlr": 6 units for the first word and space, 2 for the emoji.
        let text = "Grüße 🎉 fehlr";
        let ranges = byte_ranges(text, &[(0, 5), (9, 5)]);
        let words: Vec<_> = ranges.iter().map(|range| text.get(range.clone())).collect();
        assert_eq!(words, [Some("Grüße"), Some("fehlr")]);
    }

    #[test]
    fn a_range_behind_the_end_is_no_word() {
        assert!(byte_ranges("ab", &[(5, 3)]).is_empty());
    }
}
