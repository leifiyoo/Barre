//! Underlines misspelled words while a mail is written. The text goes only to
//! the spell checker of Windows, on this computer.

use std::ops::Range;
use std::rc::Rc;

use barre_platform::spelling::{Speller, spellers};
use gpui::{App, Entity, SharedString};
use gpui_component::input::{InputState, SpellChecker, TextareaState};

use super::language::{Dictionary, Languages};

impl Dictionary for Speller {
    fn check(&self, line: &str) -> Vec<Range<usize>> {
        Speller::check(self, line)
    }

    fn suggest(&self, word: &str) -> Vec<String> {
        Speller::suggest(self, word)
    }

    fn add(&self, word: &str) {
        Speller::add(self, word);
    }

    fn language(&self) -> &str {
        Speller::language(self)
    }
}

struct Windows(Rc<Languages<Speller>>);

impl SpellChecker for Windows {
    fn misspelled_words(&self, text: &str, _: &App) -> Vec<Range<usize>> {
        self.0.wrong(text)
    }

    fn guesses(&self, word: &str, _: &App) -> Vec<SharedString> {
        self.0.suggest(word).into_iter().map(Into::into).collect()
    }

    fn learn(&self, word: &str, _: &mut App) {
        self.0.add(word);
    }
}

/// Checks the subject and the text. Names and addresses are left alone.
pub(super) fn check(subject: &Entity<InputState>, text: &Entity<TextareaState>, cx: &mut App) {
    let languages = Rc::new(Languages::new(spellers()));
    let checker = || -> Rc<dyn SpellChecker> { Rc::new(Windows(languages.clone())) };
    subject.update(cx, |subject, cx| {
        subject.set_spell_checker(Some(checker()), cx)
    });
    text.update(cx, |text, cx| text.set_spell_checker(Some(checker()), cx));
}
