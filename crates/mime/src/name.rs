use crate::Risk;

/// The name a file from a mail gets on disk and on screen.
///
/// The sender chose it, so it may hold a path, a stream name (`a.txt:b`) or
/// characters that turn the reading direction around to hide the ending.
pub fn safe_file_name(name: &str) -> String {
    const FALLBACK: &str = "attachment";
    let last = name.rsplit(['/', '\\', ':']).next().unwrap_or(FALLBACK);
    let clean: String = last
        .chars()
        .filter(|c| !c.is_control() && !is_bidi_control(*c))
        .map(|c| if r#"<>"|?*"#.contains(c) { '_' } else { c })
        .collect();
    // Windows drops trailing dots and spaces, which would change the ending.
    let clean = clean.trim().trim_end_matches(['.', ' ']);
    let name = match clean {
        "" => FALLBACK.to_owned(),
        name if is_device(name) => format!("_{name}"),
        name => name.to_owned(),
    };
    shorten(&name)
}

/// Whether a double click on a file with this name could run something. Judges
/// the name the file gets on disk, not the one the sender wrote.
///
/// Windows and Office know hundreds of endings that run or mount something, and
/// the list grows. So everything counts that is not known to be harmless.
pub fn name_risk(name: &str) -> Risk {
    let name = safe_file_name(name);
    let ending = name
        .rsplit_once('.')
        .map(|(_, ending)| ending.to_lowercase());
    match ending {
        Some(ending) if !HARMLESS.contains(&ending.as_str()) => Risk::Executable,
        _ => Risk::Normal,
    }
}

/// Documents without macros, pictures, sound, film, archives and data. The old
/// Office endings (`doc`, `xls`, `ppt`) can hold macros and are missing.
const HARMLESS: [&str; 69] = [
    "pdf", "txt", "log", "md", "csv", "tsv", "rtf", "docx", "xlsx", "pptx", "odt", "ods", "odp",
    "pages", "numbers", "epub", "png", "jpg", "jpeg", "jfif", "gif", "webp", "bmp", "tif", "tiff",
    "heic", "heif", "avif", "ico", "psd", "mp3", "m4a", "wav", "flac", "ogg", "opus", "aac", "mp4",
    "m4v", "mov", "mkv", "webm", "avi", "zip", "7z", "rar", "gz", "tgz", "bz2", "xz", "tar", "ics",
    "vcf", "eml", "json", "xml", "yaml", "yml", "toml", "asc", "sig", "p7s", "pem", "dwg", "dxf",
    "step", "stl", "gpx", "kml",
];

/// Characters that change the reading direction and are not visible.
pub fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Names that Windows keeps for devices, with any ending.
fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let stem = stem.to_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|port| {
        stem.strip_prefix(port).is_some_and(|rest| {
            matches!(
                rest,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    });
    numbered || ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&stem.as_str())
}

/// Cuts the middle out, because the ending says what the file is.
fn shorten(name: &str) -> String {
    const MOST: usize = 120;
    const LONGEST_ENDING: usize = 16;
    // Common Unix filesystems count UTF-8 bytes, not letters. Keep room for
    // the suffix that Save All adds when two attachments have the same name.
    const MOST_BYTES: usize = 240;
    let prefix = |text: &str, chars: usize, bytes: usize| -> String {
        text.get(..text.floor_char_boundary(bytes))
            .unwrap_or_default()
            .chars()
            .take(chars)
            .collect()
    };
    if name.len() <= MOST_BYTES && name.chars().count() <= MOST {
        return name.to_owned();
    }
    match name.rsplit_once('.') {
        Some((stem, ending)) if ending.chars().count() < LONGEST_ENDING => {
            let room = MOST - ending.chars().count() - 1;
            let stem = prefix(stem, room, MOST_BYTES - ending.len() - 1);
            format!("{stem}.{ending}")
        }
        // The cut could leave `.exe` at the end of a name that had none.
        _ => prefix(name, MOST, MOST_BYTES).replace('.', "_"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_name_cannot_leave_its_folder() {
        for (name, safe) in [
            ("samples.pdf", "samples.pdf"),
            ("Übersicht für Mia.pdf", "Übersicht für Mia.pdf"),
            (r"..\..\Startup\run.bat", "run.bat"),
            ("/etc/passwd", "passwd"),
            (r"\\server\share\a.txt", "a.txt"),
            ("C:evil.exe", "evil.exe"),
            ("a.txt:hidden.exe", "hidden.exe"),
            ("a<b>|?*\".txt", "a_b_____.txt"),
            ("line\r\nbreak.txt", "linebreak.txt"),
            ("report.exe. . ", "report.exe"),
            ("invoice\u{202E}fdp.exe", "invoicefdp.exe"),
            ("..", "attachment"),
            ("  ", "attachment"),
            ("folder/", "attachment"),
        ] {
            assert_eq!(safe_file_name(name), safe, "{name:?}");
        }
    }

    #[test]
    fn a_device_name_becomes_a_normal_file() {
        for name in ["CON", "nul.txt", "Com1.pdf", "LPT9"] {
            assert_eq!(safe_file_name(name), format!("_{name}"));
        }
        assert_eq!(safe_file_name("console.txt"), "console.txt");
    }

    #[test]
    fn a_long_name_is_cut_but_keeps_its_ending() {
        let name = safe_file_name(&format!("{}.pdf", "ü".repeat(500)));
        assert!(name.ends_with("ü.pdf"));
        assert!(name.chars().count() <= 120);
        let no_ending = safe_file_name(&format!("a.{}", "b".repeat(500)));
        assert!(no_ending.chars().count() <= 120);
    }

    #[test]
    fn a_unicode_name_fits_on_disk_with_a_duplicate_suffix() {
        for letter in ["日", "🌿"] {
            let original = format!("{}.pdf", letter.repeat(110));
            let name = safe_file_name(&original);
            assert!(name.ends_with(".pdf"));
            assert!(name.len() + " (999)".len() <= 255);
            assert_eq!(safe_file_name(&name), name);
        }
    }

    #[test]
    fn cutting_a_name_does_not_make_it_a_program() {
        let name = safe_file_name(&format!("{}.exe{}", "a".repeat(116), "b".repeat(500)));
        assert_eq!(name_risk(&name), Risk::Normal, "{name}");
        assert!(!name.contains('.'));
    }

    #[test]
    fn programs_are_known_by_the_name_they_get_on_disk() {
        for name in [
            "setup.exe",
            "Setup.EXE",
            "invoice.pdf.js",
            "run.bat. .",
            "a.pdf:b.scr",
            "x.lnk",
            "x.ex\u{202E}e",
            "x.e\r\nxe",
            "disk.iso",
            "macro.docm",
            "old.xls",
            "query.oqy",
            "look.deskthemepack",
            "never-heard-of.zzz",
            "add-in.xll",
            "sheet.xlsb",
            "remote.rdp",
            "page.mhtml",
            "run.pyw",
            "page.hta",
            "a.ps1",
        ] {
            assert_eq!(name_risk(name), Risk::Executable, "{name:?}");
        }
        for name in ["a.pdf", "exe", "photo.jpeg", "notes.exe.txt", ""] {
            assert_eq!(name_risk(name), Risk::Normal, "{name:?}");
        }
    }
}
