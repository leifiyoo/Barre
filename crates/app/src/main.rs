//! The Barre desktop app.

mod args;
mod layout;
mod shell;
mod theme;

use std::process::ExitCode;

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_component::Root;

use args::Args;
use shell::Shell;

fn main() -> ExitCode {
    let args = match args::parse_args(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    gpui_platform::application().run(move |cx| start(args, cx));
    ExitCode::SUCCESS
}

fn start(args: Args, cx: &mut App) {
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
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
    cx.activate(true);
}
