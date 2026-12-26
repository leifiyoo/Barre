//! Windows has one package, the installer.

use std::path::Path;

use crate::replace;

pub struct Package;

impl Package {
    pub fn ours() -> Option<Self> {
        Some(Self)
    }

    /// The end of the name of the file that updates this package.
    pub fn ending(&self) -> &'static str {
        "-setup.exe"
    }

    /// Barre has to end then. The installer starts it again.
    pub fn install(&self, setup: &Path) -> Result<(), String> {
        replace::start(setup).map_err(|error| format!("The installer did not start: {error}"))
    }
}
