//! Linux has two packages: the `.deb`, which the system installs, and the
//! archive, whose files Barre replaces itself.

use barre_i18n::{t, tf};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::restart;

/// Where the `.deb` puts the program.
const OF_THE_SYSTEM: &str = "/usr/lib/barre/barre";

/// Found at the start: once the files are replaced, Linux no longer says where
/// the program was.
pub struct Package {
    program: PathBuf,
    /// The folder of the unpacked archive. `None` for the `.deb`.
    folder: Option<PathBuf>,
}

impl Package {
    /// `None` for a Barre that came in neither, such as one built by hand.
    pub fn ours() -> Option<Self> {
        if !cfg!(target_arch = "x86_64") {
            return None;
        }
        Self::of(env::current_exe().ok()?)
    }

    fn of(program: PathBuf) -> Option<Self> {
        if program == Path::new(OF_THE_SYSTEM) {
            return Some(Self {
                program,
                folder: None,
            });
        }
        // `<folder>/lib/barre/barre` with a link in `<folder>/bin`.
        let folder = program.ancestors().nth(3)?.to_owned();
        let ours = program.ends_with("lib/barre/barre") && folder.join("bin/barre").is_symlink();
        ours.then_some(Self {
            program,
            folder: Some(folder),
        })
    }

    /// The end of the name of the file that updates this package.
    pub fn ending(&self) -> &'static str {
        match self.folder {
            Some(_) => "-linux-x86_64.tar.gz",
            None => "-linux-amd64.deb",
        }
    }

    /// The `.deb` is installed by the system, which asks for a password.
    pub fn needs_password(&self) -> bool {
        self.folder.is_none()
    }

    /// With `relaunch`, Barre has to end then and starts again by itself.
    pub fn install(&self, file: &Path, relaunch: bool) -> Result<(), String> {
        match &self.folder {
            Some(folder) => unpack(file, folder)?,
            None => with_password(file)?,
        }
        if !relaunch {
            return Ok(());
        }
        restart::after_us(self.program.as_os_str(), &[])
            .map_err(|_| t("Barre is updated. Close it and open it again.").into())
    }
}

/// The system asks for the password in a window of its own.
fn with_password(deb: &Path) -> Result<(), String> {
    let status = Command::new("pkexec")
        .args(["apt-get", "install", "--yes"])
        .arg(deb)
        .status();
    match status.map(|status| status.code()) {
        Ok(Some(0)) => Ok(()),
        // What pkexec answers if nobody gives a password.
        Ok(Some(126 | 127)) => Err(t("The update needs your password.").into()),
        _ => Err(tf(
            "The system could not install the update. In a terminal: sudo apt install {file}",
            &[("file", &deb.display().to_string())],
        )),
    }
}

/// Unpacks beside the old files, so that each one can be swapped in one step.
fn unpack(archive: &Path, folder: &Path) -> Result<(), String> {
    let new = folder.join(".barre-update");
    let done = (|| {
        remove(&new)?;
        fs::create_dir(&new)?;
        let status = Command::new("tar")
            .arg("-xzf")
            .arg(archive)
            .arg("-C")
            .arg(&new)
            // The one folder inside is named after the version.
            .arg("--strip-components=1")
            .status()?;
        if !status.success() || !new.join("lib/barre/barre").is_file() {
            return Err(io::Error::other(t("The archive is not complete.")));
        }
        move_over(&new, folder)
    })();
    // The next update removes it as well.
    let _ = remove(&new);
    done.map_err(|error| {
        tf(
            "Barre could not replace its files: {error}",
            &[("error", &error.to_string())],
        )
    })
}

/// Renames each file of `from` to the same place in `to`.
fn move_over(from: &Path, to: &Path) -> io::Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir_all(&target)?;
            move_over(&entry.path(), &target)?;
        } else {
            fs::rename(entry.path(), target)?;
        }
    }
    Ok(())
}

fn remove(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;

    /// A folder as the archive unpacks to, with `text` as the program.
    fn unpacked(folder: &Path, text: &str) {
        fs::create_dir_all(folder.join("lib/barre")).unwrap();
        fs::create_dir_all(folder.join("bin")).unwrap();
        fs::write(folder.join("lib/barre/barre"), text).unwrap();
        fs::write(folder.join("lib/barre/barre-worker"), text).unwrap();
        symlink("../lib/barre/barre", folder.join("bin/barre")).unwrap();
    }

    #[test]
    fn the_package_is_told_by_where_the_program_lies() {
        let folder = tempfile::tempdir().unwrap();
        unpacked(folder.path(), "old");
        let archive = Package::of(folder.path().join("lib/barre/barre")).unwrap();
        assert_eq!(archive.ending(), "-linux-x86_64.tar.gz");
        let deb = Package::of(OF_THE_SYSTEM.into()).unwrap();
        assert_eq!(deb.ending(), "-linux-amd64.deb");
        assert!(Package::of("/home/a/barre/target/release/barre".into()).is_none());
    }

    #[test]
    fn the_files_of_the_archive_replace_the_old_ones() {
        let folder = tempfile::tempdir().unwrap();
        let ours = folder.path().join("ours");
        unpacked(&ours, "old");
        fs::write(ours.join("notes"), "mine").unwrap();
        unpacked(&folder.path().join("build/barre-9.0.0"), "new");
        let archive = folder.path().join("barre.tar.gz");
        let status = Command::new("tar")
            .arg("-C")
            .arg(folder.path().join("build"))
            .arg("-czf")
            .arg(&archive)
            .arg("barre-9.0.0")
            .status();
        assert!(status.unwrap().success());
        unpack(&archive, &ours).unwrap();
        for file in ["lib/barre/barre", "lib/barre/barre-worker", "bin/barre"] {
            assert_eq!(fs::read_to_string(ours.join(file)).unwrap(), "new");
        }
        assert_eq!(fs::read_to_string(ours.join("notes")).unwrap(), "mine");
        assert!(!ours.join(".barre-update").exists());
        fs::write(&archive, "broken").unwrap();
        assert!(unpack(&archive, &ours).is_err());
        assert_eq!(fs::read_to_string(ours.join("bin/barre")).unwrap(), "new");
    }
}
