//! The three things that are done most with a mail, on the row under the pointer.
//! With the keyboard they are one letter away, so only the pointer gets them.

use barre_core::protocol::{Command, Flag, MessageId, Row};
use barre_i18n::t;
use gpui::{App, Entity, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use gpui_component::h_flex;

use crate::model::Model;
use crate::motion;
use crate::shell::{MANY, ask_delete};
use crate::theme::{ActiveLook, IconName};
use crate::ui::icon_button;

pub(super) fn quick(
    model: &Entity<Model>,
    row: &Row,
    selected: bool,
    cx: &App,
) -> impl IntoElement + use<> {
    let look = *cx.look();
    let (id, on) = (row.id, !row.flagged);
    let button = |name: &'static str, icon, act: fn(&mut Model, MessageId, bool)| {
        let model = model.clone();
        let button = icon_button(name, icon, name).on_click(move |_, _, cx| {
            // Not a click on the mail.
            cx.stop_propagation();
            model.update(cx, |model, cx| {
                act(model, id, on);
                cx.notify();
            });
        });
        div()
            .debug_selector(move || format!("quick-{name}"))
            .child(button)
    };
    let flag = match row.flagged {
        true => button(t("Unpin"), IconName::FlagFill, Model::flag_line),
        false => button(t("Pin"), IconName::Flag, Model::flag_line),
    };
    let buttons = h_flex()
        .gap_0p5()
        .child(button(t("Archive"), IconName::Archive, |model, id, _| {
            model.move_line(id, Command::Archive);
        }))
        .child(flag)
        .child(delete_button(model, id));
    h_flex()
        .absolute()
        .right_0()
        .top_0()
        .bottom_0()
        .px_2()
        .rounded(px(12.0))
        // Covers the date and the marks at once, or they would shine through.
        .bg(match selected {
            true => look.selected,
            false => look.hover,
        })
        .child(motion::swap(buttons, "quick"))
}

/// In the trash it deletes for good, so it asks, as the key does.
fn delete_button(model: &Entity<Model>, id: MessageId) -> impl IntoElement + use<> {
    let model = model.clone();
    let button =
        icon_button(t("Delete"), IconName::Trash, t("Delete")).on_click(move |_, window, cx| {
            cx.stop_propagation();
            let data = model.read(cx);
            let marked = data.selection.contains(id);
            let ids = match marked {
                true => data.whole(&data.targets()),
                false => data.whole(&[id]),
            };
            let gone = !data.trashes_in_view().is_empty();
            let delete: fn(&mut Model, Vec<MessageId>) = match marked {
                true => |model, ids| model.leave_with(ids, Command::Delete),
                false => |model, ids| model.send(Command::Delete(ids)),
            };
            if gone || (marked && ids.len() > MANY) {
                return ask_delete(&model, ids, gone, delete, window, cx);
            }
            model.update(cx, |model, cx| {
                delete(model, ids);
                cx.notify();
            });
        });
    div().debug_selector(|| "quick-Delete".into()).child(button)
}

impl Model {
    /// Moves one line of the list. If it is marked, all marked ones go with it.
    fn move_line(&mut self, id: MessageId, command: fn(Vec<MessageId>) -> Command) {
        if self.selection.contains(id) {
            return self.move_targets(command);
        }
        let ids = self.whole(&[id]);
        self.send(command(ids));
    }

    fn flag_line(&mut self, id: MessageId, on: bool) {
        if self.selection.contains(id) {
            return self.set_targets(Flag::Flagged, on);
        }
        let ids = match on {
            true => vec![id],
            false => self.whole(&[id]),
        };
        self.set(ids, Flag::Flagged, on);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, MouseButton, TestAppContext};

    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[gpui::test]
    fn the_pointer_deletes_a_mail_without_opening_it(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let ids = |cx: &mut gpui::VisualTestContext| {
            shell.read_with(cx, |shell, cx| {
                let model = shell.model().read(cx);
                let ids: Vec<_> = model.rows.iter().map(|row| row.id).collect();
                (ids, model.open)
            })
        };
        let (before, _) = ids(cx);
        let row = cx.debug_bounds("row-1").unwrap();
        cx.simulate_mouse_move(row.center(), None::<MouseButton>, Modifiers::default());
        cx.run_until_parked();
        let delete = cx.debug_bounds("quick-Delete").unwrap();
        cx.simulate_click(delete.center(), Modifiers::default());
        cx.run_until_parked();
        let (after, open) = ids(cx);
        assert_eq!(open, None);
        assert_eq!(after.len(), before.len() - 1);
        assert!(!after.contains(&before[1]) && after.contains(&before[0]));
    }
}
