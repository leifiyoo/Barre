# Snippets

Texts for frequent answers. The user keeps them in Settings, Snippets, and types
`;` and the start of a name to put one into a mail.

## Decisions

- They are part of the settings, so they are in the encrypted store and need no
  migration.
- `;` rarely starts a word in a mail, so it does not get in the way.
- A name is one word and used once, ignoring case.
- At most six are offered. Typing on narrows them down.
- Only the text of a mail offers them, not the subject or the recipients.
- Plain text, without placeholders.
