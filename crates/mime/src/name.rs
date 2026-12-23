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
    if name.chars().count() <= MOST {
        return name.to_owned();
    }
    let ending = match name.rsplit_once('.') {
        Some((_, ending)) if ending.chars().count() < LONGEST_ENDING => format!(".{ending}"),
        _ => String::new(),
    };
    let room = MOST - ending.chars().count();
    name.chars().take(room).chain(ending.chars()).collect()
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
}
