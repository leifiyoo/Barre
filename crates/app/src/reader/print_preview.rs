//! What the mail will look like on paper. The print dialog of Windows shows no
//! preview for an app like this one, so Barre shows its own before it asks for the
//! printer.

use barre_i18n::{t, tf, tn};
use std::sync::Arc;

use barre_core::mime::{Bitmap, ROOM, Slice, sheets};
use barre_core::protocol::Paper;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, RenderImage, Role, ScrollHandle, StatefulInteractiveElement, Styled,
    WeakEntity, Window, div, img, px, white,
};
use gpui_component::scroll::ScrollableElement;
use gpui_component::{Disableable, Icon, WindowExt, h_flex, v_flex};
use image::{Frame, RgbaImage};

use super::ReaderPane;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, primary_button, quiet_button};

/// A sheet of A4 in millimeters, and the margin that printing leaves.
const PAPER: (f32, f32) = (210.0, 297.0);
const MARGIN: f32 = 15.0;
/// More sheets are printed but not drawn, they would only take memory.
const SHOWN: usize = 20;
/// Pictures are made smaller until they are about this wide.
const SHARP: u32 = 880;
/// How wide a sheet is shown.
const WIDE: f32 = 420.0;

/// Some rows of the mail, and where they stand on their sheet in parts of its
/// printed height.
struct Strip {
    picture: Arc<RenderImage>,
    top: f32,
    height: f32,
}

/// Ready to be shown. Made off the thread of the window.
pub struct Drawn {
    sheets: Vec<Vec<Strip>>,
    count: usize,
    pictures: Arc<Vec<Bitmap>>,
    paper: Arc<Paper>,
}

fn strip(pictures: &[Bitmap], slice: Slice) -> Option<Arc<RenderImage>> {
    let picture = pictures.get(slice.picture)?;
    let line = picture.width as usize * 4;
    let from = slice.from as usize * line;
    let rows = picture
        .rgba
        .get(from..from.checked_add(slice.rows as usize * line)?)?;
    let cut = RgbaImage::from_raw(picture.width, slice.rows, rows.to_vec())?;
    let smaller = (picture.width / SHARP).max(1);
    let mut cut = match smaller {
        1 => cut,
        by => image::imageops::thumbnail(&cut, picture.width / by, (slice.rows / by).max(1)),
    };
    // The window wants blue first.
    for pixel in cut.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(cut)])))
}

pub fn draw(pictures: Vec<Bitmap>, paper: Arc<Paper>) -> Drawn {
    let width = pictures.first().map_or(1, |one| one.width.max(1));
    let height = (u64::from(width) * u64::from(ROOM.1) / u64::from(ROOM.0)) as u32;
    let all = sheets(&pictures, width, height);
    let count = all.len();
    let tall = height.max(1) as f32;
    let shown = all
        .into_iter()
        .take(SHOWN)
        .map(|sheet| {
            let strips = sheet.into_iter().filter_map(|slice| {
                Some(Strip {
                    picture: strip(&pictures, slice)?,
                    top: slice.top as f32 / tall,
                    height: slice.height as f32 / tall,
                })
            });
            strips.collect()
        })
        .collect();
    Drawn {
        sheets: shown,
        count,
        pictures: Arc::new(pictures),
        paper,
    }
}

struct Preview {
    drawn: Drawn,
    name: String,
    reader: WeakEntity<ReaderPane>,
    scroll: ScrollHandle,
    /// The pages that the user does not want, counted from 0.
    left_out: Vec<usize>,
}

impl Preview {
    fn toggle(&mut self, page: usize, cx: &mut Context<Self>) {
        match self.left_out.iter().position(|one| *one == page) {
            Some(at) => {
                self.left_out.remove(at);
            }
            None => self.left_out.push(page),
        }
        cx.notify();
    }

    /// A sheet under its number. A click leaves it out or takes it again. The
    /// number is on top, a sheet can be taller than what the window shows.
    fn page(&self, page: usize, strips: &[Strip], wide: Pixels, cx: &Context<Self>) -> AnyElement {
        let look = *cx.look();
        let sheet = self.sheet(strips, wide);
        if self.drawn.count == 1 {
            return sheet.into_any_element();
        }
        let printed = !self.left_out.contains(&page);
        let number = page + 1;
        let mark = match printed {
            true => Icon::new(IconName::CheckCircle)
                .size(look.size(16.0))
                .text_color(look.accent)
                .into_any_element(),
            false => div()
                .size(look.size(14.0))
                .rounded_full()
                .border_1()
                .border_color(look.ink_secondary)
                .into_any_element(),
        };
        let choice = v_flex()
            .id(("page", page))
            .flex_none()
            .items_center()
            .gap_1()
            .cursor_pointer()
            // The ring of the focus would fill an element without a ground.
            .bg(look.raised())
            .rounded(px(4.0))
            .child(
                h_flex()
                    .debug_selector(move || format!("page-number-{number}"))
                    .gap_2()
                    .text_size(look.text())
                    .child(mark)
                    .child(tf("Page {n}", &[("n", &number.to_string())])),
            )
            .child(div().when(!printed, |one| one.opacity(0.35)).child(sheet));
        by_keyboard(choice, &look)
            .role(Role::CheckBox)
            .aria_label(tf("Print page {n}", &[("n", &number.to_string())]))
            .aria_selected(printed)
            .debug_selector(move || format!("page-{number}"))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(page, cx)))
            .into_any_element()
    }

    fn sheet(&self, strips: &[Strip], wide: Pixels) -> impl IntoElement + use<> {
        let dot = wide / PAPER.0;
        let (left, across) = (dot * MARGIN, dot * (PAPER.0 - 2.0 * MARGIN));
        let printed = dot * (PAPER.1 - 2.0 * MARGIN);
        let strips = strips.iter().map(|strip| {
            img(strip.picture.clone())
                .absolute()
                .left(left)
                .top(left + printed * strip.top)
                .w(across)
                .h(printed * strip.height)
        });
        div()
            .relative()
            .flex_none()
            .w(wide)
            .h(dot * PAPER.1)
            .bg(white())
            .rounded(px(4.0))
            .border_1()
            .border_color(gpui::black().opacity(0.12))
            .children(strips)
    }
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let wide = look.size(WIDE);
        let high = (window.viewport_size().height - look.size(220.0)).max(look.size(200.0));
        let sheets = self.drawn.sheets.iter().enumerate();
        let sheets: Vec<_> = sheets
            .map(|(page, strips)| self.page(page, strips, wide, cx))
            .collect();
        let all = self.drawn.count;
        let chosen = all.saturating_sub(self.left_out.len());
        let mut count = match (chosen, all) {
            (1, 1) => t("1 page").to_owned(),
            (chosen, all) if chosen == all => tn(all, "{n} page", "{n} pages"),
            (chosen, all) => tf(
                "{chosen} of {all} pages",
                &[("chosen", &chosen.to_string()), ("all", &all.to_string())],
            ),
        };
        if all > SHOWN {
            count.push_str(&tf(
                ", the first {n} are shown",
                &[("n", &SHOWN.to_string())],
            ));
        }
        let save = primary_button("save-pdf", t("Save PDF"))
            .debug_selector(|| "save-pdf".into())
            .disabled(chosen == 0)
            .on_click(cx.listener(|this, _, window, cx| {
                let (pictures, paper) = (this.drawn.pictures.clone(), this.drawn.paper.clone());
                let (name, left_out) = (this.name.clone(), this.left_out.clone());
                window.close_dialog(cx);
                // Fails only when the window is gone.
                let _ = this.reader.update(cx, |reader, cx| {
                    reader.save_pdf(&name, paper, &pictures, &left_out, cx);
                });
            }));
        // Only Windows has a print dialog that Barre can use. Elsewhere the PDF
        // is printed from the program that shows it.
        #[cfg(windows)]
        let print = Some(
            quiet_button("print-now", t("Print…"))
                .disabled(chosen == 0)
                .on_click(cx.listener(|this, _, window, cx| {
                    let (pictures, name) = (this.drawn.pictures.clone(), this.name.clone());
                    let left_out = this.left_out.clone();
                    window.close_dialog(cx);
                    let _ = this.reader.update(cx, |reader, cx| {
                        reader.send_to_printer(name, pictures, left_out, window, cx);
                    });
                })),
        );
        #[cfg(not(windows))]
        let print = None::<gpui::AnyElement>;
        let cancel = quiet_button("print-not", t("Cancel"))
            .on_click(|_, window, cx| window.close_dialog(cx));
        v_flex()
            .w_full()
            .gap_3()
            .child(
                div()
                    .relative()
                    .h(high)
                    .child(
                        v_flex()
                            .id("sheets")
                            .debug_selector(|| "sheets".into())
                            .size_full()
                            .items_center()
                            .gap_3()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .children(sheets),
                    )
                    .vertical_scrollbar(&self.scroll),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().text_color(look.ink_secondary).child(count))
                    .child(cancel)
                    .children(print)
                    .child(save),
            )
    }
}

/// Opens the preview over the window. Its pictures go when it closes.
pub fn show(
    drawn: Drawn,
    name: String,
    reader: WeakEntity<ReaderPane>,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    let preview: Entity<Preview> = cx.new(|cx| {
        cx.on_release(|this: &mut Preview, cx| {
            for strip in this.drawn.sheets.drain(..).flatten() {
                cx.drop_image(strip.picture, None);
            }
        })
        .detach();
        Preview {
            drawn,
            name,
            reader,
            scroll: ScrollHandle::new(),
            left_out: Vec::new(),
        }
    });
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .title(t("Print preview"))
            .w(cx.look().size(WIDE + 64.0))
            .child(preview.clone())
    });
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};

    use super::*;
    use crate::demo::DemoState;
    use crate::reader::tests::click;
    use crate::shell::tests::open;

    #[gpui::test]
    fn a_click_on_a_page_leaves_it_out(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let reader = shell.read_with(cx, |shell, _| shell.reader().clone());
        let tall = Bitmap {
            width: 100,
            height: 200,
            rgba: vec![255; 100 * 200 * 4],
        };
        cx.update(|window, cx| {
            show(
                draw(vec![tall], Arc::new(Paper::blank())),
                "Mail".into(),
                reader.downgrade(),
                window,
                cx,
            );
        });
        cx.run_until_parked();
        let there = |cx: &mut VisualTestContext| cx.debug_bounds("page-1").is_some();
        assert!(there(cx));
        // The sheet is as tall as the window, so its choice has to be on top.
        let number = cx.debug_bounds("page-number-1").unwrap();
        let page = cx.debug_bounds("page-1").unwrap();
        assert!(number.bottom() < page.center().y);
        click("page-1", cx);
        click("page-1", cx);
        click("save-pdf", cx);
    }

    #[test]
    fn a_long_mail_is_cut_into_sheets() {
        let tall = Bitmap {
            width: 100,
            height: 400,
            rgba: vec![255; 100 * 400 * 4],
        };
        let drawn = draw(vec![tall], Arc::new(Paper::blank()));
        assert!(drawn.count >= 3);
        assert_eq!(drawn.sheets.len(), drawn.count);
        assert_eq!(draw(Vec::new(), Arc::new(Paper::blank())).count, 0);
    }
}
