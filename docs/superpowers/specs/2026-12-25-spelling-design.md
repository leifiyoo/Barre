# Spelling while writing

## Goal

Misspelled words in the subject and the text are underlined while they are
typed. A right click offers corrections and "Learn Spelling". German and
English at least. The text does not leave the computer.

## Approaches

- **The spell checker of Windows** (chosen): local, no new dependency, no word
  lists to ship. It knows the languages that Windows has installed. The text
  field of `gpui-component` already draws the line and the menu.
- A Rust library with shipped word lists: the same on every computer, but the
  good German lists are GPL, and Barre is MIT or Apache.
- An online service: the text would leave the computer.

## Rules

- Word lists: the language of Windows, German and English, as far as installed.
- A mail can mix languages, so each line takes the list with the fewest unknown
  words.
- Parts of addresses and links are not marked.
- Names of recipients are not checked.
- "Learn Spelling" adds the word to the dictionary of the user in Windows.
- No setting. Without a word list nothing is underlined.

## Missing word lists

Windows may have no list for German or English. Any variant counts, such as en-GB.
If one is still missing, a line is only checked if it has a common word of an
installed language and none of the missing one.
