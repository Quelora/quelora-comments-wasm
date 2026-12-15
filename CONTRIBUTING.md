# Contributing

Bug reports and pull requests are welcome here. Use the issue templates; security reports go to
**security@quelora.org**, not to public issues (`SECURITY.md`).

## Tools

The Rust toolchain is pinned in `rust-toolchain.toml` (rustup picks it up). `scripts/check-size.sh` also needs
`wasm-pack`, binaryen's `wasm-opt` version 134 and the `wasm-bindgen` version in `Cargo.lock`; the README lists the
exact versions and CI installs the same ones.

## Checks

```bash
(cd markdown-parser && cargo test)
(cd image-processor && cargo test)
scripts/check-size.sh                     # builds the parser; size vs markdown-parser/size-budget.json
node scripts/check-parity.mjs markdown-parser/pkg <reference pkg>
node scripts/check-time.mjs markdown-parser/pkg
```

A change to a parser or the image processor should keep the parity and size checks green and come with tests.
`parse_markdown` and `render_markdown(text, 0)` keep their output byte for byte; new output goes behind a flag.
Comments that cite `rich-content.md` refer to the project's internal design notes; the tests pin the behavior they
describe.

## Updating the widget

The widget ([`quelora-comments-widget`](https://github.com/Quelora/quelora-comments-widget)) vendors the build
output in `js/worker/pkg/` and never edits it by hand. With a clone of the widget next to this repository,
`./build.sh all` writes there directly (or set `QUELORA_WASM_OUT_DIR`); open the widget pull request with the
regenerated files and name the commit or tag of this repository it was built from.

## Pull requests

- Keep pull requests small, one intent each, with a description of what changes and how it was tested.
- Add a line under "Unreleased" in `CHANGELOG.md` for changes users of the modules would notice.
- By contributing you agree that your contribution is licensed under the MIT License of this repository.
