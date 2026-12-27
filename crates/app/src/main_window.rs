//! Opens the window of Barre, for a new user together with the opening.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_channel::Receiver;
use barre_core::protocol::Engine;
use gpui::{
    App, AppContext, PlatformDisplay, Styled, Task, TitlebarOptions, WindowOptions, px, size,
};
use gpui_component::Root;

use crate::args::{Args, Screen};
use crate::ask::Ask;
use crate::shell::Shell;
use crate::welcome::open_intro_first;
use crate::{frame, places, tell, theme, window_place};

/// The title bar of macOS, which GPUI puts on top of the size it is asked for.
const BAR: f32 = if cfg!(target_os = "macos") { 32.0 } else { 0.0 };

/// `first` if Barre never ran on this computer.
pub fn start(
    engine: Arc<dyn Engine>,
    mut args: Args,
    asks: Receiver<Ask>,
    first: bool,
    failed: Arc<AtomicBool>,
    cx: &mut App,
) {
    // Invented mail has no icon by the clock to bring the window back.
    let quiet = args.background && !args.demo;
    // Linux cannot open a window that is not shown, and macOS has no icon by the clock.
    let shown = !quiet || !cfg!(windows);
    // Invented mail leaves nothing on the computer.
    let remembered = places::window().filter(|_| !args.demo);
    let saved = remembered.as_deref().and_then(window_place::read);
    let asked = args.demo && args.screen == Screen::Welcome;
    // Whether this user is new is only known once the engine has answered.
    let hides = asked || (!args.demo && shown && saved.is_none());
    let mut displays = cx.displays();
    // The first one is where a window goes that has no place any more.
    let primary = cx.primary_display().map(|display| display.id());
    displays.sort_by_key(|display| Some(display.id()) != primary);
    let screens: Vec<_> = displays.iter().map(|display| screen(&**display)).collect();
    let (bounds, at) = window_place::opening(saved, &screens);
    let display = displays.get(at.unwrap_or(0)).cloned();
    // Linux cannot hide a window, so there the opening comes before there is one.
    let before = display
        .clone()
        .filter(|_| cfg!(target_os = "linux") && (asked || (first && hides && !quiet)));
    if before.is_some() {
        args.opened = true;
        if asked {
            args.screen = Screen::Setup;
        }
    }
    let options = WindowOptions {
        // The desktop file has the same name, so that Linux shows its icon.
        app_id: Some("barre".into()),
        // On macOS an invisible window would still flash up before it is hidden.
        // `activate_window` shows it.
        show: shown && !(hides && cfg!(target_os = "macos")),
        focus: !quiet,
        window_bounds: Some(bounds),
        display_id: at.and(display).map(|display| display.id()),
        window_min_size: Some(size(px(window_place::SMALLEST), px(window_place::SMALLEST))),
        titlebar: Some(TitlebarOptions {
            title: Some("Barre".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let opens = move |cx: &mut App| {
        let window = Window {
            engine,
            args,
            asks,
            remembered,
            hides,
            quiet,
        };
        window.open(options, failed, cx)
    };
    match before {
        Some(display) => {
            let size = bounds.get_bounds().size;
            open_intro_first(&*display, size, Box::new(opens), cx);
        }
        None => opens(cx).detach(),
    }
    if !quiet || cfg!(windows) {
        cx.activate(true);
    }
}

fn screen(display: &dyn PlatformDisplay) -> window_place::Screen {
    let mut free = display.visible_bounds();
    free.size.height -= px(BAR);
    window_place::Screen {
        all: display.bounds(),
        free,
    }
}

struct Window {
    engine: Arc<dyn Engine>,
    args: Args,
    asks: Receiver<Ask>,
    /// Where its place is written down.
    remembered: Option<PathBuf>,
    /// The opening may come first.
    hides: bool,
    /// Barre started with the computer.
    quiet: bool,
}

impl Window {
    fn open(self, options: WindowOptions, failed: Arc<AtomicBool>, cx: &mut App) -> Task<()> {
        let window = cx.open_window(options, move |window, cx| {
            // Windows only places the window. It may stay minimized or behind others,
            // if the start took long or whoever started Barre asked for that.
            if !self.quiet {
                window.activate_window();
            }
            let shell = cx.new(|cx| {
                let scale = theme::system_text_scale();
                let mut shell = Shell::new(self.engine, self.args, self.asks, scale, window, cx);
                if let Some(file) = self.remembered {
                    shell.remember_place(file, window, cx);
                }
                if self.hides {
                    shell.draw_curtain(window, cx);
                }
                shell
            });
            let framed = frame::Frame::around(shell, cx);
            cx.new(|cx| {
                let root = Root::new(framed, window, cx);
                // The shell paints all of the window itself, and leaves the sidebar
                // free on a Mac.
                match cfg!(target_os = "macos") {
                    true => root.bg(gpui::transparent_black()),
                    false => root,
                }
            })
        });
        cx.spawn(async move |cx| {
            if let Err(error) = window.await {
                tell(&format!("Barre could not open its window: {error}"));
                failed.store(true, Ordering::Relaxed);
                cx.update(|cx| cx.quit());
            }
        })
    }
}
