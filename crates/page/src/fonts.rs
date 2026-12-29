//! The fonts of the system, read as files. The system service for fonts is out
//! of reach in the sandbox, and this way it is not one more thing to attack.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use parley::FontContext;
use parley::fontique::{
    Blob, Collection, CollectionOptions, FontInfoOverride, GenericFamily, Script, SourceCache,
};

#[cfg_attr(windows, path = "fonts/windows.rs")]
#[cfg_attr(target_os = "macos", path = "fonts/mac.rs")]
#[cfg_attr(all(unix, not(target_os = "macos")), path = "fonts/linux.rs")]
mod system;

use system::{EMOJI_FONT, EXTRA, FOLDERS, INTERFACE, LATIN, MONOSPACE, NAMED, SANS, SERIF};

/// Large files, read only if a mail has such letters.
struct Extra {
    files: &'static [&'static str],
    family: &'static str,
    scripts: &'static [&'static str],
    has: fn(char) -> bool,
}

pub fn for_text(text: &str) -> FontContext {
    let mut fonts = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    // What mails ask for. A font may also stand in for names that the system
    // does not have.
    for (file, known_as) in LATIN {
        let Some(font) = read(file) else {
            continue;
        };
        for name in *known_as {
            let named = FontInfoOverride {
                family_name: Some(name),
                ..FontInfoOverride::default()
            };
            fonts.register_fonts(font.clone(), Some(named));
        }
        fonts.register_fonts(font, None);
    }
    // Read only for a mail that names them, to keep the others quick.
    let lower = text.to_ascii_lowercase();
    for (name, files) in NAMED {
        if lower.contains(name) {
            for font in files.iter().filter_map(|file| read(file)) {
                fonts.register_fonts(font, None);
            }
        }
    }
    generic(&mut fonts, GenericFamily::SansSerif, SANS);
    generic(&mut fonts, GenericFamily::Serif, SERIF);
    generic(&mut fonts, GenericFamily::Monospace, MONOSPACE);
    generic(&mut fonts, GenericFamily::SystemUi, INTERFACE);
    generic(&mut fonts, GenericFamily::UiSansSerif, INTERFACE);
    for script in ["Latn", "Grek", "Cyrl", "Hebr", "Arab", "Zyyy", "Zinh"] {
        fallback(&mut fonts, script, SANS);
        fallback(&mut fonts, script, INTERFACE);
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
        && let Some(font) = read(EMOJI_FONT.0)
    {
        fonts.register_fonts(font, None);
        generic(&mut fonts, GenericFamily::Emoji, EMOJI_FONT.1);
        fallback(&mut fonts, "Zyyy", EMOJI_FONT.1);
    }
    FontContext {
        collection: fonts,
        source_cache: SourceCache::default(),
    }
}

fn read(file: &str) -> Option<Blob<u8>> {
    let mut found = FOLDERS.iter().map(|folder| Path::new(folder).join(file));
    let bytes = found.find_map(|path| fs::read(path).ok())?;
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
