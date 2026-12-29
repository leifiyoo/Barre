# AGENTS.md

Barre is a secure desktop mail client written in Rust with GPUI. It talks
directly to the mail provider. No mail passes through a Barre server. Anonymous statistics (`stats/`) are sent
only after a yes.

Status: early. Barre receives mail over IMAP into an encrypted store, parses it
in a sandbox and sends over SMTP. Accounts sign in with a password, or
with Google and Microsoft in the browser if the build has a client for them.
`--demo` shows invented mail.

This file is the whole project guide. Instructions for other projects, found in
parent folders, do not apply here.

## Language and writing

- Everything in the repository is in English: code, comments, docs, commits,
  branches, issues, pull requests, UI text.
- Write plainly and as short as possible. Short sentences, everyday words,
  concrete names and numbers. Say each thing once.

## Skills

Load the matching skill before you start. Load more than one if more than one
fits.

| Task | Skill |
| --- | --- |
| New feature or behavior | `superpowers:brainstorming`, then `superpowers:writing-plans` |
| Carrying out the plan | `superpowers:executing-plans`, `superpowers:test-driven-development` |
| Bug or failing test | `superpowers:systematic-debugging` |
| Anything visible: UI, motion, copy | `barre-ui` |
| Network, parsing, HTML, files, secrets, dependencies | `barre-security` |
| Committing | `barre-commits` |
| Before saying it is done | `superpowers:verification-before-completion` |
| Writing AGENTS.md or a skill | `writing-for-agents` |

Project skills live in `.claude/skills/`. Third-party skills are installed
locally, see `docs/skills.md`. If a skill is missing in your tool, read its
`SKILL.md` as a normal file.

## Decisions

Decide small things yourself and write them down in the spec. Ask only when the
answer changes what gets built, costs money or cannot be undone.

## Documents

- `docs/superpowers/specs/`: what we build and why.
- `docs/superpowers/plans/`: the steps, in order.
- `docs/security.md`: threat model and security rules.
- `docs/design.md`: screens, settings, states, tokens.
- `docs/providers/`: how users set up their mail account.
- `docs/privacy.md`: what we promise users. Keep it true.

## Commits

Many small commits: one per logical step, usually 50 to 300 changed lines. A
feature is a series of commits, often ten or more. Details in `barre-commits`.

## Code

- Files under 300 lines, never over 500.
- Doc comments say why.
- Errors are readable sentences. Never show Debug output or raw JSON.
- Text on screen goes through `barre-i18n` (`t`, `tf`, `tn`, `key`). Add it to
  every file in `crates/i18n/locales/`; a test fails otherwise.
- No `unwrap`, `expect` or byte slicing on runtime data.
- Network, disk and keyring work runs off the UI thread.
- Every task, timer and subscription has an owner that drops it. Caches are
  bounded.
- Colors, sizes and motion come from theme tokens.
- Corners inside of corners: inner radius = outer radius - padding. Use
  `theme::concentric`.
- Mail data never passes through a server of ours.

## GPUI pitfalls

Learned on GPUI 0.2. Check each one again on 0.3 and delete those that are
fixed.

- `svg()` paints only with its own text color.
- `truncate()` and `line_clamp` keep a stale first measurement.
- On Windows, the window `display_handle()` is not implemented.
- `.relative()` after `.absolute()` silently wins.
- A panic inside the window procedure aborts the process.
- `Input::context_menu` stores its closure in the field. A strong handle of the
  field in it keeps the field for ever. Take `downgrade()`.

## Working with others

Someone else may be working here. Fetch before you start, keep their changes,
and stage files by name.

## Building

Rust 1.100.1. SQLCipher builds OpenSSL from source and needs Strawberry Perl:
set `OPENSSL_SRC_PERL` to its `perl.exe`. Git ships a different Perl.

## Done means

1. `cargo test --workspace`
2. `cargo clippy --workspace --all-targets` with no warnings
3. For UI: run `cargo build -p barre-worker`, which draws the newsletters, then
   `cargo run -p barre -- --demo`, and look at it in light and dark
4. Report what you checked and what you could not
