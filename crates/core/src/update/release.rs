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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    /// The name of the installer, without a folder.
    pub(super) file: String,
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
}

fn parse(list: &str) -> Option<Release> {
    let mut lines = list.lines();
    let mut value = |name: &str| lines.next()?.strip_prefix(name)?.strip_prefix(' ');
    let release = Release {
        version: Version::parse(value("version")?)?,
        file: installer(value("file")?)?,
        sha256: sum(value("sha256")?)?,
    };
    lines.next().is_none().then_some(release)
}

/// A plain name that can lead nowhere else.
fn installer(name: &str) -> Option<String> {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b".-_".contains(&byte);
    let stem = name.strip_suffix(".exe")?;
    let fine = !stem.is_empty() && !stem.contains("..") && stem.bytes().all(plain);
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
        let read = Release::read(text.as_bytes(), &signer.sign(&text), &signer.key).unwrap();
        assert_eq!(read.version.to_string(), "0.2.10");
        assert_eq!(read.file, "barre-0.2.10-setup.exe");
        assert_eq!(read.sha256, [0x0f; 32]);
    }

    #[test]
    fn a_changed_list_or_another_key_is_refused() {
        let (signer, other) = (Signer::new(), Signer::new());
        let text = list("0.2.0", "a.exe", &"0f".repeat(32));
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
            list("0.2", "a.exe", &good),
            list("1.2.3.4", "a.exe", &good),
            list("+1.2.3", "a.exe", &good),
            list("0.2.0", "..\\a.exe", &good),
            list("0.2.0", "../a.exe", &good),
            list("0.2.0", "C:a.exe", &good),
            list("0.2.0", "a.exe:b.exe", &good),
            list("0.2.0", "a.cmd", &good),
            list("0.2.0", ".exe", &good),
            list("0.2.0", "a.exe", "0f"),
            list("0.2.0", "a.exe", &"zz".repeat(32)),
            list("0.2.0", "a.exe", &"+f".repeat(32)),
            format!("{}more\n", list("0.2.0", "a.exe", &good)),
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
