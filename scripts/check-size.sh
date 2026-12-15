#!/usr/bin/env bash
# Quelora — quelora-comments-wasm
# Copyright (C) 2026 Germán Zelaya — https://quelora.org
# SPDX-License-Identifier: MIT
#
# This file is part of Quelora. See the LICENSE file for terms.
#
# Builds the Markdown parser with the pinned toolchain, without prompting, and
# checks the size of its .wasm against markdown-parser/size-budget.json
# (rich-content.md §9). Prints the raw and `gzip -9` sizes and the sha256;
# exits 1 above the budget or when a tool is not the pinned version.
#
# Usage: scripts/check-size.sh [output directory]   (default: markdown-parser/pkg)
#
# Pinned: Rust from rust-toolchain.toml, wasm-bindgen 0.2.106 (Cargo.lock;
# wasm-pack fetches the matching CLI), binaryen (wasm-opt) version 134.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CRATE="$ROOT/markdown-parser"
OUT="${1:-$CRATE/pkg}"
WASM_BINDGEN_VERSION="0.2.106"
BINARYEN_VERSION="134"

fail() {
    echo "check-size: $*" >&2
    exit 1
}

for tool in rustup cargo wasm-pack wasm-opt gzip sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool is not installed"
done

CHANNEL="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$ROOT/rust-toolchain.toml")"
RUSTC="$(cd "$CRATE" && rustc --version)"
case "$RUSTC" in
    "rustc $CHANNEL "*) ;;
    *) fail "rustc is '$RUSTC', expected $CHANNEL (rust-toolchain.toml); run: rustup toolchain install $CHANNEL --profile minimal --target wasm32-unknown-unknown" ;;
esac

LOCKED_BINDGEN="$(grep -A1 '^name = "wasm-bindgen"$' "$CRATE/Cargo.lock" | sed -n 's/^version = "\(.*\)"/\1/p')"
[ "$LOCKED_BINDGEN" = "$WASM_BINDGEN_VERSION" ] \
    || fail "Cargo.lock has wasm-bindgen $LOCKED_BINDGEN, expected $WASM_BINDGEN_VERSION"

OPT_VERSION="$(wasm-opt --version)"
case "$OPT_VERSION" in
    "wasm-opt version $BINARYEN_VERSION"|"wasm-opt version $BINARYEN_VERSION "*) ;;
    *) fail "'$OPT_VERSION', expected binaryen $BINARYEN_VERSION" ;;
esac

echo "toolchain: $RUSTC; $(wasm-pack --version); wasm-bindgen $LOCKED_BINDGEN; $OPT_VERSION"

# The same steps as build.sh: wasm-pack (which runs wasm-opt with its default
# level), then wasm-opt -Oz.
(cd "$CRATE" && wasm-pack --quiet build --release --target web --out-dir "$OUT" >/dev/null)
WASM="$OUT/quelora_markdown_parser_bg.wasm"
[ -f "$WASM" ] || fail "no $WASM"
wasm-opt -Oz "$WASM" -o "$WASM.min"
mv "$WASM.min" "$WASM"

RAW="$(wc -c < "$WASM" | tr -d ' ')"
GZIP="$(gzip -9 < "$WASM" | wc -c | tr -d ' ')"
BUDGET_RAW="$(sed -n 's/.*"raw": *\([0-9]*\).*/\1/p' "$CRATE/size-budget.json")"
BUDGET_GZIP="$(sed -n 's/.*"gzip": *\([0-9]*\).*/\1/p' "$CRATE/size-budget.json")"

echo "wasm: $WASM"
echo "sha256: $(sha256sum "$WASM" | cut -d' ' -f1)"
printf 'raw:  %7d bytes (budget %d)\n' "$RAW" "$BUDGET_RAW"
printf 'gzip: %7d bytes (budget %d, gzip -9)\n' "$GZIP" "$BUDGET_GZIP"

if [ "$RAW" -gt "$BUDGET_RAW" ] || [ "$GZIP" -gt "$BUDGET_GZIP" ]; then
    fail "over the size budget"
fi
echo "within the size budget"
