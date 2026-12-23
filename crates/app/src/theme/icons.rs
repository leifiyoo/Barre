use std::borrow::Cow;

use gpui::{AssetSource, SharedString};
use gpui_component::IconNamed;

macro_rules! icons {
    ($($name:ident => $file:literal),* $(,)?) => {
        /// The icons Barre draws. Phosphor, except `Mark` and `Sidebar`.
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
    Sidebar => "sidebar",
    Archive => "archive",
    ArchiveFill => "archive-fill",
    Back => "arrow-left",
    Check => "check",
    CaretDown => "caret-down",
    CaretLeft => "caret-left",
    CaretRight => "caret-right",
    CaretUp => "caret-up",
    CheckCircle => "check-circle",
    Clock => "clock",
    ClockFill => "clock-fill",
    Close => "x",
    Copy => "copy",
    Download => "download-simple",
    Drafts => "pencil-simple-line",
    DraftsFill => "pencil-simple-line-fill",
    External => "arrow-square-out",
    Eye => "eye",
    EyeOff => "eye-slash",
    File => "file",
    Flag => "flag",
    FlagFill => "flag-fill",
    Folder => "folder",
    FolderFill => "folder-fill",
    Forward => "arrow-bend-up-right",
    Image => "image",
    Info => "info",
    Keyboard => "keyboard",
    Lock => "lock",
    Mail => "envelope-simple",
    Minus => "minus",
    More => "dots-three",
    Bell => "bell",
    Offline => "wifi-slash",
    Palette => "palette",
    Plus => "plus",
    Reply => "arrow-bend-up-left",
    ReplyAll => "arrow-bend-double-up-left",
    Search => "magnifying-glass",
    Sent => "paper-plane-tilt",
    SentFill => "paper-plane-tilt-fill",
    Settings => "gear",
    Shield => "shield-check",
    Spam => "warning-octagon",
    SpamFill => "warning-octagon-fill",
    Spinner => "circle-notch",
    Trash => "trash",
    TrashFill => "trash-fill",
    Tray => "tray",
    TrayFill => "tray-fill",
    Undo => "arrow-counter-clockwise",
    User => "users",
    Warning => "warning",
    Write => "note-pencil",
    XCircle => "x-circle",
    At => "at",
    Bold => "text-b",
    Italic => "text-italic",
    List => "list-bullets",
    Link => "link-simple",
}

const FOLDER: &str = "barre/";

impl IconNamed for IconName {
    fn path(self) -> SharedString {
        format!("{FOLDER}{}.svg", self.file()).into()
    }
}

/// Serves the bundled icons.
///
/// The controls of `gpui-component` ask for Lucide files. They get the Phosphor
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
            _ => return None,
        })
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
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
