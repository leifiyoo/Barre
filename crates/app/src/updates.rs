//! Looks for a newer Barre and installs it after a click.

use std::path::PathBuf;

use barre_core::update::{self, Source, UpdateError, Version, Web};

use crate::demo::DemoState;
use crate::install::Package;
use crate::places;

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

    /// Installs the newest version. Barre has to end then.
    fn install(&self) -> Result<(), String>;
}

/// The page about `version`, if this build knows one.
pub fn notes(version: Version) -> Option<String> {
    Source::built_in()?.notes(version)
}

/// `None` if this Barre cannot update itself: it has no key, or it came in no
/// package.
pub fn from_the_web() -> Option<Box<dyn Updater>> {
    let web = FromWeb {
        ours: Version::parse(env!("CARGO_PKG_VERSION"))?,
        source: Source::built_in()?,
        package: Package::ours()?,
        folder: places::update()?,
        web: Web::new(),
    };
    Some(Box::new(web))
}

struct FromWeb {
    ours: Version,
    source: Source,
    package: Package,
    folder: PathBuf,
    web: Web,
}

impl Updater for FromWeb {
    fn check(&self) -> Result<Option<Version>, String> {
        // The installer that brought this version and the copy of Barre that ran it,
        // which may still be there. The next download empties the folder as well.
        let _ = update::clear(&self.folder);
        let found = update::check(&self.web, &self.source, self.ours);
        let found = found.map_err(|error| error.to_string())?;
        Ok(found.map(|release| release.version))
    }

    fn install(&self) -> Result<(), String> {
        let ending = self.package.ending();
        let file = update::download(&self.web, &self.source, self.ours, ending, &self.folder);
        let file = file.map_err(|error: UpdateError| error.to_string())?;
        self.package.install(&file)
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
