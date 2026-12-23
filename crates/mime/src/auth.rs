use crate::{Address, AuthResults, Verdict};

/// Reads the `Authentication-Results` headers, topmost first.
///
/// Anyone can write such a header into a mail. Only those count that carry one
/// of the names of the account's own provider. A provider puts its own on top,
/// so of two with the same name the first one counts.
///
/// A pass counts only if it was given to the domain of the shown sender. A
/// check that failed always counts.
pub fn read<'a>(
    values: impl Iterator<Item = &'a [u8]>,
    trusted: &[String],
    from: &[Address],
) -> AuthResults {
    let mut domains: Vec<_> = from.iter().map(|one| domain(&one.email)).collect();
    domains.sort();
    domains.dedup();
    let sender = match domains.as_slice() {
        [one] => Some(one.as_str()),
        _ => None,
    };
    let mut seen = Vec::new();
    let mut found = AuthResults::default();
    for value in values {
        let value = String::from_utf8_lossy(value).to_lowercase();
        let (value, whole) = without_comments(&value);
        let mut parts = value.split(';');
        // A version number may follow the name.
        let name = parts.next().and_then(|part| part.split_whitespace().next());
        let Some(name) = name.filter(|name| is_trusted(name, trusted)) else {
            continue;
        };
        if seen.iter().any(|one| one == name) {
            continue;
        }
        seen.push(name.to_owned());
        if !whole {
            // The rest of the header is lost, and with it maybe a failed check.
            found = AuthResults {
                spf: Verdict::Fail,
                dkim: Verdict::Fail,
                dmarc: Verdict::Fail,
            };
            break;
        }
        for (method, verdict) in parts.filter_map(|part| check(part, sender)) {
            match method {
                "spf" => found.spf = worse(found.spf, verdict),
                "dmarc" => found.dmarc = worse(found.dmarc, verdict),
                // Often a mail service signs too, so one good one is enough.
                "dkim" if verdict == Verdict::Pass => found.dkim = verdict,
                "dkim" if found.dkim != Verdict::Pass => found.dkim = worse(found.dkim, verdict),
                _ => {}
            }
        }
    }
    if domains.len() > 1 {
        // Only one of them was checked, and the reader may look at the other.
        found.dmarc = Verdict::Fail;
    }
    found
}

fn is_trusted(name: &str, trusted: &[String]) -> bool {
    trusted.iter().any(|one| one.eq_ignore_ascii_case(name))
}

/// What comes after the `@`, or everything if there is none.
fn domain(address: &str) -> String {
    let (_, domain) = address.rsplit_once('@').unwrap_or(("", address));
    domain.trim_end_matches('.').to_lowercase()
}

fn worse(one: Verdict, other: Verdict) -> Verdict {
    match (one, other) {
        (Verdict::Fail, _) | (_, Verdict::Fail) => Verdict::Fail,
        (Verdict::Pass, _) | (_, Verdict::Pass) => Verdict::Pass,
        _ => Verdict::Unknown,
    }
}

/// `dkim=pass header.i=@example.com` becomes `dkim` and `Pass`.
fn check<'a>(part: &'a str, sender: Option<&str>) -> Option<(&'a str, Verdict)> {
    let (method, rest) = part.split_once('=')?;
    let method = method.split('/').next()?.trim();
    let mut words = rest.split_whitespace();
    let verdict = match words.next()? {
        "pass" => Verdict::Pass,
        "fail" | "softfail" | "hardfail" => Verdict::Fail,
        _ => Verdict::Unknown,
    };
    let keys: &[&str] = match method {
        "spf" => &["smtp.mailfrom", "smtp.mail"],
        "dkim" => &["header.d", "header.i"],
        _ => &["header.from"],
    };
    let mut values = words.filter_map(|word| word.split_once('='));
    let checked = values.find(|(key, _)| keys.contains(key));
    let checked = checked.map(|(_, value)| domain(value));
    let fits = sender
        .zip(checked)
        .is_some_and(|(sender, checked)| is_below(sender, &checked) || is_below(&checked, sender));
    match verdict {
        Verdict::Pass if !fits => Some((method, Verdict::Unknown)),
        verdict => Some((method, verdict)),
    }
}

/// The domain itself or one below it.
fn is_below(domain: &str, parent: &str) -> bool {
    let rest = domain.strip_suffix(parent);
    !parent.is_empty() && rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

/// Drops comments and quoted texts. Both may repeat what the sender wrote.
/// False if one of them is not closed.
fn without_comments(value: &str) -> (String, bool) {
    let mut rest = String::new();
    let mut depth = 0_u32;
    let mut quoted = false;
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' if quoted || depth > 0 => {
                chars.next();
            }
            '"' if depth == 0 => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted && depth == 0 => return (rest, false),
            ')' if !quoted => depth -= 1,
            _ if quoted || depth > 0 => {}
            _ => rest.push(c),
        }
    }
    (rest, depth == 0 && !quoted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from(headers: &[&str], trusted: &[&str], from: &[&str]) -> [Verdict; 3] {
        let trusted: Vec<_> = trusted.iter().map(|name| (*name).to_owned()).collect();
        let address = |email: &&str| Address {
            name: None,
            email: (*email).to_owned(),
        };
        let from: Vec<_> = from.iter().map(address).collect();
        let found = read(
            headers.iter().map(|header| header.as_bytes()),
            &trusted,
            &from,
        );
        [found.spf, found.dkim, found.dmarc]
    }

    fn results(headers: &[&str], trusted: &[&str]) -> [Verdict; 3] {
        from(headers, trusted, &["mia@example.com"])
    }

    const PASS: [Verdict; 3] = [Verdict::Pass; 3];
    const UNKNOWN: [Verdict; 3] = [Verdict::Unknown; 3];
    const GOOGLE: &[&str] = &["mx.google.com"];
    const GMAIL: &str = "mx.google.com;\r\n       dkim=pass header.i=@example.com \
        header.s=s1;\r\n       spf=pass (google.com: domain of a@example.com designates \
        1.2.3.4 as permitted sender) smtp.mailfrom=a@example.com;\r\n       dmarc=pass \
        (p=NONE sp=NONE dis=NONE) header.from=example.com";

    #[test]
    fn only_the_own_provider_is_believed() {
        assert_eq!(results(&[GMAIL], GOOGLE), PASS);
        assert_eq!(results(&[GMAIL], &["MX.Google.com"]), PASS);
        for other in [&["icloud.com"][..], &["google.com"], &["com"], &[""], &[]] {
            assert_eq!(results(&[GMAIL], other), UNKNOWN, "{other:?}");
        }
    }

    #[test]
    fn a_header_that_the_sender_added_below_is_ignored() {
        let real = "mx.google.com; dkim=fail; spf=softfail; dmarc=none";
        let found = results(&[real, GMAIL], GOOGLE);
        assert_eq!(found, [Verdict::Fail, Verdict::Fail, Verdict::Unknown]);
    }

    /// iCloud writes one header for each check, each under its own name.
    #[test]
    fn a_provider_can_have_several_names() {
        let parts = [
            "bimi.icloud.com; bimi=skipped reason=\"insufficient dmarc\"",
            "dmarc.icloud.com; dmarc=pass header.from=example.com",
            "dkim-verifier.icloud.com; dkim=pass (2048-bit key) header.d=example.com",
            "spf.icloud.com; spf=pass (spf.icloud.com: a) smtp.mailfrom=a@example.com",
        ];
        let names = [
            "dmarc.icloud.com",
            "dkim-verifier.icloud.com",
            "spf.icloud.com",
        ];
        assert_eq!(results(&parts, &names), PASS);
    }

    #[test]
    fn verdicts_in_comments_and_quotes_do_not_count() {
        let tricky = "mx.google.com 1; (dkim=pass (a) ; dkim=pass) dkim=fail; \
            spf=neutral reason=\"x; spf=pass; \\\"; spf=pass\"; dmarc = fail";
        let found = results(&[tricky], GOOGLE);
        assert_eq!(found, [Verdict::Unknown, Verdict::Fail, Verdict::Fail]);
        for empty in ["", ";;;", "mx.google.com", "mx.google.com;"] {
            assert_eq!(results(&[empty], GOOGLE), UNKNOWN);
        }
    }

    /// Part of the comment is text of the sender. If it breaks the header, the
    /// verdict behind it is lost, and that must not look harmless.
    #[test]
    fn a_header_that_cannot_be_read_counts_as_failed() {
        for broken in ["(", "((a)", "a)", "\"", "\"\\\"", "(\\"] {
            let header = format!("mx.google.com; spf=pass {broken}; dmarc=fail");
            assert_eq!(results(&[&header], GOOGLE), [Verdict::Fail; 3], "{broken}");
        }
    }

    #[test]
    fn the_worst_of_several_verdicts_counts() {
        let both = "mx.google.com; dmarc=pass header.from=example.com; dmarc=fail; \
            spf=pass smtp.mailfrom=example.com; spf=fail";
        let found = results(&[both], GOOGLE);
        assert_eq!(found, [Verdict::Fail, Verdict::Unknown, Verdict::Fail]);
    }

    /// Anyone can sign a mail, or send it from a server, in their own name.
    #[test]
    fn a_pass_counts_only_for_the_shown_sender() {
        let evil = GMAIL.replace("example.com", "evil.example");
        assert_eq!(results(&[&evil], GOOGLE), UNKNOWN);
        assert_eq!(from(&[GMAIL], GOOGLE, &["a@news.example.com"]), PASS);
        assert_eq!(from(&[GMAIL], GOOGLE, &["a@notexample.com"]), UNKNOWN);
        let nameless = "mx.google.com; dkim=pass; spf=pass; dmarc=pass";
        assert_eq!(results(&[nameless], GOOGLE), UNKNOWN);
        let two = "mx.google.com; dkim=pass header.i=@esp.example; dkim=pass header.d=example.com";
        assert_eq!(results(&[two], GOOGLE)[1], Verdict::Pass);
        let failed =
            "mx.google.com; dkim=pass header.i=@esp.example; dkim=fail header.i=@example.com";
        assert_eq!(results(&[failed], GOOGLE)[1], Verdict::Fail);
    }

    /// The server checked one of them, and the reader may look at the other.
    #[test]
    fn several_senders_never_pass() {
        let two = from(&[GMAIL], GOOGLE, &["a@example.com", "b@bank.example"]);
        assert_eq!(two[2], Verdict::Fail);
        assert_eq!(from(&[GMAIL], GOOGLE, &[]), UNKNOWN);
    }
}
