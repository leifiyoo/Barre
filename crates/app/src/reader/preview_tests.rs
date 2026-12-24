use std::sync::Arc;

use barre_core::mime::Attachment;
use gpui::{RenderImage, TestAppContext};
use gpui_component::WindowExt;
use image::{Frame, RgbaImage};

use super::previews::{Seen, seen};
use super::tests::{change, click, open_row};
use crate::demo::DemoState;
use crate::shell::tests::open;

fn paper() -> Arc<RenderImage> {
    Arc::new(RenderImage::new(vec![Frame::new(RgbaImage::new(30, 40))]))
}

#[gpui::test]
fn a_picture_is_in_the_mail_and_grows_with_a_click(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Studio visit on Thursday");
    // One picture is as wide as the text.
    let place = cx.debug_bounds("attached-picture").unwrap();
    assert!(place.size.width > gpui::px(300.0));
    click("attached-picture", cx);
    assert!(cx.debug_bounds("large-picture").is_some());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui::test]
fn the_pages_of_a_document_arrive_one_by_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |row| row.subject == "Invoice 2041");
    assert!(cx.debug_bounds("sheet").is_none());
    change(&shell, cx, |model| {
        let file: Attachment = model.opened.as_ref().unwrap().message.attachments[0].clone();
        let pages = |model: &crate::model::Model| match seen(model, &file) {
            Some(Seen::Pages(pages, count)) => (pages.len(), count),
            _ => (0, 0),
        };
        assert_eq!(pages(model), (0, 0));
        model.add_sheet(id, file.part, 0, Ok((paper(), 3)));
        assert_eq!(pages(model), (1, 3));
        // A page that is missing hides those after it.
        model.add_sheet(id, file.part, 2, Ok((paper(), 3)));
        model.add_sheet(id, file.part, 1, Err("no".into()));
        assert_eq!(pages(model), (1, 3));
    });
    assert!(cx.debug_bounds("sheet").is_some());
}

#[gpui::test]
fn pages_of_a_closed_mail_are_let_go(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |row| row.subject == "Invoice 2041");
    change(&shell, cx, |model| {
        model.add_sheet(id, 2, 0, Ok((paper(), 1)));
        model.close();
        assert!(model.documents.is_empty() && model.pictures.is_empty());
        model.take_unused_pictures();
        model.add_sheet(id, 2, 0, Ok((paper(), 1)));
        assert!(model.documents.is_empty());
        assert_eq!(model.take_unused_pictures().len(), 1);
    });
}
