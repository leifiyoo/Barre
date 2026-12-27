//! Looks for a newer Barre, gets it and installs it. Windows and macOS leave that
//! to the updater of the installer, Linux does it here. The window sees no
//! difference.

use barre_core::update::{Source, Tag, Version};
use barre_i18n::t;

use crate::demo::DemoState;

// Its reading of answers is tested on every system.
mod announce;
#[cfg(any(windows, target_os = "macos", test))]
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
mod bach;
#[cfg(target_os = "linux")]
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
    /// A newer one is out, which the user gets from its page.
    Out(Tag),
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

    /// The name of a newer version that the user can do something about.
    pub fn waiting(&self) -> Option<String> {
        match self {
            Self::Out(tag) => Some(tag.to_string()),
            _ => self.ready().map(|version| version.to_string()),
        }
    }

    /// Something is under way, so that nothing else is started.
    pub fn busy(&self) -> bool {
        matches!(self, Self::Downloading(_) | Self::Installing(_))
    }
}

/// A newer version, and who gets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newer {
    /// Barre downloads and installs it.
    Install(Version),
    /// The user does.
    ByHand(Tag),
}

/// All but `when_quitting` block. An error is a sentence for the user.
pub trait Updater: Send + Sync {
    /// The newest version, if it is newer than this one.
    fn check(&self) -> Result<Option<Newer>, String>;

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

/// How this copy of Barre hears of a newer version. A release with a key and a
/// package installs it too, every other copy says where to get it.
pub fn from_the_web() -> Option<Box<dyn Updater>> {
    let ours = Tag::of_this_build(option_env!("BARRE_RELEASE"), env!("CARGO_PKG_VERSION"))?;
    // Betas are not signed.
    let installing = option_env!("BARRE_RELEASE")
        .and_then(Tag::parse)
        .is_some_and(|tag| !tag.is_beta());
    let own = installing.then(installs).flatten();
    Some(own.unwrap_or_else(|| Box::new(announce::Announce { ours })))
}

/// `None` if this copy of Barre cannot update itself: there is no key yet, or it
/// came in no package.
#[cfg(any(windows, target_os = "macos"))]
fn installs() -> Option<Box<dyn Updater>> {
    // Without a key the installer was built without updates.
    Source::built_in()?;
    Some(Box::new(bach::Bach::installed()?))
}

#[cfg(target_os = "linux")]
fn installs() -> Option<Box<dyn Updater>> {
    Some(Box::new(own::Own::new()?))
}

/// What the process does that Barre leaves behind when it ends, see
/// [`Updater::when_quitting`].
#[cfg(target_os = "linux")]
pub fn quietly() {
    if let Some(own) = own::Own::new() {
        own.install_quietly();
    }
}

/// Offers a version that does not exist.
pub struct Invented(pub DemoState);

impl Updater for Invented {
    fn check(&self) -> Result<Option<Newer>, String> {
        Ok(match self.0 {
            DemoState::Update => Version::parse("9.0.0").map(Newer::Install),
            _ => None,
        })
    }

    fn download(&self) -> Result<(), String> {
        Ok(())
    }

    fn restart(&self) -> Result<(), String> {
        Err(t("There is no installer for invented mail.").into())
    }

    fn when_quitting(&self) {}
}
