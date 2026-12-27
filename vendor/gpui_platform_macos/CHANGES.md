# gpui_platform_macos

A copy of `gpui_platform_macos` 0.3.0 from crates.io (Apache-2.0, see `LICENSE-APACHE`),
commit `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9` of
<https://github.com/zed-industries/gpui>.

What is different:

- `src/platform.rs`: the dialogs to open and save a file are sheets of the window that
  asks (`begin_as_sheet`). GPUI opens them on their own, where a click beside one puts
  it behind the window, and the button that opened it seems dead.

When GPUI is updated, copy the new version here first and repeat this change.
