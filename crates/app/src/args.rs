//! Command line flags.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Args {
    /// Show invented mail instead of real accounts.
    pub demo: bool,
    pub theme: ThemeChoice,
}

/// Reads the flags after the program name. The error is a sentence for the user.
pub fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => parsed.demo = true,
            "--theme" => parsed.theme = parse_theme(args.next())?,
            other => return Err(format!("Barre does not know the option \"{other}\".")),
        }
    }
    Ok(parsed)
}

fn parse_theme(value: Option<String>) -> Result<ThemeChoice, String> {
    match value.as_deref() {
        Some("system") => Ok(ThemeChoice::System),
        Some("light") => Ok(ThemeChoice::Light),
        Some("dark") => Ok(ThemeChoice::Dark),
        Some(other) => Err(format!(
            "\"{other}\" is not a theme. Use system, light or dark."
        )),
        None => Err("--theme needs a value: system, light or dark.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Args, String> {
        parse_args(args.iter().map(ToString::to_string))
    }

    #[test]
    fn no_flags_follow_the_system_without_demo() {
        let args = parse(&[]).unwrap();
        assert_eq!(args.theme, ThemeChoice::System);
        assert!(!args.demo);
    }

    #[test]
    fn demo_and_theme_are_read() {
        let args = parse(&["--demo", "--theme", "dark"]).unwrap();
        assert_eq!(args.theme, ThemeChoice::Dark);
        assert!(args.demo);
    }

    #[test]
    fn a_bad_theme_is_named() {
        assert!(parse(&["--theme", "pink"]).unwrap_err().contains("pink"));
    }

    #[test]
    fn a_missing_theme_is_an_error() {
        assert!(parse(&["--theme"]).unwrap_err().contains("--theme"));
    }

    #[test]
    fn an_unknown_flag_is_named() {
        assert!(parse(&["--nope"]).unwrap_err().contains("--nope"));
    }
}
