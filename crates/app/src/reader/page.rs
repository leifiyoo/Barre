//! A designed mail the way its sender made it. The worker drew it, so all that is
//! left here is a picture with links on it.

use barre_i18n::t;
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
use gpui_component::scroll::ScrollableElement;
use gpui_component::tooltip::Tooltip;
use gpui_component::v_flex;

use super::menu::{Pointed, Thing};
use super::page_text::{Found, Frame, PageText};
use super::{ReaderPane, find, links, marked, matches, quoted};
use crate::model::{Design, Sheet, Tile};
use crate::motion;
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
        // The quoted mail is above in the conversation, as a mail of its own.
        let quoted = self.folds_quote(opened, cx);
        let cut = quoted.and_then(|at| quoted::cut_at(&opened.message.body, at, &sheet.lines));
        let known = self.page_text.clone();
        let marks = known.filter(|text| text.is_of(&sheet.lines));
        let marks = marks.unwrap_or_else(|| {
            PageText::new(sheet.lines.clone(), self.all.marked.clone(), window, cx)
        });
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
        let scroll = (self.scroll.clone(), self.sideways.clone());
        // As wide as without zoom, times the zoom.
        let zoomed = (self.zoom.factor != 1.0)
            .then_some(self.page_size)
            .flatten()
            .map(|size| cx.look().size(size.width) * self.zoom.factor);
        let page = div()
            .id("page")
            .role(Role::Label)
            .aria_label(t("Message"))
            .aria_value(text)
            .debug_selector(|| "page".into())
            .relative()
            .overflow_hidden()
            .flex_none()
            .map(|page| match zoomed {
                Some(zoomed) => page.w(zoomed),
                None => page.w_full(),
            })
            .aspect_ratio(width / height)
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        paint(&sheet, bounds, window);
                        let zoom = bounds.size.width.as_f32() / width;
                        let frame = Frame { bounds, zoom };
                        if let Some(found) = &found {
                            let here = found.paint(frame, window, cx);
                            if let Some(here) = here {
                                let scroll = (&scroll.0, &scroll.1);
                                find::reveal(&found.jump, scroll, here, window);
                            }
                        }
                        marks.paint(frame, &hitbox, window, cx);
                    },
                )
                .absolute()
                .size_full(),
            )
            .children(links);
        // Folded, the page ends above the quote. It is all there, only cut off.
        let page = match cut.filter(|_| !self.quote_open) {
            Some(cut) => div()
                .debug_selector(|| "cut-page".into())
                .map(|part| match zoomed {
                    Some(zoomed) => part.w(zoomed),
                    None => part.w_full(),
                })
                .flex_none()
                .overflow_hidden()
                .aspect_ratio(width / cut)
                .child(page)
                .into_any_element(),
            None => page.into_any_element(),
        };
        // Larger than its place, it moves to the side.
        let place = div()
            .id("page-sideways")
            .w_full()
            .flex()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&self.sideways)
            .when(self.zoom.factor < 1.0, |place| place.justify_center())
            .child(page);
        let place = div()
            .relative()
            .w_full()
            .child(place)
            .horizontal_scrollbar(&self.sideways);
        // The worker takes a moment to draw it. It must not pop in.
        let shown = self.shown.map_or(0, |id| id.0 as u64);
        let place = motion::swap(place, ("drawn-page", shown));
        let button = cut.map(|_| self.quote_button(cx).ml_neg_3());
        Some(
            v_flex()
                .w_full()
                .gap_3()
                .child(place)
                .children(button)
                .into_any_element(),
        )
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
                // A larger mail is drawn again, so that it stays sharp.
                // Fails only when the window is gone.
                let _ = this.update(cx, |this, cx| {
                    let drawn = PageSize {
                        scale: size.scale * this.zoom.factor,
                        ..size
                    };
                    if size.width > 0.0 && this.drawn_size != Some(drawn) {
                        this.page_size = Some(size);
                        this.drawn_size = Some(drawn);
                        this.model.read(cx).send(Command::PageSize(drawn));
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
    let rows: u32 = sheet.tiles.iter().map(Tile::height).sum();
    let zoom = bounds.size.height.as_f32() / rows.max(1) as f32;
    let seen = window.content_mask().bounds;
    let mut above = 0;
    let last = sheet.tiles.len().saturating_sub(1);
    for (place, tile) in sheet.tiles.iter().enumerate() {
        let top = px(above as f32 * zoom);
        above += tile.height();
        let part = Bounds {
            origin: bounds.origin + point(px(0.0), top),
            size: size(bounds.size.width, px(tile.height() as f32 * zoom)),
        };
        if !part.intersects(&seen) {
            // A screen further on it can go, so that scrolling back does not wait.
            if !part.intersects(&seen.dilate(seen.size.height))
                && let Some(picture) = tile.rest()
            {
                // Fails only if it was never on the graphics card.
                let _ = window.drop_image(picture);
            }
            continue;
        }
        let Some(picture) = tile.picture() else {
            continue;
        };
        let round = |on: bool| if on { RADIUS } else { px(0.0) };
        let corners = Corners {
            top_left: round(place == 0),
            top_right: round(place == 0),
            bottom_left: round(place == last),
            bottom_right: round(place == last),
        };
        // Fails if the graphics card has no room. The rest of the page still shows.
        let _ = window.paint_image(part, part, corners, picture, 0, false);
    }
}
