## What changes

<!-- One intent per pull request. What does it change, and why? Link the issue if there is one. -->

## How it was tested

<!-- The commands you ran; for parser changes, the parity and time checks against the vendored build. -->

## Checklist

- [ ] `cargo test` passes in the changed crate(s), and the change comes with tests
- [ ] `scripts/check-size.sh` stays within `markdown-parser/size-budget.json` (parser changes)
- [ ] `node scripts/check-parity.mjs` against the build the widget vendors (parser changes)
- [ ] `parse_markdown` and `render_markdown(text, 0)` keep their output byte for byte, or the change says why not
- [ ] `CHANGELOG.md` updated under "Unreleased"
