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
mod install;
mod keys;
mod layout;
mod list;
mod lock;
mod model;
mod motion;
mod moving;
mod places;
mod reader;
mod removal;
mod replace;
mod settings;
mod setup;
mod shell;
mod sidebar;
mod snooze;
mod states;
mod theme;
mod ui;
mod updates;
mod welcome;
mod window_place;

use std::io;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use gpui::{App, AppContext, TitlebarOptions, WindowOptions, px, size};
use gpui_component::Root;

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
use shell::Shell;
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
    if let Some((setup, program)) = &args.install_update {
        return match replace::run(setup, program) {
            true => ExitCode::SUCCESS,
            false => ExitCode::FAILURE,
        };
    }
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
        let later = asked.clone();
        // Fails only when the window is gone.
        let hand_over = move |text: String| drop(later.try_send(Ask::read(&text)));
        match instance::start("Barre", &given, hand_over) {
            instance::Start::First(alone) => Some(alone),
            instance::Start::HandedOver => return ExitCode::SUCCESS,
            instance::Start::NoAnswer => {
                tell("Barre is already running but does not answer.");
                return ExitCode::FAILURE;
            }
        }
    };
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
    let engine = match engine(&args, strict) {
        Ok(engine) => engine,
        Err(error) => {
            tell(&format!("Barre could not start: {error}"));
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

    // Invented mail has no icon by the clock to bring the window back.
    let quiet = args.background && !args.demo;
    // Only Windows can open a window that is not shown.
    let shown = !quiet || !cfg!(windows);
    // Invented mail leaves nothing on the computer.
    let remembered = places::window().filter(|_| !args.demo);
    let saved = remembered.as_deref().and_then(window_place::read);
    // A new user sees the opening before the window.
    let new = match args.demo {
        true => args.screen == args::Screen::Welcome,
        false => shown && saved.is_none(),
    };
    let mut displays = cx.displays();
    // The first one is where a window goes that has no place any more.
    let primary = cx.primary_display().map(|display| display.id());
    displays.sort_by_key(|display| Some(display.id()) != primary);
    let screens: Vec<_> = displays
        .iter()
        .map(|display| window_place::Screen {
            all: display.bounds(),
            free: display.visible_bounds(),
        })
        .collect();
    let (bounds, screen) = window_place::opening(saved, &screens);
    let options = WindowOptions {
        // The desktop file has the same name, so that Linux shows its icon.
        app_id: Some("barre".into()),
        show: shown,
        focus: !quiet,
        window_bounds: Some(bounds),
        display_id: screen
            .and_then(|at| displays.get(at))
            .map(|display| display.id()),
        window_min_size: Some(size(px(window_place::SMALLEST), px(window_place::SMALLEST))),
        titlebar: Some(TitlebarOptions {
            title: Some("Barre".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let window = cx.open_window(options, move |window, cx| {
        // Windows only places the window. It may stay minimized or behind others,
        // if the start took long or whoever started Barre asked for that.
        if !quiet {
            window.activate_window();
        }
        let shell = cx.new(|cx| {
            let mut shell = Shell::new(engine, args, asks, theme::system_text_scale(), window, cx);
            if let Some(file) = remembered {
                shell.remember_place(file, window, cx);
            }
            if new {
                shell.draw_curtain(window, cx);
            }
            shell
        });
        let framed = frame::Frame::around(shell, cx);
        cx.new(|cx| Root::new(framed, window, cx))
    });
    cx.spawn(async move |cx| {
        if let Err(error) = window.await {
            tell(&format!("Barre could not open its window: {error}"));
            failed.store(true, Ordering::Relaxed);
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
    if !quiet || cfg!(windows) {
        cx.activate(true);
    }
}

fn engine(args: &Args, strict: bool) -> io::Result<Arc<dyn Engine>> {
    if args.demo {
        let worker = places::places().map(|places| places.worker);
        let engine = DemoEngine::new(args.state, list::now(), worker);
        return Ok(Arc::new(engine));
    }
    let missing = || io::Error::other("The system does not name a folder for its data.");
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
