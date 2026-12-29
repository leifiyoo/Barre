# gpui_platform_apple

A copy of `gpui_platform_apple` 0.3.0 from crates.io (Apache-2.0, see `LICENSE-APACHE`),
commit `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9` of
<https://github.com/zed-industries/gpui>. Barre patches it to draw glass on macOS.

What is different:

- `src/glass.rs` and `src/glass.metal` are new. They draw a pane of glass. The shader is
  a port of `glass.hlsl` of the Direct3D renderer: change all three.
- Where the glass is and what moves comes from `crates/glass-scene`, which all three
  renderers share.
- `src/metal_renderer.rs` draws each pane at its place among the quads. The frame of the
  window can be read for that. It keeps two frames instead of three, for memory.
- `src/shaders.metal` draws rounded corners as squircles, the curve of Lisse
  (<https://corne.rs>): quads, borders, images and sharp shadows. Change all three.

When GPUI is updated, copy the new version here first and repeat these changes.
