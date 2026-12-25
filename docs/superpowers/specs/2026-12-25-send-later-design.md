# Send later

The owner wants to send a written mail at a chosen time, and to change or cancel
it before.

## Decisions

- The mail waits in the outbox on this computer. SMTP has no dependable way to
  make a provider hold it, and Barre has no server.
- So Barre has to be running and unlocked at that time. If it is not, the mail
  goes out as soon as it is again. The window says so where the time is chosen.
- The `Date` of the mail is set when it goes, not when it was written.
- "Edit" and "Cancel sending" turn it back into a draft. "Edit" opens it.
- The outbox keeps the chosen time in `outgoing.planned`. `due` still moves when
  a try fails.
- Undo right after scheduling works also with "undo send" off.
