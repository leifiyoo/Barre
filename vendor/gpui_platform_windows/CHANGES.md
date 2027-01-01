# gpui_platform_windows

A copy of `gpui_platform_windows` 0.3.0 from crates.io (Apache-2.0, see `LICENSE-APACHE`),
commit `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9` of
<https://github.com/zed-industries/gpui>. Barre patches it so that its window does not
stay empty.

What is different:

- `handle_size_msg` in `src/events.rs` keeps the frame callback when Windows says twice in
  a row that a window is minimized. The second time used to replace it with nothing, and
  the window was never drawn again: a frame around nothing.

When GPUI is updated, copy the new version here first and repeat this change, unless GPUI
has made it.
