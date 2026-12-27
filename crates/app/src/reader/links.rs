use barre_core::mime::{Link, LinkWarning, is_bidi_control, mailto};
use barre_core::protocol::ConfirmLinks;
use barre_i18n::{t, tf};
use gpui::{App, ParentElement, Styled, Window, div};
use gpui_component::{WindowExt, v_flex};

use crate::keys::WriteTo;
use crate::theme::ActiveLook;

/// What a click on a link may do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Open,
    /// Ask first. The text says why, if there is a reason besides the setting.
    Ask(Option<&'static str>),
    /// Never opened, whatever the user wants.
    Refuse,
}

/// Splits a web address into scheme with host, and the rest. `None` for
/// everything that is not a plain web address.
///
/// Everything else could start a program: `file:` and network paths open files,
/// and other schemes belong to other apps.
fn split(url: &str) -> Option<(&str, &str)> {
    /// 253 for the longest name, a colon and a port.
    const LONGEST_HOST: usize = 259;
    let odd = |c: char| c.is_control() || c.is_whitespace() || c == '\\' || is_bidi_control(c);
    if url.contains(odd) {
        return None;
    }
    let host = ["https://", "http://"].iter().find_map(|scheme| {
        let head = url.get(..scheme.len())?;
        head.eq_ignore_ascii_case(scheme)
            .then(|| url.get(scheme.len()..))?
    })?;
    let host = host.split(['/', '?', '#']).next()?;
    // In `https://bank.example@evil.example` the part before the `@` is a user
    // name that only looks like the host. No honest link needs that.
    let plain = host.starts_with(|c: char| c.is_alphanumeric() || c == '[') && !host.contains('@');
    if !plain || host.len() > LONGEST_HOST {
        return None;
    }
    let end = url.find("://")? + "://".len() + host.len();
    Some((url.get(..end)?, url.get(end..)?))
}

pub fn judge(link: &Link, setting: ConfirmLinks) -> Verdict {
    if split(&link.url).is_none() {
        return Verdict::Refuse;
    }
    let reason = link.warning.map(|warning| match warning {
        LinkWarning::TextNamesOtherHost => t("The text of the link names another site."),
        LinkWarning::LookAlike => t("The address imitates another one with similar letters."),
        LinkWarning::IpAddress => t("The link leads to a number instead of a name."),
    });
    match setting {
        ConfirmLinks::Always => Verdict::Ask(reason),
        ConfirmLinks::Suspicious if reason.is_some() => Verdict::Ask(reason),
        ConfirmLinks::Suspicious | ConfirmLinks::Never => Verdict::Open,
    }
}

/// A click on a link in a message.
pub fn click(link: &Link, setting: ConfirmLinks, window: &mut Window, cx: &mut App) {
    if mailto(&link.url).is_some() {
        let link = link.url.clone();
        return window.dispatch_action(Box::new(WriteTo { link }), cx);
    }
    match judge(link, setting) {
        Verdict::Open => open_link(&link.url, cx),
        Verdict::Ask(reason) => ask(link, reason, window, cx),
        Verdict::Refuse => window
            .open_alert_dialog(cx, |dialog, _, _| {
                dialog
                    .title(t("Barre does not open this link"))
                    .description(t("It does not lead to a web page."))
            })
            .discard(),
    }
}

fn ask(link: &Link, reason: Option<&'static str>, window: &mut Window, cx: &mut App) {
    let link = link.clone();
    window
        .open_alert_dialog(cx, move |dialog, _, cx| {
            let look = *cx.look();
            let (host, _) = split(&link.url).unwrap_or_default();
            let url = link.url.clone();
            dialog
                .confirm()
                .title(tf("Open {host}?", &[("host", host)]))
                .description(
                    v_flex()
                        .gap_2()
                        .children(reason.map(|reason| div().child(reason)))
                        .child(
                            div()
                                .text_size(look.text())
                                .text_color(look.ink_secondary)
                                .child(shorten(&link.url)),
                        ),
                )
                .ok_text(t("Open"))
                .on_ok(move |_, _, cx| {
                    open_link(&url, cx);
                    true
                })
        })
        .discard();
}

/// Enough of the address to judge it. The host is never cut.
pub fn shorten(url: &str) -> String {
    const MOST: usize = 120;
    let (host, rest) = split(url).unwrap_or(("", url));
    let mut short: String = host.chars().chain(rest.chars().take(MOST)).collect();
    if rest.chars().count() > MOST {
        short.push('…');
    }
    short
}

/// The only place that hands an address to the system browser.
pub fn open_link(url: &str, cx: &App) {
    if split(url).is_some() {
        cx.open_url(url);
    }
}

/// `open_dialog` returns an id that nobody needs here.
trait Discard {
    fn discard(self);
}

impl<T> Discard for T {
    fn discard(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(url: &str, warning: Option<LinkWarning>) -> Link {
        Link {
            url: url.into(),
            host: "example.com".into(),
            warning,
        }
    }

    #[test]
    fn only_web_pages_can_be_opened() {
        for url in [
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            r"\\server\share",
            "//server/share",
            r"https:\\server\share",
            r"https://example.com\@evil.example",
            "https://bank.example@evil.example/",
            "https://bank.example/\u{202E}moc",
            "https://bank.example:443@evil.example?a",
            "ms-settings:privacy",
            "data:text/html,hello",
            "https://",
            "https:///share",
            "https://exa mple.com",
            "https://example.com/\n--flag",
            " https://example.com",
            "",
            "ü",
        ] {
            assert_eq!(
                judge(&link(url, None), ConfirmLinks::Never),
                Verdict::Refuse,
                "{url}"
            );
        }
        for url in [
            "https://example.com/a?b=c#d",
            "https://example.com/@mia?to=a@b.example",
            "HTTP://example.com",
            "https://[::1]/",
        ] {
            assert_eq!(judge(&link(url, None), ConfirmLinks::Never), Verdict::Open);
        }
    }

    #[test]
    fn the_setting_decides_when_to_ask() {
        let plain = link("https://example.com", None);
        let odd = link("https://example.com", Some(LinkWarning::IpAddress));
        assert_eq!(judge(&plain, ConfirmLinks::Always), Verdict::Ask(None));
        assert_eq!(judge(&plain, ConfirmLinks::Suspicious), Verdict::Open);
        assert!(matches!(
            judge(&odd, ConfirmLinks::Suspicious),
            Verdict::Ask(Some(_))
        ));
        assert_eq!(judge(&odd, ConfirmLinks::Never), Verdict::Open);
    }

    #[test]
    fn a_long_address_is_cut_between_characters() {
        assert_eq!(shorten("https://example.com"), "https://example.com");
        assert_eq!(shorten(&"ü".repeat(500)).chars().count(), 121);
        let host = format!("https://{}.example.com", "a.".repeat(100));
        assert!(shorten(&format!("{host}/{}", "b".repeat(500))).starts_with(&host));
    }
}
