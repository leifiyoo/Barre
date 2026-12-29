//! The fonts of macOS.

use super::Extra;

pub const FOLDERS: &[&str] = &[
    "/System/Library/Fonts/Supplemental",
    "/System/Library/Fonts",
    "/Library/Fonts",
];

/// What mails ask for. The first one stands in for every unknown name.
pub const LATIN: &[(&str, &[&str])] = &[
    (
        "Arial.ttf",
        &["Helvetica", "Helvetica Neue", "Segoe UI", "Calibri"],
    ),
    (
        "Arial Bold.ttf",
        &["Helvetica", "Helvetica Neue", "Segoe UI", "Calibri"],
    ),
    (
        "Arial Italic.ttf",
        &["Helvetica", "Helvetica Neue", "Segoe UI", "Calibri"],
    ),
    (
        "Arial Bold Italic.ttf",
        &["Helvetica", "Helvetica Neue", "Segoe UI", "Calibri"],
    ),
    ("Georgia.ttf", &[]),
    ("Georgia Bold.ttf", &[]),
    ("Georgia Italic.ttf", &[]),
    ("Georgia Bold Italic.ttf", &[]),
    ("Verdana.ttf", &[]),
    ("Verdana Bold.ttf", &[]),
    ("Verdana Italic.ttf", &[]),
    ("Verdana Bold Italic.ttf", &[]),
    ("Tahoma.ttf", &[]),
    ("Tahoma Bold.ttf", &[]),
    ("Trebuchet MS.ttf", &[]),
    ("Trebuchet MS Bold.ttf", &[]),
    ("Times New Roman.ttf", &["Times"]),
    ("Times New Roman Bold.ttf", &["Times"]),
    ("Times New Roman Italic.ttf", &["Times"]),
    ("Times New Roman Bold Italic.ttf", &["Times"]),
    ("Courier New.ttf", &["Courier"]),
    ("Courier New Bold.ttf", &["Courier"]),
    ("Courier New Italic.ttf", &["Courier"]),
    ("Courier New Bold Italic.ttf", &["Courier"]),
];

/// The further faces of macOS, by the name in lower case that asks for them.
pub const NAMED: &[(&str, &[&str])] = &[
    ("arial black", &["Arial Black.ttf"]),
    (
        "arial narrow",
        &["Arial Narrow.ttf", "Arial Narrow Bold.ttf"],
    ),
    (
        "comic sans",
        &["Comic Sans MS.ttf", "Comic Sans MS Bold.ttf"],
    ),
    ("impact", &["Impact.ttf"]),
    ("lucida grande", &["LucidaGrande.ttc"]),
    ("palatino", &["Palatino.ttc"]),
    ("menlo", &["Menlo.ttc"]),
    ("avenir", &["Avenir.ttc", "Avenir Next.ttc"]),
    ("futura", &["Futura.ttc"]),
    ("gill sans", &["GillSans.ttc"]),
];

pub const SANS: &str = "Arial";
pub const SERIF: &str = "Times New Roman";
pub const MONOSPACE: &str = "Courier New";
pub const INTERFACE: &str = "Arial";
pub const EMOJI_FONT: (&str, &str) = ("Apple Color Emoji.ttc", "Apple Color Emoji");

pub const EXTRA: [Extra; 6] = [
    Extra {
        files: &["ヒラギノ角ゴシック W3.ttc", "ヒラギノ角ゴシック W6.ttc"],
        family: "Hiragino Sans",
        scripts: &["Hira", "Kana"],
        has: |one| matches!(one, '\u{3040}'..='\u{30FF}'),
    },
    Extra {
        files: &["Hiragino Sans GB.ttc", "PingFang.ttc"],
        family: "Hiragino Sans GB",
        scripts: &["Hani", "Bopo"],
        has: |one| matches!(one, '\u{2E80}'..='\u{303F}' | '\u{3100}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}' | '\u{20000}'..='\u{3FFFF}'),
    },
    Extra {
        files: &["AppleSDGothicNeo.ttc"],
        family: "Apple SD Gothic Neo",
        scripts: &["Hang"],
        has: |one| matches!(one, '\u{1100}'..='\u{11FF}' | '\u{AC00}'..='\u{D7FF}'),
    },
    Extra {
        files: &["ThonburiUI.ttc", "Thonburi.ttc"],
        family: "Thonburi",
        scripts: &["Thai"],
        has: |one| matches!(one, '\u{0E00}'..='\u{0E7F}'),
    },
    Extra {
        files: &["Devanagari Sangam MN.ttc"],
        family: "Devanagari Sangam MN",
        scripts: &["Deva"],
        has: |one| matches!(one, '\u{0900}'..='\u{097F}'),
    },
    Extra {
        files: &["Apple Symbols.ttf"],
        family: "Apple Symbols",
        scripts: &["Zyyy", "Zinh"],
        has: |one| matches!(one, '\u{2000}'..='\u{2BFF}' | '\u{1F000}'..),
    },
];
