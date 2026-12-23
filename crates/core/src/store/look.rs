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

/// Whether a name shows an address that is not the one behind it, such as
/// "mia@example.com" before `x@evil.example`.
pub(super) fn shows_other_address(name: &str, address: &str) -> bool {
    let name = name.nfkc().collect::<String>().replace('。', ".");
    let shape: String = name.chars().filter(|c| !c.is_whitespace()).collect();
    let shape: String = skeleton(&shape).collect();
    let mut hosts = shape.split('@').skip(1);
    // "Luca @ Notion" is no address.
    if !hosts.any(|host| host.contains('.')) {
        return false;
    }
    let address: String = address.nfkc().flat_map(char::to_lowercase).collect();
    let words = name.split(|c: char| c.is_whitespace() || "<>()[]\"',;:".contains(c));
    let mut shown = words.filter(|word| skeleton(word).any(|c| c == '@'));
    // Exactly the real one, and only that.
    let real = shown
        .next()
        .is_some_and(|word| word.to_lowercase() == address);
    !real || shown.next().is_some()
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
    fn an_address_in_a_name_has_to_be_the_real_one() {
        let real = "mia@example.com";
        for name in [
            "mia@example.com",
            "Mia <mia@example.com>",
            "Mia",
            "Mia @ Work",
        ] {
            assert!(!shows_other_address(name, real), "{name}");
        }
        let others = [
            "b@bank.example",
            "b＠bank.example",
            "b @ bank.example (Mia)",
        ];
        assert!(shows_other_address("mia@example.com", "e@xample.com"));
        // Letters that look like a dot.
        for dot in ['\u{A4F8}', '\u{660}', '。', '｡'] {
            assert!(shows_other_address(&format!("b@bank{dot}example"), real));
        }
        for name in others.into_iter().chain(["mia@example.com b@bank.example"]) {
            assert!(shows_other_address(name, real), "{name}");
        }
    }
}
