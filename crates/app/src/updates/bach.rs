//! Windows and macOS: the installer is made with Bach, whose uninstaller looks for
//! new versions, downloads them and installs them. It believes only a list signed
//! with the key of `packaging/update.pub`, see `packaging/bach-config.sh`.

use barre_i18n::{key, t};
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use barre_core::update::Version;

use super::{Newer, Updater};

/// What `--check-update` and `--download-update` end with if there is a newer
/// version.
const NEWER: i32 = 10;

const NO_ANSWER: &str = key("Barre could not check for updates. Try again later.");

pub struct Bach {
    uninstaller: PathBuf,
}

impl Bach {
    /// `None` for a Barre that no installer put here.
    pub fn installed() -> Option<Self> {
        let uninstaller = uninstaller(&std::env::current_exe().ok()?)?;
        uninstaller.is_file().then_some(Self { uninstaller })
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(&self.uninstaller);
        command.args(arguments);
        // Windows would not rename a folder that a program works in.
        command.current_dir(std::env::temp_dir());
        command
    }

    /// Starts the uninstaller to install once this process has ended.
    fn after_us(&self, what: &[&str], then: &[&str]) -> std::io::Result<()> {
        let id = process::id().to_string();
        let mut command = self.command(what);
        command.args(["--wait-for", &id]).args(then).spawn()?;
        Ok(())
    }
}

impl Updater for Bach {
    fn check(&self) -> Result<Option<Newer>, String> {
        let done = self.command(&["--check-update", "--json"]).output();
        let done = done.map_err(|_| t(NO_ANSWER))?;
        let found = read(done.status.code(), &done.stdout)?;
        Ok(found.map(Newer::Install))
    }

    fn download(&self) -> Result<(), String> {
        let status = self.command(&["--download-update"]).status();
        match status.map(|status| status.code()) {
            Ok(Some(NEWER | 0)) => Ok(()),
            _ => Err(t("The update could not be downloaded.").into()),
        }
    }

    fn restart(&self) -> Result<(), String> {
        self.after_us(&["--apply-update"], &["--launch"])
            .map_err(|_| t("The installer did not start.").into())
    }

    fn when_quitting(&self) {
        // Does nothing if there is nothing newer. If it fails, the next start
        // offers the update again.
        let _ = self.after_us(&["--update", "--silent"], &[]);
    }
}

/// Beside the program, where Bach puts it on Windows.
#[cfg(not(target_os = "macos"))]
fn uninstaller(program: &Path) -> Option<PathBuf> {
    Some(program.with_file_name("uninstall.exe"))
}

/// Bach keeps it apart from the app. A copy of the app that the installer did not
/// put there, such as one dragged to `/Applications`, has none.
#[cfg(target_os = "macos")]
fn uninstaller(program: &Path) -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let program = program.canonicalize().ok()?;
    let ours = program.starts_with(home.join("Applications/Barre.app"));
    ours.then(|| {
        home.join(
            "Library/Application Support/Bach/uninstallers/Barre/Uninstall Barre.app\
             /Contents/MacOS/bach-setup",
        )
    })
}

/// Reads what `--check-update --json` answered.
fn read(code: Option<i32>, answer: &[u8]) -> Result<Option<Version>, String> {
    match code {
        Some(0) => Ok(None),
        Some(NEWER) => {
            let answer: Option<serde_json::Value> = serde_json::from_slice(answer).ok();
            let latest = answer.as_ref().and_then(|answer| answer.get("latest"));
            let latest = latest.and_then(|latest| latest.as_str());
            latest
                .and_then(Version::parse)
                .map(Some)
                .ok_or_else(|| t(NO_ANSWER).into())
        }
        _ => Err(t(NO_ANSWER).into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_of_the_uninstaller_is_read() {
        let newer = br#"{"app":"Barre","current":"0.1.0","latest":"0.2.0","available":true}"#;
        assert_eq!(read(Some(10), newer), Ok(Version::parse("0.2.0")));
        assert_eq!(read(Some(0), b"anything"), Ok(None));
        for (code, answer) in [
            (Some(10), &b"{}"[..]),
            (Some(10), b"no json"),
            (Some(10), br#"{"latest":"../x"}"#),
            (Some(1), newer),
            (Some(2), newer),
            (None, newer),
        ] {
            assert!(read(code, answer).is_err());
        }
    }
}
