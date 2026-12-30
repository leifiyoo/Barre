use barre_i18n::t;
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use barre_core::mime::{Block, ImageRef, TableRow};
use barre_core::protocol::{Command, ConfirmLinks, Opened};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, Div, FontWeight, HighlightStyle, Hsla, InteractiveElement, IntoElement,
    ParentElement, Role, ScrollHandle, StatefulInteractiveElement, Styled, Window, div, img, px,
    relative,
};
use gpui_base::SelectableText;
use gpui_component::{ActiveTheme, Icon, h_flex, v_flex};

use super::menu::Pointed;
use super::{ReaderPane, all, find, matches, quoted, spans};
use crate::theme::{ActiveLook, IconName, Look};
use crate::ui::quiet_button;

/// Numbers the texts of a message, so that a selection runs through them in
/// reading order.
struct Drawing {
    look: Look,
    confirm: ConfirmLinks,
    next: u64,
    pointed: Pointed,
    finder: Option<Finder>,
    /// The zoom of the mail.
    zoom: f32,
    /// Behind all text, while the whole mail is marked.
    all: Option<Hsla>,
}

/// Counts the places of the word that is looked for, block by block.
struct Finder {
    needle: String,
    current: usize,
    total: Rc<Cell<usize>>,
    jump: Rc<Cell<bool>>,
    scroll: (ScrollHandle, ScrollHandle),
}

impl Drawing {
    /// The places in the next text of the mail, and how far down in it the current
    /// one stands.
    fn mark(&self, text: &str) -> Marks {
        let mut marks = Marks::default();
        let Some(finder) = &self.finder else {
            marks.highlights = all::whole(text, self.all);
            return marks;
        };
        let room = matches::MOST.saturating_sub(finder.total.get());
        for range in matches::in_text(text, &finder.needle, room) {
            let number = finder.total.get();
            finder.total.set(number + 1);
            let tint = match number == finder.current {
                true => find::TINT_HERE,
                false => find::TINT,
            };
            if number == finder.current {
                marks.here = Some(range.start as f32 / text.len().max(1) as f32);
            }
            let style = HighlightStyle {
                background_color: Some(self.look.accent.opacity(tint)),
                ..Default::default()
            };
            marks.highlights.push((range, style));
        }
        if self.all.is_some() {
            marks.highlights = all::whole(text, self.all);
        }
        marks
    }

    /// Lets the mail scroll to `element` if the current place is in it.
    fn found(&self, element: AnyElement, here: Option<f32>) -> AnyElement {
        match (&self.finder, here) {
            (Some(finder), Some(part)) => div()
                .relative()
                .w_full()
                .child(element)
                .child(find::spot(finder.jump.clone(), finder.scroll.clone(), part))
                .into_any_element(),
            _ => element,
        }
    }
}

impl Drawing {
    fn number(&mut self) -> u64 {
        self.next += 1;
        self.next
    }
}

#[derive(Default)]
struct Marks {
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    here: Option<f32>,
}

/// A picture is never higher than this.
const HIGHEST_PICTURE: f32 = 560.0;

/// The largest width of a picture, and its width for each unit of height.
pub(super) fn fit(width: f32, height: f32) -> (f32, f32) {
    let ratio = width.max(1.0) / height.max(1.0);
    (width.min(HIGHEST_PICTURE * ratio).max(1.0), ratio)
}

impl ReaderPane {
    /// The message as GPUI elements. No HTML and no address of a picture ever
    /// reaches GPUI: it would load both.
    pub(super) fn body(
        &self,
        opened: &Opened,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let look = *cx.look();
        // Only the mail grows, not what stands around it.
        let zoom = self.zoom.factor;
        let look = look.zoomed(zoom);
        let finder = self.find.as_ref().map(|find| Finder {
            needle: find.needle(cx),
            current: find.current,
            total: find.total.clone(),
            jump: find.jump.clone(),
            scroll: (self.scroll.clone(), self.sideways.clone()),
        });
        let mut drawing = Drawing {
            look,
            finder,
            zoom,
            all: self.all.tint(&look),
            confirm: self.model.read(cx).settings.confirm_links,
            next: 0,
            pointed: self.pointed.clone(),
        };
        let body = &opened.message.body;
        let quoted = self.folds_quote(opened, cx);
        let end = quoted.filter(|_| !self.quote_open).unwrap_or(body.len());
        let blocks = self.blocks(body.get(..end).unwrap_or(body), &mut drawing, cx);
        // Its word stands below the words of the mail.
        let toggle = quoted.map(|_| self.quote_button(cx).ml_neg_3());
        blocks
            .children(toggle)
            .text_size(look.text_body())
            .line_height(relative(1.55))
    }

    pub(super) fn quote_button(&self, cx: &Context<Self>) -> Div {
        let label = match self.quote_open {
            true => t("Hide quoted text"),
            false => t("Show quoted text"),
        };
        let button = quiet_button("quoted", label)
            .debug_selector(|| "quoted".into())
            .on_click(cx.listener(|this, _, _, cx| {
                this.quote_open = !this.quote_open;
                cx.notify();
            }));
        h_flex().child(button)
    }

    /// Where the quote starts that the conversation holds as mail of its own.
    pub(super) fn folds_quote(&self, opened: &Opened, cx: &Context<Self>) -> Option<usize> {
        // Looked for, it has to be there.
        if self.find.is_some() {
            return None;
        }
        let model = self.model.read(cx);
        let first = model.conversation.first()?;
        if model.open == Some(first.id) {
            return None;
        }
        // What was passed on may be nowhere else.
        let subject = opened.message.headers.subject.to_lowercase();
        let passed_on = ["fw:", "fwd:", "wg:"];
        if passed_on.iter().any(|start| subject.starts_with(start)) {
            return None;
        }
        quoted::quoted_from(&opened.message.body)
    }

    fn blocks(&self, blocks: &[Block], drawing: &mut Drawing, cx: &mut Context<Self>) -> Div {
        v_flex()
            .w_full()
            .min_w_0()
            .gap_3()
            .children(blocks.iter().map(|block| self.block(block, drawing, cx)))
    }

    fn block(&self, block: &Block, drawing: &mut Drawing, cx: &mut Context<Self>) -> AnyElement {
        let look = drawing.look;
        match block {
            Block::Paragraph(spans) => {
                let order = drawing.number();
                let marks = drawing.mark(&spans::line(spans, &look).text);
                let (confirm, pointed) = (drawing.confirm, &drawing.pointed);
                let text = spans::text(spans, order, confirm, pointed, &look, marks.highlights);
                drawing.found(text.into_any_element(), marks.here)
            }
            Block::Heading(level, spans) => {
                let size = match level {
                    1 => 20.0,
                    2 => 17.0,
                    _ => 15.0,
                };
                let order = drawing.number();
                let marks = drawing.mark(&spans::line(spans, &look).text);
                let (confirm, pointed) = (drawing.confirm, &drawing.pointed);
                let text = spans::text(spans, order, confirm, pointed, &look, marks.highlights)
                    .role(Role::Heading)
                    .aria_level(usize::from(*level))
                    .pt_1()
                    .text_size(look.size(size))
                    .line_height(relative(1.3))
                    .font_weight(FontWeight::SEMIBOLD);
                drawing.found(text.into_any_element(), marks.here)
            }
            Block::List { ordered, items } => {
                let items = items.iter().enumerate().map(|(place, item)| {
                    let mark = if *ordered {
                        format!("{}.", place + 1)
                    } else {
                        "•".into()
                    };
                    h_flex()
                        .w_full()
                        .items_start()
                        .gap_2()
                        .child(
                            div()
                                .w(look.size(20.0))
                                .flex_none()
                                .text_color(look.ink_secondary)
                                .child(mark),
                        )
                        .child(self.blocks(item, drawing, cx).flex_1())
                });
                let items: Vec<_> = items.collect();
                v_flex().w_full().gap_1().children(items).into_any_element()
            }
            Block::Quote(inner) => div()
                .w_full()
                .pl_3()
                .border_l_2()
                .border_color(look.selected)
                .text_color(look.ink_secondary)
                .child(self.blocks(inner, drawing, cx))
                .into_any_element(),
            Block::Code(text) => {
                let order = drawing.number();
                let marks = drawing.mark(text);
                let shown = SelectableText::new(("text", order), text.clone())
                    .highlights(marks.highlights)
                    .document_order(order);
                let code = div()
                    .id(("code", order))
                    .role(Role::Code)
                    .aria_label(text.clone())
                    .w_full()
                    .p_3()
                    .rounded(px(8.0))
                    .bg(look.hover)
                    .font_family(cx.theme().mono_font_family.clone())
                    .text_size(look.text())
                    .child(shown);
                drawing.found(code.into_any_element(), marks.here)
            }
            Block::Image(image) => self.image(image, drawing, cx),
            Block::Table(rows) => self.table(rows, drawing, cx),
            Block::Rule => div()
                .w_full()
                .h(px(1.0))
                .bg(look.hairline)
                .into_any_element(),
        }
    }

    fn table(
        &self,
        rows: &[TableRow],
        drawing: &mut Drawing,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let look = drawing.look;
        // Rows of different length still line up.
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let rows: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(place, row)| {
                let mut cells: Vec<_> = row
                    .iter()
                    .map(|cell| self.blocks(cell, drawing, cx).flex_1().px_2().py_1p5())
                    .collect();
                cells.resize_with(columns, || v_flex().flex_1());
                h_flex()
                    .w_full()
                    .items_start()
                    .when(place > 0, |row| {
                        row.border_t_1().border_color(look.hairline)
                    })
                    .children(cells)
            })
            .collect();
        v_flex()
            .w_full()
            .text_size(look.size(14.0))
            .children(rows)
            .into_any_element()
    }

    /// The picture if it was loaded, else an empty frame with its description.
    fn image(&self, image: &ImageRef, drawing: &mut Drawing, cx: &mut Context<Self>) -> AnyElement {
        let look = drawing.look;
        let (key, description) = match image {
            ImageRef::Inline { part } => (format!("part:{part}"), t("Picture")),
            ImageRef::Remote { url, alt } if alt.trim().is_empty() => (url.clone(), t("Picture")),
            ImageRef::Remote { url, alt } => (url.clone(), alt.as_str()),
        };
        let order = drawing.number();
        let frame = div()
            .id(("picture", order))
            .role(Role::Image)
            .aria_label(description.to_owned())
            .w_full()
            .rounded(px(8.0))
            .overflow_hidden();
        if let Some(picture) = self.model.read(cx).pictures.get(&key) {
            let size = picture.size(0);
            let (width, ratio) = fit(size.width.0 as f32, size.height.0 as f32);
            // The picture alone would keep its full height in a narrow column.
            return frame
                .child(
                    div()
                        .debug_selector(|| "picture".into())
                        .w_full()
                        .max_w(px(width * drawing.zoom))
                        .aspect_ratio(ratio)
                        .child(img(picture.clone()).size_full().rounded(px(8.0))),
                )
                .into_any_element();
        }
        let frame = frame.debug_selector(|| "picture-placeholder".into());
        frame
            .bg(look.hover)
            .p_4()
            .child(
                h_flex()
                    .gap_2()
                    .text_size(look.text())
                    .text_color(look.ink_secondary)
                    .child(Icon::new(IconName::Image).size(look.size(16.0)).flex_none())
                    .child(div().truncate().child(crate::list::one_line(description))),
            )
            .into_any_element()
    }

    /// Asks the engine for the remote pictures of the open message.
    pub(super) fn load_images(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            if let Some(id) = model.open {
                model.images_wanted = true;
                model.send(Command::LoadImages(id));
                cx.notify();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_keeps_its_shape_and_stays_low_enough() {
        assert_eq!(fit(300.0, 150.0), (300.0, 2.0));
        assert_eq!(fit(560.0, 1120.0), (280.0, 0.5));
        assert_eq!(fit(0.0, 0.0), (1.0, 1.0));
    }
}
