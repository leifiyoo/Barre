//! Only for Windows, see `windows/attack.rs`.

#[cfg(windows)]
#[path = "windows/attack.rs"]
mod windows_only;

fn main() {
    #[cfg(windows)]
    windows_only::main();
}
