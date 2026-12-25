# Any AI, simple settings, real glass

The owner wants the liquid glass of `Glass-HQ/liquid-glass`, Hide My Email in the
settings with nothing to figure out, every common AI instead of only Claude, and
settings without text that nobody needs. This replaces "Hide My Email", "AI" and "Glass"
in `2026-12-24-alive-design.md`.

## Decisions

### AI

- One AI at a time. Choosing it is one click, or pasting one key.
- **ChatGPT subscription**: "Sign in with ChatGPT", which OpenAI offers to open source
  apps on the computer of the user.
  https://developers.openai.com/siwc/token-sharing-open-source
- **Claude subscription**: Anthropic lets no other app sign in with it, but the user may
  run Claude Code. Barre starts the one that is installed.
  https://code.claude.com/docs/en/legal-and-compliance
- **OpenRouter**: gives Barre a key in the browser.
  https://openrouter.ai/docs/guides/overview/auth/oauth
- **Ollama**: on this computer, at its usual address.
- **A key** from Claude, OpenAI, Gemini or OpenRouter. Its first letters say whose it
  is, so nobody has to choose.
- The first model is a good one. The others are in one menu. Services with a key have
  a short list in `crates/net/src/ai/provider.rs`; ChatGPT and Ollama are asked.
- An earlier key for Claude keeps working.

### Hide My Email

One field for the name of the shop. "Create" makes the address and copies it. It comes
from the default account if that takes tags. The way through iCloud is one row, because
Apple has no interface for other programs.

### Settings

A gray line stays only where the consequence cannot be guessed.

### Glass

The math of the original in Rust, tested without a graphics card, and its shader in
HLSL. GPUI cannot read what it has drawn, so `vendor/gpui_renderer_d3d11` is its
renderer with one step more: it copies and blurs only what is below a pane. No pane, no
cost.

Left out: panes that melt together, and glass that turns dark over dark content.

## Not included

Several AIs at once, answers that appear word by word, an own address for a server.
