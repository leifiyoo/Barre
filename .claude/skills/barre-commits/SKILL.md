---
name: barre-commits
description: Splits Barre work into small commits. Use before committing anything in this repository.
---

# Commits

One commit per logical step: a refactor that prepares the ground, one module,
one screen, one bug fix, one dependency update. Each builds and makes sense on
its own.

## Steps

1. `git status` and `git diff`. Group the changes into logical steps. If the
   subject needs "and", that is two commits.
2. Run `cargo test --workspace` and
   `cargo clippy --workspace --all-targets`. Both pass. Docs-only commits skip
   this.
3. Stage one group by file name. Never `git add -A` or `git add .`.
4. Commit. Repeat until `git status` is clean.

## Size

50 to 300 changed lines. Lockfiles, generated files and assets may be larger
and get their own commit. A fix and its test stay together.

## Message

- Imperative subject that names the result: "Reject servers without STARTTLS".
- A short body when the reason is not obvious from the diff.
- No attribution or co-author lines.
