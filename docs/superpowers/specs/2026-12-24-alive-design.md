# Barre comes alive

The owner finds Barre dead: a blank sheet with a number, pixel patterns instead
of people, a rail of three icons, almost no motion, and text in newsletters that
cannot be selected. This replaces the parts of `2026-12-24-clean-look-design.md`
that caused it.

## Decisions

### Layout

- **Sidebar with names.** From 1100 px on it is 200 wide: icon and name. Below
  that it is a rail of 60 with icons. Inbox, Flagged, Drafts, Sent, Archive, Hide
  My Email. At the bottom Search and Settings. A pill marks the open one and
  slides to the next.
- **The list uses the window.** While nothing is open the list lies on the sheet
  and fills it. A row is then one line: picture, sender, subject, preview, date.
  When a mail opens, the list glides to 360 and the sheet with the mail comes in
  from the right. Closing it goes the same way back.
- **No large number.** The unread count is a small number beside Inbox.
- **Settings.** A button with the words "Back to mail" on top, 40 high. The rows
  lie in groups with a fill, so that title and value belong together.

### Pictures of senders

- Where: `https://<domain>/apple-touch-icon.png`, then the icon that the start
  page names, then `favicon.ico`. This is the picture that iPhones show for the
  site. `<domain>` is the part a company registers: `news.shop.example` asks
  `shop.example`, so a sender cannot put a mark for one reader in the name.
- When: a mail of that sender is on screen in the list, and the provider found the
  sender to be real (DMARC). Never for spam. Never for a mail provider such as
  gmail.com, where the picture would be that of Google and not of the person.
- Once per domain, kept for 30 days in the encrypted database, 500 at most. No
  picture: asked again after 7 days.
- Decoded in the sandbox like every other picture, then scaled to 96 px.
- A forged sender gets no logo, so the logo never helps a phishing mail.
- On by default, because the owner asked for it to work by itself. A switch in
  Privacy turns it off, and `docs/privacy.md` says what the sites learn.
- Everybody else gets a soft gradient, made from the address. No initials, no
  pixels.
- Not taken: Gravatar and icon services, because one company would learn everyone
  you hear from. BIMI needs a DNS query for text that Windows offers only through
  unsafe code, and most brands have the site icon as well.

### Text in drawn mails

The worker reports each line of text with the place of every letter. The window
paints the selection over the picture. Drag, double click for a word, triple click
for a line, `Ctrl A`, `Ctrl C` and the menu work. A link still opens with a click.

### Hide My Email

A page of its own in the sidebar with every address the user gives out.

- **Apple.** Apple offers no way for other programs to create such an address.
  "Create at iCloud" opens Apple's page in the browser. The new address is
  pasted in Barre and gets a label.
- **Address with a tag.** For Gmail, Outlook, iCloud and Fastmail Barre makes
  `name+shop-4f2k@...` at once. Barre says that the real address can still be read
  in it.
- Each address: label, copy, show its mail, remove from Barre.

### AI

- Off until the user enters an own key for Claude. The key is in the
  encrypted database.
- "Summarize" above a mail, "Write with AI" in the composer. Nothing runs by
  itself. The result is plain text, it is never sent without the user, and it can do
  nothing but be read.
- A mail can contain instructions for the model. It gets no tools, and the text of
  the mail is marked as foreign.

### Glass

The library that the owner named is for web pages (WebGL). GPUI cannot blur what
lies behind a part of a window, so real refraction would mean to draw every frame
twice. Barre uses Mica of Windows 11 behind the sidebar: Windows draws it, Barre
pays nothing for it. Floating pills are translucent with a light edge. In a contrast theme
and on older systems all of it is opaque.

### Motion

Every change can be followed. Springs of 0.25 to 0.35 s, nothing waits for them,
reduced motion drops the travel.

| Change | What moves |
| --- | --- |
| other view | pill in the sidebar slides, list swaps |
| mail opens or closes | list and sheet glide |
| next mail | content rises 8 px and fades in |
| archived | row fades, neighbours close the gap |
| new mail | neighbours make room, row fades in |
| choice in segments, section in settings | pill slides |
| picture of a sender arrives | fades over the gradient |
| flag | the icon springs once |

## Not now

Pictures for private persons from an address book, other AI services, creating
addresses at Firefox Relay or SimpleLogin.
