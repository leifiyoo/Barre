//! Where Barre keeps its files.

use std::env;
use std::path::PathBuf;

use barre_core::engine::Places;

/// In the local part of the profile, which Windows does not copy to other
/// computers. `None` if Windows does not name it.
fn data() -> Option<PathBuf> {
    let local = PathBuf::from(env::var_os("LOCALAPPDATA")?);
    local.is_absolute().then(|| local.join("Barre"))
}

pub fn log() -> Option<PathBuf> {
    Some(data()?.join("log"))
}

/// The model that turns speech into text.
pub fn speech() -> Option<PathBuf> {
    Some(data()?.join("speech"))
}

/// Holds the installer of a newer version and the copy of Barre that runs it, and
/// nothing else.
pub fn update() -> Option<PathBuf> {
    Some(data()?.join("update"))
}

/// Where the window was last.
pub fn window() -> Option<PathBuf> {
    Some(data()?.join("window"))
}

/// The licenses of the libraries. The installer puts them beside the program.
pub fn licenses() -> Option<PathBuf> {
    let file = env::current_exe().ok()?.with_file_name("licenses.txt");
    file.is_file().then_some(file)
}

pub fn places() -> Option<Places> {
    Some(Places {
        data: data()?,
        // Always the one beside this program, never one from the search path.
        worker: env::current_exe().ok()?.with_file_name("barre-worker.exe"),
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
