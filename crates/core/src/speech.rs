//! Gets the model that turns speech into text, once, after a click. Its files
//! are named here with their checksums, so that nothing else is ever read.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use barre_net::Download;
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Whisper "base" of OpenAI, under the Apache 2.0 license, at one fixed revision.
const ADDRESS: &str = "https://huggingface.co/openai/whisper-base/resolve";
const REVISION: &str = "e37978b90ca9030d5170a5c07aadb050351a65bb";

pub struct ModelFile {
    name: &'static str,
    size: u64,
    sha256: &'static str,
}

const FILES: [ModelFile; 3] = [
    ModelFile {
        name: "config.json",
        size: 1_983,
        sha256: "a153c53883a6799b6f056b4a8d1a515c9926d03994682ba88a7616618d7da0c1",
    },
    ModelFile {
        name: "tokenizer.json",
        size: 2_480_466,
        sha256: "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566",
    },
    ModelFile {
        name: "model.safetensors",
        size: 290_403_936,
        sha256: "07cadb9f25677c8d50df603e66a98fbd842cce45047139baeb16e6219a1e807b",
    },
];

/// What the download takes, in MB.
pub fn megabytes() -> u64 {
    FILES.iter().map(|file| file.size).sum::<u64>() / 1_000_000
}

#[derive(Debug, Error)]
pub enum ModelError {
    #[error("The speech model could not be downloaded. Check the connection and try again.")]
    NoAnswer,
    #[error("The download was not the expected file, so it was deleted. Try again.")]
    Wrong,
    #[error("The speech model could not be saved: {0}")]
    NotSaved(#[from] io::Error),
}

/// Whether all files are there. Each was checked before it got its name.
pub fn is_there(folder: &Path) -> bool {
    FILES.iter().all(|file| {
        let found = fs::metadata(folder.join(file.name));
        found.is_ok_and(|found| found.len() == file.size)
    })
}

/// Blocks. `progress` gets a number from 0 to 100.
pub fn download(
    http: &dyn Download,
    folder: &Path,
    progress: &mut dyn FnMut(u8),
) -> Result<(), ModelError> {
    get(http, folder, &FILES, progress)
}

fn get(
    http: &dyn Download,
    folder: &Path,
    files: &[ModelFile],
    progress: &mut dyn FnMut(u8),
) -> Result<(), ModelError> {
    fs::create_dir_all(folder)?;
    let all: u64 = files.iter().map(|file| file.size).sum();
    let mut done = 0;
    for file in files {
        let path = folder.join(file.name);
        let part = folder.join(format!("{}.part", file.name));
        let mut to = Checked {
            file: File::create(&part)?,
            sum: Sha256::new(),
            count: &mut |count| progress(percent(done + count, all)),
            written: 0,
            trouble: None,
        };
        let url = format!("{ADDRESS}/{REVISION}/{}", file.name);
        let arrived = http.save(&url, &mut to, file.size);
        let Checked { sum, trouble, .. } = to;
        let result = match trouble {
            Some(error) => Err(error.into()),
            None if !arrived => Err(ModelError::NoAnswer),
            None if hex(&sum.finalize()) != file.sha256 => Err(ModelError::Wrong),
            None => fs::rename(&part, &path).map_err(Into::into),
        };
        if result.is_err() {
            let _ = fs::remove_file(&part);
            return result;
        }
        done += file.size;
    }
    progress(100);
    Ok(())
}

fn percent(done: u64, all: u64) -> u8 {
    u8::try_from(done.saturating_mul(100) / all.max(1)).map_or(100, |percent| percent.min(100))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Sums up and counts what it writes, and keeps the reason if that fails.
struct Checked<'a> {
    file: File,
    sum: Sha256,
    count: &'a mut dyn FnMut(u64),
    written: u64,
    trouble: Option<io::Error>,
}

impl Write for Checked<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self.file.write_all(bytes) {
            Ok(()) => {
                self.sum.update(bytes);
                self.written += bytes.len() as u64;
                (self.count)(self.written);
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
    use barre_net::Http;

    use super::*;

    struct Fake(&'static [u8]);

    impl Http for Fake {
        fn get(&self, _: &str) -> Option<Vec<u8>> {
            None
        }
    }

    impl Download for Fake {
        fn save(&self, _: &str, to: &mut dyn Write, most: u64) -> bool {
            self.0.len() as u64 <= most && to.write_all(self.0).is_ok()
        }
    }

    fn file(content: &[u8]) -> [ModelFile; 1] {
        let sum: &'static str = hex(&Sha256::digest(content)).leak();
        [ModelFile {
            name: "model",
            size: content.len() as u64,
            sha256: sum,
        }]
    }

    #[test]
    fn only_the_named_file_gets_its_name() {
        let folder = tempfile::tempdir().unwrap();
        let wanted = file(b"the model");
        let mut seen = Vec::new();
        for wrong in [b"the modem".as_slice(), b"the model and more", b"the"] {
            let got = get(&Fake(wrong), folder.path(), &wanted, &mut |_| {});
            assert!(got.is_err());
            assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
        }
        get(&Fake(b"the model"), folder.path(), &wanted, &mut |done| {
            seen.push(done);
        })
        .unwrap();
        assert_eq!(fs::read(folder.path().join("model")).unwrap(), b"the model");
        assert_eq!(seen.last(), Some(&100));
    }
}
