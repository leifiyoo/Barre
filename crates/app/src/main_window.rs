//! Opens the window of Barre.

use barre_i18n::tf;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_channel::Receiver;
use barre_core::protocol::Engine;
use gpui::{
    App, AppContext, PlatformDisplay, Task, TitlebarOptions, WindowOptions, point, px, size,
};
use gpui_component::Root;

use crate::args::Args;
use crate::ask::Ask;
use crate::shell::Shell;
use crate::{frame, places, tell, theme, window_place};

pub fn start(
    engine: Arc<dyn Engine>,
    args: Args,
    asks: Receiver<Ask>,
    failed: Arc<AtomicBool>,
    cx: &mut App,
) {
    // Invented mail has no icon by the clock to bring the window back.
    let quiet = args.background && !args.demo;
    // Windows shows a window before anything is drawn in it: a frame around nothing.
    // There it is shown and brought to the front once it has its content, see
    // `Window::open`. Linux cannot open a window that is not shown, and macOS has
    // no icon by the clock.
    let shown = !cfg!(windows);
    // Invented mail leaves nothing on the computer.
    let remembered = places::window().filter(|_| !args.demo);
    let saved = remembered.as_deref().and_then(window_place::read);
    let mut displays = cx.displays();
    // The first one is where a window goes that has no place any more.
    let primary = cx.primary_display().map(|display| display.id());
    displays.sort_by_key(|display| Some(display.id()) != primary);
    let screens: Vec<_> = displays.iter().map(|display| screen(&**display)).collect();
    let (bounds, at) = window_place::opening(saved, &screens);
    let display = at.and_then(|at| displays.get(at)).cloned();
    let options = WindowOptions {
        // The desktop file has the same name, so that Linux shows its icon.
        app_id: Some("barre".into()),
        show: shown,
        focus: !quiet,
        window_bounds: Some(bounds),
        display_id: display.map(|display| display.id()),
        window_min_size: Some(size(px(window_place::SMALLEST), px(window_place::SMALLEST))),
        // macOS draws no grey bar: the app reaches to the top, with the three
        // buttons of the window on it, and moves the window itself.
        titlebar: Some(TitlebarOptions {
            title: Some("Barre".into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(14.0), px(14.0))),
        }),
        app_owns_titlebar_drag: cfg!(target_os = "macos"),
        ..Default::default()
    };
    let window = Window {
        engine,
        args,
        asks,
        remembered,
        quiet,
    };
    window.open(options, failed, cx).detach();
    if !quiet || cfg!(windows) {
        cx.activate(true);
    }
}

fn screen(display: &dyn PlatformDisplay) -> window_place::Screen {
    window_place::Screen {
        all: display.bounds(),
        free: display.visible_bounds(),
    }
}

struct Window {
    engine: Arc<dyn Engine>,
    args: Args,
    asks: Receiver<Ask>,
    /// Where its place is written down.
    remembered: Option<PathBuf>,
    /// Barre started with the computer.
    quiet: bool,
}

impl Window {
    fn open(self, options: WindowOptions, failed: Arc<AtomicBool>, cx: &mut App) -> Task<()> {
        let window = cx.open_window(options, move |window, cx| {
            // On Windows this shows the window, after its first frame. Elsewhere it
            // may stay behind others, if the start took long.
            // It also restores a window that whoever started Barre wanted minimized.
            if !self.quiet {
                window.activate_window();
            }
            let shell = cx.new(|cx| {
                let scale = theme::system_text_scale();
                let mut shell = Shell::new(self.engine, self.args, self.asks, scale, window, cx);
                if let Some(file) = self.remembered {
                    shell.remember_place(file, window, cx);
                }
                shell
            });
            let framed = frame::Frame::around(shell, cx);
            cx.new(|cx| Root::new(framed, window, cx))
        });
        cx.spawn(async move |cx| {
            if let Err(error) = window.await {
                tell(&tf(
                    "Barre could not open its window: {error}",
                    &[("error", &error.to_string())],
                ));
                failed.store(true, Ordering::Relaxed);
                cx.update(|cx| cx.quit());
            }
        })
    }
}
