//! macOS and Linux: Barre reads the signed list of the newest release, saves the
//! file for its kind of package and puts it in place itself.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};

use barre_core::update::{self, Source, Version, Web};

use super::{Newer, Updater};
use crate::args::QUIETLY;
use crate::install::Package;
use crate::places;

pub struct Own {
    ours: Version,
    source: Source,
    package: Package,
    folder: PathBuf,
    web: Web,
    /// The file that `download` saved.
    got: Mutex<Option<PathBuf>>,
}

impl Own {
    pub fn new() -> Option<Self> {
        Some(Self {
            ours: Version::parse(env!("CARGO_PKG_VERSION"))?,
            source: Source::built_in()?,
            package: Package::ours()?,
            folder: places::update()?,
            web: Web::new(),
            got: Mutex::new(None),
        })
    }

    fn fetch(&self, folder: &Path) -> Result<PathBuf, String> {
        let ending = self.package.ending();
        let file = update::download(&self.web, &self.source, self.ours, ending, folder);
        file.map_err(|error| error.to_string())
    }

    fn got(&self) -> Option<PathBuf> {
        let got = self.got.lock().unwrap_or_else(PoisonError::into_inner);
        got.clone().filter(|file| file.is_file())
    }

    /// The whole round, after Barre has ended. Nobody is left to hear of an
    /// error, and the next start offers the update again.
    pub fn install_quietly(&self) {
        // Its own folder: a Barre that was opened again empties the other one.
        let folder = self.folder.with_file_name("update-quit");
        if let Ok(file) = self.fetch(&folder) {
            let _ = self.package.install(&file, false);
        }
        let _ = update::clear(&folder);
    }
}

impl Updater for Own {
    fn check(&self) -> Result<Option<Newer>, String> {
        let found = update::check(&self.web, &self.source, self.ours);
        let found = found.map_err(|error| error.to_string())?;
        if found.is_none() {
            // What brought this version is of no use any more.
            let _ = update::clear(&self.folder);
        }
        Ok(found.map(|release| Newer::Install(release.version)))
    }

    fn download(&self) -> Result<(), String> {
        // The system asks for a password for the `.deb`, and it gets the file
        // fresh then, so that nothing could change it in between.
        if self.package.needs_password() {
            return Ok(());
        }
        let file = self.fetch(&self.folder)?;
        *self.got.lock().unwrap_or_else(PoisonError::into_inner) = Some(file);
        Ok(())
    }

    fn restart(&self) -> Result<(), String> {
        let file = match self.got() {
            Some(file) => file,
            None => self.fetch(&self.folder)?,
        };
        self.package.install(&file, true)
    }

    fn when_quitting(&self) {
        // Whoever put another copy there does not want it undone.
        #[cfg(target_os = "macos")]
        if crate::takeover::replaced() {
            return;
        }
        // Nobody should be asked for a password by a program that is gone.
        if self.package.needs_password() {
            return;
        }
        if let Ok(program) = std::env::current_exe() {
            use std::os::unix::process::CommandExt;
            // If it does not start, the next start offers the update again.
            let _ = Command::new(program)
                .arg(QUIETLY)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .process_group(0)
                .spawn();
        }
    }
}
