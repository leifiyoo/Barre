use url::Url;

use crate::Unsubscribe;
use crate::text::one_line;

/// Reads `List-Unsubscribe` and `List-Unsubscribe-Post`. Takes the way that
/// needs the least from the user.
pub fn read(list: &[u8], post: Option<&[u8]>) -> Option<Unsubscribe> {
    let list = std::str::from_utf8(list).ok()?;
    let post = post.is_some_and(|post| post.trim_ascii().eq_ignore_ascii_case(ONE_CLICK));
    let ways = list.split('<').skip(1).filter_map(|entry| {
        let (address, _) = entry.split_once('>')?;
        // Long addresses are folded over several lines.
        let address: String = address.split_whitespace().collect();
        way(&Url::parse(&address).ok()?, post)
    });
    ways.min_by_key(|way| match way {
        Unsubscribe::OneClick(_) => 0,
        Unsubscribe::Mail { .. } => 1,
        Unsubscribe::Page(_) => 2,
    })
}

const ONE_CLICK: &[u8] = b"List-Unsubscribe=One-Click";

fn way(url: &Url, post: bool) -> Option<Unsubscribe> {
    match url.scheme() {
        "mailto" => mail(url),
        "https" | "http" if !url.username().is_empty() || url.password().is_some() => None,
        "https" if post => Some(Unsubscribe::OneClick(url.to_string())),
        "https" | "http" => Some(Unsubscribe::Page(url.to_string())),
        _ => None,
    }
}

fn mail(url: &Url) -> Option<Unsubscribe> {
    // An address that needs escapes is none that a list would use.
    let to = url.path();
    let (user, host) = to.split_once('@')?;
    let odd = |c: char| matches!(c, '%' | ',' | ';' | '@') || c.is_whitespace() || c.is_control();
    if user.is_empty() || host.is_empty() || user.contains(odd) || host.contains(odd) {
        return None;
    }
    let mut pairs = url.query_pairs();
    let subject = pairs.find(|(key, _)| key.eq_ignore_ascii_case("subject"));
    Some(Unsubscribe::Mail {
        to: to.to_owned(),
        subject: subject.map_or("unsubscribe".into(), |(_, text)| one_line(&text)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST: Option<&[u8]> = Some(b"List-Unsubscribe=One-Click");

    fn mail(to: &str, subject: &str) -> Option<Unsubscribe> {
        Some(Unsubscribe::Mail {
            to: to.into(),
            subject: subject.into(),
        })
    }

    #[test]
    fn the_easiest_way_wins() {
        let both =
            b"<mailto:leave@news.example?subject=out%20123>,\r\n <https://news.example/u?a=1>";
        let url = "https://news.example/u?a=1".to_owned();
        assert_eq!(read(both, POST), Some(Unsubscribe::OneClick(url.clone())));
        assert_eq!(read(both, None), mail("leave@news.example", "out 123"));
        let page = b"<https://news.example/u?a=1>";
        assert_eq!(read(page, None), Some(Unsubscribe::Page(url)));
        assert_eq!(
            read(b"<mailto:a@b.example>", None),
            mail("a@b.example", "unsubscribe")
        );
    }

    #[test]
    fn a_click_is_only_sent_encrypted() {
        let plain = b"<http://news.example/u>";
        let page = Some(Unsubscribe::Page("http://news.example/u".into()));
        assert_eq!(read(plain, POST), page);
    }

    #[test]
    fn other_addresses_are_no_way_out() {
        for bad in [
            &b""[..],
            b"<",
            b"<>",
            b"news.example",
            b"<javascript:alert(1)>",
            b"<file:///c:/run.exe>",
            b"<https://user@news.example/>",
            b"<mailto:>",
            b"<mailto:a@b.example%0d%0abcc:x@y.example>",
            b"<mailto:a@b.example,c@d.example>",
            b"\xff<\xfe>",
        ] {
            assert_eq!(read(bad, POST), None, "{:?}", String::from_utf8_lossy(bad));
        }
        let lines = b"<mailto:a@b.example?subject=x%0d%0aBcc:%20c@d.example>";
        assert_eq!(read(lines, None), mail("a@b.example", "x Bcc: c@d.example"));
    }
}
