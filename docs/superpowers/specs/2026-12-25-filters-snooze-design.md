# Snooze and filters

Date: 2026-12-25. Proposed to the owner, built with the proposals until
they say otherwise.

## Why

Clearing mail: put away what is for later, and let routine mail sort itself.

## Snooze

- Choices: today 18:00, tomorrow 8:00, Saturday 8:00, Monday 8:00, local time.
  "Today" is offered before 18:00 only. No date of one's own yet.
- The whole conversation leaves the inbox and is listed under "Snoozed", with
  its wake time and "Unsnooze". Search and Flagged still show it.
- At the wake time it is at the top of the inbox again, unread and announced.
  The list shows the date of the mail, not the wake time.
- A new mail in the conversation wakes it at once.
- If Barre is closed or locked, everything that is due wakes at the next start
  or unlock.
- Archive, delete or move ends the snooze.

## Where a snoozed mail is

| | Local (picked) | Folder on the server |
| --- | --- | --- |
| On the phone | still in the inbox | gone until it wakes |
| Barre not running | nothing is hidden | the mail stays hidden |
| Cost | one table | folder handling per provider |

Local: a table `snooze` in the encrypted database. The server is not changed,
except that waking marks the mail unread.

## Filters

- Settings > Filters. A filter looks for text in From, in To or Cc, and in the
  subject. Every field that is filled has to match, without regard to case.
- It can archive, move to a folder or to the trash, mark as read and flag. It
  never deletes for good and never sends.
- Only mail that arrives in the inbox after the filter was made.
- Filters run while Barre runs. Of several that move, the first one wins.
- A move to a folder belongs to one account.
- Kept with the settings, in the encrypted database.
- Anyone can write any sender, so no filter does more than the list above.
