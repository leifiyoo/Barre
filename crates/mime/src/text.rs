//! Small helpers for text from strangers.

/// Longer header texts are cut. No honest subject or name comes close.
const LONGEST_LINE: usize = 1_000;

/// One line without control characters, so that a header value cannot start a
/// new line anywhere later.
pub fn one_line(text: &str) -> String {
    let mut line = String::new();
    for word in text.split(|c: char| c.is_control() || c.is_whitespace()) {
        if word.is_empty() {
            continue;
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    match line.char_indices().nth(LONGEST_LINE) {
        Some((end, _)) => {
            line.truncate(end);
            line.push('…');
            line
        }
        None => line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_stays_one_line_and_short() {
        assert_eq!(one_line(" a\r\n\tb\0c  "), "a b c");
        assert_eq!(one_line(&"ü".repeat(5_000)).chars().count(), 1_001);
    }
}
