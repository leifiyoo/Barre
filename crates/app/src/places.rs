//! Where Barre keeps its files.

use std::env;
use std::path::PathBuf;

use barre_core::engine::Places;

/// In the local part of the profile, which Windows does not copy to other
/// computers. `None` if Windows does not name it.
#[cfg(windows)]
fn data() -> Option<PathBuf> {
    let local = PathBuf::from(env::var_os("LOCALAPPDATA")?);
    local.is_absolute().then(|| local.join("Barre"))
}

#[cfg(target_os = "macos")]
fn data() -> Option<PathBuf> {
    let home = PathBuf::from(env::var_os("HOME")?);
    home.is_absolute()
        .then(|| home.join("Library/Application Support/Barre"))
}

/// `$XDG_DATA_HOME/barre`, or `~/.local/share/barre`.
#[cfg(target_os = "linux")]
fn data() -> Option<PathBuf> {
    let set = env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    let share = match set.filter(|path| path.is_absolute()) {
        Some(set) => set,
        None => PathBuf::from(env::var_os("HOME")?).join(".local/share"),
    };
    share.is_absolute().then(|| share.join("barre"))
}

pub fn log() -> Option<PathBuf> {
    Some(data()?.join("log"))
}

/// Holds the files of a newer version while Barre installs it, and nothing else.
#[cfg(unix)]
pub fn update() -> Option<PathBuf> {
    Some(data()?.join("update"))
}

/// Holds all mail. It is there once Barre ran.
pub fn database() -> Option<PathBuf> {
    Some(data()?.join("mail.db"))
}

/// The picture of Barre for the notifications of Windows.
pub fn notification_icon() -> Option<PathBuf> {
    Some(data()?.join("notification.png"))
}

/// Where the window was last.
pub fn window() -> Option<PathBuf> {
    Some(data()?.join("window"))
}

/// The licenses of the libraries. The installer puts them beside the program.
/// The packages for Linux and macOS have them elsewhere.
pub fn licenses() -> Option<PathBuf> {
    let program = env::current_exe().ok()?;
    let beside = [
        "licenses.txt",
        "../Resources/licenses.txt",
        "../../share/doc/barre/licenses.txt",
    ];
    let folder = program.parent()?;
    beside
        .iter()
        .map(|name| folder.join(name))
        .find(|file| file.is_file())
}

pub fn places() -> Option<Places> {
    Some(Places {
        data: data()?,
        // Always the one beside this program, never one from the search path.
        worker: env::current_exe()
            .ok()?
            .with_file_name(format!("barre-worker{}", env::consts::EXE_SUFFIX)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_places_are_whole_paths() {
        let places = places().unwrap();
        assert!(places.data.is_absolute() && places.worker.is_absolute());
        assert!(log().unwrap().starts_with(&places.data));
    }
}
