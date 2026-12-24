# Clean look and real HTML mail

Date: 2026-12-24. Status: ordered by the owner, being built.

## Intent

The owner does not like the current window: too much on screen, heavy buttons,
too much text. Newsletters show as plain text. Both get rebuilt. The model for
the look is [Pond](https://github.com/raphaelsalaja/pond) (MIT).

## Goals

- One quiet window: gray, with the mail as the only white sheet on it, few words.
- A newsletter looks the way its sender drew it.
- The security rules stay: no request when a mail opens, no scripts, and mail is
  only read inside the sandbox.

**Not part of this:** new mail features, macOS, animation of GIFs, selecting
text inside a drawn mail.

## HTML mail

### Approaches

1. Teach the native reader colors and layout tables. A second half of a browser,
   written by us, and it would never be right.
2. WebView2 without scripts and network. Looks right, but it brings a whole
   browser into the reading path, runs outside of our sandbox and lies over the
   window as a foreign surface.
3. **Draw the page in the sandbox.** [Blitz](https://github.com/DioxusLabs/blitz)
   lays out HTML and CSS in Rust, without scripts and without a network of its
   own. `barre-worker` draws the mail into a picture. Barre gets pixels and the
   places of the links. **Picked.**

A trial with three invented mails (nested tables, columns made of `div`, classes
with media queries) took 40 to 60 ms each and looked right.

This replaces "Show original in WebView2 later" in the first spec.

### How it works

```
parse   raw mail        -> blocks, text, files, and the page: cleaned HTML
draw    page, pictures, -> bitmap, links with their places,
        width, scale       pictures that are missing
```

- Both steps run in the worker, each in a new process.
- **Which mails are drawn.** Only designed ones: a background color on a box, or
  at least three tables together with a picture. Letters between people keep the
  native reader, where text can be selected and follows the dark theme.
- The page passes its own allow list: style sheets, classes, colors and sizes
  stay. Scripts, forms, frames, `link`, `meta`, `svg` and event attributes go.
  Pictures of one or two pixels go too, so nobody is told about them.
- The renderer asks Barre's own provider for pictures. It hands out the bytes that
  came with the request and refuses everything else.
- Pictures inside the mail are there at once. Those on servers come after "Load
  images", as before, and the page is drawn again.
- It is drawn at the width of the reader, sharp for the screen. While the window
  changes its size the old picture is stretched, and drawn again 150 ms after
  the last change.
- A click on a link goes through the same check and dialog as everywhere.
- "Show as text" in the menu switches to the native reader. There text can be
  selected.
- If drawing fails, crashes or takes too long, the native reader shows the mail.
- A drawn mail stays light in the dark theme, on a card with round corners.
- Screen readers get the text of the mail.

### Limits

| What | Limit |
| --- | --- |
| page | 2 MB of HTML, else the native reader |
| bitmap | 60 MB. Longer pages are drawn less sharp, down to half |
| links | 2,000 |
| pictures | 100, 40 MB together |
| memory and time | those of the sandbox: 512 MB, 10 s |

## Look

The first version kept the three columns, put them into one panel with hairlines
and drew its own title bar. The owner turned it down: it looked like before, had
box after box, and the title bar has to be the normal one of Windows. So the
layout changed too.

### Approaches

Four layouts were compared as pictures.

1. A: three columns with less in them. Still the old window.
2. B: rail, list and mail as three sheets. Three boxes side by side.
3. **C: rail and list on the window, the mail as the only sheet. Picked.** It has
   the fewest edges, and the mail is what the eye finds first. Pond is built the
   same way.
4. D: one column, the mail opens over the list. Quiet, but clearing an inbox
   means going back after each mail.

### Decisions

- **Title bar.** That of Windows, in the color Windows gives it.
- **Rail.** Icons for what is used all day: inbox, flagged, sent, search,
  settings.
- **Folders.** They open from the title of the list and close after the choice.
  All accounts are open in there. Nobody needs the folders on screen all day.
- **List.** The picture of the sender helps to find a mail faster than a third
  line of text would. No preview.
- **Mail.** Archive, delete and a menu above it. One line below it starts the
  answer and replaces the buttons "Reply" and "Forward". Newsletters do without.
- **Writing, settings, setup, lock.** The same sheet, without lines between rows.
- **Buttons.** Gray fill, no outline. The accent is only for the one main action
  of a page.
- **Icons.** Those of Pond, 18 by 18 with a line of 1.25. Missing ones (reply,
  reply all, forward, send, offline, at) are drawn on the same grid.

Values are in `docs/design.md`.

## Second round

The owner found the icon for a new mail unclear, wanted to see files without saving
them, missed the right click, and disliked the text field and the way to answer.

- **New mail.** A button with a pencil and its name above the list. An icon alone
  in the rail looked like one more folder.
- **Files.** Pictures, PDFs and text files are shown in the mail. The sandbox draws
  their pages with [hayro](https://github.com/LaurenzV/hayro), which is written in
  Rust. At most 20 files of a mail, 24 MB each, 20 pages each. Word, Excel, SVG
  and HTML files and programs are not shown.
- **Right click.** One menu for the whole mail, which knows the link or file under
  the pointer, and one for a row of the list.
- **Answering.** A card below the mail. The full composer covered the message that
  was being answered. It is still there behind a button.
- **Original.** It filled the text field and hid where to write. Now it waits
  behind "Show original message". Barre remembers what it added and does not search
  the text for it: a mail link could bring text of the same form, which would be
  sent unseen. That is also why a stored draft shows all of it.
- **Names.** `Mia Berger <mia@example.com>` without quotation marks, unless the name
  has signs that separate addresses.

## Third round

The owner wanted better elements, texts and fonts, taken from the skill `poise`. The
layout stayed.

- **Titles.** Inter Display, bundled next to Inter. All text is 1 to 4 larger.
- **Main action.** Ink instead of blue. Blue was on buttons, switches, unread dots
  and links at once. Now it says "new" or "link" and nothing else.
- **Buttons.** Round ends everywhere, one height.
- **Fields.** Filled, without an outline. A contrast theme of Windows still gets one,
  because a tint is hard to see there.
- **Settings.** Short choices lie side by side, so nobody opens a menu for two of
  them. Four settings got a gray line that says what they do.
- **Empty sheet.** The number of unread mails, because that is what the user came for.
- **Texts.** Titles start with what to do. Errors say what is wrong in everyday words.

Left out: `poise` makes a pressed button smaller. GPUI 0.3 cannot scale a button, so
it gets darker.
