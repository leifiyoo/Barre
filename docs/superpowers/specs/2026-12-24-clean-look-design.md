# Clean look and real HTML mail

Date: 2026-12-24. Status: ordered by the owner, being built.

## Intent

The owner does not like the current window: too much on screen, heavy buttons,
too much text. Newsletters show as plain text. Both get rebuilt. The model for
the look is [Pond](https://github.com/raphaelsalaja/pond) (MIT).

## Goals

- One quiet window: a gray frame, one white panel, hairlines, few words.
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

- **Frame.** The title bar belongs to us: sidebar button, search, "New mail" and
  the window buttons. Below it one panel with round corners and a hairline holds
  folders, list and mail, split by hairlines.
- **Folders.** The views on top, then one line per account. A click opens its
  folders. Only the account in use is open. With one account its folders stand
  there directly.
- **List.** Two lines per mail: sender and date, subject. No avatar and no
  preview. Unread is a dot and a darker subject. Compact is one line.
- **Mail.** Actions in a bar. Reply, reply all and forward below the mail.
- **Buttons.** 28 high, corners of 8, a hairline instead of a gray fill. The
  accent is only for the one main action of a page.
- **Icons.** Those of Pond, 18 by 18 with a line of 1.25. Missing ones (reply,
  reply all, forward, send, offline, at) are drawn on the same grid.

Values are in `docs/design.md`.
