//! Looks for a newer Barre and installs it after a click.

use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use barre_core::update::{self, Release, Source, UpdateError, Version, Web};

use crate::demo::DemoState;
use crate::places;

/// It waits for this Barre to end, replaces it and starts the new one.
const QUIETLY: [&str; 2] = ["/S", "/UPDATE"];

/// What the window knows about a newer version.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Update {
    #[default]
    None,
    /// The last look failed, with the reason.
    Unknown(String),
    Found(Version),
    Installing(Version),
    NotInstalled(Version, String),
}

impl Update {
    /// The version that can be installed.
    pub fn version(&self) -> Option<Version> {
        match self {
            Self::None | Self::Unknown(_) => None,
            Self::Found(version) | Self::Installing(version) | Self::NotInstalled(version, _) => {
                Some(*version)
            }
        }
    }
}

/// Both block. The error is a sentence for the user.
pub trait Updater: Send + Sync {
    /// The newest version, if it is newer than this one.
    fn check(&self) -> Result<Option<Version>, String>;

    /// Starts the installer of the version that was found. Barre has to end then.
    fn install(&self) -> Result<(), String>;
}

/// `None` if this build does not know where updates are.
pub fn from_the_web() -> Option<Box<dyn Updater>> {
    let web = FromWeb {
        ours: Version::parse(env!("CARGO_PKG_VERSION"))?,
        source: Source::built_in()?,
        folder: places::update()?,
        web: Web::new(),
        found: Mutex::default(),
    };
    Some(Box::new(web))
}

struct FromWeb {
    ours: Version,
    source: Source,
    folder: PathBuf,
    web: Web,
    found: Mutex<Option<Release>>,
}

impl Updater for FromWeb {
    fn check(&self) -> Result<Option<Version>, String> {
        // The installer that brought this version. It may still run, and the next
        // download empties the folder as well.
        let _ = update::clear(&self.folder);
        let found = update::check(&self.web, &self.source, self.ours);
        let found = found.map_err(|error| error.to_string())?;
        let version = found.as_ref().map(|release| release.version);
        *self.found.lock().unwrap_or_else(PoisonError::into_inner) = found;
        Ok(version)
    }

    fn install(&self) -> Result<(), String> {
        let found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        let release = found.as_ref().ok_or(UpdateError::NoAnswer);
        let install = |release: &Release| {
            let path = update::download(&self.web, &self.source, release, &self.folder)?;
            Command::new(path).args(QUIETLY).spawn()?;
            Ok::<_, UpdateError>(())
        };
        let started = release.and_then(install);
        started.map_err(|error| error.to_string())
    }
}

/// Offers a version that does not exist.
pub struct Invented(pub DemoState);

impl Updater for Invented {
    fn check(&self) -> Result<Option<Version>, String> {
        Ok(match self.0 {
            DemoState::Update => Version::parse("9.0.0"),
            _ => None,
        })
    }

    fn install(&self) -> Result<(), String> {
        Err("There is no installer for invented mail.".into())
    }
}
