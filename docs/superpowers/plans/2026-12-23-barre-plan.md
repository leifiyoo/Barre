# Barre Implementation Plan

> Built. Every test named here exists. Later milestones changed some details; the
> spec and `docs/design.md` say what counts now.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A secure desktop mail client in Rust and GPUI.

**Architecture:** `app`, `core`, `net`, `mime`, `worker`, `platform`. The engine
runs on its own runtime and talks to the UI over channels. Hostile input is
parsed in a sandboxed worker. Mail is stored in one encrypted database.

**Tech Stack:** Rust 1.100.1, `gpui` 0.3.0, `gpui-component` 1.1.0, `rusqlite`
0.44 with SQLCipher and FTS5, `keyring` 4.2, later `async-imap` 0.12, `lettre`
0.11, `mail-parser` 1.0, `ammonia` 4.2, `oauth2` 5.0, `rustls` 0.23.

**Spec:** `docs/superpowers/specs/2026-12-23-barre-design.md`. Also read
`docs/security.md` and `docs/design.md`.

## Global Constraints

- Windows first.
- Everything in English.
- Files under 300 lines, never over 500.
- `unsafe_code = "forbid"` everywhere except `crates/platform`, where each
  `unsafe` block has a `SAFETY` comment.
- clippy `unwrap_used` and `expect_used` denied outside tests.
- No telemetry, no Barre server.
- Small commits, see `barre-commits`.
- A crate is created by the first task that needs it.

What comes after the last milestone: `2026-12-24-after-milestones.md`.

These apply to every milestone file. Shared names and verified library facts:
[interfaces](2026-12-23-interfaces.md).

## Milestones

Each one ends in something you can run or test. Milestone 1 is below.

| # | Milestone | Done when |
| --- | --- | --- |
| 1 | Foundation | Window opens, encrypted store and keyring work, CI is green |
| 2 | [UI with demo data](2026-12-23-m02-ui.md) | `--demo` shows every screen in `docs/design.md`, light and dark |
| 3 | [Messages and sandbox](2026-12-23-m03-messages.md) | Mail is parsed and sanitized in `barre-worker`; fuzzed |
| 4 | [Receive](2026-12-23-m04-receive.md) | IMAP over TLS: folders, headers, bodies, IDLE, Gmail labels |
| 5 | [Send](2026-12-23-m05-send.md) | SMTP, drafts, outbox, undo send |
| 6 | [Accounts and lock](2026-12-23-m06-accounts.md) | iCloud, app passwords, autoconfig, app lock |
| 7 | [Sign-in](2026-12-23-m07-signin.md) | Google and Microsoft |
| 8 | [Daily use](2026-12-23-m08-daily-use.md) | Search, conversations, notifications, unsubscribe |
| 9 | [Hardening](2026-12-23-m09-hardening.md) | Network test, process rules, quality targets, accessibility |
| 10 | [Release](2026-12-23-m10-release.md) | Installer, signed updates, security review |

## Build requirements

Rust 1.100.1, the Visual Studio C++ build tools, Strawberry Perl with
`OPENSSL_SRC_PERL` set to its `perl.exe`, `cargo-deny`, `cargo-audit`.

## Needed from the owner

| When | What |
| --- | --- |
| Milestone 1 | A GitHub repository for CI |
| Milestone 7 | Google client (`docs/google-login.md`), Microsoft Entra app registration |
| Milestone 10 | Code signing certificate (costs money), final name |

## Review Focus

- The keyring is locked or missing: a readable error, no new key, data
  untouched (Task 5).
- The database exists but its key is gone: never create a new key over it
  (Task 5).
- The database file is damaged or not ours: an error, the file stays (Task 4).
- The Windows user folder contains spaces and umlauts: the store opens
  (Task 4).
- A second instance writes at the same time: it waits, nothing is lost
  (Task 4).

---

# Milestone 1: Foundation

### Task 1: Workspace

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `deny.toml`,
  `.github/workflows/ci.yml`
- Create: `crates/core/{Cargo.toml,src/lib.rs}`,
  `crates/app/{Cargo.toml,src/main.rs}`

**Interfaces:**
- Produces: library `barre-core` (`barre_core`), binary package `barre`.

- [x] Write the workspace manifest with the shared lints from Global
      Constraints and a `clippy.toml` that allows `unwrap` in tests.
- [x] Pin toolchain `1.100.1` with `rustfmt` and `clippy`.
- [x] `cargo test --workspace && cargo clippy --workspace --all-targets`:
      both pass with no warnings. Commit.
- [x] Add `deny.toml` as below (tested against the planned libraries).
      `cargo deny check` passes. Commit.

```toml
[graph]
targets = ["x86_64-pc-windows-msvc"]

[advisories]
unmaintained = "workspace"

[licenses]
allow = [
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib",
    "Unicode-3.0", "0BSD", "CC0-1.0", "BSL-1.0", "MPL-2.0",
    "CDLA-Permissive-2.0",
]
exceptions = [{ name = "sqlcipher-src", allow = ["blessing", "WTFPL"] }]
private = { ignore = true }

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

- [x] Add CI on `windows-latest`: `cargo fmt --check`, clippy with
      `-D warnings`, tests, `cargo deny check`, `cargo audit`. Commit.

### Task 2: Theme and layout rules

**Files:**
- Create: `crates/app/src/theme.rs`, `crates/app/src/layout.rs`

**Interfaces:**
- Produces: `enum Mode { Light, Dark }`; `struct Palette { canvas, sidebar,
  selected, hairline, ink, ink_secondary, accent, on_accent, negative: u32 }`;
  `const fn palette(mode: Mode) -> Palette`; `enum Panes { Three, Two, One }`;
  `fn panes_for(width: f32) -> Panes`.

- [x] Write the failing tests:

```rust
#[test]
fn text_is_readable_in_both_modes() {
    for p in [palette(Mode::Light), palette(Mode::Dark)] {
        for bg in [p.canvas, p.sidebar, p.selected] {
            assert!(contrast(p.ink, bg) >= 4.5);
            assert!(contrast(p.ink_secondary, bg) >= 4.5);
            assert!(contrast(p.accent, bg) >= 3.0);
        }
        assert!(contrast(p.on_accent, p.accent) >= 4.5);
    }
}

#[test]
fn panes_follow_the_window_width() {
    assert_eq!(panes_for(1000.0), Panes::Three);
    assert_eq!(panes_for(999.0), Panes::Two);
    assert_eq!(panes_for(719.0), Panes::One);
}
```

- [x] `cargo test -p barre`: fails, functions are missing.
- [x] Implement with the token values from `docs/design.md`. `contrast` is the
      WCAG 2 ratio, written in the test module.
- [x] `cargo test -p barre`: passes. Commit palette and layout separately.

### Task 3: Window

**Files:**
- Create: `crates/app/src/args.rs`, `crates/app/src/shell.rs`
- Modify: `crates/app/src/main.rs`

**Interfaces:**
- Consumes: `palette`, `panes_for`.
- Produces: `struct Args { demo: bool, theme: ThemeChoice }`;
  `enum ThemeChoice { System, Light, Dark }`;
  `fn parse_args(args: impl Iterator<Item = String>) -> Result<Args, String>`.

- [x] Write failing tests: no flags gives `System` without demo;
      `--demo --theme dark` is read; `--theme pink` and `--nope` return a
      sentence naming the bad value.
- [x] Implement `parse_args`. Tests pass. Commit.
- [x] Open a 1280x800 window (minimum 480x480) with three empty panes, widths
      220, 360 and the rest, following `panes_for`.
- [x] `cargo run -p barre -- --theme light`, then `dark`: screenshot both and
      resize across 1000 and 720. Commit.
- [x] Add `gpui-component` 1.1.0: call `gpui_component::init`, wrap the view in
      `Root`, show one text input. `open_window` returns a `Task`; await it.
- [x] Type umlauts and use an input method. Write the result into the spec
      under "Components" and commit that.

### Task 4: Encrypted store

**Files:**
- Create: `crates/core/src/store/{mod.rs,key.rs,error.rs}`
- Test: `crates/core/tests/store.rs`

**Interfaces:**
- Produces: `struct DbKey` with `DbKey::from_bytes([u8; 32])`,
  `DbKey::generate() -> Result<DbKey, StoreError>`, `as_bytes(&self) -> &[u8; 32]`,
  wiped on drop, no `Debug` output of bytes;
  `Store::open(path: &Path, key: &DbKey) -> Result<Store, StoreError>`;
  `StoreError::{NotReadable, Io, Database, Random}`.

- [x] Depend on `rusqlite` with `bundled-sqlcipher-vendored-openssl` (checked:
      builds with Strawberry Perl, FTS5 works).
- [x] Write failing tests: `reopens_with_the_same_key`,
      `wrong_key_is_not_readable`, `foreign_file_is_not_readable_and_kept`,
      `content_is_not_on_disk_in_clear` (the written marker string and the
      `SQLite format 3` header are absent from the file bytes),
      `opens_in_a_folder_with_spaces_and_umlauts`, `fts5_finds_a_word`,
      `second_writer_waits` (busy timeout 5 s).
- [x] Implement `Store::open`: `cipher_log_level = NONE`, raw key pragma, WAL, `foreign_keys`, busy
      timeout, then read one page to check the key.
- [x] `cargo test -p barre-core`: passes. Commit key, store and search check
      separately.

### Task 5: Keyring

**Files:**
- Create: `crates/core/src/secrets/{mod.rs,system.rs,memory.rs}`

**Interfaces:**
- Consumes: `DbKey`.
- Produces: `trait SecretStore { fn get(&self, name: &str) ->
  Result<Option<Vec<u8>>, SecretError>; fn set(&self, name: &str, value: &[u8])
  -> Result<(), SecretError>; fn delete(&self, name: &str) ->
  Result<(), SecretError>; }`; `SystemSecrets`, `MemorySecrets`;
  `fn load_or_create_db_key(secrets: &dyn SecretStore, database_exists: bool)
  -> Result<DbKey, SecretError>`;
  `SecretError::{Unavailable, KeyMissing, KeyDamaged}`.

- [x] Write failing tests: first call creates a key and the second returns the
      same; the stored value is 33 bytes, a version byte `1` and the key;
      `database_exists` without a key gives `KeyMissing` and writes nothing; a
      5-byte value or an unknown version gives `KeyDamaged` and stays; an unavailable
      store gives `Unavailable` and writes nothing.
- [x] Implement the function against `MemorySecrets`. Tests pass. Commit.
- [x] Implement `SystemSecrets` with `keyring`, service `barre`. Run one manual
      round trip on Windows and delete the test entry. Commit.
