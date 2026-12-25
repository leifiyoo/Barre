//! A designed mail the way its sender made it. The worker drew it, so all that is
//! left here is a picture with links on it.

use std::rc::Rc;

use barre_core::mime::{PageLink, Place};
use barre_core::protocol::{Command, ConfirmLinks, Opened, PageSize};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Bounds, Context, Corners, HitboxBehavior, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, StatefulInteractiveElement, Styled, Window, canvas, div, point,
    px, relative, size,
};
use gpui_base::TextSelection;
use gpui_component::tooltip::Tooltip;

use super::menu::{Pointed, Thing};
use super::page_text::{Found, Frame, PageText};
use super::{ReaderPane, find, links, marked, matches};
use crate::model::{Design, Sheet};
use crate::theme::ActiveLook;

/// Senders draw for about 600.
pub const PAGE_WIDTH: f32 = 720.0;
const RADIUS: Pixels = px(8.0);

impl ReaderPane {
    /// `None` if the message is to be shown as text.
    pub(super) fn page(
        &mut self,
        opened: &Opened,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let model = self.model.read(cx);
        if model.as_text {
            return None;
        }
        let sheet = match &model.design {
            Design::Drawn(sheet) => sheet.clone(),
            // It takes a moment. The text would only flash up.
            Design::Coming => return Some(div().h(px(320.0)).into_any_element()),
            Design::None => return None,
        };
        let confirm = model.settings.confirm_links;
        let known = self.page_text.clone();
        let marks = known.filter(|text| text.is_of(&sheet.lines));
        let marks = marks.unwrap_or_else(|| PageText::new(sheet.lines.clone(), window, cx));
        self.page_text = Some(marks.clone());
        let (width, height) = (sheet.width.max(1.0), sheet.height.max(1.0));
        let text = opened.message.text.clone();
        let places = sheet.links.iter();
        let places = places.flat_map(|link| link.places.iter().map(move |place| (link, *place)));
        let links: Vec<_> = places
            .enumerate()
            .map(|(number, link)| area(number, link, (width, height), confirm, &self.pointed))
            .collect();
        let found = self.find.as_ref().map(|find| {
            let all = matches::on_page(&sheet.lines, &find.needle(cx));
            find.total.set(all.len());
            let here = find.current.min(all.len().saturating_sub(1));
            let places = all.iter().enumerate().flat_map(|(number, one)| {
                let places = marked::places(&sheet.lines, one).into_iter();
                places.map(move |place| (place, number == here))
            });
            Found {
                places: places.collect(),
                jump: find.jump.clone(),
            }
        });
        let scroll = self.scroll.clone();
        let page = div()
            .id("page")
            .role(Role::Label)
            .aria_label("Message")
            .aria_value(text)
            .debug_selector(|| "page".into())
            .relative()
            .overflow_hidden()
            .w_full()
            .aspect_ratio(width / height)
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        paint(&sheet, bounds, window);
                        let zoom = bounds.size.width.as_f32() / width;
                        let frame = Frame { bounds, zoom };
                        if let Some(found) = &found
                            && let Some(here) = found.paint(frame, window, cx)
                        {
                            find::reveal(&found.jump, &scroll, here, window);
                        }
                        marks.paint(frame, &hitbox, window, cx);
                    },
                )
                .absolute()
                .size_full(),
            )
            .children(links);
        Some(page.into_any_element())
    }

    /// Tells the engine how wide the next page may be. It is there before the first
    /// message is opened, so that no page is drawn twice.
    pub(super) fn ruler(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let this = cx.weak_entity();
        canvas(
            move |bounds, window, cx| {
                let grown = cx.look().scale();
                let size = PageSize {
                    width: (bounds.size.width.as_f32() / grown).floor(),
                    scale: window.scale_factor() * grown,
                };
                // Fails only when the window is gone.
                let _ = this.update(cx, |this, cx| {
                    if size.width > 0.0 && this.page_size != Some(size) {
                        this.page_size = Some(size);
                        this.model.read(cx).send(Command::PageSize(size));
                    }
                });
            },
            |_, (), _, _| {},
        )
        .w_full()
        .h(px(0.0))
    }
}

/// A part of a link on the page. The pointer shows where it leads.
fn area(
    number: usize,
    (link, place): (&PageLink, Place),
    (width, height): (f32, f32),
    confirm: ConfirmLinks,
    pointed: &Pointed,
) -> impl IntoElement + use<> {
    let target = Rc::new(link.link.clone());
    let shown = target.clone();
    let (pointed, thing) = (pointed.clone(), Thing::Link(link.link.clone()));
    let name = match link.text.trim() {
        "" => target.host.clone(),
        text => text.to_owned(),
    };
    div()
        .id(("page-link", number))
        .role(Role::Link)
        .aria_label(name)
        .when(number == 0, |area| {
            area.debug_selector(|| "page-link".into())
        })
        .absolute()
        .left(relative(place.x / width))
        .top(relative(place.y / height))
        .w(relative(place.width / width))
        .h(relative(place.height / height))
        .cursor_pointer()
        .on_hover(move |over, _, _| pointed.hover(&thing, *over))
        .tooltip(move |window, cx| Tooltip::new(links::shorten(&shown.url)).build(window, cx))
        .on_click(move |_, window, cx| {
            // Another link may lie below this one.
            cx.stop_propagation();
            // The click only ended a drag over the text.
            if TextSelection::has_selection(window, cx) {
                return;
            }
            links::click(&target, confirm, window, cx);
        })
}

fn paint(sheet: &Sheet, bounds: Bounds<Pixels>, window: &mut Window) {
    let rows: u32 = sheet.tiles.iter().map(|tile| rows_of(tile)).sum();
    let zoom = bounds.size.height.as_f32() / rows.max(1) as f32;
    let mut above = 0;
    let last = sheet.tiles.len().saturating_sub(1);
    for (place, tile) in sheet.tiles.iter().enumerate() {
        let top = px(above as f32 * zoom);
        above += rows_of(tile);
        let part = Bounds {
            origin: bounds.origin + point(px(0.0), top),
            size: size(bounds.size.width, px(rows_of(tile) as f32 * zoom)),
        };
        if !part.intersects(&window.content_mask().bounds) {
            continue;
        }
        let round = |on: bool| if on { RADIUS } else { px(0.0) };
        let corners = Corners {
            top_left: round(place == 0),
            top_right: round(place == 0),
            bottom_left: round(place == last),
            bottom_right: round(place == last),
        };
        // Fails if the graphics card has no room. The rest of the page still shows.
        let _ = window.paint_image(part, part, corners, tile.clone(), 0, false);
    }
}

fn rows_of(tile: &gpui::RenderImage) -> u32 {
    tile.size(0).height.0.max(0).unsigned_abs()
}
