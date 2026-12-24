# UI design

The look follows [Pond](https://github.com/raphaelsalaja/pond). Details of motion
and states come from `poise`, layout rules from `product-design-rules`.

## Job

Someone at their desk clearing mail. First thing they see: what is unread.

## Main window

A gray frame with one panel in it. The panel has round corners and a hairline, and
hairlines split it. The title bar is ours and lies on the frame.

```
 [|]        [ Search                    Ctrl K ]        [New mail]  _ [] x
+--------------+----------------------+-----------------------------------+
| Inbox      4 | Inbox            [o] | [archive] [trash] [flag]     [..] |
| Flagged      |----------------------|-----------------------------------|
| Sent         | Mia Berger     14:24 |  Studio visit on Thursday         |
|              | Studio visit on Thu  |                                   |
| Accounts     |                      |  (o) Mia Berger  mia@...    14:24 |
| > iCloud   3 | . Jonas Weiss  13:52 |                                   |
| v Gmail    2 |   Invoice 2041       |  I will bring the paper samples   |
|     Inbox  2 |                      |                                   |
|     Drafts   | . Field Notes  12:36 |  [file] samples.pdf       240 KB  |
|              |   Five gardens       |                                   |
| Settings     |                      |  [Reply] [Forward]                |
+--------------+----------------------+-----------------------------------+
   220, or none          340                   rest, text max 680
```

- Hero: the open message.
- Below 1000 px the sidebar goes and opens over the mail with its button. Below
  720 px list and reader take turns. With larger text this happens earlier.
- One line per account. A click opens its folders, and only the account in use is
  open. With a single account its folders stand there directly.
- A mail in the list has two lines: sender and date, then the subject. Unread is a
  dot and dark text. No avatar, no preview.
- A newsletter is drawn the way its sender made it, on a light card. "Show as text"
  in the menu turns it into plain text that can be selected. Letters between people
  are always text.
- Remote images blocked: one quiet row above the body with "Load images". It says
  that the sender learns of the reading. That they also see the IP address is the
  tooltip of the button, and is read out.
- A conversation is one line in the list with its number of messages. In the
  reader the others are single rows above and below the open one.
- A click on an attachment opens it, the button beside it saves it. For a program
  both save it, after a question.
- A mail from a file says so above the body. It has no archive or delete button.

## Composer

Opens in the reader pane. The list stays.

```
|  Re: Studio visit on Thursday                                  [x] |
|--------------------------------------------------------------------|
|  From     me@example.com                                           |
|  To       mia@example.com                                          |
|  Subject  Re: Studio visit on Thursday                             |
|                                                                    |
|  See you at ten.                                                   |
|                                                                    |
|  [clip]  [B] [I] [list] [link]                            [ Send ] |
```

"Send" becomes a spinner, then a check, in place. Undo for 10 seconds.
"From" shows only with more than one address.

Below To, Cc and Bcc: up to 5 people the user wrote to, name and address. Arrows
choose, `Enter` or `Tab` takes one, `Esc` closes the list. Bold, italic, list and
link put plain marks around the selection. The text is saved by itself, without
a message.

## Add account

One question per step, centered, 400 wide.

1. "Your email address" and "Continue".
2. By provider:
   - Gmail: "Sign in with Google". Below it, quiet: "Use an app password".
   - Outlook: "Sign in with Microsoft".
   - While the browser is open: the button turns, "Continue in your browser.",
     "Open the page again" and "Cancel".
   - A build without a client for Google asks for the app password. Without one
     for Microsoft it says that it cannot sign in there.
   - iCloud, Yahoo, AOL, Fastmail: password field, quiet link "Create app
     password" that opens the provider's page.
   - GMX, WEB.DE: password field and "Server settings".
   - Other: password field. "Server settings" opens host, port, security and
     user name. It also opens by itself if Barre finds no servers. Below it, who
     is asked for them. "Sign in with Google" and "Sign in with Microsoft" are
     there too, because a company can have its mail at one of them.
   - A server that nobody vouches for: "Trust this server?" with its
     fingerprint.
3. First account only: "Protect Barre with a passphrase". "Set passphrase" or
   "Not now".
4. Once: "Look for new versions of Barre?". "Check for updates" or "Not now".
5. The inbox fills while syncing.

## Settings

Replaces the three panes. Sections on the left, rows on the right with the
value on the right. Changes apply at once. Danger sits at the bottom, alone.
Defaults are the safe choice.

| Section | Rows (default) |
| --- | --- |
| Accounts | add; per account: name, sender name, signature, aliases, keep offline (1 year), sign out, remove |
| Appearance | theme (System), text size, density (Comfortable), reduce motion (System) |
| Mail | mark as read (after 2 s), conversations (on), undo send (10 s), default account, app for mail links |
| Notifications | per account (on), show sender and subject (off), sound (on) |
| Privacy | remote images (Ask), trusted senders, blocked senders, strip tracking from links (on), confirm links (Suspicious) |
| Security | app lock (off), lock after (5 min), hide from screen capture (off), pinned certificates, delete all data |
| Shortcuts | list of all shortcuts |
| About | version, check for updates (asked on first run), a newer version with "Install and restart", licenses, open log folder |

## Command search

`Ctrl K`. One field, results below: mail, people, folders, links of the open
message, actions. 560 wide, centered, no tabs.

## Lock screen

Mark, one passphrase field, "Unlock", quiet: "Forgot passphrase", which deletes
all data after a question. After several wrong passphrases it counts down the
seconds until the next try. Nothing about the mail is visible.

## States

| State | Shows |
| --- | --- |
| first sync | rows as gray bars, then real rows as they arrive |
| empty folder | "No mail" |
| no results | "Nothing found", "Search the server" |
| offline | pill "Offline", actions queue |
| sign-in expired | banner on the account, "Sign in again" |
| certificate changed | account paused, old and new fingerprint |
| send failed | message stays in Outbox with the reason and "Retry" |
| mailbox full | banner with the server's reason |
| mail cannot be opened | fills the window: the reason, "Try again", "Delete all data" |

## Keyboard

`C` new mail, `R` reply, `A` reply all, `F` forward, `E` archive, `Del` delete,
`J` `K` next and previous, `Shift J` `Shift K` select more, `Ctrl A` select all,
`/` search, `Ctrl K` command search, `Ctrl Enter` send, `Ctrl B` bold and
`Ctrl I` italic while writing, `Z` undo, `Ctrl ,` settings, `Ctrl L` lock.

## Tokens

| Role | Light | Dark |
| --- | --- | --- |
| canvas, the panel | `#FFFFFF` | `#121212` |
| frame | `#F7F7F7` | `#0A0A0A` |
| hover | `#F7F7F7` | `#1A1A1A` |
| selected | `#EFEFEF` | `#212121` |
| hairline | `#E6E6E6` | `#262626` |
| ink | `#1B1B1B` | `#EEEEEE` |
| ink secondary | `#5F5F5F` | `#9C9C9C` |
| accent, fills only | `#0074D0` | `#0074D0` |
| on accent | `#FFFFFF` | `#FFFFFF` |
| link, accent as text | `#0067B8` | `#3DA5F5` |
| danger, fills only | `#DC1F2E` | `#DC1F2E` |
| negative, danger as text | `#CD0021` | `#FC5A5D` |

Neutrals are untinted. Blue marks unread, focus, links and the main action only.

## Type, shape, space

- Inter, bundled as static files. 400, 500, 600.
- Lists, sidebar and buttons 13, small text 12, body 14 with 1.6 line height,
  subject 20/600.
- Space: 4, 8, 12, 16, 24, 32.
- Rows in the sidebar 28 high, bars 44, title bar 44.
- Radius: buttons, fields and rows 8, cards and the panel 12, dialogs 16.
- Buttons are 28 high, 32 below a field of the same width. The main one is filled with the accent, the others have a
  hairline, icon buttons have nothing until the pointer is over them.
- No gradients, no glass, no shadows except on floating menus.

## Icons and avatars

The icons of Pond, 18 by 18 with a line of 1.25. Those that it does not have are
drawn on its grid: reply, reply all, forward, send, offline, at, spinner. The mark is
our own. Avatars are dithered patterns generated from the address. They stand only
beside the open message and in settings. No initials.

## Motion

From `poise`: a pressed control gets darker, open about 320 ms, close 180 ms,
content swap 200 ms in. Archived rows fade, neighbours glide up. Reduced
motion keeps the change and drops the travel.

## Accessibility

Everything works by keyboard. Text contrast at least 4.5:1. Text size and
reduced motion are settings. A contrast theme of Windows replaces our colors. Links in a message are opened by keyboard through
the command search. Every text has a role and a name for screen readers.

## Copy

Short and specific. Sentence case. "Archive", "Load images", "Add account".
No helper text where the control explains itself.
