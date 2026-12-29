# gpui_renderer_d3d11

A copy of `gpui_renderer_d3d11` 0.3.0 from crates.io (Apache-2.0, see
`LICENSE-APACHE`), commit `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9` of
<https://github.com/zed-industries/gpui>. Barre patches it to draw glass.

What is different:

- `crates/glass-scene` finds the glass: a quad whose color has a hue that does not
  exist, see `Fill` in `crates/glass`. All three renderers share it.
- `src/glass.rs` and `src/glass.hlsl` are new. They draw a pane of glass.
- `crates/glass-scene` also moves parts of the window: GPUI cannot scale an element with what is on it. The app paints a
  mark before and after such a part, see `Moved` in `crates/glass`, and everything
  between the two is scaled and shifted before it goes to the graphics card.
- `src/directx_renderer.rs` draws each pane at its place among the quads. The opaque
  quads above a pane wait until it is drawn, and a shadow of GPUI around it is left out,
  because glass has its own.
- `build.rs` compiles the new shaders.
- `src/shaders.hlsl` draws rounded corners as squircles, the curve of Lisse
  (<https://corne.rs>): quads, borders, images and sharp shadows. Change all three.

When GPUI is updated, copy the new version here first and repeat these changes.
