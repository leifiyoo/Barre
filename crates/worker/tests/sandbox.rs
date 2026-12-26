//! Only for Windows, see `windows/sandbox.rs`.

#[cfg(windows)]
#[path = "windows/sandbox.rs"]
mod windows_only;

fn main() {
    #[cfg(windows)]
    windows_only::main();
}
