//! Reads the code of the other crates for the texts they ask for.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Default)]
pub struct Found {
    pub texts: BTreeSet<String>,
    /// The English plurals, under which the forms of a language are kept.
    pub plurals: BTreeSet<String>,
}

pub fn scan() -> Found {
    let mut found = Found::default();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    walk(&crates, &mut found);
    assert!(found.texts.len() > 300, "the scan found too little");
    found
}

fn walk(folder: &Path, found: &mut Found) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !matches!(name.as_str(), "i18n" | "target" | "tests" | "locales") {
                walk(&path, found);
            }
        } else if name.ends_with(".rs")
            && !name.ends_with("tests.rs")
            && let Ok(code) = fs::read_to_string(&path)
        {
            read(&code, found);
        }
    }
}

fn read(code: &str, found: &mut Found) {
    let code = code.split("#[cfg(test)]\nmod tests {").next().unwrap_or("");
    for (call, count) in [("t(", 1), ("key(", 1), ("tf(", 1), ("tn(", 2)] {
        for (at, _) in code.match_indices(call) {
            let (before, after) = code.split_at(at);
            // `set(` is not `t(`.
            if before.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.') {
                continue;
            }
            let mut rest = after.strip_prefix(call).unwrap_or("").trim_start();
            if count == 2 {
                // Past the number, to the first of the two texts.
                rest = rest.find('"').and_then(|at| rest.get(at..)).unwrap_or("");
            }
            for place in 0..count {
                let Some((text, behind)) = literal(rest) else {
                    break;
                };
                if place == 1 {
                    found.plurals.insert(text.clone());
                }
                // The English singular needs no translation.
                if count == 1 || place == 1 {
                    found.texts.insert(text);
                }
                rest = behind.trim_start();
                rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
            }
        }
    }
}

/// A string literal at the start of `code`, as Rust reads it.
fn literal(code: &str) -> Option<(String, &str)> {
    let mut chars = code.strip_prefix('"')?.chars();
    let mut text = String::new();
    loop {
        match chars.next()? {
            '"' => return Some((text, chars.as_str())),
            '\\' => match chars.next()? {
                'n' => text.push('\n'),
                't' => text.push('\t'),
                'u' => {
                    let rest = chars.as_str().strip_prefix('{')?;
                    let (hex, behind) = rest.split_once('}')?;
                    text.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?);
                    chars = behind.chars();
                }
                // A line that goes on: the break and the indent are not text.
                '\n' => chars = chars.as_str().trim_start().chars(),
                other => text.push(other),
            },
            other => text.push(other),
        }
    }
}
