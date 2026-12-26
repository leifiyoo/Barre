//! The package tells the system that Barre reads mail links: the desktop file on
//! Linux, `Info.plist` on macOS. The user chooses in the settings of the system.

use std::io;
use std::path::Path;

/// Nothing to write.
pub fn register(_program: &Path, _argument: &str) -> io::Result<()> {
    Ok(())
}

pub fn unregister() -> io::Result<()> {
    Ok(())
}
