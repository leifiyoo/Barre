//! The fonts of Linux. Liberation has the widths of the fonts that mails name.

use super::Extra;

pub const FOLDERS: &[&str] = &[
    "/usr/share/fonts/truetype/liberation",
    "/usr/share/fonts/truetype/liberation2",
    "/usr/share/fonts/liberation",
    "/usr/share/fonts/liberation-sans",
    "/usr/share/fonts/liberation-serif",
    "/usr/share/fonts/liberation-mono",
    "/usr/share/fonts/truetype/dejavu",
    "/usr/share/fonts/TTF",
    "/usr/share/fonts/opentype/noto",
    "/usr/share/fonts/truetype/noto",
    "/usr/share/fonts/noto-cjk",
    "/usr/share/fonts/google-noto-cjk",
];

/// What mails ask for. The first one stands in for every unknown name.
pub const LATIN: &[(&str, &[&str])] = &[
    (
        "LiberationSans-Regular.ttf",
        &[
            "Arial",
            "Helvetica",
            "Helvetica Neue",
            "Verdana",
            "Tahoma",
            "Trebuchet MS",
            "Calibri",
            "Segoe UI",
        ],
    ),
    (
        "LiberationSans-Bold.ttf",
        &[
            "Arial",
            "Helvetica",
            "Helvetica Neue",
            "Verdana",
            "Tahoma",
            "Trebuchet MS",
            "Calibri",
            "Segoe UI",
        ],
    ),
    (
        "LiberationSans-Italic.ttf",
        &[
            "Arial",
            "Helvetica",
            "Helvetica Neue",
            "Verdana",
            "Tahoma",
            "Trebuchet MS",
            "Calibri",
            "Segoe UI",
        ],
    ),
    (
        "LiberationSans-BoldItalic.ttf",
        &[
            "Arial",
            "Helvetica",
            "Helvetica Neue",
            "Verdana",
            "Tahoma",
            "Trebuchet MS",
            "Calibri",
            "Segoe UI",
        ],
    ),
    (
        "LiberationSerif-Regular.ttf",
        &["Times New Roman", "Times", "Georgia"],
    ),
    (
        "LiberationSerif-Bold.ttf",
        &["Times New Roman", "Times", "Georgia"],
    ),
    (
        "LiberationSerif-Italic.ttf",
        &["Times New Roman", "Times", "Georgia"],
    ),
    (
        "LiberationSerif-BoldItalic.ttf",
        &["Times New Roman", "Times", "Georgia"],
    ),
    ("LiberationMono-Regular.ttf", &["Courier New", "Courier"]),
    ("LiberationMono-Bold.ttf", &["Courier New", "Courier"]),
    ("LiberationMono-Italic.ttf", &["Courier New", "Courier"]),
    ("LiberationMono-BoldItalic.ttf", &["Courier New", "Courier"]),
    ("DejaVuSans.ttf", &[]),
    ("DejaVuSans-Bold.ttf", &[]),
];

/// Linux has no further faces that mails name.
pub const NAMED: &[(&str, &[&str])] = &[];

pub const SANS: &str = "Arial";
pub const SERIF: &str = "Times New Roman";
pub const MONOSPACE: &str = "Courier New";
pub const INTERFACE: &str = "Arial";
pub const EMOJI_FONT: (&str, &str) = ("NotoColorEmoji.ttf", "Noto Color Emoji");

pub const EXTRA: [Extra; 4] = [
    Extra {
        files: &["NotoSansCJK-Regular.ttc", "NotoSansCJK-Bold.ttc"],
        family: "Noto Sans CJK SC",
        scripts: &["Hani", "Bopo"],
        has: |one| matches!(one, '\u{2E80}'..='\u{303F}' | '\u{3100}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}' | '\u{20000}'..='\u{3FFFF}'),
    },
    Extra {
        files: &["NotoSansThai-Regular.ttf"],
        family: "Noto Sans Thai",
        scripts: &["Thai"],
        has: |one| matches!(one, '\u{0E00}'..='\u{0E7F}'),
    },
    Extra {
        files: &["NotoSansDevanagari-Regular.ttf"],
        family: "Noto Sans Devanagari",
        scripts: &["Deva"],
        has: |one| matches!(one, '\u{0900}'..='\u{097F}'),
    },
    Extra {
        files: &["NotoSansSymbols2-Regular.ttf"],
        family: "Noto Sans Symbols2",
        scripts: &["Zyyy", "Zinh"],
        has: |one| matches!(one, '\u{2000}'..='\u{2BFF}' | '\u{1F000}'..),
    },
];
