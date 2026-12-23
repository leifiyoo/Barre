//! The Barre desktop app.

mod args;
#[allow(dead_code, unused_imports, reason = "the window uses it next")]
mod demo;
mod layout;
mod shell;
mod theme;

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_component::Root;

use args::Args;
use shell::Shell;

fn main() -> ExitCode {
    // `args()` panics on text that is not Unicode. No flag of ours has any, so
    // replaced characters end up in the "does not know" sentence.
    let given = std::env::args_os().map(|arg| arg.to_string_lossy().into_owned());
    let args = match args::parse_args(given.skip(1)) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let failed = Arc::new(AtomicBool::new(false));
    let failed_to_start = failed.clone();
    gpui_platform::application().run(move |cx| start(args, failed_to_start, cx));
    if failed.load(Ordering::Relaxed) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn start(args: Args, failed: Arc<AtomicBool>, cx: &mut App) {
    gpui_component::init(cx);
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1280.0), px(800.0)),
            cx,
        ))),
        window_min_size: Some(size(px(480.0), px(480.0))),
        titlebar: Some(TitlebarOptions {
            title: Some("Barre".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let window = cx.open_window(options, move |window, cx| {
        let shell = cx.new(|cx| Shell::new(args.theme, window, cx));
        cx.new(|cx| Root::new(shell, window, cx))
    });
    cx.spawn(async move |cx| {
        if let Err(error) = window.await {
            eprintln!("Barre could not open its window: {error}");
            failed.store(true, Ordering::Relaxed);
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
    cx.activate(true);
}
