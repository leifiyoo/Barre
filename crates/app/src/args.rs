//! Command line flags.

use barre_core::protocol::ThemeChoice;

use crate::demo::DemoState;

/// The screen to start with, chosen with `--screen`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Mail,
    Message,
    Composer,
    Setup,
    Settings,
    Lock,
    Search,
}

impl Screen {
    const ALL: [(&str, Self); 7] = [
        ("mail", Self::Mail),
        ("message", Self::Message),
        ("composer", Self::Composer),
        ("setup", Self::Setup),
        ("settings", Self::Settings),
        ("lock", Self::Lock),
        ("search", Self::Search),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Args {
    /// Show invented mail instead of real accounts.
    pub demo: bool,
    /// Wins over the setting, for looking at the app.
    pub theme: Option<ThemeChoice>,
    pub state: DemoState,
    pub screen: Screen,
}

/// Reads the flags after the program name. The error is a sentence for the user.
pub fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => parsed.demo = true,
            "--theme" => parsed.theme = Some(pick(&arg, args.next(), &THEMES)?),
            "--state" => parsed.state = pick(&arg, args.next(), &DemoState::ALL)?,
            "--screen" => parsed.screen = pick(&arg, args.next(), &Screen::ALL)?,
            other => return Err(format!("Barre does not know the option \"{other}\".")),
        }
    }
    Ok(parsed)
}

const THEMES: [(&str, ThemeChoice); 3] = [
    ("system", ThemeChoice::System),
    ("light", ThemeChoice::Light),
    ("dark", ThemeChoice::Dark),
];

/// Finds the value of `flag` in its table.
fn pick<T: Copy>(flag: &str, value: Option<String>, table: &[(&str, T)]) -> Result<T, String> {
    let value = value.as_deref();
    if let Some((_, found)) = table.iter().find(|(name, _)| Some(*name) == value) {
        return Ok(*found);
    }
    let names: Vec<_> = table.iter().map(|(name, _)| *name).collect();
    let names = names.join(", ");
    Err(match value {
        Some(other) => format!("{flag} does not know \"{other}\". Use one of: {names}."),
        None => format!("{flag} needs a value: {names}."),
    })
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
        assert_eq!(args, Args::default());
    }

    #[test]
    fn demo_and_theme_are_read() {
        let args = parse(&["--demo", "--theme", "dark"]).unwrap();
        assert_eq!(args.theme, Some(ThemeChoice::Dark));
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
    fn a_state_and_a_screen_are_read() {
        let args = parse(&["--state", "offline", "--screen", "lock"]).unwrap();
        assert_eq!(args.state, DemoState::Offline);
        assert_eq!(args.screen, Screen::Lock);
        let error = parse(&["--state", "broken"]).unwrap_err();
        assert!(error.contains("broken") && error.contains("offline"));
    }

    #[test]
    fn an_unknown_flag_is_named() {
        assert!(parse(&["--nope"]).unwrap_err().contains("--nope"));
    }
}
