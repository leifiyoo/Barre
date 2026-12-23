use crate::{AuthResults, Verdict};

/// Reads the `Authentication-Results` headers, topmost first.
///
/// Anyone can write such a header into a mail. Only those count that carry the
/// name of the account's own provider. A provider puts its own on top, so of two
/// with the same name the first one counts, and so does the first verdict.
pub fn read<'a>(values: impl Iterator<Item = &'a [u8]>, trusted: Option<&str>) -> AuthResults {
    let Some(trusted) = trusted.filter(|name| !name.is_empty()) else {
        return AuthResults::default();
    };
    let trusted = trusted.to_lowercase();
    let mut seen = Vec::new();
    let (mut spf, mut dkim, mut dmarc) = (None, None, None);
    for value in values {
        let value = without_comments(&String::from_utf8_lossy(value)).to_lowercase();
        let mut parts = value.split(';');
        // A version number may follow the name.
        let name = parts.next().and_then(|part| part.split_whitespace().next());
        let Some(name) = name.filter(|name| belongs_to(name, &trusted)) else {
            continue;
        };
        if seen.iter().any(|one| one == name) {
            continue;
        }
        seen.push(name.to_owned());
        let found: Vec<_> = parts.filter_map(verdict).collect();
        let first = |method| found.iter().find(|one| one.0 == method).map(|one| one.1);
        // Mails are often signed twice, by the sender and by its mail service.
        let signed = found.contains(&("dkim".to_owned(), Verdict::Pass));
        spf = spf.or(first("spf"));
        dkim = dkim.or(first("dkim").map(|one| if signed { Verdict::Pass } else { one }));
        dmarc = dmarc.or(first("dmarc"));
    }
    AuthResults {
        spf: spf.unwrap_or_default(),
        dkim: dkim.unwrap_or_default(),
        dmarc: dmarc.unwrap_or_default(),
    }
}

/// The host itself or one below it.
fn belongs_to(name: &str, trusted: &str) -> bool {
    let rest = name.strip_suffix(trusted);
    rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

/// `dkim=pass header.i=@example.com` becomes `dkim` and `Pass`.
fn verdict(part: &str) -> Option<(String, Verdict)> {
    let (method, rest) = part.split_once('=')?;
    let method = method.split('/').next()?.trim().to_owned();
    let verdict = match rest.split_whitespace().next()? {
        "pass" => Verdict::Pass,
        "fail" | "softfail" | "hardfail" => Verdict::Fail,
        _ => Verdict::Unknown,
    };
    Some((method, verdict))
}

/// Drops comments and quoted texts. Both may repeat what the sender wrote.
fn without_comments(value: &str) -> String {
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
            ')' if !quoted && depth > 0 => depth -= 1,
            _ if quoted || depth > 0 => {}
            _ => rest.push(c),
        }
    }
    rest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn results(headers: &[&str], trusted: Option<&str>) -> [Verdict; 3] {
        let found = read(headers.iter().map(|header| header.as_bytes()), trusted);
        [found.spf, found.dkim, found.dmarc]
    }

    const PASS: [Verdict; 3] = [Verdict::Pass; 3];
    const UNKNOWN: [Verdict; 3] = [Verdict::Unknown; 3];
    const GMAIL: &str = "mx.google.com;\r\n       dkim=pass header.i=@example.com \
        header.s=s1;\r\n       spf=pass (google.com: domain of a@example.com designates \
        1.2.3.4 as permitted sender) smtp.mailfrom=a@example.com;\r\n       dmarc=pass \
        (p=NONE sp=NONE dis=NONE) header.from=example.com";

    #[test]
    fn only_the_own_provider_is_believed() {
        assert_eq!(results(&[GMAIL], Some("mx.google.com")), PASS);
        assert_eq!(results(&[GMAIL], Some("MX.Google.com")), PASS);
        assert_eq!(results(&[GMAIL], Some("icloud.com")), UNKNOWN);
        assert_eq!(results(&[GMAIL], None), UNKNOWN);
        let similar = GMAIL.replace("mx.google.com;", "evilmx.google.com;");
        assert_eq!(results(&[&similar], Some("mx.google.com")), UNKNOWN);
        assert_eq!(results(&[GMAIL], Some("")), UNKNOWN);
    }

    #[test]
    fn a_header_that_the_sender_added_below_is_ignored() {
        let real = "mx.google.com; dkim=fail; spf=softfail; dmarc=none";
        let found = results(&[real, GMAIL], Some("mx.google.com"));
        assert_eq!(found, [Verdict::Fail, Verdict::Fail, Verdict::Unknown]);
    }

    /// iCloud writes one header for each check.
    #[test]
    fn hosts_of_the_provider_count_too() {
        let parts = [
            "bimi.icloud.com; bimi=skipped reason=\"insufficient dmarc\"",
            "dmarc.icloud.com; dmarc=pass header.from=example.com",
            "dkim-verifier.icloud.com; dkim=pass (2048-bit key) header.d=example.com",
            "spf.icloud.com; spf=pass (spf.icloud.com: a) smtp.mailfrom=a@example.com",
        ];
        assert_eq!(results(&parts, Some("icloud.com")), PASS);
    }

    #[test]
    fn verdicts_in_comments_and_quotes_do_not_count() {
        let tricky = "mx.google.com 1; (dkim=pass (a) ; dkim=pass) dkim=fail; \
            spf=neutral reason=\"x; spf=pass; \\\"; spf=pass\"; dmarc = fail";
        let found = results(&[tricky], Some("mx.google.com"));
        assert_eq!(found, [Verdict::Unknown, Verdict::Fail, Verdict::Fail]);
        for broken in [
            "",
            ";;;",
            "mx.google.com",
            "mx.google.com; ((((",
            "mx.google.com; \"\\",
        ] {
            assert_eq!(results(&[broken], Some("mx.google.com")), UNKNOWN);
        }
    }

    /// Mails are often signed twice, by the sender and by the service it uses.
    #[test]
    fn one_good_signature_is_enough() {
        let two = "mx.google.com; dkim=fail header.i=@a; dkim=pass header.i=@b";
        assert_eq!(results(&[two], Some("mx.google.com"))[1], Verdict::Pass);
    }
}
