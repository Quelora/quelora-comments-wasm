// Quelora — quelora-comments-wasm
// Copyright (C) 2026 Germán Zelaya — https://quelora.org
// SPDX-License-Identifier: MIT
//
// This file is part of Quelora. See the LICENSE file for terms.
//
// Parity of the built parser with a reference build (rich-content.md §3.1,
// §3.2): for every input, `parse_markdown(t)` and `render_markdown(t, 0)` of
// the new build must equal the reference's `parse_markdown(t)` byte for byte,
// and the reserved flag bits must change nothing. When the reference has
// `render_markdown` too (8.1 or later), every flag set the reference
// understands must give the reference's bytes as well, so a new flag (8.4:
// FIDELITY, 0x0400) cannot change an existing output. With --legacy, also
// compares with the binary shipped before the R1 fix, where only the escaping
// of `&`, `<` and `>` may differ.
//
// Usage: node scripts/check-parity.mjs <new pkg dir> <reference pkg dir>
//          [--legacy <shipped pkg dir>] [--count N]
// A pkg dir holds quelora_markdown_parser.js and quelora_markdown_parser_bg.wasm.

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const args = process.argv.slice(2);
const option = (name, fallback) => {
    const i = args.indexOf(name);
    return i < 0 ? fallback : args.splice(i, 2)[1];
};
const legacyDir = option('--legacy', null);
const count = Number(option('--count', 50000));
if (args.length !== 2) {
    console.error('usage: node scripts/check-parity.mjs <new pkg> <reference pkg> [--legacy <pkg>] [--count N]');
    process.exit(2);
}

async function load(dir) {
    const glue = pathToFileURL(path.resolve(dir, 'quelora_markdown_parser.js')).href;
    const m = await import(`${glue}?${encodeURIComponent(dir)}`);
    m.initSync({ module: fs.readFileSync(path.resolve(dir, 'quelora_markdown_parser_bg.wasm')) });
    return m;
}

const neu = await load(args[0]);
const ref = await load(args[1]);
const legacy = legacyDir ? await load(legacyDir) : null;
// 8.1 understood 0x031F; 8.4 adds FIDELITY (0x0400).
if (typeof neu.render_markdown !== 'function' || neu.render_features() !== 0x071f) {
    console.error('the new build has no render_markdown or an unexpected render_features()');
    process.exit(1);
}
// The reference's flag sets: none, each provider alone, each feature alone and
// together, and all of them.
const refFeatures = typeof ref.render_features === 'function' ? ref.render_features() >>> 0 : 0;
const flagSets = refFeatures
    ? [...new Set([0x0001, 0x0002, 0x0004, 0x0008, 0x0010, 0x001f, 0x0100, 0x0200, 0x0300, 0x0110, 0x011f, 0x021f, 0x031f]
        .map((f) => (f & refFeatures) >>> 0))]
    : [];

// Fixed vectors (§2.3, §10.1) and random inputs from Markdown syntax, entities,
// mentions, URLs, provider URLs, fences and payload fragments.
const fixed = [
    'Hello **bold** _it_ ~~del~~', 'para one\n\npara two', '```js\nfunction f() {\n    return 1;\n}\n```',
    'text\n```\ncode\n\n\n  more\n```', '    indented code', '`inline <b>code</b>`', 'a <b>bold</b> c',
    'x &lt;b&gt; y', 'see [docs](https://example.com) now', '[x](javascript:alert(1))',
    'go https://www.youtube.com/watch?v=dQw4w9WgXcQ now', 'see https://e.com/a). Next', '- a\n  - b\n    - c',
    '# Title', '![GIF](giphy|abc123)', 'text https://media.giphy.com/media/abc123/giphy.gif and https://e.com',
    '![x](https://e.com/a.png)', '| a | b |\n|---|---|\n| 1 | 2 |', '> [!NOTE]\n> hi',
    'a\\&lt;img src=x onerror=alert(1) https://e.com', 'a\\<img src=x onerror=alert(1) @bob',
    'x\\<img src=x onerror=alert(1)//@bob', '\\<svg onload=alert(1)\\> @bob',
    'https://e.com/"onmouseover=alert(1)', 'https://e.com/@bob', 'https://youtu.be/_bcdefghijk',
    'https://soundcloud.com/forss/flickermood', 'https://www.tiktok.com/@scout2015/video/6718335390845095173',
    '```py\n  x = 1\n\n  y = 2\n```', '~~~rust\nfn main() {}\n~~~', '```html\n<img src=x onerror=alert(1)>\n```',
    'a'.repeat(65536), Array.from({ length: 2000 }, (_, i) => `https://e.com/${i}`).join(' '),
];
const atoms = [
    'a', 'b', ' ', '\n', '@bob', '@x_1', 'https://e.com/', 'http://x.y/?a=1&b=2', '<', '>', '&', '"', "'", '\\',
    '\\<', '\\>', '\\&lt;', '\\&gt;', '&lt;', '&gt;', '&amp;', '&quot;', '&#039;', '&#60;', '*', '_', '~~', '`',
    '```', '> ', '- ', '1. ', '# ', '[', ']', '(', ')', '](', '![', 'giphy|abc',
    'https://media.giphy.com/media/Ab1/giphy.gif', 'img src=x onerror=alert(1)', '<b>', '</b>', '<img src=x>',
    'javascript:', '|', '\t', 'é', '🔗', '"onmouseover=x', '</code></pre>', 'mailto:', '#',
    'https://youtu.be/dQw4w9WgXcQ', 'https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=1m', 'https://vimeo.com/76979871',
    'https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=', 'https://soundcloud.com/a/sets/b',
    'https://giphy.com/gifs/x-Ab1', '\n```js\n', '\n```\n', '\n~~~\n', '    ', '/*', '"""', '${', '\r\n',
];
let seed = 0x2545f491;
const rnd = () => {
    seed ^= seed << 13; seed >>>= 0;
    seed ^= seed >>> 17;
    seed ^= seed << 5; seed >>>= 0;
    return seed / 0x100000000;
};
const inputs = [...fixed];
for (let i = 0; i < count; i++) {
    let s = '';
    const n = 1 + Math.floor(rnd() * 16);
    for (let j = 0; j < n; j++) s += atoms[Math.floor(rnd() * atoms.length)];
    inputs.push(s);
}

const unescape = (s) => s.replaceAll('&lt;', '<').replaceAll('&gt;', '>').replaceAll('&amp;', '&');
const reserved = ~neu.render_features() >>> 0;
let mismatches = 0;
let legacyDiffering = 0;
let legacyOther = 0;
const report = (what, input, a, b) => {
    if (mismatches++ < 5) console.error(`${what}\n  input: ${JSON.stringify(input)}\n  new:   ${a}\n  ref:   ${b}`);
};
for (const t of inputs) {
    const expected = ref.parse_markdown(t);
    const p = neu.parse_markdown(t);
    if (p !== expected) report('parse_markdown differs', t, p, expected);
    const r0 = neu.render_markdown(t, 0);
    if (r0 !== expected) report('render_markdown(t, 0) differs', t, r0, expected);
    const rr = neu.render_markdown(t, reserved);
    if (rr !== expected) report('render_markdown(t, reserved bits) differs', t, rr, expected);
    for (const flags of flagSets) {
        const want = ref.render_markdown(t, flags);
        const got = neu.render_markdown(t, flags);
        if (got !== want) report(`render_markdown(t, 0x${flags.toString(16)}) differs`, t, got, want);
    }
    if (legacy) {
        const l = legacy.parse_markdown(t);
        if (l !== p) {
            legacyDiffering++;
            if (unescape(l) !== unescape(p)) {
                legacyOther++;
                report('differs from the shipped binary beyond the R1 escaping', t, p, l);
            }
        }
    }
}
const summary = {
    inputs: inputs.length,
    parse_markdown_equal: mismatches === 0,
    render_markdown_0_equal: mismatches === 0,
    flag_sets_compared: flagSets.map((f) => `0x${f.toString(16).padStart(4, '0')}`),
    mismatches,
};
if (legacy) Object.assign(summary, { differ_from_shipped: legacyDiffering, differ_beyond_r1_escaping: legacyOther });
console.log(JSON.stringify(summary));
process.exit(mismatches === 0 ? 0 : 1);
