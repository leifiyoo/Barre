use std::borrow::Cow;

use gpui::{AssetSource, SharedString};
use gpui_component::IconNamed;

macro_rules! icons {
    ($($name:ident => $file:literal),* $(,)?) => {
        /// The icons Barre draws. Most are from Pond, see
        /// `LICENSE-POND.txt` beside them.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum IconName { $($name),* }

        impl IconName {
            #[cfg(test)]
            const ALL: &[Self] = &[$(Self::$name),*];

            const fn file(self) -> &'static str {
                match self { $(Self::$name => $file),* }
            }

            const fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$name => include_bytes!(concat!("../../assets/icons/", $file, ".svg"))),*
                }
            }

            fn from_file(file: &str) -> Option<Self> {
                match file { $($file => Some(Self::$name),)* _ => None }
            }
        }
    };
}

icons! {
    Mark => "mark",
    Sidebar => "sidebar-left",
    Archive => "archive",
    Back => "arrow-left",
    Bell => "bell",
    BellOff => "bell-off",
    Bold => "text-bold",
    CaretDown => "chevron-down",
    CaretLeft => "chevron-left",
    CaretRight => "chevron-right",
    CaretUp => "chevron-up",
    Check => "check",
    CheckCircle => "circle-check",
    Clock => "clock",
    Close => "xmark",
    Copy => "copy",
    Download => "download",
    Drafts => "note-edit",
    Expand => "expand",
    External => "external-link",
    Eye => "eye",
    EyeOff => "eye-slash",
    File => "file",
    Flag => "flag",
    FlagFill => "flag-fill",
    Folder => "folder",
    Forward => "forward",
    Image => "image",
    Info => "circle-info",
    Italic => "text-italic",
    Keyboard => "keyboard",
    Link => "link-2",
    List => "bullet-list",
    Lock => "lock",
    Mail => "envelope",
    Minus => "minus",
    More => "dots",
    Offline => "offline",
    Palette => "palette",
    Paperclip => "paperclip",
    Plus => "plus",
    Refresh => "refresh",
    Reply => "reply",
    ReplyAll => "reply-all",
    Search => "magnifier",
    Sent => "send",
    Sparkles => "sparkles",
    Settings => "sliders",
    Shield => "shield-check",
    Spam => "ban",
    Spinner => "spinner",
    Trash => "trash",
    Tray => "inbox",
    Undo => "undo",
    User => "user",
    Warning => "triangle-warning",
    WindowClose => "window-close",
    WindowMaximize => "window-maximize",
    WindowMinimize => "window-minimize",
    WindowRestore => "window-restore",
    Write => "pencil",
    XCircle => "circle-xmark",
}

const FOLDER: &str = "barre/";

macro_rules! scenes {
    ($($name:literal),*) => {
        const SCENES: &[(&str, &[u8])] = &[
            $((
                concat!("scene/", $name, ".svg"),
                include_bytes!(concat!("../../assets/scenes/", $name, ".svg")),
            )),*
        ];
    };
}

// The layers of the pictures in `ui/scene.rs`. They are ours.
scenes!(
    "envelope-back",
    "envelope-front",
    "flag",
    "lens",
    "lens-glass"
);

impl IconNamed for IconName {
    fn path(self) -> SharedString {
        format!("{FOLDER}{}.svg", self.file()).into()
    }
}

/// Serves the bundled icons.
///
/// The controls of `gpui-component` ask for Lucide files. They get our
/// icon that means the same, so the app draws one family.
pub struct Assets;

impl Assets {
    fn find(path: &str) -> Option<IconName> {
        if let Some(file) = path.strip_prefix(FOLDER) {
            return IconName::from_file(file.strip_suffix(".svg")?);
        }
        Some(match path.strip_prefix("icons/")?.strip_suffix(".svg")? {
            "check" => IconName::Check,
            "chevron-down" | "chevrons-up-down" => IconName::CaretDown,
            "chevron-left" => IconName::CaretLeft,
            "chevron-right" => IconName::CaretRight,
            "chevron-up" => IconName::CaretUp,
            "circle-check" => IconName::CheckCircle,
            "circle-x" => IconName::XCircle,
            "close" | "x" => IconName::Close,
            "copy" => IconName::Copy,
            "external-link" => IconName::External,
            "eye" => IconName::Eye,
            "eye-off" => IconName::EyeOff,
            "file" => IconName::File,
            "info" => IconName::Info,
            "inbox" => IconName::Tray,
            "loader" | "loader-circle" => IconName::Spinner,
            "minus" => IconName::Minus,
            "panel-left" | "panel-left-close" | "panel-left-open" => IconName::Sidebar,
            "plus" => IconName::Plus,
            "search" => IconName::Search,
            "triangle-alert" => IconName::Warning,
            "undo" | "undo-2" => IconName::Undo,
            "window-close" => IconName::WindowClose,
            "window-maximize" => IconName::WindowMaximize,
            "window-minimize" => IconName::WindowMinimize,
            "window-restore" => IconName::WindowRestore,
            _ => return None,
        })
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = SCENES.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(*bytes)));
        }
        Ok(Self::find(path).map(|icon| Cow::Borrowed(icon.bytes())))
    }

    fn list(&self, _: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_name_has_a_file() {
        for icon in IconName::ALL {
            let bytes = Assets.load(&icon.path()).unwrap().unwrap();
            let text = std::str::from_utf8(&bytes).unwrap();
            assert!(
                text.contains("<svg") && text.contains("viewBox"),
                "{icon:?}"
            );
        }
    }

    #[test]
    fn components_get_icons_of_the_same_family() {
        use gpui_component::IconName as Component;
        for icon in [
            Component::Check,
            Component::ChevronDown,
            Component::ChevronLeft,
            Component::ChevronRight,
            Component::CircleX,
            Component::Close,
            Component::Eye,
            Component::EyeOff,
            Component::Loader,
            Component::Minus,
            Component::Plus,
            Component::Search,
            Component::TriangleAlert,
            Component::WindowClose,
            Component::WindowMaximize,
            Component::WindowMinimize,
            Component::WindowRestore,
        ] {
            let path = icon.path();
            assert!(Assets.load(&path).unwrap().is_some(), "{path}");
        }
    }

    #[test]
    fn an_unknown_path_is_no_icon() {
        for path in ["", "barre/", "icons/nope.svg", "C:/Windows/win.ini"] {
            assert!(Assets.load(path).unwrap().is_none());
        }
    }
}
