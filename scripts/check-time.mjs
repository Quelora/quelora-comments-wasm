// Quelora — quelora-comments-wasm
// Copyright (C) 2026 Germán Zelaya — https://quelora.org
// SPDX-License-Identifier: MIT
//
// This file is part of Quelora. See the LICENSE file for terms.
//
// The size and time rows of rich-content.md §10.2 on a built parser: each
// input with flags 0 and with every flag (embeds and HIGHLIGHT, then PREVIEW
// too), each also with FIDELITY (8.4, §13.7, which adds rows S13 to S18); the
// best of three runs after a warm-up must stay within the row's bound, and
// the outputs keep their properties.
//
// Usage: node scripts/check-time.mjs <pkg dir>

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const dir = process.argv[2];
if (!dir) {
    console.error('usage: node scripts/check-time.mjs <pkg dir>');
    process.exit(2);
}
const m = await import(pathToFileURL(path.resolve(dir, 'quelora_markdown_parser.js')).href);
m.initSync({ module: fs.readFileSync(path.resolve(dir, 'quelora_markdown_parser_bg.wasm')) });

const RUST = [
    '/// Sums the items.', '#[derive(Debug)]', 'fn total(v: &[u64])', '    -> u64 {', '    let mut s = 0x10;',
    '    for x in v {', '        s += x * 2;', '    }', '    if s > 1_000 {', '        return 0;', '    }',
    "    let c = 'a';", '    let t = "tot";', '    println!("{s}");', '    s // done', '}',
];
const rows = [
    ['S1', 'a'.repeat(65536), 100],
    ['S2', Array.from({ length: 2000 }, (_, i) => `https://e.com/${i}`).join(' '), 100],
    ['S3', Array(5000).fill('@ab').join(' '), 120],
    ['S4', '>'.repeat(1000) + ' x', 10],
    ['S5', Array.from({ length: 1000 }, (_, i) => ' '.repeat(i * 2) + '- x').join('\n'), 60],
    ['S6', '```js\n' + 'let a = 1; // c\n'.repeat(5000) + '```', 100],
    ['S7', '*a '.repeat(10000), 80],
    ['S8', '['.repeat(10000) + 'x' + ']'.repeat(10000), 60],
    ['S9', Array(2000).fill('https://youtu.be/dQw4w9WgXcQ').join(' '), 100],
    ['S10', '```js\n' + '1 '.repeat(4095) + '\n```', 50],
    ['S11', '```py\n' + '"'.repeat(8191) + '\n```', 50],
    ['S12', '```rust\n' + Array.from({ length: 400 }, (_, i) => RUST[i % RUST.length] + '\n').join('') + '```', 50],
    // FIDELITY (8.4): tables, task lists, line breaks, typed tags and entities, nesting, HTML blocks.
    ['S13', '|a'.repeat(2000) + '|\n' + '|-'.repeat(2000) + '|\n' + 'x\n'.repeat(2000), 100],
    ['S14', '- [x] a\n'.repeat(5000), 100],
    ['S15', 'a\n'.repeat(20000), 100],
    ['S16', '<b>&lt;i&gt;</b> '.repeat(5000), 100],
    ['S17', '> - '.repeat(5000) + 'x', 60],
    ['S18', '<div>\n<b>x</b>\n</div>\n\n'.repeat(2000), 100],
];
const FLAGS = [0, 0x011f, 0x031f, 0x0400, 0x051f, 0x071f];

const best = (f) => {
    f();
    let min = Infinity;
    for (let i = 0; i < 3; i++) {
        const t = performance.now();
        f();
        min = Math.min(min, performance.now() - t);
    }
    return min;
};

let failed = 0;
console.log('row  flags   input B   output B   ms (best of 3)  bound');
for (const [row, input, bound] of rows) {
    for (const flags of FLAGS) {
        let out = '';
        const ms = best(() => { out = m.render_markdown(input, flags); });
        const problems = [];
        if (ms > bound) problems.push('over the bound');
        const highlighting = (flags & 0x100) && !(flags & 0x200);
        if (row === 'S9' && (flags === 0x011f || flags === 0x051f) && (out.match(/<template /g) || []).length !== 3) problems.push('not three placeholders');
        if (row === 'S6' && highlighting && out.includes('qlc-')) problems.push('highlighted over the limits');
        if (['S10', 'S11', 'S12'].includes(row) && highlighting) {
            if (!out.includes('qlc-')) problems.push('not highlighted');
            if (out.length / input.length > 16) problems.push(`ratio ${(out.length / input.length).toFixed(1)}`);
        }
        failed += problems.length ? 1 : 0;
        console.log(
            `${row.padEnd(4)} 0x${flags.toString(16).padStart(4, '0')} ${String(input.length).padStart(9)} ${String(out.length).padStart(10)} ${ms.toFixed(1).padStart(16)} ${String(bound).padStart(6)}  ${problems.join(', ') || 'ok'}`,
        );
    }
}
process.exit(failed ? 1 : 0);
