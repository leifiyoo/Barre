//! There is no print dialog of the system here that Barre can use, so it writes
//! a PDF into the folder for downloads and opens it. The viewer prints it.

mod pdf;

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, thread};

use thiserror::Error;

/// Red, green, blue and alpha, row by row from the top.
#[derive(Clone, Copy)]
pub struct Picture<'a> {
    pub width: u32,
    pub rgba: &'a [u8],
}

/// Some rows of one picture, as wide as the sheet.
#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub picture: usize,
    pub from: u32,
    pub rows: u32,
    /// From the top of the sheet, in the units of the sheet.
    pub top: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PrintError {
    #[error("The PDF could not be saved in your Downloads folder.")]
    Dialog,
    #[error("The message could not be made into a PDF.")]
    Printer,
}

/// The width of a sheet in units: 180 mm at 200 dots per inch.
const WIDTH: u32 = 1440;

/// Saves `name.pdf` into the folder for downloads and opens it. `sheets` and
/// `shape` are as on Windows.
pub fn print(
    _owner: isize,
    name: &str,
    pictures: &[Picture<'_>],
    shape: (u32, u32),
    sheets: impl FnOnce(u32, u32) -> Vec<Vec<Part>>,
) -> Result<bool, PrintError> {
    let tall = u64::from(WIDTH) * u64::from(shape.1) / u64::from(shape.0.max(1));
    let tall = u32::try_from(tall).map_err(|_| PrintError::Printer)?;
    let sheets = sheets(WIDTH, tall);
    let bytes = pdf::document(pictures, (WIDTH, tall), &sheets).ok_or(PrintError::Printer)?;
    let folder = downloads().ok_or(PrintError::Dialog)?;
    let file = save(&folder, &file_name(name), &bytes).map_err(|_| PrintError::Dialog)?;
    open(&file);
    Ok(true)
}

/// Whatever a subject says, the name stays inside the folder and is plain.
fn file_name(subject: &str) -> String {
    let plain: String = subject
        .chars()
        .map(|one| match one {
            one if one.is_alphanumeric() || " -_,()".contains(one) => one,
            _ => '_',
        })
        .take(60)
        .collect();
    match plain.trim() {
        "" => "Message".into(),
        name => name.into(),
    }
}

fn downloads() -> Option<PathBuf> {
    let home = env::var_os("HOME").map(PathBuf::from)?;
    // Linux names the folder in the language of the user.
    let asked = cfg!(target_os = "linux").then(|| {
        let said = Command::new("xdg-user-dir").arg("DOWNLOAD").output().ok()?;
        let said = String::from_utf8(said.stdout).ok()?;
        let folder = PathBuf::from(said.trim_end_matches('\n'));
        (folder.is_absolute() && folder != home).then_some(folder)
    });
    let folder = asked.flatten().unwrap_or_else(|| home.join("Downloads"));
    fs::create_dir_all(&folder).ok()?;
    Some(folder)
}

/// Never over a file that is there.
fn save(folder: &Path, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    for number in 1..1000 {
        let file = match number {
            1 => folder.join(format!("{name}.pdf")),
            number => folder.join(format!("{name} ({number}).pdf")),
        };
        match File::create_new(&file) {
            Ok(mut made) => {
                made.write_all(bytes)?;
                return Ok(file);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// The file is saved either way, so a missing viewer is no error.
fn open(file: &Path) {
    let program = match cfg!(target_os = "macos") {
        true => "/usr/bin/open",
        false => "xdg-open",
    };
    let started = Command::new(program)
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut viewer) = started {
        // Without the wait, a dead process stays behind.
        thread::spawn(move || viewer.wait());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_subject_cannot_leave_the_folder() {
        assert_eq!(file_name("../../.bashrc"), "_______bashrc");
        assert_eq!(file_name("  "), "Message");
        assert_eq!(file_name("Grüße (2)"), "Grüße (2)");
    }

    #[test]
    fn a_file_that_is_there_stays() {
        let folder = env::temp_dir().join(format!("barre-pdf-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let first = save(&folder, "a", b"1").unwrap();
        let second = save(&folder, "a", b"2").unwrap();
        let kept = fs::read(&first).unwrap();
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(kept, b"1");
        assert!(second.ends_with("a (2).pdf"));
    }
}
