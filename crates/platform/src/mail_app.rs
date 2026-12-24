//! Tells Windows that Barre can write mails and open mail files. The user still
//! chooses in the settings of Windows.

use std::io;
use std::path::Path;

use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows_registry::{CURRENT_USER, Key};

const LINK: &str = "Barre.mailto";
const FILE: &str = "Barre.eml";
const CLIENT: &str = "Clients\\Mail\\Barre";
const KNOWN: &str = "RegisteredApplications";

/// Writes only below the key of this user. `argument` stands before what is
/// opened.
pub fn register(program: &Path, argument: &str) -> io::Result<()> {
    let software = CURRENT_USER.create("Software").map_err(failed)?;
    write(&software, program, argument).map_err(failed)
}

/// Takes all of it back.
pub fn unregister() -> io::Result<()> {
    let software = CURRENT_USER.create("Software").map_err(failed)?;
    remove(&software).map_err(failed)
}

fn failed(error: windows::core::Error) -> io::Error {
    io::Error::other(error.message())
}

fn write(software: &Key, program: &Path, argument: &str) -> windows::core::Result<()> {
    let program = program.display();
    // A link with a quote in it could add arguments. So `argument` stands first,
    // and Barre takes exactly one more after it or does not start.
    let command = format!("\"{program}\" {argument} \"%1\"");
    let icon = format!("\"{program}\",0");
    for (kind, title) in [(LINK, "Mail link"), (FILE, "Mail message")] {
        let class = software.create(format!("Classes\\{kind}"))?;
        class.set_string("", title)?;
        if kind == LINK {
            class.set_string("URL Protocol", "")?;
        }
        class.create("DefaultIcon")?.set_string("", &icon)?;
        let open = class.create("shell\\open\\command")?;
        open.set_string("", &command)?;
    }
    let client = software.create(CLIENT)?;
    client.set_string("", "Barre")?;
    let able = client.create("Capabilities")?;
    able.set_string("ApplicationName", "Barre")?;
    able.set_string("ApplicationDescription", "Reads and sends mail.")?;
    able.set_string("ApplicationIcon", &icon)?;
    able.create("URLAssociations")?.set_string("mailto", LINK)?;
    able.create("FileAssociations")?.set_string(".eml", FILE)?;
    let known = software.create(KNOWN)?;
    known.set_string("Barre", "Software\\Clients\\Mail\\Barre\\Capabilities")
}

fn remove(software: &Key) -> windows::core::Result<()> {
    let classes = [LINK, FILE].map(|kind| format!("Classes\\{kind}"));
    for key in classes.iter().map(String::as_str).chain([CLIENT]) {
        unless_missing(software.remove_tree(key))?;
    }
    match software.open(KNOWN) {
        Ok(_) => unless_missing(software.create(KNOWN)?.remove_value("Barre")),
        // Nobody has ever registered an app.
        Err(_) => Ok(()),
    }
}

pub(crate) fn unless_missing(done: windows::core::Result<()>) -> windows::core::Result<()> {
    match done {
        Err(error) if error.code() == ERROR_FILE_NOT_FOUND.into() => Ok(()),
        done => done,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_taken_back_and_nothing_else() {
        let place = format!("Software\\BarreTestAway{}", std::process::id());
        let root = CURRENT_USER.create(&place).unwrap();
        let known = root.create("RegisteredApplications").unwrap();
        known.set_string("Other", "stays").unwrap();
        write(&root, Path::new("C:\\barre.exe"), "--open").unwrap();
        let gone = [remove(&root), remove(&root)];
        let names: Vec<_> = known.values().unwrap().map(|(name, _)| name).collect();
        let classes = root.open("Classes").unwrap().keys().unwrap().count();
        let client = root.open("Clients\\Mail\\Barre").is_ok();
        CURRENT_USER.remove_tree(&place).unwrap();
        assert!(gone.iter().all(Result::is_ok), "{gone:?}");
        assert_eq!((names, classes, client), (vec!["Other".into()], 0, false));
    }

    #[test]
    fn windows_finds_a_command_that_takes_one_argument() {
        let place = format!("Software\\BarreTest{}", std::process::id());
        let root = CURRENT_USER.create(&place).unwrap();
        let program = Path::new("C:\\Program Files\\Barre\\barre.exe");
        let written = write(&root, program, "--open");
        let read = |path: &str, name: &str| root.open(path).unwrap().get_string(name).unwrap();
        let link = read("Classes\\Barre.mailto\\shell\\open\\command", "");
        let protocol = read("Classes\\Barre.mailto", "URL Protocol");
        let able = "Clients\\Mail\\Barre\\Capabilities";
        let file = read(&format!("{able}\\FileAssociations"), ".eml");
        let named = read("RegisteredApplications", "Barre");
        CURRENT_USER.remove_tree(&place).unwrap();
        written.unwrap();
        assert_eq!(
            link,
            "\"C:\\Program Files\\Barre\\barre.exe\" --open \"%1\""
        );
        assert_eq!((protocol.as_str(), file.as_str()), ("", FILE));
        assert_eq!(named, format!("Software\\{able}"));
    }
}
