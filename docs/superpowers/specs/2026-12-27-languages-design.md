# Languages

## What and why

Barre speaks 18 languages, so that it can be used by people who do not read English.
The language is picked at the first start and changed in the settings.

## How

- A crate of our own, `barre-i18n`. The English text is the key.
- One table per language, `crates/i18n/locales/<code>.tsv`: English, a tab, the
  translation. The tables are built into the program.
- `t` for a text, `tf` with `{name}` for values, `tn` for counted words with the
  plural forms of the language, `key` for constants that are translated later.
- Messages that other crates make in English are matched against the table where
  they are shown (`translate`).
- Tests read the code and the tables: every text is in every language, with the
  same placeholders and the right number of plural forms.

## Approaches

- A library such as Fluent or gettext: more grammar, more dependencies and a build
  step. Not needed for short texts.
- Keys like `settings.general.title`: the code no longer says what is on screen.

## Not translated

- The lines Barre puts into a reply or a forwarded mail, and "Re:" and "Fwd:".
  Other mail programs look for them.
- Errors on the command line.
- Arabic and Hebrew: they need a mirrored layout.

The translations have not been read by native speakers.
