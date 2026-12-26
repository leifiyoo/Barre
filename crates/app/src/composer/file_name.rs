//! A click on the name of an attached file changes it.

use barre_core::mime::safe_file_name;
use gpui::{AppContext, Context, Entity, Subscription, Window};
use gpui_component::input::{InputEvent, InputState};

use super::Composer;

/// The field that takes the place of a name.
pub(super) struct Renaming {
    /// Which row. Those of a stored message come first.
    pub place: usize,
    pub field: Entity<InputState>,
    _done: Subscription,
}

/// What a file is called from now on. Without an ending of its own it keeps the
/// old one, so that it still opens with the same program.
fn new_name(old: &str, typed: &str) -> Option<String> {
    let typed = typed.trim();
    if typed.is_empty() {
        return None;
    }
    let ending = old.rsplit_once('.').map(|(_, ending)| ending);
    let name = match ending {
        Some(ending) if !typed.contains('.') => format!("{typed}.{ending}"),
        _ => typed.to_owned(),
    };
    Some(safe_file_name(&name))
}

impl Composer {
    fn name_of(&self, place: usize) -> Option<&str> {
        match place.checked_sub(self.start.kept.len()) {
            Some(new) => self.files.get(new).map(|file| file.name.as_str()),
            None => self.start.kept.get(place).map(|file| file.name.as_str()),
        }
    }

    pub(super) fn start_rename(
        &mut self,
        place: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.finish_rename(cx);
        let Some(name) = self.name_of(place).map(safe_file_name) else {
            return;
        };
        // Everything but the ending, which is rarely the part to change.
        let stem = name.rfind('.').filter(|end| *end > 0).unwrap_or(name.len());
        let field = cx.new(|cx| InputState::new(window, cx).default_value(name));
        field.update(cx, |field, cx| {
            field.focus(window, cx);
            field.set_selected_range(0..stem, cx);
        });
        let done = cx.subscribe(&field, |this, _, event, cx| {
            if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                this.finish_rename(cx);
            }
        });
        self.renaming = Some(Renaming {
            place,
            field,
            _done: done,
        });
        cx.notify();
    }

    pub(super) fn finish_rename(&mut self, cx: &mut Context<Self>) {
        let Some(renaming) = self.renaming.take() else {
            return;
        };
        cx.notify();
        let typed = renaming.field.read(cx).value();
        let Some(old) = self.name_of(renaming.place) else {
            return;
        };
        let Some(name) = new_name(old, &typed).filter(|name| *name != safe_file_name(old)) else {
            return;
        };
        self.rename(renaming.place, name);
        self.save_soon(cx);
    }

    fn rename(&mut self, place: usize, name: String) {
        self.files_changed = true;
        let Some(new) = place.checked_sub(self.start.kept.len()) else {
            let part = self.start.mail.parts.get(place).copied();
            if let (Some(file), Some(part)) = (self.start.kept.get_mut(place), part) {
                file.name.clone_from(&name);
                self.start.mail.renamed.retain(|(one, _)| *one != part);
                self.start.mail.renamed.push((part, name));
            }
            return;
        };
        if let Some(file) = self.files.get_mut(new) {
            file.name = name;
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::new_name;
    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::reader::tests::click;
    use crate::shell::tests::open;

    #[test]
    fn a_new_name_keeps_the_ending_and_stays_a_plain_name() {
        assert_eq!(new_name("a.pdf", " Offer ").unwrap(), "Offer.pdf");
        assert_eq!(new_name("a.pdf", "b.txt").unwrap(), "b.txt");
        assert_eq!(new_name("a.pdf", "  "), None);
        assert!(!new_name("a.pdf", "../../x").unwrap().contains('/'));
    }

    #[gpui::test]
    fn a_click_on_the_name_renames_a_file_of_a_forwarded_mail(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("j j f");
        cx.run_until_parked();
        let writing = composer(&shell, cx).unwrap();
        click("file-name-0", cx);
        cx.simulate_input("Plan");
        cx.simulate_keystrokes("enter");
        writing.read_with(cx, |composer, _| {
            assert_eq!(composer.start.kept[0].name, "Plan.pdf");
            assert_eq!(composer.start.mail.renamed.len(), 1);
        });
        // Escape leaves the name, not the mail.
        click("file-name-1", cx);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(composer(&shell, cx).is_some());
        writing.read_with(cx, |composer, _| assert!(composer.renaming.is_none()));
    }
}
