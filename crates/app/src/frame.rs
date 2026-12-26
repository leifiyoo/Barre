//! What Linux and macOS need around the app: a title bar of our own for desktops
//! that draw none, such as GNOME on Wayland, and the way out of the Mac menu.

use gpui::{
    AnyView, Context, Decorations, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div,
};
use gpui_component::TitleBar;

use crate::keys::Quit;
use crate::shell::Shell;

pub struct Frame {
    shell: Entity<Shell>,
}

impl Frame {
    /// The window around `shell`, or `shell` alone where the system draws it.
    pub fn around(shell: Entity<Shell>, cx: &mut gpui::App) -> AnyView {
        use gpui::AppContext;
        match cfg!(not(windows)) {
            true => cx.new(|_| Self { shell }).into(),
            false => shell.into(),
        }
    }
}

impl Render for Frame {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ours = matches!(window.window_decorations(), Decorations::Client { .. });
        let shell = self.shell.clone();
        let bar = ours.then(|| {
            // The same questions as the close button of the system, such as
            // about a mail that is not saved.
            TitleBar::new()
                .child("Barre")
                .on_close_window(move |_, window, cx| {
                    if shell.update(cx, |shell, cx| shell.closing(window, cx)) {
                        window.remove_window();
                    }
                })
        });
        let content = div().flex_1().min_h_0().child(self.shell.clone());
        let shell = self.shell.clone();
        let column = div().size_full().flex().flex_col().on_action(
            // Asks about a mail that is not saved, as the close button does.
            move |_: &Quit, window, cx| {
                shell.update(cx, |shell, cx| {
                    if !shell.asks_before_quitting(window, cx) {
                        shell.quit(window, cx);
                    }
                });
            },
        );
        match bar {
            Some(bar) => column.child(bar).child(content),
            None => column.child(content),
        }
    }
}

/// How much of the window the app has. A window that draws its own frame keeps a
/// border around it for the shadow, which `gpui-component` makes this wide.
pub fn width(window: &Window) -> gpui::Pixels {
    const SHADOW: f32 = 20.0;
    let viewport = window.viewport_size().width;
    match window.window_decorations() {
        Decorations::Client { tiling } if cfg!(target_os = "linux") => {
            let sides = [tiling.left, tiling.right];
            let shadows = sides.into_iter().filter(|tiled| !tiled).count();
            viewport - gpui::px((SHADOW + 1.0) * shadows as f32)
        }
        _ => viewport,
    }
}
