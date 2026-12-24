use std::sync::Arc;

use barre_core::mime::Bitmap;
use barre_core::protocol::{Command, Engine, Event, Notice, UndoSend};
use gpui::{AppContext, Context, RenderImage, Task, Window};
use image::{Frame, RgbaImage};

use super::Shell;
use super::pages::Page;
use crate::args::Screen;
use crate::capture;
use crate::keys;
use crate::settings::Section;
use crate::theme;

impl Shell {
    /// Takes the answers of the engine until the window closes.
    pub(super) fn listen(
        engine: &Arc<dyn Engine>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let events = engine.events();
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(event) = events.recv().await {
                // A large picture takes a while to convert, so not here.
                let picture = match &event {
                    Event::Image(_, _, bitmap) => {
                        let bitmap = bitmap.clone();
                        cx.background_spawn(async move { to_image(&bitmap) }).await
                    }
                    _ => None,
                };
                let handled = this.update_in(cx, |this, window, cx| {
                    this.take(event, picture, window, cx);
                });
                if handled.is_err() {
                    break;
                }
            }
        })
    }

    pub(crate) fn take(
        &mut self,
        event: Event,
        picture: Option<Arc<RenderImage>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let settings_changed = matches!(event, Event::Settings(_));
        let rows = matches!(event, Event::Rows(..));
        let locks = matches!(event, Event::Locked);
        let unlocks = matches!(event, Event::Unlocked);
        let starts_over = matches!(event, Event::StartedOver);
        let accounts = matches!(event, Event::Accounts(_));
        let undoable = matches!(event, Event::Undoable { .. });
        if let Event::Undoable { sent, .. } = &event {
            if sent.is_some() && self.model.read(cx).settings.undo_send == UndoSend::Off {
                // Undo would now stop the mail, not the step before it.
                self.hide_undo(cx);
                return;
            }
            // A newer step is on offer, so an older mail cannot come back.
            self.undo_start
                .take_if(|(ticket, _)| Some(*ticket) != *sent);
        }
        match &event {
            Event::NewMail(new) => self.tell_of(new.clone(), window, cx),
            Event::Notice(Notice::Sent(Some(ticket))) => self.sent(*ticket, cx),
            Event::Notice(Notice::NotSent { ticket, reason }) => {
                self.not_sent(*ticket, reason, cx);
            }
            Event::Notice(Notice::TakenBack(ticket)) => self.taken_back(*ticket, window, cx),
            Event::Notice(Notice::Saved(ticket)) => self.draft_answered(*ticket, None, cx),
            Event::Notice(Notice::NotSaved { ticket, reason }) => {
                self.draft_answered(*ticket, Some(reason), cx);
            }
            Event::OpenFile(path) if self.lock.is_none() => cx.open_with_system(path),
            Event::OpenBrowser(page) => {
                if let Page::Setup(setup, _) = &self.page {
                    setup
                        .clone()
                        .update(cx, |setup, cx| setup.open_page(page, cx));
                }
            }
            Event::CannotOpen(reason) => self.cannot_open(reason.clone(), window, cx),
            Event::Notice(Notice::NotAdded(why)) => {
                if let Page::Setup(setup, _) = &self.page {
                    let setup = setup.clone();
                    setup.update(cx, |setup, cx| setup.not_added(why.clone(), window, cx));
                }
            }
            _ => {}
        }
        if let Event::Notice(Notice::Error(_) | Notice::Done(_)) = &event {
            self.start_error_timer(cx);
        }
        self.model.update(cx, |model, cx| {
            match event {
                Event::Image(id, key, _) => {
                    if let Some(picture) = picture {
                        model.add_picture(id, key, picture);
                    }
                }
                event => model.apply(event),
            }
            for image in model.take_unused_pictures() {
                cx.drop_image(image, Some(window));
            }
            cx.notify();
        });
        if settings_changed {
            self.restyle(window, cx);
            self.look_for_update(cx);
        }
        if locks {
            self.cover(window, cx);
        } else if starts_over {
            self.start_over(window, cx);
        } else if unlocks {
            self.uncover(window, cx);
        }
        if accounts {
            self.accounts_changed(window, cx);
        }
        if rows && let Some(screen) = self.start.take() {
            self.start_with(screen, window, cx);
        }
        self.answer_waiting(window, cx);
        self.bring_back(window, cx);
        self.answer_asked(window, cx);
        if undoable {
            self.start_undo_timer(cx);
        }
        cx.notify();
    }

    /// Shows the screen from the command line, for looking at it.
    fn start_with(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        match screen {
            Screen::Message => self.step(true, cx),
            Screen::Composer => self.on_write(&keys::Write, window, cx),
            Screen::Settings => self.open_settings(Section::Accounts, window, cx),
            Screen::Setup => self.open_setup(window, cx),
            Screen::Search => self.on_search_all(&keys::SearchAll, window, cx),
            Screen::Lock => self.model.read(cx).send(Command::Lock),
            Screen::Mail => {}
        }
    }

    /// Applies theme, text size and motion from the settings.
    pub(super) fn restyle(&self, window: &Window, cx: &mut Context<Self>) {
        let settings = self.model.read(cx).settings.clone();
        let choice = self.theme.unwrap_or(settings.theme);
        let mode = theme::resolve(choice, window.appearance());
        theme::apply(mode, &settings, self.system_scale, cx);
        capture::hide(window, settings.hide_from_capture);
    }
}

/// `None` if the size does not match the pixels.
fn to_image(bitmap: &Bitmap) -> Option<Arc<RenderImage>> {
    let mut pixels = RgbaImage::from_raw(bitmap.width, bitmap.height, bitmap.rgba.clone())?;
    for pixel in pixels.pixels_mut() {
        // GPUI wants blue first.
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(pixels)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_with_missing_pixels_is_dropped() {
        let bitmap = |bytes| Bitmap {
            width: 2,
            height: 2,
            rgba: vec![0; bytes],
        };
        assert!(to_image(&bitmap(16)).is_some());
        assert!(to_image(&bitmap(15)).is_none());
    }
}
