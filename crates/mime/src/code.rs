//! Finds the code that a mail sends for signing in, so that one click copies it.
//!
//! It only answers if the mail speaks of signing in and a number stands next to a
//! word for "code". A wrong button is worse than none: discount codes and order
//! numbers look much the same.

/// Codes stand at the top. The rest of a long mail is not worth its time.
const MOST_LETTERS: usize = 6_000;
/// How far below the word the code may stand.
const BELOW: usize = 3;
/// A code below the word stands alone or in a short line. Long lines are text.
const SHORT: usize = 40;

/// One of these has to be in the mail.
const SIGN_IN: [&str; 25] = [
    "sign in",
    "sign-in",
    "signin",
    "log in",
    "log-in",
    "login",
    "verif",
    "security",
    "authenticat",
    "one-time",
    "one time",
    "password",
    "passcode",
    "confirm",
    "2fa",
    "anmeld",
    "einlogg",
    "bestätig",
    "sicherheit",
    "verifizier",
    "einmal",
    "passwort",
    "identit",
    "access",
    "zugang",
];

/// Words that end in "code" but are not for signing in.
const OTHER: [&str; 14] = [
    "zip",
    "post",
    "postal",
    "promo",
    "discount",
    "coupon",
    "voucher",
    "gift",
    "gutschein",
    "rabatt",
    "aktions",
    "vorteils",
    "qr",
    "bar",
];

/// The code to sign in with, without spaces.
pub fn login_code(subject: &str, text: &str) -> Option<String> {
    let text: String = text.chars().take(MOST_LETTERS).collect();
    let subject: String = subject.chars().take(MOST_LETTERS).collect();
    let all = format!("{subject}\n{text}").to_lowercase();
    if !SIGN_IN.iter().any(|word| all.contains(word)) {
        return None;
    }
    let lines: Vec<&str> = std::iter::once(subject.as_str())
        .chain(text.lines())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    lines.iter().enumerate().find_map(|(at, line)| {
        let end = key_end(line)?;
        // After the word, before it ("123456 is your code"), then below it.
        let after = line.get(end..).and_then(first_code);
        after
            .or_else(|| line.get(..end).and_then(first_code))
            .or_else(|| {
                let below = lines.iter().skip(at + 1).take(BELOW);
                below
                    .filter(|line| line.chars().count() <= SHORT)
                    .find_map(|line| first_code(line))
            })
    })
}

/// Where the first word for "code" in the line ends.
fn key_end(line: &str) -> Option<usize> {
    let mut before = "";
    let mut start = 0;
    let breaks = |c: char| !c.is_alphanumeric();
    for piece in line.split_inclusive(breaks) {
        let word = piece.trim_end_matches(breaks);
        start += piece.len();
        if word.is_empty() {
            continue;
        }
        if is_key(&word.to_lowercase(), &before.to_lowercase()) {
            return Some(start - piece.len() + word.len());
        }
        before = word;
    }
    None
}

fn is_key(word: &str, before: &str) -> bool {
    if ["otp", "pin", "einmalkennwort", "einmalpasswort"].contains(&word) {
        return true;
    }
    let Some(kind) = ["code", "codes", "código", "codice"]
        .iter()
        .find_map(|end| word.strip_suffix(end))
    else {
        return false;
    };
    // "promo code" and "Gutscheincode" alike.
    let kind = if kind.is_empty() { before } else { kind };
    !OTHER
        .iter()
        .any(|other| kind.trim_end_matches('-') == *other)
}

/// The first thing in `text` that looks like a code.
fn first_code(text: &str) -> Option<String> {
    let words: Vec<&str> = text
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .collect();
    let mut at = 0;
    while let Some(word) = words.get(at) {
        let next = words.get(at + 1).copied().unwrap_or_default();
        // "123 456" is one code.
        if word.len() == 3 && next.len() == 3 && digits(word) && digits(next) {
            let third = words.get(at + 2).copied().unwrap_or_default();
            if !(digits(third) && !third.is_empty()) {
                return Some(format!("{word}{next}"));
            }
            // A phone number.
            at += 3;
            continue;
        }
        if let Some(code) = code_of(word) {
            return Some(code);
        }
        at += 1;
    }
    None
}

fn digits(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit())
}

fn code_of(word: &str) -> Option<String> {
    // Google writes "G-123456" and takes the digits.
    let word = word.strip_prefix("G-").unwrap_or(word);
    if let Some((left, right)) = word.split_once('-')
        && left.len() == right.len()
        && (3..=4).contains(&left.len())
    {
        let both = format!("{left}{right}");
        return (digits(&both) || mixed(&both)).then(|| word.to_owned());
    }
    let year = word.len() == 4 && ("1990"..="2039").contains(&word);
    let number = digits(word) && (4..=8).contains(&word.len()) && !year;
    let letters = (5..=8).contains(&word.len()) && mixed(word);
    (number || letters).then(|| word.to_owned())
}

/// Capitals and digits, both of them: "R4TQ9".
fn mixed(word: &str) -> bool {
    word.bytes()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && word.bytes().any(|b| b.is_ascii_uppercase())
        && word.bytes().any(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(subject: &str, text: &str) -> Option<String> {
        login_code(subject, text)
    }

    #[test]
    fn a_code_to_sign_in_is_found() {
        for (subject, text, code) in [
            (
                "Your verification code",
                "Hi,\n\n482913\n\nIt expires in 10 minutes.",
                "482913",
            ),
            ("Sign in", "Your code is 4821.", "4821"),
            (
                "123456 is your Instagram code",
                "Confirm it is you.",
                "123456",
            ),
            (
                "Anmeldung",
                "Dein Bestätigungscode lautet: 593 027",
                "593027",
            ),
            (
                "Dein Sicherheitscode",
                "Gib ihn ein:\n\n  771204  \n",
                "771204",
            ),
            (
                "Google",
                "G-582913 is your Google verification code.",
                "582913",
            ),
            ("Steam", "Your login code:\nR4TQ9\n", "R4TQ9"),
            (
                "Login",
                "Use the one-time passcode (12345678) now.",
                "12345678",
            ),
            ("Slack", "Your confirmation code:\nABC-9X2\n", "ABC-9X2"),
        ] {
            assert_eq!(found(subject, text).as_deref(), Some(code), "{text}");
        }
    }

    #[test]
    fn other_numbers_are_left_alone() {
        for (subject, text) in [
            ("Sale", "Your discount code: SAVE2026"),
            (
                "Sicher shoppen",
                "Gutscheincode 12345 für dein Konto und Passwort",
            ),
            (
                "Your order",
                "Order 48291 has shipped. Track it with code 48291.",
            ),
            ("Security", "Scan the QR code. Call 0800 123 456 789."),
            ("Verify", "Our zip code is 90210."),
            ("Login", "We changed our code of conduct in 2026."),
            ("Invoice", "Please confirm invoice 123456."),
            (
                "Security",
                "Read the code of conduct.\nThis is a long line about our company, founded at number 123456.",
            ),
            ("", ""),
        ] {
            assert_eq!(found(subject, text), None, "{subject}: {text}");
        }
    }

    #[test]
    fn hostile_text_is_no_problem() {
        let long = "code ".repeat(100_000);
        assert_eq!(found("login", &long), None);
        assert_eq!(found("login code", "ＣＯＤＥ \u{202e}１２３４５６"), None);
        assert_eq!(found("login", "İİİ code İ123456İ"), None);
        assert_eq!(found("login", "code -\n- - -\nG-\n-123"), None);
    }
}
