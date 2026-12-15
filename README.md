# quelora-wasm

**WebAssembly modules for the Quelora widget.**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)

Rust crates compiled to WebAssembly, used inside the Quelora widget's Web
Worker to keep heavy work off the main thread.

## Modules

| Module | Purpose |
|--------|---------|
| **Image processor** | Resize and compress images before upload |
| **Markdown parser** | Convert user Markdown to sanitized, XSS-safe HTML |

## Markdown parser

Exports (`markdown-parser`, built with `wasm-pack --target web`):

| Export | Behavior |
|--------|----------|
| `parse_markdown(text)` | The original output, byte for byte (with the escaping of the text around mentions and links) |
| `render_markdown(text, flags)` | Rich content chosen by `flags`; `render_markdown(text, 0)` equals `parse_markdown(text)` |
| `render_features()` | The flags this binary understands (`0x071F`); send `flags & render_features()` |

| Flag | Effect |
|------|--------|
| `0x0001` `0x0002` `0x0004` `0x0008` `0x0010` | YouTube, Vimeo, Spotify, SoundCloud, TikTok links become click-to-load placeholders (the player sits in an inert `<template>`; nothing loads before a click) |
| `0x0100` | Fenced code keeps its whitespace and is highlighted (20 languages, `qlc-*` classes) |
| `0x0200` | Preview: provider links become labelled links, code is not highlighted |
| `0x0400` | Fidelity: the text is parsed as typed (entities and HTML tags show as text, line breaks, paragraphs, indented code and nested lists are kept), links show their own text, and tables, task lists, callouts (`> [!NOTE]`) and footnotes render |

Bits 5–7 and 11–31 are reserved and ignored. Without `0x0400`, every other
flag gives the output it gave before that flag existed. The full specification is in the
Quelora Comments plan (`specs/rich-content.md`).

## Build

Built with [`wasm-pack`](https://rustwasm.github.io/wasm-pack/) and binaryen's
`wasm-opt`. The Rust toolchain is pinned in `rust-toolchain.toml`.

```bash
./build.sh               # asks which crate to build
./build.sh markdown-parser
```

`build.sh` writes into `../quelora-widget-community/js/worker/pkg`.

## Checks

```bash
cd markdown-parser && cargo test     # golden vectors, patterns, XSS vectors, timing
scripts/check-size.sh                # builds into markdown-parser/pkg; size vs size-budget.json
node scripts/check-parity.mjs markdown-parser/pkg <reference pkg> [--legacy <shipped pkg>]
node scripts/check-time.mjs markdown-parser/pkg
```

`check-size.sh` needs the pinned versions: Rust from `rust-toolchain.toml`,
`wasm-bindgen` 0.2.106 (from `Cargo.lock`; wasm-pack fetches it) and
binaryen 134. `check-parity.mjs` compares a build with a reference build
(for example the binary the widget vendors) on fixed and 50,000 random
inputs.

The generated `.wasm` files and JS bindings are consumed by
the Quelora Comments widget, [`quelora-comments-widget`](https://github.com/Quelora/quelora-comments-widget).

## Requirements

- Rust (`rust-toolchain.toml`) · `wasm-pack` · binaryen `wasm-opt` · Node.js 20 for the scripts

## License

[MIT](./LICENSE) — Copyright (C) 2026 Germán Zelaya.

Part of the **[Quelora](https://github.com/Quelora)** project.
