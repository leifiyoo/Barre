# Reminder if nobody answers

Date: 2026-12-25. Asked for by the owner.

## What

A bell beside "Send": no reminder (default), 1 day, 3 days or 1 week. The days
count from when the server took the mail. If nothing came in its conversation by
then, the sent mail shows at the top of the inbox with "No answer", and a
notification says so. An answer, or a new mail of the user in the
conversation, ends it. So do "Dismiss" above the mail, archive and delete, which
leave the mail in the sent folder.

## Decisions

- Chosen for each mail. A reminder for all sent mail would mostly remind of
  "thanks".
- Only on this computer, like snooze. It shares the timer of snooze.
- An automatic reply counts as an answer.
- A saved draft does not keep the choice.

## Approaches

1. Chosen for each mail (picked).
2. Automatic for every sent mail: no click, but much noise.
3. Guessed from the text, such as a question mark: wrong too often.

The owner asked not to be asked, so this was picked without them.
