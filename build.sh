#!/bin/bash
# Quelora — quelora-comments-wasm
# Copyright (C) 2026 Germán Zelaya — https://quelora.org
# SPDX-License-Identifier: MIT
#
# This file is part of Quelora. See the LICENSE file for terms.
#
# Builds the crates with wasm-pack (--release --target web), then shrinks each
# .wasm with `wasm-opt -Oz`.
#
# Usage: ./build.sh [image-processor|markdown-parser|all|1|2|3]
#        (without an argument it asks which crate to build)
#
# Output: QUELORA_WASM_OUT_DIR if set (created when missing), otherwise
# ../quelora-comments-widget/js/worker/pkg next to this repository, which must
# be a clone of https://github.com/Quelora/quelora-comments-widget.

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEFAULT_DEST="$ROOT/../quelora-comments-widget/js/worker/pkg"

GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

if [ -n "${QUELORA_WASM_OUT_DIR:-}" ]; then
    mkdir -p "$QUELORA_WASM_OUT_DIR" || exit 1
    DEST_DIR="$(cd "$QUELORA_WASM_OUT_DIR" && pwd)"
elif [ -d "$DEFAULT_DEST" ]; then
    DEST_DIR="$(cd "$DEFAULT_DEST" && pwd)"
else
    echo -e "${RED}No output directory: $DEFAULT_DEST does not exist.${NC}" >&2
    echo "Clone quelora-comments-widget next to this repository, or set QUELORA_WASM_OUT_DIR." >&2
    exit 1
fi

optimize_wasm() {
    local WASM_FILE="$1"

    if [ ! -f "$WASM_FILE" ]; then
        echo -e "${RED}$WASM_FILE not found${NC}"
        exit 1
    fi

    echo -e "${BLUE}Optimizing the .wasm (${YELLOW}wasm-opt -Oz${BLUE})...${NC}"
    wasm-opt -Oz "$WASM_FILE" -o "${WASM_FILE}.min" || exit 1
    mv "${WASM_FILE}.min" "$WASM_FILE"
}

compile_crate() {
    local CRATE_NAME=$1

    echo -e "${BLUE}Building ${YELLOW}$CRATE_NAME${NC}"

    if [ ! -d "$ROOT/$CRATE_NAME" ]; then
        echo -e "${RED}The directory $CRATE_NAME does not exist.${NC}"
        exit 1
    fi

    if (cd "$ROOT/$CRATE_NAME" && wasm-pack build --release --target web --out-dir "$DEST_DIR"); then
        echo -e "${GREEN}$CRATE_NAME built.${NC}"
    else
        echo -e "${RED}Building $CRATE_NAME failed.${NC}"
        exit 1
    fi

    local WASM_FILE
    WASM_FILE=$(ls "$DEST_DIR"/*"${CRATE_NAME//-/_}"*_bg.wasm 2>/dev/null | head -n 1)

    if [ -z "$WASM_FILE" ]; then
        echo -e "${RED}No .wasm was generated for $CRATE_NAME${NC}"
        exit 1
    fi

    optimize_wasm "$WASM_FILE"

    echo -e "${GREEN}Optimized: ${NC}$(basename "$WASM_FILE")"
    echo -e "${BLUE}Output: ${NC}$DEST_DIR"
    echo "----------------------------------------"
}

option="${1:-}"
case $option in
    image-processor) option=1 ;;
    markdown-parser) option=2 ;;
    all) option=3 ;;
esac

if [ -z "$option" ]; then
    echo -e "${YELLOW}quelora-comments-wasm builder${NC}"
    echo "Output directory: $DEST_DIR"
    echo "----------------------------------------"
    echo "1. image-processor"
    echo "2. markdown-parser"
    echo "3. all"
    echo "----------------------------------------"
    read -r -p "Build (1-3): " option
    echo ""
fi

case $option in
    1)
        compile_crate "image-processor"
        ;;
    2)
        compile_crate "markdown-parser"
        ;;
    3)
        compile_crate "image-processor"
        compile_crate "markdown-parser"
        echo -e "${GREEN}All crates built.${NC}"
        ;;
    *)
        echo -e "${RED}Unknown option: $option${NC}"
        exit 1
        ;;
esac
