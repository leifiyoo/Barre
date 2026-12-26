//! Asks the update server and gets an installer from it.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use barre_net::Download;
use sha2::{Digest, Sha256};

use super::{Release, UpdateError, Version};

/// Where the releases of Barre are.
const HOME: &str = "https://github.com/leifiyoo/Barre/releases";
/// The public half of the key that signs them. Empty until there is one.
const KEY: &str = include_str!("../../../../packaging/update.pub");
const LIST: &str = "release.txt";
const SIGNATURE: &str = "release.txt.minisig";
/// Ten times what the installer has today.
const LARGEST: u64 = 300 * 1024 * 1024;

/// Where releases are, and the public half of the key that signs them.
#[derive(Clone)]
pub struct Source {
    /// Without a slash at the end.
    address: String,
    key: String,
}

impl Source {
    /// The releases of Barre and the key in `packaging/update.pub`, unless whoever
    /// builds it says otherwise. `None` without a key: this build cannot update
    /// itself.
    pub fn built_in() -> Option<Self> {
        let home = format!("{HOME}/latest/download");
        Self::new(
            option_env!("BARRE_UPDATE_ADDRESS")
                .filter(|set| !set.is_empty())
                .unwrap_or(&home),
            option_env!("BARRE_UPDATE_KEY")
                .filter(|set| !set.is_empty())
                .unwrap_or_else(|| key_in(KEY)),
        )
    }

    /// The page that says what `version` brought, if the releases are on a page
    /// like that of GitHub.
    pub fn notes(&self, version: Version) -> Option<String> {
        let releases = self.address.strip_suffix("/latest/download")?;
        Some(format!("{releases}/tag/v{version}"))
    }

    pub(super) fn new(address: &str, key: &str) -> Option<Self> {
        let address = address.trim_end_matches('/');
        (address.starts_with("https://") && !key.is_empty()).then(|| Self {
            address: address.to_owned(),
            key: key.to_owned(),
        })
    }

    fn url(&self, file: &str) -> String {
        format!("{}/{file}", self.address)
    }
}

/// The key is the last line of a public key file of minisign.
fn key_in(file: &str) -> &str {
    file.lines().next_back().unwrap_or_default().trim()
}

/// The newest release, if it is newer than `ours`. An older one is signed as
/// well, and somebody could offer it to bring back an old hole.
pub fn check(
    http: &dyn Download,
    source: &Source,
    ours: Version,
) -> Result<Option<Release>, UpdateError> {
    let get = |file| http.get(&source.url(file)).ok_or(UpdateError::NoAnswer);
    let (list, signature) = (get(LIST)?, get(SIGNATURE)?);
    let signature = String::from_utf8(signature).map_err(|_| UpdateError::NotGenuine)?;
    let release = Release::read(&list, &signature, &source.key)?;
    Ok(Some(release).filter(|release| release.version > ours))
}

/// Saves the newest file of the kind that ends in `ending` in `folder`, which holds nothing else and is emptied
/// first. It is there only if it is the one that was signed. Asks again which one
/// is the newest, because the server drops older ones and the user may click days
/// after Barre looked.
pub fn download(
    http: &dyn Download,
    source: &Source,
    ours: Version,
    ending: &str,
    folder: &Path,
) -> Result<PathBuf, UpdateError> {
    let release = check(http, source, ours)?.ok_or(UpdateError::Gone)?;
    let file = release.file(ending).ok_or(UpdateError::Gone)?;
    clear(folder)?;
    fs::create_dir_all(folder)?;
    let path = folder.join(&file.name);
    let mut to = Summed {
        file: File::create_new(&path)?,
        sum: Sha256::new(),
        trouble: None,
    };
    let arrived = http.save(&source.url(&file.name), &mut to, LARGEST);
    let Summed {
        file: saved,
        sum,
        trouble,
    } = to;
    // Windows does not delete a file that is open.
    drop(saved);
    let result = match trouble {
        Some(error) => Err(error.into()),
        None if !arrived => Err(UpdateError::NoAnswer),
        None if sum.finalize()[..] != file.sha256 => Err(UpdateError::NotGenuine),
        None => Ok(path),
    };
    if result.is_err() {
        // The first error says more, and the next try empties the folder too.
        let _ = clear(folder);
    }
    result
}

/// Removes installers from before.
pub fn clear(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Sums up what it writes, and keeps the reason if that fails.
struct Summed {
    file: File,
    sum: Sha256,
    trouble: Option<io::Error>,
}

impl Write for Summed {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self.file.write_all(bytes) {
            Ok(()) => {
                self.sum.update(bytes);
                Ok(bytes.len())
            }
            Err(error) => {
                let kind = error.kind();
                self.trouble = Some(error);
                Err(kind.into())
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use barre_net::Http;

    use super::*;
    use crate::update::tests::Signer;

    const INSTALLER: &[u8] = b"MZ the installer";

    #[derive(Default)]
    struct Server {
        files: HashMap<String, Vec<u8>>,
        /// The line breaks in the middle of a large file.
        breaks: bool,
        asked: Mutex<Vec<String>>,
    }

    impl Http for Server {
        fn get(&self, url: &str) -> Option<Vec<u8>> {
            self.asked.lock().unwrap().push(url.to_owned());
            self.files.get(url).cloned()
        }
    }

    impl Download for Server {
        fn save(&self, url: &str, to: &mut dyn Write, _: u64) -> bool {
            let Some(file) = self.get(url) else {
                return false;
            };
            let end = if self.breaks {
                file.len() / 2
            } else {
                file.len()
            };
            to.write_all(&file[..end]).is_ok() && !self.breaks
        }
    }

    fn offers(version: &str) -> (Server, Source) {
        let signer = Signer::new();
        let sum = Sha256::digest(INSTALLER);
        let sum: String = sum.iter().map(|byte| format!("{byte:02x}")).collect();
        let list = format!("version {version}\nfile a-setup.exe\nsha256 {sum}\n");
        let source = Source::new("https://updates.example/new/", &signer.key).unwrap();
        let files = [
            (LIST, list.clone().into_bytes()),
            (SIGNATURE, signer.sign(&list).into_bytes()),
            ("a-setup.exe", INSTALLER.to_vec()),
        ];
        let files = files.map(|(name, file)| (source.url(name), file)).into();
        let server = Server {
            files,
            ..Server::default()
        };
        (server, source)
    }

    fn ours() -> Version {
        Version::parse("0.2.0").unwrap()
    }

    #[test]
    fn only_a_newer_version_is_offered() {
        for (version, newer) in [("0.2.1", true), ("0.2.0", false), ("0.1.9", false)] {
            let (server, source) = offers(version);
            let found = check(&server, &source, ours()).unwrap();
            assert_eq!(found.is_some(), newer, "{version}");
        }
    }

    #[test]
    fn a_missing_or_changed_answer_offers_nothing() {
        let (mut server, source) = offers("0.3.0");
        let list = server.files.remove(&source.url(LIST)).unwrap();
        let none = check(&server, &source, ours());
        assert!(matches!(none, Err(UpdateError::NoAnswer)));
        let changed = [&list[..], b"\n"].concat();
        server.files.insert(source.url(LIST), changed);
        let changed = check(&server, &source, ours());
        assert!(matches!(changed, Err(UpdateError::NotGenuine)));
    }

    #[test]
    fn the_signed_installer_is_saved_alone() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("update");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("version.dll"), "planted").unwrap();
        let (server, source) = offers("0.3.0");
        let path = download(&server, &source, ours(), "-setup.exe", &folder).unwrap();
        assert_eq!(fs::read(&path).unwrap(), INSTALLER);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        clear(&folder).unwrap();
        clear(&folder).unwrap();
        assert!(!folder.exists());
    }

    #[test]
    fn a_changed_or_cut_off_installer_does_not_stay() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("update");
        let (mut server, source) = offers("0.3.0");
        server.breaks = true;
        let cut_off = download(&server, &source, ours(), "-setup.exe", &folder);
        assert!(matches!(cut_off, Err(UpdateError::NoAnswer)));
        assert!(!folder.exists());
        server.breaks = false;
        server
            .files
            .insert(source.url("a-setup.exe"), b"MZ other".into());
        let changed = download(&server, &source, ours(), "-setup.exe", &folder);
        assert!(matches!(changed, Err(UpdateError::NotGenuine)));
        assert!(!folder.exists());
    }

    #[test]
    fn a_release_that_was_withdrawn_is_not_installed() {
        let folder = tempfile::tempdir().unwrap();
        let (server, source) = offers("0.2.0");
        let gone = download(
            &server,
            &source,
            ours(),
            "-setup.exe",
            &folder.path().join("update"),
        );
        assert!(matches!(gone, Err(UpdateError::Gone)));
        let asked = server.asked.lock().unwrap();
        assert!(!asked.contains(&source.url("a-setup.exe")));
    }

    #[test]
    fn a_release_without_a_file_for_this_system_keeps_what_is_there() {
        let folder = tempfile::tempdir().unwrap();
        let (server, source) = offers("0.3.0");
        let dmg = "-macos-arm64.dmg";
        let gone = download(&server, &source, ours(), dmg, folder.path());
        assert!(matches!(gone, Err(UpdateError::Gone)));
        assert!(folder.path().exists());
    }

    #[test]
    fn the_notes_of_a_version_are_beside_its_files() {
        let at = |address| Source::new(address, "key").unwrap().notes(ours());
        let notes = at("https://github.com/a/b/releases/latest/download");
        let tag = "https://github.com/a/b/releases/tag/v0.2.0";
        assert_eq!(notes.as_deref(), Some(tag));
        assert_eq!(at("https://updates.example/new"), None);
    }

    #[test]
    fn the_key_is_read_from_a_public_key_file() {
        assert_eq!(key_in("untrusted comment: x\nRWQabc\n"), "RWQabc");
        assert_eq!(key_in("RWQabc"), "RWQabc");
        assert_eq!(key_in(""), "");
    }

    #[test]
    fn an_address_without_encryption_or_a_key_is_no_source() {
        assert!(Source::new("http://updates.example", "key").is_none());
        assert!(Source::new("https://updates.example", "").is_none());
    }
}
