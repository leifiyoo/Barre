//! All attached files in one list, found by their name, sender or kind.

use barre_i18n::{t, tf};
use std::ops::Range;
use std::rc::Rc;

use barre_core::protocol::{AttachmentRow, View};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, AppContext, Context, Corners, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Role, ScrollStrategy, SharedString, StatefulInteractiveElement, Styled,
    Subscription, UniformListScrollHandle, Window, div, px, uniform_list,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Icon, h_flex, v_flex};

use super::file_filter::{KINDS, Kind, kind_of, matching};
use super::{ListPane, long_date, now, one_line, row, short_date};
use crate::layout::{BAR, sheet_round};
use crate::reader::size_label;
use crate::theme::{ActiveLook, IconName};
use crate::ui::field_menu;
use crate::ui::{Fade, Scene, by_keyboard, glide, scene, segments};

/// What the list of files keeps while it is on screen.
pub(super) struct Files {
    input: Entity<InputState>,
    kind: Kind,
    scroll: UniformListScrollHandle,
    /// What `shown` was made of, so that typing filters once and not each frame.
    of: (Rc<Vec<AttachmentRow>>, String, Kind),
    shown: Rc<Vec<usize>>,
    _typing: Subscription,
}

impl ListPane {
    /// Puts the cursor into the field above the files.
    pub(super) fn focus_files(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(files) = &self.files else {
            return false;
        };
        files.input.update(cx, |input, cx| input.focus(window, cx));
        true
    }

    /// Empties the field. False if it was empty already.
    pub(super) fn clear_files(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(files) = &self.files else {
            return false;
        };
        if files.input.read(cx).value().is_empty() {
            return false;
        }
        files
            .input
            .update(cx, |input, cx| input.set_value("", window, cx));
        window.focus(&self.focus, cx);
        cx.notify();
        true
    }

    /// Its placeholder is in the old language.
    pub(crate) fn make_again(&mut self) {
        self.files = None;
    }

    /// Drops the field when another view is on screen.
    pub(super) fn forget_files(&mut self, cx: &mut Context<Self>) {
        if self.model.read(cx).view != View::Attachments {
            self.files = None;
        }
    }

    fn build_files(&mut self, window: &mut Window, cx: &mut Context<Self>) -> &mut Files {
        self.files.get_or_insert_with(|| {
            let input =
                cx.new(|cx| InputState::new(window, cx).placeholder(t("Search files or senders")));
            let typing = cx.subscribe(&input, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            });
            Files {
                input,
                kind: Kind::All,
                scroll: UniformListScrollHandle::new(),
                of: Default::default(),
                shown: Rc::default(),
                _typing: typing,
            }
        })
    }

    pub(super) fn files_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let (all, loaded) = {
            let model = self.model.read(cx);
            (model.files.clone(), model.loaded)
        };
        let files = self.build_files(window, cx);
        let words = files.input.read(cx).value().to_string();
        let kind = files.kind;
        let (of, before, chosen) = &files.of;
        if !Rc::ptr_eq(of, &all) || *before != words || *chosen != kind {
            // Another question starts at the top. More files do not move the list.
            if *before != words || *chosen != kind {
                files.scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            files.shown = Rc::new(matching(&all, &words, kind));
            files.of = (all.clone(), words, kind);
        }
        let count = files.shown.len();
        let scroll = files.scroll.clone();
        let handle = scroll.0.borrow().base_handle.clone();
        let input = files.input.clone();

        let this = cx.weak_entity();
        let choose = Rc::new(move |place: usize, cx: &mut gpui::App| {
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                if let (Some(files), Some((kind, _))) = (&mut this.files, KINDS.get(place)) {
                    files.kind = *kind;
                    cx.notify();
                }
            });
        });
        let names: Vec<SharedString> = KINDS.iter().map(|(_, name)| t(name).into()).collect();
        let place = KINDS.iter().position(|(one, _)| *one == kind).unwrap_or(0);
        let filter = v_flex()
            .flex_none()
            .px_2()
            .pt(look.size(BAR))
            .pb_2()
            .gap_2()
            .child(
                Input::new(&input)
                    .context_menu(field_menu(&input))
                    .aria_label(t("Search files or senders"))
                    .prefix(Icon::new(IconName::Search).size(look.size(16.0))),
            )
            .child(h_flex().child(segments(&t("Kind").into(), &names, place, &choose, cx)));

        let list =
            div()
                .id("files")
                .role(Role::List)
                .aria_label(t("Attachments"))
                .relative()
                .flex_1()
                .min_h_0()
                .px_2()
                .map(|place| {
                    if !loaded {
                        return place.child(self.placeholders(cx));
                    }
                    if count == 0 {
                        return place.child(no_files(all.is_empty(), cx));
                    }
                    place
                        .child(
                            uniform_list("file-rows", count, cx.processor(Self::file_rows))
                                .track_scroll(&scroll)
                                .size_full()
                                .pb(px(12.0)),
                        )
                        .child(glide("files-glide", &handle).fade(
                            Fade::into_color(self.under).corners(Corners::all(sheet_round())),
                        ))
                });
        v_flex()
            .size_full()
            .relative()
            .child(filter)
            .child(list)
            .child(self.head(cx))
            .into_any_element()
    }

    fn file_rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(files) = &self.files else {
            return Vec::new();
        };
        let (all, shown) = (files.of.0.clone(), files.shown.clone());
        range
            .filter_map(|place| Some((place, all.get(*shown.get(place)?)?)))
            .map(|(place, file)| self.file_row(file, (place, shown.len()), cx))
            .collect()
    }

    /// A click goes to the mail that the file came in.
    fn file_row(
        &self,
        file: &AttachmentRow,
        (place, total): (usize, usize),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let look = *cx.look();
        let id = file.message;
        let open = self.model.read(cx).open == Some(id);
        let name = one_line(&file.name);
        let from = one_line(&file.from);
        let subject = match file.subject.trim() {
            "" => t("(No subject)").to_owned(),
            subject => one_line(subject),
        };
        let size = size_label(file.size);
        let date = short_date(file.date, now(), &self.zone);
        let spoken = tf(
            "{name}, {size}, from {from}, {subject}, {date}",
            &[
                ("name", &name),
                ("size", &size),
                ("from", &from),
                ("subject", &subject),
                ("date", &long_date(file.date, &self.zone)),
            ],
        );
        let icon = match kind_of(file) {
            Kind::Images => IconName::Image,
            _ => IconName::File,
        };
        let second = |text: String| {
            div()
                .truncate()
                .text_size(look.text_small())
                .text_color(look.ink_secondary)
                .child(text)
        };
        by_keyboard(h_flex().id(("file", place)), &look)
            .role(Role::ListItem)
            .aria_label(spoken)
            .aria_selected(open)
            .aria_position_in_set(place + 1)
            .aria_size_of_set(total)
            .debug_selector(|| format!("file-{place}"))
            .h(row::height(&look).max(look.size(52.0)))
            .w_full()
            .px_2p5()
            .gap_3()
            .rounded(px(12.0))
            .text_size(look.text())
            .map(|row| match open {
                true => row.bg(look.selected),
                false => row.hover(|row| row.bg(look.hover)),
            })
            .child(
                h_flex()
                    .size(look.size(36.0))
                    .flex_none()
                    .justify_center()
                    .rounded(px(10.0))
                    .bg(look.fill())
                    .child(
                        Icon::new(icon)
                            .size(look.size(16.0))
                            .text_color(look.ink_secondary),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().font_weight(FontWeight::MEDIUM).child(name))
                    .child(second(format!("{from} · {subject}"))),
            )
            .child(
                v_flex()
                    .flex_none()
                    .items_end()
                    .child(second(date))
                    .child(second(size)),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.update(cx, |model, cx| {
                    model.open(id);
                    cx.notify();
                });
            }))
            .into_any_element()
    }
}

fn no_files(none: bool, cx: &mut Context<ListPane>) -> AnyElement {
    let look = *cx.look();
    let (picture, words) = match none {
        true => (Scene::Letter, t("No attachments")),
        false => (Scene::Nothing, t("Nothing found")),
    };
    v_flex()
        .size_full()
        .pt_8()
        .items_center()
        .gap_4()
        .child(scene(picture, cx))
        .child(
            div()
                .text_size(look.text_body())
                .text_color(look.ink_secondary)
                .child(words),
        )
        // Nobody could guess it.
        .when(none, |place| {
            place.child(
                div()
                    .px_4()
                    .text_center()
                    .text_size(look.text_small())
                    .text_color(look.ink_secondary)
                    .child(t("Only mail that is stored on this computer is listed.")),
            )
        })
        .into_any_element()
}
