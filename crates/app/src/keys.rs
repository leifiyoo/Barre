//! Every action and its key. The list in the settings comes from here too.

use gpui::{App, KeyBinding, actions};

actions!(
    barre,
    [
        Write,
        Quit,
        ShowWelcome,
        Reply,
        ReplyAll,
        Forward,
        WriteAgain,
        Print,
        Archive,
        Delete,
        Next,
        Previous,
        MarkNext,
        MarkPrevious,
        MarkAll,
        SearchMail,
        SearchAll,
        Send,
        Undo,
        Refresh,
        OpenSettings,
        OpenNewsletters,
        ShowUpdate,
        InstallUpdate,
        CheckForUpdates,
        Lock,
        Close,
        ToggleFlag,
        ToggleRead,
        UnreadOnly,
        Spam,
        ShowFolders,
        Unsnooze,
        Bold,
        Italic,
        Find,
        ResetZoom,
        PageDown,
        PageUp,
    ]
);

/// Where single letters are shortcuts: the mail screen, unless a text field has
/// the focus.
const LETTERS: &str = "Mail && !Input";

/// The shortcuts as the settings show them.
pub const SHORTCUTS: [(&str, &str); 30] = [
    ("New mail", "C, Ctrl N"),
    ("Reply", "R"),
    ("Reply all", "A"),
    ("Forward", "F"),
    ("Print or save as PDF", "Ctrl P"),
    ("Archive", "E"),
    ("Delete", "Del"),
    ("Spam", "!"),
    ("Pin", "S"),
    ("Mark as read or unread", "U"),
    ("Show only unread", "Shift U"),
    ("Next message", "J"),
    ("Previous message", "K"),
    ("Select more", "Shift J or K"),
    ("Select all", "Ctrl A"),
    ("Undo", "Z, Ctrl Z"),
    ("Scroll the mail", "Space, Shift Space"),
    ("Look for new mail", "F5"),
    ("Search mail", "/"),
    ("Search everything", "Ctrl K"),
    ("Find in this mail", "Ctrl F"),
    ("Zoom the mail", "Ctrl wheel, Ctrl 0"),
    ("Send", "Ctrl Enter"),
    ("Bold, while writing", "Ctrl B"),
    ("Italic, while writing", "Ctrl I"),
    ("Snippet, while writing", "; and its name"),
    ("Folders", "Ctrl B"),
    ("Settings", "Ctrl ,"),
    ("Lock", "Ctrl L"),
    ("Close", "Esc, Ctrl W, mouse back"),
];

/// Puts the marked mail away until later.
#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = barre, no_json)]
pub struct Snooze {
    pub choice: crate::snooze::Choice,
}

/// Shows the mail of one sender.
#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = barre, no_json)]
pub struct MailFrom {
    pub address: String,
}

/// Starts a filter for mail of one sender, in the settings.
#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = barre, no_json)]
pub struct FilterFrom {
    pub address: String,
}

/// Asks for the sign-in of an account that exists.
#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = barre, no_json)]
pub struct SignInAgain {
    pub account: i64,
}

/// Starts a mail from a `mailto:` link.
#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = barre, no_json)]
pub struct WriteTo {
    pub link: String,
}

/// The key with Command on a Mac and with Ctrl elsewhere.
macro_rules! secondary {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}

/// Names a shortcut the way this system does: a Mac has Command for Ctrl.
pub fn named(keys: &str) -> String {
    match cfg!(target_os = "macos") {
        true => keys
            .replace("Ctrl ", "\u{2318}")
            .replace("Ctrl", "\u{2318}"),
        false => keys.to_owned(),
    }
}

pub fn bind(cx: &mut App) {
    let letters = Some(LETTERS);
    if cfg!(target_os = "linux") {
        cx.bind_keys([KeyBinding::new("ctrl-q", Quit, None)]);
    }
    // The menu of a Mac, which has to offer the way out.
    if cfg!(target_os = "macos") {
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
        cx.set_menus(vec![gpui::Menu {
            name: "Barre".into(),
            items: vec![
                gpui::MenuItem::action("Check for Updates…", CheckForUpdates),
                gpui::MenuItem::action("Play Opening Animation", ShowWelcome),
                gpui::MenuItem::separator(),
                gpui::MenuItem::action("Quit Barre", Quit),
            ],
            disabled: false,
        }]);
    }
    cx.bind_keys([
        // Bound again, so that menus name the key that people know, not Shift+Insert.
        KeyBinding::new(secondary!("v"), gpui_component::input::Paste, Some("Input")),
        KeyBinding::new("c", Write, letters),
        KeyBinding::new(secondary!("n"), Write, Some("Mail")),
        KeyBinding::new("space", PageDown, letters),
        KeyBinding::new("shift-space", PageUp, letters),
        KeyBinding::new("shift-u", UnreadOnly, letters),
        KeyBinding::new("r", Reply, letters),
        KeyBinding::new("a", ReplyAll, letters),
        KeyBinding::new("f", Forward, letters),
        KeyBinding::new(secondary!("p"), Print, Some("Mail")),
        KeyBinding::new("e", Archive, letters),
        KeyBinding::new("delete", Delete, letters),
        KeyBinding::new("!", Spam, letters),
        KeyBinding::new("s", ToggleFlag, letters),
        KeyBinding::new("u", ToggleRead, letters),
        KeyBinding::new("j", Next, letters),
        KeyBinding::new("k", Previous, letters),
        KeyBinding::new("down", Next, letters),
        KeyBinding::new("up", Previous, letters),
        KeyBinding::new("shift-j", MarkNext, letters),
        KeyBinding::new("shift-k", MarkPrevious, letters),
        KeyBinding::new("shift-down", MarkNext, letters),
        KeyBinding::new("shift-up", MarkPrevious, letters),
        KeyBinding::new(secondary!("a"), MarkAll, letters),
        KeyBinding::new("z", Undo, letters),
        KeyBinding::new(secondary!("z"), Undo, letters),
        KeyBinding::new("/", SearchMail, letters),
        KeyBinding::new(secondary!("k"), SearchAll, Some("Barre")),
        KeyBinding::new(secondary!("f"), Find, Some("Mail")),
        KeyBinding::new(secondary!("0"), ResetZoom, Some("Mail")),
        KeyBinding::new("f5", Refresh, Some("Barre")),
        KeyBinding::new(secondary!("r"), Refresh, Some("Barre")),
        KeyBinding::new(secondary!(","), OpenSettings, Some("Barre")),
        KeyBinding::new(secondary!("l"), Lock, Some("Barre")),
        KeyBinding::new(secondary!("b"), ShowFolders, Some("Mail")),
        KeyBinding::new(secondary!("enter"), Send, Some("Composer")),
        KeyBinding::new(secondary!("b"), Bold, Some("MailText")),
        KeyBinding::new(secondary!("i"), Italic, Some("MailText")),
        KeyBinding::new("escape", Close, Some("Barre")),
        KeyBinding::new(secondary!("w"), Close, Some("Barre")),
    ]);
}
