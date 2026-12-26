use crate::{Address, AuthResults, Verdict, relayed_domain};

/// Reads the `Authentication-Results` headers, topmost first.
///
/// Anyone can write such a header into a mail. Only those count that carry one
/// of the names of the account's own provider. A provider puts its own on top,
/// so of two with the same name the first one counts.
///
/// A pass counts only if it was given to the domain of the shown sender. Behind
/// Apple's relay that is the sender's own, and only iCloud can tell. A check that
/// failed always counts.
pub fn read<'a>(
    values: impl Iterator<Item = &'a [u8]>,
    trusted: &[String],
    from: &[Address],
) -> AuthResults {
    let mut domains: Vec<_> = from.iter().map(|one| domain(&one.email)).collect();
    domains.sort();
    domains.dedup();
    let relayed = from.iter().find_map(|one| relayed_domain(&one.email));
    // Only iCloud saw who wrote to the relay before Apple put its own address
    // there.
    let apple = trusted.iter().any(|name| name.ends_with(".icloud.com"));
    let sender = match domains.as_slice() {
        [_] if apple && relayed.is_some() => relayed.as_deref(),
        [one] => Some(one.as_str()),
        _ => None,
    };
    let mut seen = Vec::new();
    let mut found = (None, None, None);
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
            let failed = Some(Verdict::Fail);
            found = (failed, failed, failed);
            break;
        }
        // Within one header the worst verdict counts.
        let (mut spf, mut dkim, mut dmarc) = (None, None, None);
        let only = METHODS.iter().find(|method| name.starts_with(*method));
        for (method, verdict) in parts.filter_map(|part| check(part, sender)) {
            match method {
                _ if only.is_some_and(|only| *only != method) => {}
                "spf" => spf = worse(spf, verdict),
                "dmarc" => dmarc = worse(dmarc, verdict),
                // Often a mail service signs too, so one good one is enough.
                "dkim" if verdict == Verdict::Pass => dkim = Some(verdict),
                "dkim" if dkim != Some(Verdict::Pass) => dkim = worse(dkim, verdict),
                _ => {}
            }
        }
        found.0 = found.0.or(spf);
        found.1 = found.1.or(dkim);
        found.2 = found.2.or(dmarc);
        if only.is_none() {
            // This one speaks for all checks. What follows is not from the
            // provider.
            break;
        }
    }
    // Elsewhere a pass is about Apple, and the logo would be the sender's.
    if relayed.is_some() && !apple {
        let doubt = |verdict: &mut Option<Verdict>| {
            if *verdict == Some(Verdict::Pass) {
                *verdict = Some(Verdict::Unknown);
            }
        };
        for verdict in [&mut found.0, &mut found.1, &mut found.2] {
            doubt(verdict);
        }
    }
    if domains.len() > 1 {
        // Only one of them was checked, and the reader may look at the other.
        found.2 = Some(Verdict::Fail);
    }
    AuthResults {
        spf: found.0.unwrap_or_default(),
        dkim: found.1.unwrap_or_default(),
        dmarc: found.2.unwrap_or_default(),
    }
}

/// Some providers write one header for each check, under names such as
/// `spf.icloud.com`. Such a name says nothing about the other checks.
const METHODS: [&str; 3] = ["spf", "dkim", "dmarc"];

fn is_trusted(name: &str, trusted: &[String]) -> bool {
    trusted.iter().any(|one| one.eq_ignore_ascii_case(name))
}

/// What comes after the `@`, or everything if there is none.
fn domain(address: &str) -> String {
    let (_, domain) = address.rsplit_once('@').unwrap_or(("", address));
    domain.trim_end_matches('.').to_lowercase()
}

fn worse(one: Option<Verdict>, other: Verdict) -> Option<Verdict> {
    let rank = |verdict: &Verdict| match verdict {
        Verdict::Fail => 0,
        Verdict::Unknown => 1,
        Verdict::Pass => 2,
    };
    one.into_iter().chain([other]).min_by_key(rank)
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

    /// A sender can add headers below those of the provider, to fill a gap that
    /// they leave.
    #[test]
    fn a_forged_header_cannot_fill_a_gap() {
        let one = "mx.google.com; spf=fail";
        let forged = GMAIL.replace("mx.google.com;", "mx2.google.com;");
        let found = results(&[one, &forged], &["mx.google.com", "mx2.google.com"]);
        assert_eq!(found, [Verdict::Fail, Verdict::Unknown, Verdict::Unknown]);
        // A name that stands for one check says nothing about the others.
        let names = ["dmarc.icloud.com", "spf.icloud.com"];
        let real = "dmarc.icloud.com; dmarc=none header.from=example.com";
        let forged = "spf.icloud.com; dmarc=pass header.from=example.com; \
            dkim=pass header.d=example.com";
        assert_eq!(results(&[forged, real], &names), UNKNOWN);
        assert_eq!(results(&[real, forged], &names), UNKNOWN);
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

    /// Apple's relay puts its own address in place of the sender's.
    #[test]
    fn a_pass_counts_for_the_sender_behind_the_relay() {
        let relay = "news_at_example_com_q7rtz2m4kd_9f3a21bc@icloud.com";
        let icloud = ["dmarc.icloud.com"];
        let checked = "dmarc.icloud.com; dmarc=pass header.from=example.com";
        assert_eq!(from(&[checked], &icloud, &[relay])[2], Verdict::Pass);
        let other = checked.replace("example.com", "icloud.com");
        assert_eq!(from(&[&other], &icloud, &[relay])[2], Verdict::Unknown);
    }

    /// Another provider only sees that Apple sent it, and Apple's relay also
    /// forwards mail that forges its sender.
    #[test]
    fn another_provider_cannot_vouch_for_who_is_behind_the_relay() {
        let relay = "news_at_example_com_q7rtz2m4kd_9f3a21bc@icloud.com";
        let apple = GMAIL.replace("example.com", "icloud.com");
        for header in [apple.as_str(), GMAIL] {
            assert_eq!(from(&[header], GOOGLE, &[relay]), UNKNOWN);
        }
        let failed = "mx.google.com; dmarc=fail header.from=icloud.com";
        assert_eq!(from(&[failed], GOOGLE, &[relay])[2], Verdict::Fail);
    }

    /// The server checked one of them, and the reader may look at the other.
    #[test]
    fn several_senders_never_pass() {
        let two = from(&[GMAIL], GOOGLE, &["a@example.com", "b@bank.example"]);
        assert_eq!(two[2], Verdict::Fail);
        assert_eq!(from(&[GMAIL], GOOGLE, &[]), UNKNOWN);
    }
}
