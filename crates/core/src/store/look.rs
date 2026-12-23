use unicode_normalization::UnicodeNormalization;
use unicode_security::skeleton;

/// Two texts that look the same on screen compare as equal: no case, no spaces,
/// nothing invisible, and letters of other alphabets by their shape.
pub(super) fn look(text: &str) -> String {
    // Twice, because a capital can look like a letter that its small one does not.
    let text: String = text.nfkc().collect();
    let small: String = skeleton(&text).flat_map(char::to_lowercase).collect();
    skeleton(&small)
        .flat_map(char::to_lowercase)
        // Letters by the book, but they show nothing.
        .filter(|c| c.is_alphanumeric() && !matches!(c, '\u{115F}' | '\u{1160}'))
        // A capital I and a small L are the same line.
        .map(|c| if c == 'i' { 'l' } else { c })
        .collect()
}

/// The looks of all addresses in a name, such as "Mia <mia@example.com>".
pub(super) fn addresses_in(name: &str) -> Vec<String> {
    let name: String = name.nfkc().collect();
    name.split(|c: char| c.is_whitespace() || "<>()[]\"',;:".contains(c))
        .filter(|word| word.contains('@'))
        .map(look)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_look_the_same_are_the_same() {
        for name in [
            "mia  berger",
            "M\u{200B}ia Berger",
            "M\u{3164}ia Berger",
            "Ｍia Berger",
            "М\u{456}\u{430} Berger",
            "MIA BERGER",
        ] {
            assert_eq!(look(name), look("Mia Berger"), "{name:?}");
        }
        assert_eq!(look("Zoe\u{308}"), look("ZOË"));
        assert_eq!(look("PayPaI"), look("PayPal"));
        assert_ne!(look("Mia Berger"), look("Mia Burger"));
        assert_ne!(look("王芳"), look("李娜"));
    }

    #[test]
    fn addresses_are_found_inside_a_name() {
        let expected = [look("mia@example.com")];
        for name in [
            "mia@example.com",
            "Mia <mia@example.com>",
            "\"mia＠example.com\"",
        ] {
            assert_eq!(addresses_in(name), expected, "{name}");
        }
        assert!(addresses_in("Mia").is_empty());
    }
}
