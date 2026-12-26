//! Only for Windows, see `windows/process.rs`.

#[cfg(windows)]
#[path = "windows/process.rs"]
mod windows_only;

fn main() {
    #[cfg(windows)]
    windows_only::main();
}
