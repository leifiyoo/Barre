//! Rules that Barre sets for its own process before it does anything else.

use std::process::Command;

use rustix::process::{Resource, Rlimit, setrlimit};

/// Linux and macOS do not load libraries from the current folder.
pub fn restrict_dll_search() -> bool {
    true
}

/// A crash leaves no copy of the memory, where mail and keys are in the clear.
/// False if the system refuses.
pub fn disable_crash_dumps() -> bool {
    let none = Rlimit {
        current: Some(0),
        maximum: Some(0),
    };
    let limited = setrlimit(Resource::Core, none).is_ok();
    // A core handler such as apport ignores the limit, but not this.
    #[cfg(target_os = "linux")]
    let hidden = {
        use rustix::process::{DumpableBehavior, set_dumpable_behavior};
        set_dumpable_behavior(DumpableBehavior::NotDumpable).is_ok()
    };
    #[cfg(not(target_os = "linux"))]
    let hidden = true;
    limited && hidden
}

/// Shows a sentence in a small window and waits until it is closed. It is also
/// written to the console, in case no window can be shown.
pub fn tell(title: &str, text: &str) {
    eprintln!("{title}: {text}");
    let _ = window(title, text, false).and_then(|mut shown| shown.status().ok());
}

/// Asks in a small window. True only after a click on "Yes".
pub fn ask(title: &str, question: &str) -> bool {
    window(title, question, true)
        .and_then(|mut shown| shown.status().ok())
        .is_some_and(|status| status.success())
}

/// The text goes in as an argument, never as part of a script.
#[cfg(target_os = "macos")]
fn window(title: &str, text: &str, question: bool) -> Option<Command> {
    let buttons = match question {
        true => "{\"No\", \"Yes\"} default button \"No\" cancel button \"No\"",
        false => "{\"OK\"}",
    };
    let dialog =
        format!("display dialog (item 2 of argv) with title (item 1 of argv) buttons {buttons}");
    let mut command = Command::new("/usr/bin/osascript");
    command.args(["-e", "on run argv", "-e", &dialog, "-e", "end run", "--"]);
    command.args([title, text]);
    Some(command)
}

#[cfg(not(target_os = "macos"))]
fn window(title: &str, text: &str, question: bool) -> Option<Command> {
    let mut command = Command::new("/usr/bin/zenity");
    command.arg(if question { "--question" } else { "--error" });
    command.arg("--no-markup");
    command.arg(format!("--title={title}"));
    command.arg(format!("--text={text}"));
    Some(command)
}
