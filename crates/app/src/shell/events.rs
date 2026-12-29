use barre_i18n::{t, translate};
use std::sync::Arc;

use barre_core::mime::{Bitmap, Page as Drawn, PageLink, Place};
use barre_core::protocol::ThemeChoice;
use barre_core::protocol::{Asked, Command, Engine, Event, Notice, UndoSend};
use gpui::{AppContext, Context, RenderImage, Task, Window};
use image::{Frame, RgbaImage};
use raw_window_handle::HasWindowHandle;

use super::Shell;
use super::pages::Page;
use crate::args::Screen;
use crate::capture;
use crate::demo::SHOP;
use crate::keys;
use crate::model::{Sheet, Tile};
use crate::reader::open_link;
use crate::settings::Section;
use crate::theme;
use crate::tour::Round;
use crate::ui::Faces;
use crate::ui::close_menu;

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
                let ready = match &event {
                    Event::Image(_, _, bitmap) => {
                        let bitmap = bitmap.clone();
                        let image = cx.background_spawn(async move { to_image(&bitmap) });
                        image.await.map(Ready::Picture)
                    }
                    Event::Thumbnail(_, Some(bitmap)) => {
                        let bitmap = bitmap.clone();
                        let image = cx.background_spawn(async move { to_image(&bitmap) });
                        image.await.map(Ready::Picture)
                    }
                    Event::Face(_, face) => {
                        let face = face.clone();
                        let image = cx.background_spawn(async move { to_image(&face) });
                        image.await.map(Ready::Picture)
                    }
                    Event::Sheet {
                        sheet: Ok(sheet), ..
                    } => {
                        let sheet = sheet.clone();
                        let image = cx.background_spawn(async move { to_image(&sheet.bitmap) });
                        image.await.map(Ready::Picture)
                    }
                    Event::Page(_, Some(page)) => {
                        let page = page.clone();
                        let sheet = cx.background_spawn(async move { to_sheet(&page) });
                        sheet.await.map(Ready::Page)
                    }
                    _ => None,
                };
                let handled = this.update_in(cx, |this, window, cx| {
                    this.take(event, ready, window, cx);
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
        ready: Option<Ready>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let (Event::Face(site, _), Some(Ready::Picture(picture))) = (&event, &ready) {
            if self.lock.is_none() {
                Faces::add(site.clone(), picture.clone(), cx);
            }
            return cx.refresh_windows();
        }
        if let (Event::Thumbnail(ticket, _), Some(Ready::Picture(picture))) = (&event, &ready) {
            if let Some(writing) = &self.writing {
                let composer = writing.composer.clone();
                composer.update(cx, |composer, cx| {
                    composer.thumbnail(*ticket, picture.clone(), cx);
                });
            }
            return;
        }
        let logos = self.model.read(cx).settings.sender_pictures;
        let settings_changed = matches!(event, Event::Settings(_));
        let rows = matches!(event, Event::Rows(..));
        let locks = matches!(event, Event::Locked);
        if locks {
            close_menu(cx);
        }
        let unlocks = matches!(event, Event::Unlocked);
        let starts_over = matches!(event, Event::StartedOver);
        let accounts = matches!(event, Event::Accounts(_));
        let undoable = matches!(event, Event::Undoable { .. });
        if let Event::Undoable { sent, .. } = &event {
            let off = self.model.read(cx).settings.undo_send == UndoSend::Off;
            // A scheduled mail can be taken back all the same.
            let start = self.undo_start.as_ref();
            let planned = start.is_some_and(|(_, start)| start.mail.at.is_some());
            if sent.is_some() && off && !planned {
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
                self.not_sent(*ticket, &translate(reason), cx);
            }
            Event::Notice(Notice::TakenBack(ticket)) => self.taken_back(*ticket, window, cx),
            Event::Notice(Notice::Unscheduled(id)) => self.unscheduled(*id, window, cx),
            Event::Notice(Notice::Saved(ticket)) => self.draft_answered(*ticket, None, cx),
            Event::Notice(Notice::NotSaved { ticket, reason }) => {
                self.draft_answered(*ticket, Some(&translate(reason)), cx);
            }
            Event::Answer(Asked::Text(ticket), answer) => self.helped(*ticket, answer, cx),
            Event::DraftFound(to, found) => {
                self.draft_found(*to, found.as_deref(), window, cx);
            }
            Event::OpenFile(path) if self.lock.is_none() => cx.open_with_system(path),
            Event::OpenBrowser(page) => {
                // It may come after the user gave up.
                if self.model.read(cx).waits_for_browser() {
                    open_link(page, cx);
                } else if let Page::Setup(setup, _) = &self.page {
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
                    if let Some(Ready::Picture(picture)) = ready {
                        model.add_picture(id, key, picture);
                    }
                }
                Event::Sheet {
                    id,
                    part,
                    number,
                    sheet,
                } => {
                    let sheet = match (sheet, ready) {
                        (Ok(sheet), Some(Ready::Picture(picture))) => Ok((picture, sheet.pages)),
                        (Ok(_), _) => Err(t("This document cannot be shown here.").into()),
                        (Err(reason), _) => Err(reason),
                    };
                    model.add_sheet(id, part, number, sheet);
                }
                Event::Page(id, _) => {
                    let sheet = match ready {
                        Some(Ready::Page(sheet)) => Some(sheet),
                        _ => None,
                    };
                    model.add_page(id, sheet);
                }
                event => model.apply(event),
            }
            for image in model.take_unused_pictures() {
                cx.drop_image(image, Some(window));
            }
            cx.notify();
        });
        // After a lock and with another choice the engine has to answer again.
        if locks || starts_over || logos != self.model.read(cx).settings.sender_pictures {
            Faces::forget(cx);
        }
        if accounts && !self.model.read(cx).accounts.is_empty() {
            self.notices.ask();
        }
        if settings_changed {
            self.follow_settings(window, cx);
            self.restyle(window, cx);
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
        self.ask_consent(window, cx);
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
            Screen::Newsletter => self.model.update(cx, |model, cx| {
                let shop = model.rows.iter().find(|row| row.from == SHOP);
                if let Some(id) = shop.map(|row| row.id) {
                    model.open(id);
                    cx.notify();
                }
            }),
            Screen::Composer => self.on_write(&keys::Write, window, cx),
            Screen::Appearance => self.open_settings(Section::General, window, cx),
            Screen::Settings => self.open_settings(Section::Accounts, window, cx),
            Screen::Ai => self.open_settings(Section::Ai, window, cx),
            Screen::Setup => self.open_setup(window, cx),
            Screen::Search => self.on_search_all(&keys::SearchAll, window, cx),
            Screen::Lock => self.model.read(cx).send(Command::Lock),
            // As a new user sees it.
            Screen::Welcome => {
                self.open_setup(window, cx);
                self.on_show_welcome(&keys::ShowWelcome, window, cx);
            }
            Screen::Tour => self.start_tour(Round::Again, window, cx),
            Screen::Mail => {}
        }
    }

    /// Applies theme, text size and motion from the settings.
    pub(super) fn restyle(&self, window: &Window, cx: &mut Context<Self>) {
        let settings = self.model.read(cx).settings.clone();
        let choice = self.theme.unwrap_or(settings.theme);
        let night = self.on_night(cx);
        let mode = match night {
            true => theme::Mode::Dark,
            false => theme::resolve(choice, window.appearance()),
        };
        let glass = theme::has_glass(&settings, window).then(|| window.scale_factor());
        theme::apply(mode, &settings, self.system_scale, glass, cx);
        if night {
            theme::night(crate::ui::silk::NIGHT, cx);
        }
        // The title bar of macOS goes with the theme, not only with the system.
        let dark = (choice != ThemeChoice::System).then(|| mode == theme::Mode::Dark);
        if let Ok(handle) = HasWindowHandle::window_handle(window)
            && let Some(dress) = barre_platform::window::dress(handle, dark)
        {
            cx.spawn(async move |_, _| dress()).detach();
        }
        capture::hide(window, settings.hide_from_capture);
    }
}

/// What a mail brought, in the form that the window paints.
pub(crate) enum Ready {
    Picture(Arc<RenderImage>),
    Page(Sheet),
}

/// Lower than what every graphics card can hold, and short, so that little more than
/// what is on screen is unpacked.
const TILE_ROWS: usize = 512;

/// `None` if the size does not match the pixels.
fn to_sheet(page: &Drawn) -> Option<Sheet> {
    let Bitmap {
        width,
        height,
        rgba,
    } = &page.bitmap;
    let row = usize::try_from(*width).ok()?.checked_mul(4)?;
    let whole = row.checked_mul(usize::try_from(*height).ok()?)?;
    if whole == 0 || whole != rgba.len() {
        return None;
    }
    let tiles = rgba
        .chunks(row * TILE_ROWS)
        .map(|part| Tile::new(*width, u32::try_from(part.len() / row).ok()?, part));
    Some(Sheet {
        tiles: tiles.collect::<Option<_>>()?,
        width: page.width,
        height: page.height,
        links: page
            .links
            .iter()
            .filter_map(|link| clip(link, page))
            .collect(),
        lines: page.lines.clone().into(),
        incomplete: !page.missing.is_empty(),
    })
}

/// The part of a link that lies on the page. The rest would take clicks that are
/// meant for our own buttons.
fn clip(link: &PageLink, page: &Drawn) -> Option<PageLink> {
    let clip = |place: &Place| {
        let (x, y) = (place.x.max(0.0), place.y.max(0.0));
        let width = (place.x + place.width).min(page.width) - x;
        let height = (place.y + place.height).min(page.height) - y;
        (width > 0.0 && height > 0.0).then_some(Place {
            x,
            y,
            width,
            height,
        })
    };
    let places: Vec<_> = link.places.iter().filter_map(clip).collect();
    (!places.is_empty()).then(|| PageLink {
        places,
        ..link.clone()
    })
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

    #[test]
    fn a_link_ends_where_the_page_does() {
        let page = Drawn {
            bitmap: Bitmap {
                width: 1,
                height: 1,
                rgba: vec![0; 4],
            },
            width: 100.0,
            height: 50.0,
            links: Vec::new(),
            missing: Vec::new(),
            lines: Vec::new(),
        };
        let clipped = |x, y, width, height| {
            let link = barre_core::mime::link("https://example.com", "", false)?;
            let link = PageLink {
                places: vec![Place {
                    x,
                    y,
                    width,
                    height,
                }],
                text: String::new(),
                link,
            };
            let link = clip(&link, &page)?;
            let it = link.places.first()?;
            Some((it.x, it.y, it.width, it.height))
        };
        assert_eq!(
            clipped(-10.0, -900.0, 500.0, 2_000.0),
            Some((0.0, 0.0, 100.0, 50.0))
        );
        assert_eq!(clipped(0.0, -40.0, 100.0, 40.0), None);
        assert_eq!(clipped(5.0, 5.0, 10.0, 10.0), Some((5.0, 5.0, 10.0, 10.0)));
    }

    #[test]
    fn a_long_page_is_cut_into_tiles() {
        let page = |height, bytes| Drawn {
            bitmap: Bitmap {
                width: 2,
                height,
                rgba: vec![0; bytes],
            },
            width: 2.0,
            height: height as f32,
            links: Vec::new(),
            missing: Vec::new(),
            lines: Vec::new(),
        };
        let rows = |page| -> Option<Vec<u32>> {
            let tiles = to_sheet(&page)?.tiles;
            Some(tiles.iter().map(Tile::height).collect())
        };
        assert_eq!(rows(page(1_026, 1_026 * 8)), Some(vec![512, 512, 2]));
        assert_eq!(rows(page(1_026, 1_026 * 8 - 1)), None);
        assert_eq!(rows(page(0, 0)), None);
    }
}
