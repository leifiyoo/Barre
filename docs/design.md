# UI design

Proposed. Based on `poise` and `product-design-rules`.

## Job

Someone at their desk clearing mail. First thing they see: what is unread.

## Main window

Three panes. No top bar, no dividers where space is enough.

```
+---------------+------------------------+-----------------------------------+
| (mark)    [|] | Inbox           [edit] |  Re: Studio visit on Thursday     |
|               |                        |                                   |
| Search  Ctrl K| (o) Mia Berger    9:12 |  (o) Mia Berger        [<] [..]   |
|               |     Studio visit on Thu|                                   |
| All inboxes 4 |     I will bring the   |  I will bring the paper samples   |
| Flagged       |                        |  to the studio on Thursday.       |
| Sent          | (o) Jonas Weiss   8:40 |                                   |
|               |     Invoice 2041       |  [file] samples.pdf        240 KB |
| iCloud        |                        |                                   |
|   Inbox     1 | (o) Ada Novak     Mon  |                                   |
|   Archive     |     Train tickets      |  [ Reply ]                        |
| Gmail         |                        |                                   |
|   Inbox     3 |                        |                                   |
| Settings      |                        |                                   |
+---------------+------------------------+-----------------------------------+
   220, compact           360                         rest, text max 680
```

- Hero: the open message.
- One primary action: Reply.
- Below 1000 px the sidebar collapses, below 720 px list and reader take turns.
- Remote images blocked: one quiet row above the body with "Load images".

## Composer

Opens in the reader pane. The list stays.

```
|  To       mia@example.com                                      [x] |
|  Subject  Re: Studio visit on Thursday                             |
|                                                                    |
|  See you at ten.                                                   |
|                                                                    |
|  [+]                                                      [ Send ] |
```

"Send" becomes a spinner, then a check, in place. Undo for 10 seconds.

## Tokens

| Role | Light | Dark |
| --- | --- | --- |
| canvas | `#FFFFFF` | `#0A0A0A` |
| sidebar | `#F5F5F5` | `#141414` |
| selected | `#EBEBEB` | `#262626` |
| hairline | `#F0F0F0` | `#222222` |
| ink | `#121212` | `#FAFAFA` |
| ink secondary | `#666666` | `#A3A3A3` |
| accent | `#0A6CD6` | `#4C9BF0` |
| on accent | `#FFFFFF` | `#0A0A0A` |
| negative | `#D6182E` | `#FF5266` |

Neutrals are untinted. Blue marks unread, focus and the primary action only.

## Type, shape, space

- Inter Variable, bundled. 400, 500, 600.
- List and sidebar 13, body 15 with 1.55 line height, subject 20/600.
- Space: 4, 8, 12, 16, 24, 32.
- Radius: rows 8, panels 12, dialogs 16, buttons full.
- No gradients, no glass, no shadows except on floating menus.

## Icons and avatars

Phosphor, regular weight, filled for the selected folder. The sidebar toggle
gets slightly rounder corners than the stock glyph. Avatars are dithered
patterns generated from the address. No initials.

## Motion

From `poise`: press scale 0.97, open about 320 ms, close 180 ms, content swap
80 ms out and 200 ms in. Archived rows fade, neighbours glide up. Reduced
motion keeps the change and drops the travel.

## Copy

Short and specific. Sentence case. "Archive", "Load images", "Add account".
No helper text where the control explains itself.
