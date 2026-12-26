//! Looks for a newer Barre, gets it and installs it. Windows leaves that to the
//! updater of the installer, macOS and Linux do it here. The window sees no
//! difference.

use barre_core::update::{Source, Version};

use crate::demo::DemoState;

// Its reading of answers is tested on every system.
#[cfg(any(windows, test))]
#[cfg_attr(not(windows), allow(dead_code))]
mod bach;
#[cfg(unix)]
mod own;

/// What the window knows about a newer version.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Update {
    /// Barre has not looked yet.
    #[default]
    Unchecked,
    Checking,
    /// There is nothing newer.
    Current,
    Downloading(Version),
    /// It is here, and installing it takes a moment.
    Ready(Version),
    Installing(Version),
    NotInstalled(Version, String),
    /// The last look or download failed, with the reason.
    Failed(String),
}

impl Update {
    /// The version that waits to be installed.
    pub fn ready(&self) -> Option<Version> {
        match self {
            Self::Ready(version) | Self::Installing(version) | Self::NotInstalled(version, _) => {
                Some(*version)
            }
            _ => None,
        }
    }

    /// Something is under way, so that nothing else is started.
    pub fn busy(&self) -> bool {
        matches!(self, Self::Downloading(_) | Self::Installing(_))
    }
}

/// All but `when_quitting` block. An error is a sentence for the user.
pub trait Updater: Send + Sync {
    /// The newest version, if it is newer than this one.
    fn check(&self) -> Result<Option<Version>, String>;

    /// Gets the newest version.
    fn download(&self) -> Result<(), String>;

    /// Installs it once this Barre has ended, and starts Barre again. Barre has
    /// to end then.
    fn restart(&self) -> Result<(), String>;

    /// Barre ends. Looks once more and installs what is newer without a window,
    /// in another process, so that this returns at once.
    fn when_quitting(&self);
}

/// The page about `version`, if this build knows one.
pub fn notes(version: Version) -> Option<String> {
    Source::built_in()?.notes(version)
}

/// Where someone gets Barre by hand.
pub const RELEASES: &str = "https://github.com/leifiyoo/Barre/releases";

/// `None` if this copy of Barre cannot update itself: there is no key yet, or it
/// came in no package.
#[cfg(windows)]
pub fn from_the_web() -> Option<Box<dyn Updater>> {
    // Without a key the installer was built without updates.
    Source::built_in()?;
    Some(Box::new(bach::Bach::installed()?))
}

#[cfg(unix)]
pub fn from_the_web() -> Option<Box<dyn Updater>> {
    Some(Box::new(own::Own::new()?))
}

/// What the process does that Barre leaves behind when it ends, see
/// [`Updater::when_quitting`].
#[cfg(unix)]
pub fn quietly() {
    if let Some(own) = own::Own::new() {
        own.install_quietly();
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

    fn download(&self) -> Result<(), String> {
        Ok(())
    }

    fn restart(&self) -> Result<(), String> {
        Err("There is no installer for invented mail.".into())
    }

    fn when_quitting(&self) {}
}
