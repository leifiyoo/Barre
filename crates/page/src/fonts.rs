//! The fonts of Windows, read as files. The system service for fonts is out of
//! reach in the sandbox, and this way it is not one more thing to attack.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use parley::FontContext;
use parley::fontique::{
    Blob, Collection, CollectionOptions, FontInfoOverride, GenericFamily, Script, SourceCache,
};

const FOLDER: &str = r"C:\Windows\Fonts";

/// What mails ask for. The first one stands in for every unknown name.
const LATIN: [&str; 24] = [
    "arial.ttf",
    "arialbd.ttf",
    "ariali.ttf",
    "arialbi.ttf",
    "segoeui.ttf",
    "segoeuib.ttf",
    "segoeuii.ttf",
    "georgia.ttf",
    "georgiab.ttf",
    "georgiai.ttf",
    "georgiaz.ttf",
    "verdana.ttf",
    "verdanab.ttf",
    "verdanai.ttf",
    "tahoma.ttf",
    "tahomabd.ttf",
    "trebuc.ttf",
    "trebucbd.ttf",
    "times.ttf",
    "timesbd.ttf",
    "timesi.ttf",
    "cour.ttf",
    "courbd.ttf",
    "calibri.ttf",
];

/// Common on other systems and not on Windows. Arial has the same widths.
const LIKE_ARIAL: [&str; 2] = ["Helvetica", "Helvetica Neue"];

/// Large files, read only if a mail has such letters.
struct Extra {
    files: &'static [&'static str],
    family: &'static str,
    scripts: &'static [&'static str],
    has: fn(char) -> bool,
}

const EXTRA: [Extra; 6] = [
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

const EMOJI: &str = "seguiemj.ttf";

pub fn for_text(text: &str) -> FontContext {
    let mut fonts = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    for file in LATIN {
        let Some(font) = read(file) else {
            continue;
        };
        if file.starts_with("arial") {
            for name in LIKE_ARIAL {
                let named = FontInfoOverride {
                    family_name: Some(name),
                    ..FontInfoOverride::default()
                };
                fonts.register_fonts(font.clone(), Some(named));
            }
        }
        fonts.register_fonts(font, None);
    }
    generic(&mut fonts, GenericFamily::SansSerif, "Arial");
    generic(&mut fonts, GenericFamily::Serif, "Times New Roman");
    generic(&mut fonts, GenericFamily::Monospace, "Courier New");
    generic(&mut fonts, GenericFamily::SystemUi, "Segoe UI");
    generic(&mut fonts, GenericFamily::UiSansSerif, "Segoe UI");
    for script in ["Latn", "Grek", "Cyrl", "Hebr", "Arab", "Zyyy", "Zinh"] {
        fallback(&mut fonts, script, "Arial");
        fallback(&mut fonts, script, "Segoe UI");
    }
    // An entity could stand for any letter. The common ones are arrows and signs.
    let has = |wanted: fn(char) -> bool| text.contains(wanted) || text.contains("&#");
    for extra in EXTRA.iter().filter(|extra| has(extra.has)) {
        for file in extra.files {
            if let Some(font) = read(file) {
                fonts.register_fonts(font, None);
            }
        }
        for script in extra.scripts {
            fallback(&mut fonts, script, extra.family);
        }
    }
    if has(|one| matches!(one, '\u{2190}'..='\u{2BFF}' | '\u{1F000}'..))
        && let Some(font) = read(EMOJI)
    {
        fonts.register_fonts(font, None);
        generic(&mut fonts, GenericFamily::Emoji, "Segoe UI Emoji");
        fallback(&mut fonts, "Zyyy", "Segoe UI Emoji");
    }
    FontContext {
        collection: fonts,
        source_cache: SourceCache::default(),
    }
}

fn read(file: &str) -> Option<Blob<u8>> {
    let bytes = fs::read(Path::new(FOLDER).join(file)).ok()?;
    Some(Blob::new(Arc::new(bytes)))
}

fn generic(fonts: &mut Collection, role: GenericFamily, family: &str) {
    let family = fonts.family_id(family);
    fonts.set_generic_families(role, family.into_iter());
}

fn fallback(fonts: &mut Collection, script: &str, family: &str) {
    let family = fonts.family_id(family);
    if let Ok(script) = script.parse::<Script>() {
        fonts.append_fallbacks(script, family.into_iter());
    }
}
