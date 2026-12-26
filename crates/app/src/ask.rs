//! What Windows asks Barre to open: a link that starts a mail, or a mail file.

use std::path::{Path, PathBuf};

use barre_core::mime::{Mailto, mailto};

/// Only a second start of Barre itself hands this over.
pub const QUIT: &str = "--quit";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// Barre was started again without anything to open.
    Show,
    /// The uninstaller needs the program to end.
    Quit,
    Write(Mailto),
    Open(PathBuf),
}

impl Ask {
    /// Reads what stands behind `--open`, or what a second start handed over.
    /// Other programs can send that too, so anything odd only shows the window.
    pub fn read(text: &str) -> Self {
        if text == QUIT {
            return Self::Quit;
        }
        if let Some(mail) = mailto(text) {
            return Self::Write(mail);
        }
        let path = Path::new(text);
        let ending = path.extension().unwrap_or_default();
        match path.is_absolute() && ending.eq_ignore_ascii_case("eml") {
            true => Self::Open(path.to_owned()),
            false => Self::Show,
        }
    }
}

/// A path is only known in the folder where Barre was started, and the first
/// Barre may run in another.
pub fn whole(text: String) -> String {
    let link = mailto(&text).is_some();
    let path = (!link).then(|| std::path::absolute(&text).ok()).flatten();
    path.and_then(|path| path.to_str().map(ToOwned::to_owned))
        .unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_links_and_mail_files_are_opened() {
        let link = Ask::read("mailto:mia@example.com?subject=Hi");
        assert!(matches!(link, Ask::Write(mail) if mail.subject == "Hi"));
        let file = match cfg!(windows) {
            true => "C:\\Mail\\a.EML",
            false => "/home/mia/a.EML",
        };
        assert_eq!(Ask::read(file), Ask::Open(file.into()));
        for odd in [
            "",
            "a.eml",
            "C:\\Windows\\notepad.exe",
            "https://example.com/a.eml",
            "--demo",
        ] {
            assert_eq!(Ask::read(odd), Ask::Show, "{odd}");
        }
    }

    #[test]
    fn only_the_exact_word_quits() {
        assert_eq!(Ask::read(QUIT), Ask::Quit);
        assert_eq!(Ask::read(&whole(QUIT.into())), Ask::Show);
    }

    #[test]
    fn a_path_is_made_whole_and_a_link_is_not() {
        assert!(Path::new(&whole("a.eml".into())).is_absolute());
        let link = "mailto:mia@example.com";
        assert_eq!(whole(link.into()), link);
    }
}
