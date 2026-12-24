# Clean look and real HTML mail

**Spec:** `../specs/2026-12-24-clean-look-design.md`

Each step ends with tests, clippy and its own commits.

1. **Tokens and icons.** `theme/mod.rs`, `theme/apply.rs`, `theme/icons.rs`,
   `ui/bits.rs`, `assets/icons`. Contrast tests for the new roles.
2. **Page in `barre-mime`.** `html/page.rs`: allow list and "is it designed".
   `Message.page`. Tests with hostile HTML.
3. **`barre-page`.** New crate: fonts, provider, layout, bitmap, links. Tests:
   nothing is fetched, links are judged, huge and broken pages end in an error.
4. **Worker and engine.** `Request::Draw`, checks of the answer, `Command::Draw`,
   `Event::Page`. Drawn again when pictures or the width change.
5. **Reader.** `reader/page.rs`: tiles, links, "Show as text", fallback. Real HTML
   mails in the demo.
6. **Window.** Title bar, panel, folders, list, reader.
7. **Other screens.** Composer, settings, setup, lock, command search.
8. **Check.** All screens in light and dark, at 1600x900 and 480x480. Then
   `docs/security.md`, `docs/design.md` and the pictures.
