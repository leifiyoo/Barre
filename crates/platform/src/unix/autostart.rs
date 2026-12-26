//! Starts Barre when the user signs in: a desktop file in `~/.config/autostart`
//! on Linux, a launch agent on macOS.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// Starts `program` with `argument` at every sign-in. The argument is one of
/// ours, so it needs no quoting.
pub fn enable(program: &Path, argument: &str) -> io::Result<()> {
    let file = file()?;
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    // An AppImage runs from a folder that is gone after it ends.
    let program = env::var_os("APPIMAGE").map_or_else(|| program.to_owned(), PathBuf::from);
    let program = program.to_str().ok_or(io::ErrorKind::InvalidFilename)?;
    fs::write(file, entry(program, argument))
}

/// Fine if there was nothing to take back.
pub fn disable() -> io::Result<()> {
    match fs::remove_file(file()?) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

fn home() -> io::Result<PathBuf> {
    let home = env::var_os("HOME").map(PathBuf::from);
    home.filter(|home| home.is_absolute())
        .ok_or_else(|| io::ErrorKind::NotFound.into())
}

#[cfg(target_os = "macos")]
fn file() -> io::Result<PathBuf> {
    Ok(home()?.join("Library/LaunchAgents/app.barre.Barre.plist"))
}

#[cfg(target_os = "macos")]
fn entry(program: &str, argument: &str) -> String {
    let program = program
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <plist version=\"1.0\"><dict>\
         <key>Label</key><string>app.barre.Barre</string>\
         <key>ProgramArguments</key><array><string>{program}</string><string>{argument}</string></array>\
         <key>RunAtLoad</key><true/>\
         </dict></plist>\n"
    )
}

#[cfg(not(target_os = "macos"))]
fn file() -> io::Result<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let config = match config.filter(|path| path.is_absolute()) {
        Some(config) => config,
        None => home()?.join(".config"),
    };
    Ok(config.join("autostart/barre.desktop"))
}

#[cfg(not(target_os = "macos"))]
fn entry(program: &str, argument: &str) -> String {
    // Quoting of the `Exec` key: these four get a backslash, `%` is doubled.
    let mut quoted = String::new();
    for one in program.chars() {
        match one {
            '"' | '`' | '$' | '\\' => quoted.push_str("\\\\"),
            '%' => quoted.push('%'),
            '\n' => continue,
            _ => {}
        }
        quoted.push(one);
    }
    format!("[Desktop Entry]\nType=Application\nName=Barre\nExec=\"{quoted}\" {argument}\n")
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    use super::*;

    #[test]
    fn a_path_cannot_add_lines_or_arguments() {
        let entry = entry("/a b/\"x\"\n%f", "--background");
        assert!(
            entry.ends_with("Exec=\"/a b/\\\\\"x\\\\\"%%f\" --background\n"),
            "{entry}"
        );
    }
}
