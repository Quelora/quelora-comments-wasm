# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- `build.sh` writes into `../quelora-comments-widget/js/worker/pkg` by default, or into `QUELORA_WASM_OUT_DIR`, and
  works from any directory; its messages are in English.
- CI: `cargo test` for both crates, `build.sh all` and the size check with the pinned toolchain.
- Issue and pull request templates, contribution notes.

The crates' code is unchanged: the built `.wasm` files and bindings are the same as in 0.1.0.

## [0.1.0] - 2026-12-15

First public release as its own repository.

- `markdown-parser`: `parse_markdown`, `render_markdown(text, flags)` (click-to-load embeds for YouTube, Vimeo,
  Spotify, SoundCloud and TikTok, code highlighting for 20 languages, preview and fidelity modes) and
  `render_features`; sanitized, XSS-safe HTML, with golden, XSS-vector, fidelity, size and time tests.
- `image-processor`: resize and compress images before upload.
- Pinned toolchain (`rust-toolchain.toml`), size budget and parity and time scripts.

[Unreleased]: https://github.com/Quelora/quelora-comments-wasm/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Quelora/quelora-comments-wasm/releases/tag/v0.1.0
