//! What the signed list of a release says.

use std::fmt;

use minisign_verify::{PublicKey, Signature};

use super::UpdateError;

/// Three numbers, such as 0.2.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(number);
        let version = Self(parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(version)
    }
}

/// Digits only: `parse` alone would also take a sign.
fn number(text: &str) -> Option<u32> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| text.parse().ok())?
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// The endings of the files that Barre can install, one per kind of package.
const ENDINGS: [&str; 4] = [
    "-setup.exe",
    "-macos-arm64.dmg",
    "-linux-amd64.deb",
    "-linux-x86_64.tar.gz",
];
/// More than there are kinds, so that a new one does not stop old versions.
const MOST_FILES: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub(super) files: Vec<File>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct File {
    /// The name without a folder.
    pub(super) name: String,
    pub(super) sha256: [u8; 32],
}

impl Release {
    /// Believes nothing in `list` before `signature` fits it and `key`.
    pub fn read(list: &[u8], signature: &str, key: &str) -> Result<Self, UpdateError> {
        let genuine = || {
            let key = PublicKey::from_base64(key).ok()?;
            let signature = Signature::decode(signature).ok()?;
            key.verify(list, &signature, false).ok()
        };
        genuine().ok_or(UpdateError::NotGenuine)?;
        let list = std::str::from_utf8(list).ok();
        list.and_then(parse).ok_or(UpdateError::Unreadable)
    }

    /// The file for the kind of package that ends in `ending`.
    pub(super) fn file(&self, ending: &str) -> Option<&File> {
        self.files.iter().find(|file| file.name.ends_with(ending))
    }
}

/// A line with the version, then two lines for each file.
fn parse(list: &str) -> Option<Release> {
    let mut lines = list.lines().peekable();
    let version = Version::parse(value(lines.next()?, "version")?)?;
    let mut files = Vec::new();
    while lines.peek().is_some() {
        files.push(File {
            name: plain_name(value(lines.next()?, "file")?)?,
            sha256: sum(value(lines.next()?, "sha256")?)?,
        });
        if files.len() > MOST_FILES {
            return None;
        }
    }
    (!files.is_empty()).then_some(Release { version, files })
}

fn value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    line.strip_prefix(name)?.strip_prefix(' ')
}

/// A name that can lead nowhere else.
fn plain_name(name: &str) -> Option<String> {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b".-_".contains(&byte);
    let ending = ENDINGS.iter().find(|ending| name.ends_with(*ending))?;
    let stem = name.strip_suffix(ending)?;
    let fine = !stem.is_empty() && !name.contains("..") && name.bytes().all(plain);
    fine.then(|| name.to_owned())
}

fn sum(text: &str) -> Option<[u8; 32]> {
    let digits: &[u8; 64] = text.as_bytes().try_into().ok()?;
    let digit = |byte: u8| char::from(byte).to_digit(16);
    let mut sum = [0; 32];
    for (byte, [high, low]) in sum.iter_mut().zip(digits.as_chunks().0) {
        *byte = u8::try_from(digit(*high)? << 4 | digit(*low)?).ok()?;
    }
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::tests::Signer;

    fn list(version: &str, file: &str, sha256: &str) -> String {
        format!("version {version}\nfile {file}\nsha256 {sha256}\n")
    }

    #[test]
    fn a_signed_list_is_read() {
        let signer = Signer::new();
        let text = list("0.2.10", "barre-0.2.10-setup.exe", &"0f".repeat(32));
        let text = format!(
            "{text}file barre-0.2.10-linux-amd64.deb\nsha256 {}\n",
            "1e".repeat(32)
        );
        let read = Release::read(text.as_bytes(), &signer.sign(&text), &signer.key).unwrap();
        assert_eq!(read.version.to_string(), "0.2.10");
        let setup = read.file("-setup.exe").unwrap();
        assert_eq!(setup.name, "barre-0.2.10-setup.exe");
        assert_eq!(setup.sha256, [0x0f; 32]);
        assert_eq!(read.file("-linux-amd64.deb").unwrap().sha256, [0x1e; 32]);
        assert!(read.file("-macos-arm64.dmg").is_none());
    }

    #[test]
    fn a_changed_list_or_another_key_is_refused() {
        let (signer, other) = (Signer::new(), Signer::new());
        let text = list("0.2.0", "a-setup.exe", &"0f".repeat(32));
        let signature = signer.sign(&text);
        let changed = text.replace("0.2.0", "0.3.0");
        for (text, signature, key) in [
            (&changed, &signature, &signer.key),
            (&text, &signature, &other.key),
            (&text, &other.sign(&text), &signer.key),
            (&text, &String::new(), &signer.key),
            (&text, &"no signature".to_owned(), &signer.key),
            (&text, &signature, &"no key".to_owned()),
        ] {
            let read = Release::read(text.as_bytes(), signature, key);
            assert!(matches!(read, Err(UpdateError::NotGenuine)));
        }
    }

    #[test]
    fn a_signed_list_that_makes_no_sense_is_refused() {
        let signer = Signer::new();
        let good = "0f".repeat(32);
        for text in [
            String::new(),
            list("0.2", "a-setup.exe", &good),
            list("1.2.3.4", "a-setup.exe", &good),
            list("+1.2.3", "a-setup.exe", &good),
            list("0.2.0", "..\\a-setup.exe", &good),
            list("0.2.0", "../a-setup.exe", &good),
            list("0.2.0", "C:a-setup.exe", &good),
            list("0.2.0", "a.exe:b-setup.exe", &good),
            list("0.2.0", "a.cmd", &good),
            list("0.2.0", "-setup.exe", &good),
            list("0.2.0", "a-setup.exe", "0f"),
            list("0.2.0", "a-setup.exe", &"zz".repeat(32)),
            list("0.2.0", "a-setup.exe", &"+f".repeat(32)),
            format!("{}more\n", list("0.2.0", "a-setup.exe", &good)),
            format!("{}file b-setup.exe\n", list("0.2.0", "a-setup.exe", &good)),
            "version 0.2.0\n".to_owned(),
        ] {
            let read = Release::read(text.as_bytes(), &signer.sign(&text), &signer.key);
            assert!(matches!(read, Err(UpdateError::Unreadable)), "{text}");
        }
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        let version = |text| Version::parse(text).unwrap();
        assert!(version("0.10.0") > version("0.9.9"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert!(version("0.1.0") == version("0.1.0"));
    }
}
