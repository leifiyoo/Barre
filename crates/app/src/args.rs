//! Command line flags.

use std::path::PathBuf;

use barre_core::protocol::ThemeChoice;

use crate::demo::DemoState;

/// The screen to start with, chosen with `--screen`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Mail,
    Message,
    /// The mail of a shop.
    Newsletter,
    Composer,
    Setup,
    Settings,
    /// A page of the settings full of rows.
    Appearance,
    Lock,
    Search,
    Ai,
    /// The opening animation.
    Welcome,
}

impl Screen {
    const ALL: [(&str, Self); 11] = [
        ("mail", Self::Mail),
        ("message", Self::Message),
        ("newsletter", Self::Newsletter),
        ("composer", Self::Composer),
        ("setup", Self::Setup),
        ("settings", Self::Settings),
        ("appearance", Self::Appearance),
        ("lock", Self::Lock),
        ("search", Self::Search),
        ("ai", Self::Ai),
        ("welcome", Self::Welcome),
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Args {
    /// Show invented mail instead of real accounts.
    pub demo: bool,
    /// Wins over the setting, for looking at the app.
    pub theme: Option<ThemeChoice>,
    pub state: DemoState,
    pub screen: Screen,
    /// The opening animation was on the screen already.
    pub opened: bool,
    /// Start next to the clock, without showing the window.
    pub background: bool,
    /// A mail link or a mail file.
    pub open: Option<String>,
    /// The installer of an update gave up and started this Barre again.
    pub update_failed: bool,
    /// Take Barre out of Windows and end.
    pub uninstall: bool,
    /// With `uninstall`: ask whether to delete the mail as well.
    pub ask: bool,
    /// Run this installer as soon as this program has ended, then start it again.
    pub install_update: Option<(PathBuf, PathBuf)>,
}

/// Reads the flags after the program name. The error is a sentence for the user.
pub fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => parsed.demo = true,
            "--background" => parsed.background = true,
            "--theme" => parsed.theme = Some(pick(&arg, args.next(), &THEMES)?),
            "--state" => parsed.state = pick(&arg, args.next(), &DemoState::ALL)?,
            "--screen" => parsed.screen = pick(&arg, args.next(), &Screen::ALL)?,
            "--update-failed" => parsed.update_failed = true,
            "--uninstall" => parsed.uninstall = true,
            "--ask" => parsed.ask = true,
            "--install-update" => {
                let (Some(setup), Some(program)) = (args.next(), args.next()) else {
                    return Err("--install-update needs an installer and a program.".into());
                };
                parsed.install_update = Some((setup.into(), program.into()));
            }
            // Windows puts in what a web page wrote, so nothing after it is read
            // as an option.
            "--open" => {
                parsed.open = match args.next() {
                    // The menu of Linux starts Barre with nothing behind it.
                    None if !cfg!(windows) => return Ok(parsed),
                    given => Some(given.ok_or("--open needs a link or a file.")?),
                };
                return match args.next() {
                    Some(_) => Err("--open takes one link or file.".into()),
                    None => Ok(parsed),
                };
            }
            other => return Err(format!("Barre does not know the option \"{other}\".")),
        }
    }
    if parsed.ask && !parsed.uninstall {
        return Err("--ask needs --uninstall.".into());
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
    fn nothing_that_is_opened_becomes_an_option() {
        let args = parse(&["--open", "--demo"]).unwrap();
        assert_eq!((args.demo, args.open.as_deref()), (false, Some("--demo")));
        assert_eq!(parse(&["--open"]).is_err(), cfg!(windows));
        assert!(parse(&["--open", "mailto:a@b.example", "--demo"]).is_err());
    }

    #[test]
    fn the_uninstaller_can_let_barre_ask_about_the_mail() {
        let args = parse(&["--uninstall"]).unwrap();
        assert!(args.uninstall && !args.ask);
        assert!(parse(&["--uninstall", "--ask"]).unwrap().ask);
        assert!(parse(&["--ask"]).is_err());
        assert!(!parse(&["--open", "--uninstall"]).unwrap().uninstall);
    }

    #[test]
    fn an_update_names_the_installer_and_the_program() {
        let args = parse(&["--install-update", "a.exe", "b.exe"]).unwrap();
        assert_eq!(args.install_update, Some(("a.exe".into(), "b.exe".into())));
        assert!(parse(&["--install-update", "a.exe"]).is_err());
    }

    #[test]
    fn the_installer_can_say_that_it_failed() {
        assert!(parse(&["--update-failed"]).unwrap().update_failed);
    }

    #[test]
    fn an_unknown_flag_is_named() {
        assert!(parse(&["--nope"]).unwrap_err().contains("--nope"));
    }
}
