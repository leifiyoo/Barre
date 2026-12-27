//! Which passphrases are too easy to guess. The key of the database hangs on it, and
//! whoever copies the files can try as long as they like.
use barre_i18n::{t, tf};

/// Shorter ones fall to guessing, even with Argon2.
const SHORTEST: usize = 12;
/// Digits and signs say less than letters.
const SHORTEST_WITHOUT_LETTERS: usize = 16;
/// Fewer are one or two keys pressed again and again.
const FEWEST_SIGNS: usize = 5;

/// Keys and letters in the order in which people walk along them.
const ROWS: [&str; 4] = [
    "abcdefghijklmnopqrstuvwxyz",
    "123456789012345678901234567890",
    "qwertyuiopasdfghjklzxcvbnm",
    "qwertzuiopasdfghjklyxcvbnm",
];

/// Words that are tried first. Digits and signs around them do not help.
const COMMON: [&str; 13] = [
    "admin",
    "barre",
    "hallo",
    "ichliebedich",
    "iloveyou",
    "letmein",
    "password",
    "passwort",
    "qwerty",
    "qwertz",
    "sommer",
    "welcome",
    "willkommen",
];

/// What is wrong with a new passphrase, as a sentence.
pub fn weakness(passphrase: &str) -> Option<String> {
    let signs: Vec<char> = passphrase.chars().flat_map(char::to_lowercase).collect();
    let length = passphrase.chars().count();
    if length < SHORTEST {
        return Some(tf(
            "Use at least {n} characters. A few words work well.",
            &[("n", &SHORTEST.to_string())],
        ));
    }
    if length < SHORTEST_WITHOUT_LETTERS && !signs.iter().any(|sign| sign.is_alphabetic()) {
        return Some(t("Use letters, not only digits and signs.").into());
    }
    let mut different = signs.clone();
    different.sort_unstable();
    different.dedup();
    let word: String = signs.iter().collect();
    let word = word.trim_matches(|sign: char| !sign.is_alphabetic());
    let easy = different.len() < FEWEST_SIGNS
        || repeats(&signs)
        || walks_along(&signs)
        || COMMON.contains(&word);
    easy.then(|| t("This is too easy to guess. Try a few words.").into())
}

/// One part again and again, such as `secretsecret`.
fn repeats(signs: &[char]) -> bool {
    let again = |part| {
        signs
            .iter()
            .zip(signs.iter().skip(part))
            .all(|(a, b)| a == b)
    };
    (1..=signs.len() / 2).any(|part| signs.len().is_multiple_of(part) && again(part))
}

/// All of it in one row, forward or backward.
fn walks_along(signs: &[char]) -> bool {
    let forward: String = signs.iter().collect();
    let backward: String = signs.iter().rev().collect();
    ROWS.iter()
        .any(|row| row.contains(&forward) || row.contains(&backward))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_passphrases_are_refused() {
        for easy in [
            "",
            "12345678",
            "199012311985",
            "aaaaaaaaaaaa",
            "abababababab",
            "horsehorsehorse",
            "abcdefghijkl",
            "qwertzuiopas",
            "lkjhgfdsapoi",
            "Password1234",
            "passwort2026!",
            "!!!!2026????",
            // Eight letters, not sixteen bytes.
            "üöäßüöäß",
        ] {
            assert!(weakness(easy).is_some(), "{easy}");
        }
    }

    #[test]
    fn a_few_words_are_enough() {
        for fine in [
            "grüße an alle",
            "correct horse battery staple",
            "Tr0ub4dor&3xyz",
            "3141592653589793",
            "my password is long",
        ] {
            assert_eq!(weakness(fine), None, "{fine}");
        }
    }
}
