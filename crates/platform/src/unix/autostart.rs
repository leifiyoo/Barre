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
    if misplaced(&program) {
        return Err(io::ErrorKind::Unsupported.into());
    }
    let program = program.to_str().ok_or(io::ErrorKind::InvalidFilename)?;
    if !valid_word(program) || !valid_word(argument) || !Path::new(program).is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let entry = entry(program, argument);
    // macOS tells the user of every new one, so it is only written if it changed.
    if fs::read_to_string(&file).is_ok_and(|there| there == entry) {
        return Ok(());
    }
    fs::write(file, entry)
}

/// A desktop entry or a launch agent cannot faithfully store a path with line breaks.
fn valid_word(word: &str) -> bool {
    !word.is_empty() && !word.chars().any(char::is_control)
}

/// True if `program` runs from a place that is gone at the next sign-in: the copy
/// that macOS makes of a downloaded app, or the disk image it came in.
pub fn misplaced(program: &Path) -> bool {
    cfg!(target_os = "macos")
        && (program.to_string_lossy().contains("/AppTranslocation/")
            || program.starts_with("/Volumes/Barre"))
}

/// True if the user turned the start at sign-in off in the settings of the
/// system. Only macOS says.
#[cfg(target_os = "macos")]
pub fn blocked() -> bool {
    use objc2_foundation::{NSString, NSURL};
    use objc2_service_management::{SMAppService, SMAppServiceStatus};

    let Ok(file) = file() else {
        return false;
    };
    let Some(path) = file.to_str().filter(|_| file.exists()) else {
        return false;
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    // SAFETY: takes the address of a file and gives a number back.
    let status = unsafe { SMAppService::statusForLegacyURL(&url) };
    status == SMAppServiceStatus::RequiresApproval
}

#[cfg(not(target_os = "macos"))]
pub fn blocked() -> bool {
    false
}

/// Opens the page of the system where it is allowed. Only macOS has one.
pub fn open_settings() {
    #[cfg(target_os = "macos")]
    {
        // SAFETY: takes nothing and only opens System Settings.
        unsafe { objc2_service_management::SMAppService::openSystemSettingsLoginItems() };
    }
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
         <key>AssociatedBundleIdentifiers</key><string>app.barre.Barre</string>\
         <key>EnvironmentVariables</key><dict>\
         <key>MallocNanoZone</key><string>0</string>\
         <key>MallocLargeCache</key><string>0</string>\
         <key>MallocSpaceEfficient</key><string>1</string>\
         </dict>\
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
    // First the desktop-entry parser unescapes a string, then Exec unquotes it.
    // The literal backslash therefore needs four backslashes on disk.
    let mut quoted = String::new();
    for one in program.chars() {
        match one {
            '\\' => quoted.push_str(r"\\\\"),
            '"' | '`' | '$' => {
                quoted.push_str(r"\\");
                quoted.push(one);
            }
            '%' => quoted.push_str("%%"),
            _ => quoted.push(one),
        }
    }
    format!("[Desktop Entry]\nType=Application\nName=Barre\nExec=\"{quoted}\" {argument}\n")
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    use super::*;

    #[test]
    fn a_path_keeps_its_literal_characters() {
        let path = "/a b/\"x\"\\b%f";
        let built = entry(path, "--background");
        let exec = built.lines().find(|line| line.starts_with("Exec="));
        assert_eq!(exec, Some(r#"Exec="/a b/\\"x\\"\\\\b%%f" --background"#));
        assert!(!valid_word("/a\nb"));
        assert!(!valid_word("/a\rb"));
    }
}
