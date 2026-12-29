//! The Barre desktop app.

// While Barre is being built, messages go to the console.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod args;
mod ask;
mod capture;
mod command;
mod composer;
mod demo;
mod drag;
mod frame;
#[cfg(unix)]
mod install;
mod keys;
mod layout;
mod list;
mod lock;
mod main_window;
mod model;
mod motion;
mod moving;
mod places;
mod reader;
mod removal;
mod settings;
mod setup;
mod shell;
mod sidebar;
mod snooze;
mod states;
#[cfg(any(target_os = "macos", all(test, unix)))]
mod takeover;
mod theme;
mod tour;
mod ui;
mod updates;
mod welcome;
mod window_place;

use barre_i18n::{t, tf};
use std::io;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use gpui::App;

use args::Args;
use ask::Ask;
use async_channel::Receiver;
use barre_core::engine::MailEngine;
use barre_core::log;
use barre_core::protocol::{Engine, Settings};
use barre_core::secrets::SystemSecrets;
use barre_platform::instance;
use barre_platform::process::{disable_crash_dumps, restrict_dll_search};
use demo::DemoEngine;
use theme::{Assets, Mode, fonts};

fn main() -> ExitCode {
    // First of all, so that nothing loads or crashes before.
    let strict = [restrict_dll_search(), disable_crash_dumps()];
    // `args()` panics on text that is not Unicode. No flag of ours has any, so
    // replaced characters end up in the "does not know" sentence.
    let given = std::env::args_os().map(|arg| arg.to_string_lossy().into_owned());
    let mut args = match args::parse_args(given.skip(1)) {
        Ok(args) => args,
        Err(message) => {
            tell(&message);
            return ExitCode::from(2);
        }
    };
    // Left behind by a Barre that ended, see `updates::Updater::when_quitting`.
    #[cfg(unix)]
    if args.update_quietly {
        updates::quietly();
        return ExitCode::SUCCESS;
    }
    barre_i18n::follow_system();
    if args.uninstall {
        return match removal::uninstall(args.ask) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                // The uninstaller has a window of its own.
                eprintln!("{message}");
                ExitCode::FAILURE
            }
        };
    }
    let (asked, asks) = async_channel::unbounded();
    let given = args.open.take().map(ask::whole).unwrap_or_default();
    // The demo has no data that two could write to.
    let _alone = if args.demo {
        None
    } else {
        #[cfg(target_os = "macos")]
        if let Some(places) = places::places() {
            takeover::take_over(&places.data, "Barre");
        }
        let later = asked.clone();
        // Fails only when the window is gone.
        let hand_over = move |text: String| drop(later.try_send(Ask::read(&text)));
        match instance::start("Barre", &given, hand_over) {
            instance::Start::First(alone) => Some(alone),
            instance::Start::HandedOver => return ExitCode::SUCCESS,
            instance::Start::NoAnswer => {
                tell(t("Barre is already running but does not answer."));
                return ExitCode::FAILURE;
            }
        }
    };
    #[cfg(target_os = "macos")]
    if !args.demo {
        takeover::drop_installed_copy();
    }
    if !given.is_empty() {
        let _ = asked.try_send(Ask::read(&given));
    }
    let failed = Arc::new(AtomicBool::new(false));
    let failed_to_start = failed.clone();
    let running = Arc::new(OnceLock::new());
    let started = running.clone();
    let application = gpui_platform::application().with_assets(Assets);
    // macOS hands mail links over this way, not as arguments.
    let links = asked.clone();
    application.on_open_urls(move |urls| {
        for url in urls {
            // Fails only when the window is gone.
            let _ = links.try_send(Ask::read(&url));
        }
    });
    application.run(move |cx| {
        start(
            args,
            strict == [true; 2],
            asks,
            failed_to_start,
            &started,
            cx,
        )
    });
    // The last draft was handed over while the window closed.
    if let Some(engine) = running.get() {
        engine.finish();
    }
    if failed.load(Ordering::Relaxed) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Says why there is no window.
fn tell(message: &str) {
    if cfg!(debug_assertions) {
        eprintln!("{message}");
    } else {
        barre_platform::process::tell("Barre", message);
    }
}

fn start(
    args: Args,
    strict: bool,
    asks: Receiver<Ask>,
    failed: Arc<AtomicBool>,
    running: &OnceLock<Arc<dyn Engine>>,
    cx: &mut App,
) {
    gpui_component::init(cx);
    fonts::load(cx);
    keys::bind(cx);
    // Until the engine reports the settings.
    theme::apply(Mode::Light, &Settings::default(), 1.0, None, cx);
    // The engine makes it.
    let first = !args.demo && places::database().is_some_and(|file| !file.exists());
    let engine = match engine(&args, strict) {
        Ok(engine) => engine,
        Err(error) => {
            tell(&tf(
                "Barre could not start: {error}",
                &[("error", &error.to_string())],
            ));
            failed.store(true, Ordering::Relaxed);
            cx.quit();
            return;
        }
    };
    let _ = running.set(engine.clone());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();

    main_window::start(engine, args, asks, first, failed, cx);
}

fn engine(args: &Args, strict: bool) -> io::Result<Arc<dyn Engine>> {
    if args.demo {
        let worker = places::places().map(|places| places.worker);
        let engine = DemoEngine::new(args.state, list::now(), worker);
        return Ok(Arc::new(engine));
    }
    let missing = || io::Error::other(t("The system does not name a folder for its data."));
    let places = places::places().ok_or_else(missing)?;
    // Other users of this computer have no business here.
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&places.data)?;
        std::fs::set_permissions(&places.data, std::fs::Permissions::from_mode(0o700))?;
    }
    // Mail works without a log.
    if let Some(folder) = places::log() {
        let _ = log::start(&folder);
    }
    log::note(concat!("Barre ", env!("CARGO_PKG_VERSION"), " starts"));
    if !strict {
        log::note("The system refused a rule for this process");
    }
    Ok(Arc::new(MailEngine::start(
        places,
        Arc::new(SystemSecrets::new()),
    )?))
}
