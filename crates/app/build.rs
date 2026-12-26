//! Puts the icon and the version into the program, where Windows looks for them.

use std::error::Error;
use std::{env, fmt::Write, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    // Only Windows reads resources out of the program.
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return Ok(());
    }
    let assets = Path::new(&env::var("CARGO_MANIFEST_DIR")?).join("assets");
    let [icon, unread, dot] = ["barre.ico", "barre-unread.ico", "unread-dot.ico"].map(|name| {
        println!("cargo:rerun-if-changed=assets/{name}");
        assets.join(name).to_string_lossy().replace('\\', "/")
    });
    let version = env::var("CARGO_PKG_VERSION")?;
    let mut parts = String::new();
    for part in ["MAJOR", "MINOR", "PATCH"] {
        write!(parts, "{},", env::var(format!("CARGO_PKG_VERSION_{part}"))?)?;
    }
    // GPUI takes the icon with the number 1 for its windows. 2 and 3 carry the dot
    // for unread mail. 040904b0 is English
    // text in Unicode.
    let resource = format!(
        r#"1 ICON "{icon}"
2 ICON "{unread}"
3 ICON "{dot}"
1 VERSIONINFO
FILEVERSION {parts}0
PRODUCTVERSION {parts}0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "FileDescription", "Barre"
      VALUE "FileVersion", "{version}"
      VALUE "LegalCopyright", "MIT or Apache-2.0"
      VALUE "OriginalFilename", "barre.exe"
      VALUE "ProductName", "Barre"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let file = Path::new(&env::var("OUT_DIR")?).join("barre.rc");
    fs::write(&file, resource)?;
    embed_resource::compile(&file, embed_resource::NONE).manifest_optional()?;
    Ok(())
}
