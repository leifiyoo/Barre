# UI design

The layout follows [Pond](https://github.com/raphaelsalaja/pond). Type, buttons,
fields, motion and wording come from `poise`, layout rules from
`product-design-rules`.

## Job

Someone at their desk clearing mail. First thing they see: what is unread.

## Main window

Whoever opens Barre sees the window in front, not minimized. Only the start
with Windows stays in the background.

The window opens with the size and place it had last, also maximized. If that
screen is gone, it opens in the middle of the main one. All of it always fits between
menu bar, Dock and taskbar. The first time it takes 66 % of the free width and 74 % of the
free height, at least 900 by 600 and at most 1200 by 780.

A page that stands alone, such as "Add account" or the lock screen, fills the window. Only
mail lies on a sheet.

On Windows and Linux the normal title bar on top. macOS draws none: the app reaches to
the top, the three buttons of the window lie on the sidebar, and bare room at the top
moves the window. Below it a gray window. The open mail is the
only white sheet on it. The rail and the list lie on the window itself, without
boxes and lines.

```
 Barre                                                             _ [] x
 [in]  All inboxes v [New mail]+-------------------------------------------+
                              |             [reply] [archive] [trash] [..] |
 [fl]  (o) Mia Berger   14:24 |                                           |
 [se]      Studio visit     . |     Studio visit on Thursday              |
                              |                                           |
       (o) Jonas Weiss  13:52 |     (o) Mia Berger  mia@...        14:24  |
           Invoice 2041     . |                                           |
                              |     I will bring the paper samples        |
       (o) Field Notes  12:36 |                                           |
           Five gardens       |     (picture, or first page of a file)    |
 [/]                          |                                           |
 [=]                          |                                           |
                              +-------------------------------------------+
 60 or 208   360                rest, text max 680
```

- Hero: the open message. While none is open, the list lies on the sheet and has the
  whole window: sender, subject with the beginning of the mail, and date in one line.
- The line between list and open mail can be dragged, from 280 to 560 px. The reader
  keeps 400. A double click goes back to 360.
- At the top of the sidebar stand the mark, in white on the icon's blue, and "Barre".
  The mark is small and stands in the middle above the icons of the places, the name
  where their names start. A little more room than between places follows.
- The sidebar has inbox, pinned, drafts, sent, archive and trash, at the
  bottom search and settings. The folder of one account that is chosen from the title marks the
  place of its kind. Deleted mail goes to the trash and the pill says so. From 1100 px on it shows names and is 208 wide, below
  that only icons. A version that is ready to install shows up there too.
- "New mail" is a button above the list, with a pencil and its name. The round button
  beside it looks for new mail in all accounts. Its arrow turns until the servers have
  answered, once around at least. Barre looks by itself every minute.
- All other folders open from the title of the list. With several accounts each one is
  a line that unfolds, one at a time.
  `Ctrl B` does the same.
- Mails are dragged from the list onto a folder, all marked ones together. While they
  are carried, the folders open, an account unfolds under the pointer, and "Archive" and
  "Trash" in the sidebar take them too. The folder under the pointer is tinted, and those
  that cannot take them are faded. `Esc` puts them back. "Undo" works as after "Archive".
  Dragging never deletes for good.
- "Empty spam" on a right click on a spam folder and above its list works like "Empty trash".
- In the trash, "Delete" asks first and says how many mails go. Nowhere else does it
  delete for good. Anywhere, more than 10 mails at once ask "Move 42 mails to the trash?" first.
- "Move to" in the menu at a mail and on a right click lists the folders of its account.
  In a spam folder, "Spam" reads "Not spam" and brings the mail back to the inbox.
- A right click on an inbox or folder offers "Mark all as read".
- "Pin" sets the flag of the server: in inboxes and folders, pinned mail stays above all other, newest
  first. The flag is the one of the server, so other mail apps see it too.
- "New folder" is the last line of the folders of an account. A right click renames or
  deletes a folder that the user made, and empties the trash. The trash has "Empty
  trash" above its list too. Deleting a folder and emptying the trash ask first, and
  name the mail server. Folders change only while connected. A new
  folder shows at once, gray with a spinner, until the server has made it.
- Below 760 px list and mail take turns. With larger text this happens earlier.
- A mail in the list has the picture of the sender and two lines: sender and
  date, then the subject. Unread is a dot below the date and dark text. No
  preview beside an open mail. Compact is one line without the picture.
- With "Summaries in the list" on, a new unread mail shows one line of the AI in place of
  how it begins, behind a sparkle. Where only the subject fits, the line replaces it.
- With an AI connected, "Summarize" is above the mail. The summary is a card between
  the sender and the text, with a button to close it. While it is made, a light wanders
  over the words "Reading the mail". It is written in very easy words, in the language of
  the mail. A field at the foot of the card asks more about the mail, and the answers
  follow below each other. The card has corners of 20, because the field has 12.
- "Replies go to …, not to the sender." shows above the body if an answer would go to
  another domain. Lists and newsletters are left out.
- "Save as file…" in the menu writes the mail as an `.eml` file.
- The envelope above the list, or Shift U, shows only unread mail. It then reads
  "Unread" with a cross, and the open mail stays.
- In a narrow list the buttons lose their words, then the refresh button goes, so
  that nothing covers the name of the view. "Unread" is then an envelope in blue.
- "Edit as new mail" in the menu of a sent mail starts a copy with the same
  recipients, text and files.
- A mail that cannot be opened says why in its place, with "Try again". Barre tries by
  itself when the connection is back. One that takes more than a second says that it loads.
- Above the mail: reply, archive, delete and the menu. A draft has a pencil in place of
  reply. Everything else is in the menu, also reply all and forward. A pin shows there only if it is set.
  A struck bell shows there only for a muted conversation and turns it on again.
- "Mute conversation", in the menu and on a right click, stops notifications of new mail in
  that conversation. The mail still arrives unread. Only this computer knows of it.
- A notification of one new mail has "Mark as read" and "Archive". They act without
  bringing up the window. A locked Barre does nothing.
- macOS is asked once, when there is an account. If notifications or the start at sign-in
  are turned off in System Settings, the settings of Barre say so and open that page. A
  Barre opened from the disk image or a download says to move it to Applications first.
- Notifications on macOS are only ever shown by Barre, under its icon. If macOS refuses
  them, there are none, and the settings say so.
- A preview and a notification show what is new in a mail, never the quoted one.
- "Print or save as PDF…" in the menu, on a right click and with Ctrl P opens a preview
  of the sheets. With more than one, a click on a sheet leaves it out. "Save PDF" asks
  where to, writes a PDF whose text can be marked and searched, and opens it. Windows
  also has "Print…", which opens its classic print dialog: the new one would only say
  that it has no preview.
- The side buttons of the mouse go back like `Esc`, and forward to the mail that was
  closed last. `Ctrl W` closes like `Esc`, never the app.
- "Reply" with text marked in the mail quotes only that text. On paper the mail has subject, sender, recipients and date above it,
  and looks as in the reader.
- Subject, sender, recipients and date can be marked and copied. The pointer on the
  sender or the recipients shows every name with its address.
- `Ctrl A` with a mail open marks that whole mail, never the list. In the list alone it
  marks all rows.
- A newsletter is drawn the way its sender made it, on a light card. Its
  text can be marked by dragging, a word with two clicks and a paragraph with three,
  and copied. A drag over a link does not open it. "Show as text" in the menu turns
  the mail into plain text. Letters between people are always text. A mail counts
  as designed if it colors a box or a button, lays pictures out in tables, or goes
  to a list and has a table or a picture. Text without a font is sans serif, as in
  Gmail and iCloud.
- `Ctrl F` finds a word in the open mail. A field appears under the actions, with the
  number of the place and a button to close it. Every place is tinted, the current one
  stronger. `Enter` goes to the next, `Shift Enter` back, `Esc` closes.
- `Ctrl` and the wheel make the mail larger or smaller, `Ctrl 0` sets it back. The size
  stays for the next mail until Barre closes. Text breaks anew. A designed mail grows
  as a whole, is drawn again to stay sharp and moves to the side if it is too wide.
- Remote images blocked: one quiet row above the body with "Load images". It says
  that the sender learns of the reading. That they also see the IP address is the
  tooltip of the button, and is read out.
- A mail with a code to sign in shows it above the body with a "Copy" button. The
  code is found on this computer and written to no log.
- A conversation is one line in the list. In the reader the other messages are
  single rows above and below the open one. A screen reader says their number.
  Each mail shows once: a mail to yourself is in the inbox and in "Sent". A click
  on a row opens that mail where the row was. The quote at the end of an answer is
  folded behind "Show quoted text", on a drawn page only if a line like "wrote:"
  or "From:" and "Sent:" says where it starts. The title keeps its words from mail
  to mail, without "Re:".
- Attached pictures and documents are shown below the text, nobody has to save
  them first. One picture has the width of the text, several are tiles in two
  columns. Of a PDF or a text file the first page shows, a button shows the
  others, 20 at most. A click opens the large view with "Save".
- Other files are a line with name, size and a button to save. For a program there
  is a question first.
- With several files, "Save all" puts them into one folder that the user picks. A file
  that is there stays: the new one gets a number. Programs among them ask first.
- A right click on the mail offers: copy, copy all text, reply, reply all,
  forward. On a link also open and copy, on a file open and save. In the list it
  offers what can be done with the mail. Fields have the same kind of menu with cut, copy
  and paste.
- "All mail from sender", in the menu and on a right click on the sender, opens the
  search with their address.
- An invitation has a quiet card above the body: title, time in the zone of the reader,
  place, and "Cancelled" or "Repeats" where it is so. If it asks for an answer, it has
  "Accept", "Maybe" and "Decline", which mail the answer to who invited. Barre has no
  calendar, and the file stays below to be saved.
- A mail from a file says so above the body. It has no archive or delete button.

## Remind me

"Remind me" is in the menu of a mail in an inbox and in the menu at the open one, with
"Today, 18:00", "Tomorrow, 8:00", "Saturday, 8:00" and "Monday, 8:00". Only choices
that are still ahead show. "Reminders" is with the folders. Its lines show when each
mail comes back, and their menu has "Back to inbox". Command search can do both.

## Attachments

Opened from command search. All files of all mail in one list, newest first: name, sender and subject, date and
size. Above it a field that searches names and senders, and All, Images, Docs or
Other. A click opens the mail, where the file is opened or saved as always. Spam and
trash are left out. Only mail that is stored on this computer is listed. Mail that
was stored before this list existed is read when the list is first shown.

## Composer

An answer is a card at the foot of the mail. The mail
stays readable above it. The card grows from 3 to 9 lines and has To, Cc, the text
and "Send". A button gives it the whole sheet. In a window less than 600 high it
has the sheet from the start.

A new mail or a forwarded one opens on the sheet. The list stays. No bar with a
title, and one line that shows where the text begins.

```
|                                                                [x] |
|  From     me@example.com                                           |
|  To       mia@example.com                                      Cc  |
|                                                                    |
|  Re: Studio visit on Thursday                                      |
|  ----------------------------------------------------------------  |
|  See you at ten.                                                   |
|                                                                    |
|  ... Show original message                                         |
|  [+]  [B] [I] [list] [link]                               [ Send ] |
```

The subject is as large as in the finished mail. The message that is answered is
not in the text field until "Show original message", but it is always sent. Only
text that Barre put there itself is left out like this. The text of a designed mail
is shown at once, because it can hold more than its picture does.

What is marked looks like it while it is written: bold is bold, italic is italic, a
link's text is underlined. The marks stay, faint. "- " at the start of a line turns
into a bullet, Enter goes on with the list, and Enter on an empty item ends it.
The dots beside "Send" hold "Send later" and "Remind me if no reply". A reminder
comes after 1 day, 3 days or 1 week, and a line below the text then says so. The mail
shows at the top of the inbox with "No answer".
"Send" becomes a spinner, then a check, in place. Undo for 10 seconds.
"From" shows in the card, and on the sheet only with more than one address. While an
answer is written, its draft is not listed with the conversation. A listed draft says
"Draft" in place of the name. "Reply" and "Reply all" go on with the draft that answers the mail
already, so there is no second one. An attached picture
shows small beside its name.

Barre asks before a mail goes out without a subject, or with no file although the
text speaks of one in English or German. Quoted and forwarded text does not count.
It asks too when more than 10 addresses are in To and Cc.
`Ctrl V` attaches copied files, or a picture such as a screenshot.
"Discard draft" beside "Close" asks and then deletes the draft, also at the provider.
Quitting while scheduled mail waits asks first.

"Send later" offers times: in an hour, this evening, tomorrow or Monday
morning, or a day and time of the user's own. The mail waits in the Outbox. It can
be changed or taken back there until it goes. It goes only while Barre runs and is
unlocked, else at the next chance, and is dated when it goes.

Below To, Cc and Bcc: up to 5 people, name and address. First those the user wrote to,
then those who wrote to them, without spam, trash and addresses that take no answer. Arrows
choose, `Enter` or `Tab` takes one, `Esc` closes the list. Bold, italic, list and
link put plain marks around the selection. The text is saved by itself, without
a message.

Misspelled words in the subject and the text have a wavy line, German and English
also in one mail. If Windows has no list for one of the two, only lines that are
clearly in the other are checked. "Re:", "Fwd:" and "AW:" are never marked. A right click on one offers corrections and "Learn Spelling".

With an AI connected, a blue symbol beside the marks, "Write with AI",
opens a field for what
to write or change. The answer shows below it with "Use this text". `Ctrl Z` brings
the old text back.

## AI

Nothing on this page explains what the AI does, the buttons at a mail do. Only "Summaries
in the list" has a line, because it reads without a click.

- Not connected: ChatGPT, Claude, OpenRouter and Ollama, each with one button, and one
  field for a key. The key says itself whether it is from Claude, OpenAI, Gemini or
  OpenRouter. While the browser is open there is "Cancel". An error is below its row.
- Connected: the name and the account with "Disconnect", "Summaries in the list" (off),
  the model, and for ChatGPT
  "Manage usage", which OpenAI asks for. OpenAI also sets the words "Continue with
  ChatGPT".

## Welcome

A new user sees the opening once, over the whole screen. "Opening animation" under
"About" in the settings plays it again, and so does the command search.

1. There is only the desktop, as it is. Barre's own window is invisible so far. Softly the
   whole screen gets 50 % darker, with menu bar, notch, Dock and taskbar.
2. The piano strikes five times, and each stroke does one thing over the dark desktop. An
   envelope rises from below the screen, pale blue like paper in the evening. Its flap comes
   loose. It opens and shows a bright blue lining, with warm light on the edge of the pocket.
   The letter rises out of it: a small picture of the card. The envelope drops away. There
   are no words yet.
3. The strings open, and the letter grows into the card in the middle of the screen. The card
   takes 66 % of the width and 72 % of the height at most, and envelope and words follow it.
   "Your mail." and "Nobody else's." rise word by word. Then come "Barre" at the top left and
   "Get started".
4. Colors and music go on until "Get started", `Enter` or `Esc`. The card then turns into
   the window of Barre, with the sign-in in it.

- There is nothing else on it: no picture, no second button.
- All of the envelope moves on one curve, `glide`: a spring from rest that never swings over.
  Nothing bounces, tilts or fades in. Between two strokes it stands still.
- The envelope is drawn once, in the pixels of the screen, and is only moved after that. Its
  flap turns by getting shorter, a little longer as it comes near, brighter outside and
  darker inside.
- Colors are its own, the same in light and dark: night blue, bright blue, peach and
  orange, with grain. They stay dark behind the words, so that white can be read.
- The large words are set in Special Gothic Expanded One, the small ones in Funnel
  Display. Both are used nowhere else.
- The music is made by Barre, in E flat major: felt piano for the strokes, strings that
  open with the colors, then a round of eight chords, 22 seconds, that repeats without a
  gap. Picture and music share the times in `crates/sound/src/score.rs`. It fades when
  the card goes, below one last chord.
- Windows and macOS can make a window invisible. Linux cannot, so there the opening comes
  first and the window of Barre opens when the card has reached its place.
- On Wayland a window cannot lie over the panels of the desktop, so those stay as they are.
- Whoever has no account yet can play it again with a click on the mark in "Add account". On
  macOS it is also in the menu "Barre".
- With reduced motion the finished card is there right away and stands still, with one
  calm chord.

## Add account

One question per step, centered, 400 wide.

Each step has the mark, a title and, where it helps, one gray line. At the top right
of every step a quiet button names the language and opens the list of all of them.

1. "Add your email", "Your mail goes straight from your provider to you." and
   "Continue".
2. By provider:
   - Gmail: "Sign in with Google". Below it, quiet: "Use an app password".
   - Outlook: "Sign in with Microsoft".
   - While the browser is open: the button turns, "Continue in your browser.",
     "Open the page again" and "Cancel".
   - A build without a client for Google asks for the app password.
   - Outlook without a client: one line on why, "Application (client) ID",
     "Sign in with Microsoft" and "How to get the ID", which opens the guide. Once
     an ID is kept, "Change client ID" is below the button.
   - Gmail, iCloud, Yahoo, AOL, Fastmail: password field, a line on how to
     create an app password, and "Create app password" that opens the
     provider's page.
   - GMX, WEB.DE: password field, a line on what to switch on, and "Switch on
     IMAP" that opens the provider's help.
   - T-Online, Proton, Zoho: the same, with what that provider needs.
   - freenet, Posteo, mailbox.org, mail.de, Vodafone, 1&1: password field only.
   - Other: password field. "Server settings" opens host, port, security and
     user name. It also opens by itself if Barre finds no servers. Below it, who
     is asked for them. "Sign in with Google" and "Sign in with Microsoft" are
     there too, because a company can have its mail at one of them.
   - A server that nobody vouches for: "Trust this server?" with its
     fingerprint.
3. The inbox fills while syncing. After the first account the questions follow.

## Questions

After the first account, the window turns to the night of the website, with its light
standing on the lower edge. No cards, no buttons, only words: the start of a sentence,
small, and its two ends below it, very large. The one that holds now or is under the
pointer is white, the other faint. A click picks it. A small line of explanation stands
under the sentence, above the light.

1. "Your addresses in Barre": "one more" / "that’s all"
2. "Whoever sits at this computer sees your mail": "after a passphrase" / "right away"
3. "When you switch on your computer, Barre is": "already there" / "still closed"
4. "Pictures in your mail show": "right away" / "on a click"
5. Windows only, "A click on an email address opens": "Barre" / "as before"
6. Only with a counter, "Barre may count you, without a name": "count me" / "rather not".
   Both are equally faint until one is pointed at.
7. "All set.": "to my mail". The page lifts away from the mail.

The mark and "Barre" are top left, dots that count and a back arrow top right. `Esc`
goes back. Each answer applies at once. A question that has its answer is left out.
Whoever used Barre before and never answered about statistics gets that one alone.
"Set up again" under "About" and in the command search shows all of them.

## Settings

Replaces list and mail. "Back" is at the top of the sections. Rows that belong
together share a gray card. Sections on the window, the chosen one on the sheet. The
value of a row is on the right, without lines between the rows. Two or three short
choices lie side by side, longer ones open a menu. A gray line below the title is
rare: only for what nobody could guess, such as what loading images tells the sender. Changes apply at once. Danger sits at the bottom, alone.
Defaults are the safe choice.

A page with more than one group names the further ones with a heading. The first
group has none, so all pages start at the same height. The forms for a filter and a
snippet show only after "Add".

| Section | Rows (default) |
| --- | --- |
| Accounts | add; per account: name, sender name, other addresses, mail on this computer (last year), Hide My Email (iCloud only, opens the page of Apple), signature (text with marks, or HTML code) with a logo (PNG, JPEG or GIF up to 200 KB), remove |
| General | language (system language), theme (System), text size, density (Comfortable), reduce motion (System), glass (on). Notifications: per account (on), show preview (on), sound (on), run in background (on), start with Windows (off) |
| Mail | mark as read (after 2 s), conversations (on), undo send (10 s), default account, default mail app. Senders: blocked and trusted in one list, each with a button to remove it. Filters: "If a new mail has" sender, recipient, subject, "Then" move to inbox, archive, trash or a folder, mark as read, pin. "Filter sender…" in the menu of a mail opens that form with the address filled in. Snippets: ";name" and its text. Both forms unfold |
| Newsletters | every sender that offers to unsubscribe, except those the user wrote to, pinned, got a PDF from or whose subjects or address speak of bills, passwords, codes or orders. The latest first: name, address, how many mails, and "Unsubscribe" or "Unsubscribe on the web". A click takes the sender off the page at once, also one that opens a web page. The sender comes back with a short error if it could not be told. A mail that unsubscribes leaves without the time to undo. One who writes on after that is marked. Spam is left out |
| AI | one AI (none), its model, summaries in the list (off) |
| Privacy | remote images (Ask), logos of companies (Well-known), strip tracking from links (on), ask before opening links (Risky only), anonymous statistics (only in builds with a counter; asked once in the questions, "Share" or "No thanks"). Security: app lock (off; turning it off asks for the passphrase), lock after (5 min), hide from screen capture (off), pinned certificates |
| About | version, "Set up again", "Check for updates" with how it went, a newer version with "What's new" and "Restart" or with "Download", licenses, open log folder. Shortcuts: list of all shortcuts. "Transfer": save and load filters, snippets, signatures and settings as a file, without passwords and mail. A loaded file never changes security settings. "Reset Barre" at the very end |

## Updates

Barre looks at the start, when its window is closed or comes back, when it ends and
every four hours. A newer version is downloaded without a word. Then a card at the
bottom right says "Barre X is ready" with "Later" and "Restart". Without "Restart" it
is installed when Barre ends. "Restart" keeps what is being written as a draft.

A copy that cannot install it (a beta, no key, no package) looks just as often. Its
card says "Barre X is out", and "Download" opens the page of the release. There is no
state in which Barre only says that updates are done by hand.

## In the background

After signing in, the newest 200 mails of inbox, sent, drafts and archive come first, then the
older ones. Whole mails of the last month follow, inbox and sent first, so that switching there
does not wait.

Closing the window hides it, and the first time Windows says so, without a sound.
An icon by the clock stays: a click opens Barre, a
right click offers "Open Barre" and "Quit". New mail is told as before. While an
inbox has unread mail, this icon and the button in the taskbar carry a red dot.
A locked Barre shows none. With the
app lock on, closing also locks, and a locked Barre gets no mail. "Start with
Windows" starts it without a window.

## Command search

`Ctrl K`. One field, results below: mail, people, folders, links of the open
message, actions such as "Newsletters". 560 wide, centered, no tabs. Folders show once something is
typed, and "Move to …" for the open or marked mail.

## Lock screen

Mark, "Barre is locked", one passphrase field, "Unlock", quiet: "Forgot passphrase", which resets
Barre after a question. After several wrong passphrases it counts down the
seconds until the next try. Nothing about the mail is visible.

## States

| State | Shows |
| --- | --- |
| first sync | rows as gray bars, then real rows as they arrive |
| empty folder | a small picture and a sentence for that place, such as "Your inbox is empty" |
| no results | "Nothing found", "Search the server" |
| offline | "Offline" beside the title of the list, actions queue |
| sign-in expired | banner on the account, "Sign in again" |
| no sign-in in this build | banner on the account, "Use a password", for Microsoft "Set up sign-in" |
| certificate changed | account paused, old and new fingerprint |
| send later | message waits in Outbox with its time, "Edit" and "Cancel sending" |
| send failed | message stays in Outbox with the reason and "Retry" |
| mailbox full | banner with the server's reason |
| mail cannot be opened | fills the window: the reason, "Try again", "Reset Barre" |

## Keyboard

`C` or `Ctrl N` new mail, `Space` and `Shift Space` scroll the open mail, `R` reply, `A` reply all, `F` forward, `E` archive, `Del` delete,
`J` `K` next and previous, `Shift J` `Shift K` select more, `Ctrl A` select all,
`F5` or `Ctrl R` look for new mail, `/` search, `Ctrl K` command search, `Ctrl B` folders, `Ctrl Enter` send, `Ctrl B` bold and
`Ctrl I` italic while writing, `Ctrl F` find in the mail, `Ctrl 0` normal size, `;` and a name
inserts a snippet, `Z` or `Ctrl Z` undo, `Ctrl ,` settings, `Ctrl L` lock.

## Tokens

| Role | Light | Dark |
| --- | --- | --- |
| canvas, the sheet | `#FFFFFF` | `#171717` |
| frame, the window | `#F4F4F4` | `#0C0C0C` |
| hover | `#EDEDED` | `#1F1F1F` |
| selected | `#E6E6E6` | `#292929` |
| hairline | `#E6E6E6` | `#262626` |
| ink | `#1B1B1B` | `#EEEEEE` |
| ink secondary | `#5F5F5F` | `#9C9C9C` |
| accent, fills only | `#0074D0` | `#0074D0` |
| on accent | `#FFFFFF` | `#FFFFFF` |
| link, accent as text | `#0067B8` | `#3DA5F5` |
| danger, fills only | `#DC1F2E` | `#DC1F2E` |
| negative, danger as text | `#CD0021` | `#FC5A5D` |

Neutrals are untinted. Blue marks unread, focus and links only. The main action is
ink with a label in the color of the canvas, so it is black in light and white in
dark. Fields and tracks are ink at 6 %. In a contrast theme of Windows they get an
outline too.

## Type, shape, space

- Inter, bundled as static files. 400, 500, 600. Titles use Inter Display 600, the
  cut for large text. GPUI has no letter spacing, and this cut is already tighter.
- Lists, folders and buttons 14, small text 13, body and fields 15, body with 1.6
  line height. Subject and page titles 28, the title of the list 20, headings 16.
- Space: 4, 8, 12, 16, 24, 32.
- Rows in the list 60 high with a picture of 36, places in the sidebar 36, folders 34, settings 52, bars 56. The
  sheet is 8 away from the edge of the window.
- Shape: every rounded corner is a squircle, with continuous curvature like
  <https://corne.rs> (60 % smoothing). Dots and pills stay round. The renderers draw
  it, so a radius is all a view sets.
- Radius: buttons full, places in the sidebar 10, fields and mails in the list 12, dialogs and cards 16, the panel with the folders 20.
- The sheet follows the corners of the window, which are 8 on Windows 11. At 8 away
  that gives 6, the smallest rounded corner. A maximized window has square corners,
  the sheet keeps its own.
- Corners inside of corners are concentric: inner radius = outer radius - the space
  between the two edges. A row 6 inside of a panel with 20 has 14. In code this is
  `theme::concentric(outer, padding)`. Never pick the inner number by eye. A shape that
  touches no corner of the outer one is free, and so is a pill.
- Buttons are 32 high. Fields and the button below them are 44 high. The main
  button is filled with ink, the others with gray. Icon buttons have nothing until the
  pointer is over them.
- Fields are filled and have no outline until they have the focus.
- What just happened is one quiet line at the foot of the list with "Undo". Errors and
  news are above it: news for 4 seconds, errors for 7. Nothing pops up in a corner, and
  unsubscribing says nothing unless it fails. It asks nothing either.
- Above a mail, what the reader should know is a row of small chips. Only a danger is
  red: a forged sender, replies that go elsewhere, a mail that was not sent.
- A new version shows only as "Update available" in the sidebar. About has the rest.
- Space separates before a line does. Lines are only in tables, in dialogs and
  around floating menus, and one above the text of a new mail.
- The frame is Mica on Windows 11, which the window manager blurs once from the
  wallpaper, so it costs nothing for each frame. The gray of the frame lies over it at
  50 %. Without Mica, with a contrast theme or with another theme than the one of
  Windows, the frame is plain gray.
- What pops up to be read is raised, with a soft edge and a shadow: the folders, the
  search and lists of suggestions are plain. In dark it is lighter than the page. Menus
  are frosted glass that lets a little of the page through; without glass they are
  plain. A right click, also in a text field, opens the same menu, which grows out of
  the pointer. A submenu stays open while the pointer moves towards it and closes once
  the pointer has left the menu and the submenu.
- What floats over mail to be pressed is liquid glass: the bars at a mail, the
  knob of a switch and of a choice. It blurs and bends what lies below and has a bright
  edge. `crates/glass` computes it, the renderer in `vendor` draws it. Dialogs with
  text to read are plain. Without a real graphics card, with a contrast theme or with
  glass turned off, everything is plain.
- The window and its sidebar are opaque on every system. The desktop never shows
  through.
- Gradients are only in the pictures of senders, shadows only on what floats.

## Icons and avatars

The icons of Pond, 18 by 18 with a line of 1.25. Those that it does not have are
drawn on its grid: reply, reply all, forward, send, offline, spinner, expand. The mark is
our own: a sheet that leans to the right, with the notch of an open letter. One closed
shape in one color. On the icon of the app it is white glass on blue, `#0088ff`, and fills
the four middle rows of Apple's grid. How the icon is made: `docs/release.md`.
The place that is chosen in the sidebar or the settings shows its icon
filled.

What scrolls has soft edges: below, and above once it has moved, it runs out into
the color behind it, over 32. Behind a floating bar, in the list and the open
mail, it is covered and comes out below. An edge comes over the first 24 of
scrolling.

A company whose address the provider checked shows its logo: one that comes
with Barre, as a white or black sign on the brand color, or else the one of its site,
with a faint ring so that white ones keep an edge. Everyone else gets a soft
gradient made from the address. Its two colors are close, so that a full list
stays calm. No initials. A logo fades in over the gradient.

## Motion

What lies on glass is one piece with it: words and icons move, lean and grow with the
pane. On a bar with several buttons the pressed icon grows, not the bar. A menu grows
out of its button on a spring and shrinks back into it. The thumb of a choice grows,
slides and shrinks, also under a held pointer.

From `poise`: a pressed control gets darker, open about 200 ms, close 100 ms (menus about 140 and 100 ms),
content swap 120 ms in. The mark under the pointer in the list fades for 180 ms after
it, also on rows that a fast pointer jumped over. A drawn mail fades in the same way when the worker has it. The pill in the sidebar follows the choice on a spring of
220 ms and can turn around at any time. Large surfaces move without a swing. A mail
rises 10 into place, rows come in 6 ms apart. Archived rows fade, neighbours glide
up. The pictures of empty places move once. Nothing moves without a reason or without
an end. Reduced motion keeps the change and drops the travel.

Pages glide: the notches of a mouse wheel run into each other, within about half a
second. A touchpad is smooth by itself. A press on the wheel puts a small mark there,
and the page follows the pointer, faster the farther it is. The next click ends it, and
so does letting go after a drag. With reduced motion the page jumps by notches.

## Accessibility

Everything works by keyboard. Text contrast at least 4.5:1. Text size and
reduced motion are settings. A contrast theme of Windows replaces our colors. Links in a message are opened by keyboard through
the command search. Every text has a role and a name for screen readers.

## Languages

English, German, Spanish, French, Italian, Portuguese, Dutch, Polish, Swedish,
Turkish, Russian, Ukrainian, Hindi, Indonesian, Japanese, Korean and Chinese
(simplified and traditional). Barre starts in the language of the system, English if
it has none of these. A choice takes effect at once. Each language is listed by its
own name. Arabic and Hebrew wait until the layout can be mirrored.

The large words of the opening are sized to their longer line.

## Copy

Short and specific. Sentence case. "Archive", "Load images", "Add account".
No helper text where the control explains itself.

## Deleting

Only what cannot be undone asks first, with a red button, and says in one short
sentence whether the mail at the provider stays: delete in the trash, empty the
trash, delete a folder, remove an account, reset Barre. Delete elsewhere moves to
the trash.
