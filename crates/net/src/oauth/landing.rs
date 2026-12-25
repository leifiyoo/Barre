//! The page that the browser shows at the end. It loads nothing and runs no script,
//! because its address holds the code of the sign-in.

const PAGE: &str = include_str!("landing.html");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Landing {
    /// Barre has the code. Whether it is good shows only in Barre.
    SignedIn,
    Refused,
    /// Somebody who has no business here.
    Nothing,
}

impl Landing {
    pub const fn status(self) -> &'static str {
        match self {
            Self::SignedIn | Self::Refused => "200 OK",
            Self::Nothing => "404 Not Found",
        }
    }

    pub fn page(self) -> String {
        let (title, text) = match self {
            Self::SignedIn => (
                "All done here",
                "Go back to Barre. You can close this page.",
            ),
            Self::Refused => ("You are not signed in", "Go back to Barre and try again."),
            Self::Nothing => ("There is nothing here", "You can close this page."),
        };
        let (light, dark, line) = match self {
            Self::SignedIn => ("#1f9d55", "#3ecf7c", "M28 45 39.5 56.5 61 33"),
            Self::Refused | Self::Nothing => ("#5f5f5f", "#9c9c9c", "M32 32 56 56M56 32 32 56"),
        };
        PAGE.replace("{title}", title)
            .replace("{text}", text)
            .replace("{light}", light)
            .replace("{dark}", dark)
            .replace("{line}", line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_asks_nobody_for_anything() {
        for landing in [Landing::SignedIn, Landing::Refused, Landing::Nothing] {
            let page = landing.page();
            for outside in [
                "http", "//", "<script", "url(", "@import", "<link", "{t", "{l", "{d",
            ] {
                assert!(!page.contains(outside), "{landing:?}: {outside}");
            }
        }
    }
}
