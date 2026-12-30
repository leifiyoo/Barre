//! macOS has one package, a disk image with the app. Barre copies the app out of
//! it and swaps it with itself.

use barre_i18n::{t, tf};
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::restart;

/// Found at the start, before anything moves.
pub struct Package {
    app: PathBuf,
}

impl Package {
    /// `None` for a Barre that is no app, such as one built by hand.
    pub fn ours() -> Option<Self> {
        if !cfg!(target_arch = "aarch64") {
            return None;
        }
        Self::of(&env::current_exe().ok()?)
    }

    fn of(program: &Path) -> Option<Self> {
        // `<app>/Contents/MacOS/barre`
        let app = program.ancestors().nth(3)?;
        let ours =
            program.ends_with("Contents/MacOS/barre") && app.extension() == Some(OsStr::new("app"));
        ours.then(|| Self {
            app: app.to_owned(),
        })
    }

    /// The end of the name of the file that updates this package.
    pub fn ending(&self) -> &'static str {
        "-macos-arm64.dmg"
    }

    /// Only the `.deb` of Linux does.
    pub fn needs_password(&self) -> bool {
        false
    }

    /// With `relaunch`, Barre has to end then and starts again by itself.
    pub fn install(&self, image: &Path, relaunch: bool) -> Result<(), String> {
        // macOS runs a freshly downloaded app from a copy that cannot change.
        if self.app.to_string_lossy().contains("/AppTranslocation/") {
            return Err(t("Move Barre to Applications, open it again, then update.").into());
        }
        swap(image, &self.app).map_err(|error| {
            tf(
                "Barre could not replace its app: {error}",
                &[("error", &error.to_string())],
            )
        })?;
        if !relaunch {
            return Ok(());
        }
        restart::after_us(
            "/usr/bin/open".as_ref(),
            &["-n".as_ref(), self.app.as_ref()],
        )
        .map_err(|_| t("Barre is updated. Close it and open it again.").into())
    }
}

/// Copies the app out of `image` beside `app`, then swaps the two.
fn swap(image: &Path, app: &Path) -> io::Result<()> {
    let parent = app.parent().ok_or(io::ErrorKind::InvalidInput)?;
    // The app itself changes inode when it is replaced.
    let install = fs::File::open(parent)?;
    install.try_lock()?;
    let beside = tempfile::Builder::new()
        .prefix(".barre-update-")
        .tempdir_in(parent)?;
    let mount = tempfile::Builder::new()
        .prefix("image-")
        .tempdir_in(image.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    run(Command::new("/usr/bin/hdiutil")
        .args([
            "attach",
            "-nobrowse",
            "-readonly",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(mount.path())
        .arg(image))?;
    let new = beside.path().join("Barre.app");
    let copied = run(Command::new("/usr/bin/ditto")
        .arg(mount.path().join("Barre.app"))
        .arg(&new));
    if run(Command::new("/usr/bin/hdiutil")
        .arg("detach")
        .arg(mount.path()))
    .is_err()
    {
        // Never try to remove a directory while the image is still mounted there.
        let _ = mount.keep();
    }
    copied?;
    if !new.join("Contents/MacOS/barre").is_file()
        || !new.join("Contents/MacOS/barre-worker").is_file()
    {
        return Err(io::Error::other(t("The archive is not complete.")));
    }
    let old = beside.path().join("old.app");
    fs::rename(app, &old)?;
    if let Err(error) = fs::rename(&new, app) {
        if fs::rename(&old, app).is_err() {
            // The old application is the only recoverable copy.
            let _ = beside.keep();
        }
        return Err(error);
    }
    Ok(())
}

fn run(command: &mut Command) -> io::Result<()> {
    let status = command.stdout(Stdio::null()).status()?;
    match status.success() {
        true => Ok(()),
        false => Err(io::Error::other(t("The disk image could not be read."))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(at: &Path, text: &str) {
        fs::create_dir_all(at.join("Contents/MacOS")).unwrap();
        fs::write(at.join("Contents/MacOS/barre"), text).unwrap();
        fs::write(at.join("Contents/MacOS/barre-worker"), text).unwrap();
    }

    #[test]
    fn only_a_program_inside_of_an_app_is_a_package() {
        let package = Package::of(Path::new("/Applications/Barre.app/Contents/MacOS/barre"));
        assert_eq!(package.unwrap().app, Path::new("/Applications/Barre.app"));
        assert!(Package::of(Path::new("/a/target/release/barre")).is_none());
    }

    #[test]
    fn the_app_of_the_image_replaces_the_old_one() {
        let folder = tempfile::tempdir().unwrap();
        let ours = folder.path().join("Barre.app");
        app(&ours, "old");
        fs::create_dir(folder.path().join(".barre-update")).unwrap();
        fs::write(folder.path().join(".barre-update/note"), "mine").unwrap();
        app(&folder.path().join("dmg/Barre.app"), "new");
        let image = folder.path().join("barre.dmg");
        run(Command::new("/usr/bin/hdiutil")
            .args([
                "create",
                "-volname",
                "Barre",
                "-format",
                "UDZO",
                "-srcfolder",
            ])
            .arg(folder.path().join("dmg"))
            .arg(&image))
        .unwrap();
        swap(&image, &ours).unwrap();
        let program = ours.join("Contents/MacOS/barre");
        assert_eq!(fs::read_to_string(&program).unwrap(), "new");
        assert_eq!(
            fs::read_to_string(folder.path().join(".barre-update/note")).unwrap(),
            "mine"
        );
        fs::write(&image, "broken").unwrap();
        assert!(swap(&image, &ours).is_err());
        assert_eq!(fs::read_to_string(&program).unwrap(), "new");
    }
}
