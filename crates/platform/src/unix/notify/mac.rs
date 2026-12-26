use std::process::Command;

use super::Notice;

pub struct Desk;

impl Desk {
    pub fn open(_name: String) -> Option<Self> {
        Some(Self)
    }

    /// The texts go in as arguments, never as part of the script, so nothing in
    /// a subject can run.
    pub fn show(&mut self, notice: Notice) {
        let text = match notice.detail.is_empty() {
            true => notice.text,
            false => format!("{}\n{}", notice.text, notice.detail),
        };
        let sound = if notice.sound {
            " sound name \"default\""
        } else {
            ""
        };
        let show =
            format!("display notification (item 2 of argv) with title (item 1 of argv){sound}");
        let mut command = Command::new("/usr/bin/osascript");
        command.args(["-e", "on run argv", "-e", &show, "-e", "end run", "--"]);
        // Waits, so that no dead process stays behind.
        let _ = command.args([notice.title, text]).status();
    }

    /// macOS keeps them. `osascript` cannot take one back.
    pub fn clear(&mut self) {}
}
