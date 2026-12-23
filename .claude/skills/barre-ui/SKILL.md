---
name: barre-ui
description: UI design and implementation workflow for Barre. Use for any screen, component, color, type, icon, motion or interface text.
---

# UI work

## Steps

1. Read `docs/design.md`.
2. Load `product-design-rules` and `poise`. Follow their reading steps.
3. Build it in GPUI with demo data. There is no Figma step.
4. Run `--demo`, screenshot light and dark at 1600x900 and at the smallest
   window size, and compare with `docs/design.md` and the avoid images.

## Who wins

The two skills disagree in places. Use this order:

1. `docs/design.md`
2. `product-design-rules`: layout, density, text, icons, borders
3. `poise`: motion, states, wording

Their React, CSS and SwiftUI kits are references for sizes and states. Barre
code is GPUI only.

Skip the self-update check in `product-design-rules`.
