//! The fonts of Windows.

use super::Extra;

pub const FOLDERS: &[&str] = &[r"C:\Windows\Fonts"];

/// What mails ask for. The first one stands in for every unknown name.
pub const LATIN: &[(&str, &[&str])] = &[
    ("arial.ttf", &["Helvetica", "Helvetica Neue"]),
    ("arialbd.ttf", &["Helvetica", "Helvetica Neue"]),
    ("ariali.ttf", &["Helvetica", "Helvetica Neue"]),
    ("arialbi.ttf", &["Helvetica", "Helvetica Neue"]),
    ("segoeui.ttf", &[]),
    ("segoeuib.ttf", &[]),
    ("segoeuii.ttf", &[]),
    ("georgia.ttf", &[]),
    ("georgiab.ttf", &[]),
    ("georgiai.ttf", &[]),
    ("georgiaz.ttf", &[]),
    ("verdana.ttf", &[]),
    ("verdanab.ttf", &[]),
    ("verdanai.ttf", &[]),
    ("tahoma.ttf", &[]),
    ("tahomabd.ttf", &[]),
    ("trebuc.ttf", &[]),
    ("trebucbd.ttf", &[]),
    ("times.ttf", &[]),
    ("timesbd.ttf", &[]),
    ("timesi.ttf", &[]),
    ("cour.ttf", &[]),
    ("courbd.ttf", &[]),
    ("calibri.ttf", &[]),
];

/// The further faces of Windows, by the name in lower case that asks for them.
pub const NAMED: &[(&str, &[&str])] = &[
    (
        "segoe ui",
        &[
            "segoeuil.ttf",
            "segoeuisl.ttf",
            "seguisb.ttf",
            "segoeuiz.ttf",
        ],
    ),
    (
        "calibri",
        &[
            "calibril.ttf",
            "calibrib.ttf",
            "calibrii.ttf",
            "calibriz.ttf",
        ],
    ),
    ("trebuchet", &["trebucit.ttf", "trebucbi.ttf"]),
    ("courier", &["couri.ttf", "courbi.ttf"]),
    ("arial black", &["ariblk.ttf"]),
    (
        "cambria",
        &[
            "cambria.ttc",
            "cambriab.ttf",
            "cambriai.ttf",
            "cambriaz.ttf",
        ],
    ),
    ("candara", &["Candara.ttf", "Candarab.ttf"]),
    ("consolas", &["consola.ttf", "consolab.ttf"]),
    ("constantia", &["constan.ttf", "constanb.ttf"]),
    ("corbel", &["corbel.ttf", "corbelb.ttf"]),
    ("comic sans", &["comic.ttf", "comicbd.ttf"]),
    ("impact", &["impact.ttf"]),
    ("lucida", &["l_10646.ttf", "lucon.ttf"]),
    ("palatino", &["pala.ttf", "palab.ttf", "palai.ttf"]),
    ("franklin gothic", &["framd.ttf"]),
];

pub const SANS: &str = "Arial";
pub const SERIF: &str = "Times New Roman";
pub const MONOSPACE: &str = "Courier New";
pub const INTERFACE: &str = "Segoe UI";
pub const EMOJI_FONT: (&str, &str) = ("seguiemj.ttf", "Segoe UI Emoji");

pub const EXTRA: [Extra; 6] = [
    Extra {
        files: &["YuGothR.ttc", "YuGothB.ttc"],
        family: "Yu Gothic",
        scripts: &["Hira", "Kana"],
        has: |one| matches!(one, '\u{3040}'..='\u{30FF}'),
    },
    Extra {
        files: &["msyh.ttc", "msyhbd.ttc"],
        family: "Microsoft YaHei",
        scripts: &["Hani", "Bopo"],
        has: |one| matches!(one, '\u{2E80}'..='\u{303F}' | '\u{3100}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}' | '\u{20000}'..='\u{3FFFF}'),
    },
    Extra {
        files: &["malgun.ttf", "malgunbd.ttf"],
        family: "Malgun Gothic",
        scripts: &["Hang"],
        has: |one| matches!(one, '\u{1100}'..='\u{11FF}' | '\u{AC00}'..='\u{D7FF}'),
    },
    Extra {
        files: &["LeelawUI.ttf"],
        family: "Leelawadee UI",
        scripts: &["Thai", "Laoo", "Khmr"],
        has: |one| matches!(one, '\u{0E00}'..='\u{0EFF}' | '\u{1780}'..='\u{17FF}'),
    },
    Extra {
        files: &["Nirmala.ttc", "Nirmala.ttf"],
        family: "Nirmala UI",
        scripts: &[
            "Deva", "Beng", "Guru", "Gujr", "Orya", "Taml", "Telu", "Knda", "Mlym", "Sinh",
        ],
        has: |one| matches!(one, '\u{0900}'..='\u{0DFF}'),
    },
    Extra {
        files: &["seguisym.ttf"],
        family: "Segoe UI Symbol",
        scripts: &["Zyyy", "Zinh"],
        has: |one| matches!(one, '\u{2000}'..='\u{2BFF}' | '\u{1F000}'..),
    },
];
