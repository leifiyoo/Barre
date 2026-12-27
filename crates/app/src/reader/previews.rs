//! What is in the attached files, shown below the mail.

use barre_i18n::{t, tf, tn, translate};
use std::rc::Rc;
use std::sync::Arc;

use barre_core::mime::{Attachment, Preview, preview};
use barre_core::protocol::{Command, MOST_PAGES, MessageId};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, Context, FontWeight, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, RenderImage, Role, StatefulInteractiveElement, Styled, StyledImage, Window, div,
    img, px,
};
use gpui_component::{WindowExt, h_flex, v_flex};

use super::ReaderPane;
use super::blocks::fit;
use super::menu::Thing;
use crate::list::one_line;
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, icon_button, plain_button};

/// The room between a large picture and the window.
const AROUND: f32 = 48.0;
/// The line above a large picture.
const HEAD: f32 = 48.0;

/// Something that can be seen of a file.
pub(super) enum Seen {
    Picture(Arc<RenderImage>),
    /// The first pages, and how many there are.
    Pages(Vec<Arc<RenderImage>>, u32),
    /// Why there is nothing.
    Refused(String),
}

/// `None` if the file cannot be shown, or its content is still on its way.
pub(super) fn seen(model: &Model, file: &Attachment) -> Option<Seen> {
    match preview(file)? {
        Preview::Picture => {
            let picture = model.pictures.get(&format!("part:{}", file.part))?;
            Some(Seen::Picture(picture.clone()))
        }
        Preview::Document => {
            let document = model.documents.get(&file.part)?;
            if let Some(reason) = &document.refused {
                return Some(Seen::Refused(translate(reason).into_owned()));
            }
            let pages = (0..document.pages.min(MOST_PAGES))
                .map_while(|number| model.sheet(file.part, number))
                .collect();
            Some(Seen::Pages(pages, document.pages))
        }
    }
}

impl ReaderPane {
    /// A picture as wide as the text, or cut to a tile if there are more. A click
    /// shows all of it.
    pub(super) fn picture(
        &self,
        id: MessageId,
        file: &Attachment,
        picture: &Arc<RenderImage>,
        tile: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let look = *cx.look();
        let size = picture.size(0);
        let (width, ratio) = fit(size.width.0 as f32, size.height.0 as f32);
        let (shown, large) = (file.clone(), picture.clone());
        let (pointed, thing) = (self.pointed.clone(), Thing::File(file.clone()));
        let place = div().id(("attached-picture", u64::from(file.part)));
        by_keyboard(place, &look)
            .role(Role::Button)
            .aria_label(tf("Show {name} larger", &[("name", &one_line(&file.name))]))
            .debug_selector(|| "attached-picture".into())
            .cursor_pointer()
            .on_hover(move |over, _, _| pointed.hover(&thing, *over))
            .w_full()
            .rounded(px(8.0))
            .overflow_hidden()
            .bg(look.hover)
            .map(|place| match tile {
                true => place.aspect_ratio(4.0 / 3.0),
                false => place.max_w(px(width)).aspect_ratio(ratio),
            })
            .child(
                img(picture.clone())
                    .size_full()
                    .rounded(px(8.0))
                    .object_fit(if tile {
                        ObjectFit::Cover
                    } else {
                        ObjectFit::Contain
                    }),
            )
            .on_click(cx.listener(move |_, _, window, cx| {
                enlarge(id, &shown, &large, window, cx);
            }))
            .into_any_element()
    }

    /// The pages on a gray ground, so that white paper has an edge.
    pub(super) fn pages(
        &self,
        id: MessageId,
        file: &Attachment,
        pages: &[Arc<RenderImage>],
        count: u32,
        cx: &Context<Self>,
    ) -> AnyElement {
        let look = *cx.look();
        let part = file.part;
        let name = one_line(&file.name);
        let sheets = pages.iter().enumerate().map(|(place, page)| {
            let size = page.size(0);
            let ratio = size.width.0.max(1) as f32 / size.height.0.max(1) as f32;
            div()
                .id(("sheet", u64::from(part) * 1_000 + place as u64))
                .role(Role::Image)
                .aria_label(tf(
                    "{name}, page {page} of {count}",
                    &[
                        ("name", &name),
                        ("page", &(place + 1).to_string()),
                        ("count", &count.to_string()),
                    ],
                ))
                .debug_selector(|| "sheet".into())
                .w_full()
                .aspect_ratio(ratio)
                .child(img(page.clone()).size_full())
        });
        let sheets: Vec<_> = sheets.collect();
        let asked = self.model.read(cx).documents.get(&part);
        let asked = asked.is_some_and(|document| document.all);
        let rest = (pages.len() == 1 && count > 1 && !asked).then(|| {
            let label = match count {
                2 => t("Show page 2").to_owned(),
                count if count > MOST_PAGES => tn(
                    MOST_PAGES as usize,
                    "Show the first page",
                    "Show the first {n} pages",
                ),
                count => tn(count as usize, "Show all {n} page", "Show all {n} pages"),
            };
            plain_button(("all-pages", u64::from(part)), label)
                .on_click(cx.listener(move |this, _, _, cx| this.show_pages(id, part, cx)))
        });
        let (pointed, thing) = (self.pointed.clone(), Thing::File(file.clone()));
        v_flex()
            .id(("pages", u64::from(part)))
            .on_hover(move |over, _, _| pointed.hover(&thing, *over))
            .w_full()
            .p_4()
            .gap_4()
            .items_center()
            .rounded(px(12.0))
            .bg(look.frame)
            .children(sheets)
            .children(rest)
            .into_any_element()
    }

    fn show_pages(&mut self, id: MessageId, part: u32, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            if let Some(document) = model.documents.get_mut(&part) {
                document.all = true;
                model.send(Command::ShowPages { id, part });
                cx.notify();
            }
        });
    }
}

/// What the button "Save" above a large picture does.
pub(crate) type Save = Rc<dyn Fn(&mut Window, &mut App)>;

/// The picture as large as the window allows.
fn enlarge(
    id: MessageId,
    file: &Attachment,
    picture: &Arc<RenderImage>,
    window: &mut Window,
    cx: &mut Context<ReaderPane>,
) {
    let this = cx.entity().downgrade();
    let saved = file.clone();
    let save: Save = Rc::new(move |window, cx| {
        // Fails only when the window is gone.
        let _ = this.update(cx, |this, cx| this.save(id, &saved, window, cx));
    });
    show_large(
        one_line(&file.name),
        picture.clone(),
        Some(save),
        window,
        cx,
    );
}

/// A dialog with the picture, its name and, if it can be saved, a button for that.
pub(crate) fn show_large(
    name: String,
    picture: Arc<RenderImage>,
    save: Option<Save>,
    window: &mut Window,
    cx: &mut App,
) {
    window.open_dialog(cx, move |dialog, window, cx| {
        let look = *cx.look();
        let room = window.viewport_size();
        let size = picture.size(0);
        let (wide, high) = (size.width.0.max(1) as f32, size.height.0.max(1) as f32);
        let across = (room.width.as_f32() - 2.0 * AROUND).max(200.0);
        let down = (room.height.as_f32() - 2.0 * AROUND - HEAD).max(120.0);
        let zoom = (across / wide).min(down / high).min(1.0);
        // The line above needs some room even if the picture is tiny.
        let width = (wide * zoom).max(280.0);
        let save = save.clone();
        dialog
            .close_button(false)
            .w(px(width))
            .margin_top(px(AROUND))
            .p_0()
            .overflow_hidden()
            .child(
                v_flex()
                    .w_full()
                    .debug_selector(|| "large-picture".into())
                    .child(
                        h_flex()
                            .w_full()
                            .h(px(HEAD))
                            .pl_4()
                            .pr_2()
                            .gap_1()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(look.text())
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(name.clone()),
                            )
                            .children(save.map(|save| {
                                icon_button("save-large", IconName::Download, t("Save"))
                                    .text_color(look.ink_secondary)
                                    .on_click(move |_, window, cx| save(window, cx))
                            }))
                            .child(
                                icon_button("close-large", IconName::Close, t("Close"))
                                    .text_color(look.ink_secondary)
                                    .on_click(|_, window, cx| window.close_dialog(cx)),
                            ),
                    )
                    .child(
                        h_flex().w_full().justify_center().child(
                            img(picture.clone())
                                .w(px(wide * zoom))
                                .h(px(high * zoom))
                                // Else it stands out of the corners of the dialog.
                                .rounded_b(px(10.0)),
                        ),
                    ),
            )
    });
}
