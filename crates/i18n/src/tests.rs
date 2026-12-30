use std::collections::BTreeSet;

use super::*;
use crate::message::translate_to;

mod source;

/// Every text Barre can say, as the code has it.
fn english() -> Vec<String> {
    let lines = table::file(Language::English).lines();
    lines
        .map(|line| table::unescape(line).into_owned())
        .collect()
}

/// The `{…}` of a text, sorted. `{}` and `{0}` count as the same thing.
fn holes(text: &str) -> Vec<String> {
    let mut found: Vec<String> = text
        .split('{')
        .skip(1)
        .filter_map(|after| after.split_once('}'))
        .map(|(name, _)| match name.parse::<usize>() {
            Ok(_) => String::new(),
            Err(_) => name.to_owned(),
        })
        .collect();
    found.sort();
    found
}

#[test]
fn every_language_has_every_text_and_no_other() {
    let english: BTreeSet<String> = english().into_iter().collect();
    for language in Language::ALL {
        if language == Language::English {
            continue;
        }
        let table = table::of(language);
        let theirs: BTreeSet<String> = table.keys().map(|key| key.to_string()).collect();
        let missing: Vec<_> = english.difference(&theirs).take(5).collect();
        let extra: Vec<_> = theirs.difference(&english).take(5).collect();
        assert!(missing.is_empty(), "{language:?} misses {missing:?}");
        assert!(extra.is_empty(), "{language:?} has unknown {extra:?}");
    }
}

#[test]
fn a_translation_keeps_the_placeholders_and_the_plural_forms() {
    let plurals = source::scan().plurals;
    for language in Language::ALL {
        if language == Language::English {
            continue;
        }
        for (english, other) in table::of(language) {
            let counted = plurals.contains(english.as_ref());
            let forms: Vec<&str> = match counted {
                true => other.split('|').collect(),
                false => vec![other],
            };
            if counted {
                let most = (0..200).map(|count| language.plural(count)).max();
                let wanted = most.map_or(1, |place| place + 1);
                assert_eq!(forms.len(), wanted, "{language:?}: {english}");
            }
            for form in forms {
                assert!(!form.is_empty(), "{language:?}: {english}");
                assert_eq!(holes(form), holes(english), "{language:?}: {english}");
            }
        }
    }
}

#[test]
fn every_text_in_the_code_is_in_the_list() {
    let known: BTreeSet<String> = english().into_iter().collect();
    let missing: Vec<_> = source::scan().texts.difference(&known).cloned().collect();
    assert!(missing.is_empty(), "not in en.tsv: {missing:#?}");
}

#[test]
fn a_locale_names_its_language() {
    let of = Language::of_locale;
    assert_eq!(of("de-AT"), Some(Language::German));
    assert_eq!(of("pt_BR.UTF-8"), Some(Language::Portuguese));
    assert_eq!(of("zh-CN"), Some(Language::ChineseSimplified));
    assert_eq!(of("zh_TW"), Some(Language::ChineseTraditional));
    assert_eq!(of("zh-Hant-HK"), Some(Language::ChineseTraditional));
    assert_eq!(of("zh-Hans-TW"), Some(Language::ChineseSimplified));
    assert_eq!(of("zh-Hant-CN"), Some(Language::ChineseTraditional));
    assert_eq!(of("in_ID"), Some(Language::Indonesian));
    assert_eq!(of("ar-EG"), None);
    assert_eq!(of(""), None);
    for language in Language::ALL {
        assert_eq!(of(language.code()), Some(language));
    }
}

#[test]
fn slavic_languages_count_in_three_forms() {
    let forms =
        |language: Language| [1, 2, 5, 11, 12, 21, 22, 25, 101].map(|count| language.plural(count));
    assert_eq!(forms(Language::Russian), [0, 1, 2, 2, 2, 0, 1, 2, 0]);
    assert_eq!(forms(Language::Polish), [0, 1, 2, 2, 2, 2, 1, 2, 2]);
    assert_eq!(forms(Language::German), [0, 1, 1, 1, 1, 1, 1, 1, 1]);
    assert_eq!(forms(Language::Japanese), [0; 9]);
}

#[test]
fn a_message_from_elsewhere_is_translated_with_what_was_filled_in() {
    let german = |message| translate_to(Language::German, message).into_owned();
    assert_ne!(german("The disk is full."), "The disk is full.");
    let inner = german("The disk is full.");
    let outer = german("The draft was not saved. The disk is full.");
    assert!(outer.ends_with(&inner), "{outer}");
    assert_eq!(german("Something nobody wrote."), "Something nobody wrote.");
}

#[test]
fn values_go_in_once() {
    let out = fill("{a} and {b}", &[("a", "{b}"), ("b", "2")]);
    assert_eq!(out, "{b} and 2");
    assert_eq!(fill("{x} {", &[]), "{x} {");
}
