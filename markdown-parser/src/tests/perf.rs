/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! Size and time (`rich-content.md` §10.2). The bounds in milliseconds are
//! for the release `.wasm` and are checked by `scripts/check-time.mjs`; here,
//! in a test build, the rows must finish without a panic, their outputs keep
//! their properties, and pathological inputs scale linearly: four times the
//! input may take at most eight times as long (a quadratic path takes 16).

use std::time::{Duration, Instant};

use super::Checker;
use crate::highlight::highlight;
use crate::langs::LANGS;
use crate::{render_markdown, EMBEDS, FIDELITY, HIGHLIGHT, PREVIEW};

const ALL: u32 = EMBEDS | HIGHLIGHT;

/// The inputs of §10.2.
pub(crate) fn size_rows() -> Vec<(&'static str, String)> {
    vec![
        ("S1", "a".repeat(65_536)),
        ("S2", (0..2_000).map(|i| format!("https://e.com/{i}")).collect::<Vec<_>>().join(" ")),
        ("S3", vec!["@ab"; 5_000].join(" ")),
        ("S4", format!("{} x", ">".repeat(1_000))),
        ("S5", (0..1_000).map(|i| format!("{}- x", " ".repeat(i * 2))).collect::<Vec<_>>().join("\n")),
        ("S6", format!("```js\n{}```", "let a = 1; // c\n".repeat(5_000))),
        ("S7", "*a ".repeat(10_000)),
        ("S8", format!("{}x{}", "[".repeat(10_000), "]".repeat(10_000))),
        ("S9", vec!["https://youtu.be/dQw4w9WgXcQ"; 2_000].join(" ")),
        ("S10", format!("```js\n{}\n```", "1 ".repeat(4_095))),
        ("S11", format!("```py\n{}\n```", "\"".repeat(8_191))),
        ("S12", format!("```rust\n{}```", rust_lines(400))),
    ]
}

/// Typical Rust, 400 lines of 20 bytes on average, so that the block stays
/// within the 8 KiB limit and is highlighted.
fn rust_lines(n: usize) -> String {
    const LINES: &[&str] = &[
        "/// Sums the items.",
        "#[derive(Debug)]",
        "fn total(v: &[u64])",
        "    -> u64 {",
        "    let mut s = 0x10;",
        "    for x in v {",
        "        s += x * 2;",
        "    }",
        "    if s > 1_000 {",
        "        return 0;",
        "    }",
        "    let c = 'a';",
        "    let t = \"tot\";",
        "    println!(\"{s}\");",
        "    s // done",
        "}",
    ];
    (0..n).map(|i| format!("{}\n", LINES[i % LINES.len()])).collect()
}

#[test]
fn size_rows_finish_and_keep_their_properties() {
    let checker = Checker::new();
    for (row, input) in size_rows() {
        for flags in [0, ALL, ALL | PREVIEW, u32::MAX] {
            let out = render_markdown(&input, flags);
            let placeholders = checker.check(row, &out);
            match row {
                "S9" if flags & PREVIEW == 0 && flags & EMBEDS != 0 => assert_eq!(placeholders, 3),
                "S6" if flags & HIGHLIGHT != 0 => assert!(!out.contains("qlc-"), "S6 is over the limits"),
                "S10" | "S11" | "S12" if flags & HIGHLIGHT != 0 && flags & PREVIEW == 0 => {
                    if row == "S12" {
                        assert!(input.len() <= 8 * 1024 + 13, "S12: {} bytes", input.len());
                    }
                    assert!(out.contains("qlc-"), "{row} is highlighted");
                    let ratio = out.len() as f64 / input.len() as f64;
                    assert!(ratio <= 16.0, "{row}: ratio {ratio}");
                }
                _ => {}
            }
        }
    }
}

/// The shortest of three runs.
fn time(f: &dyn Fn()) -> Duration {
    (0..3)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed()
        })
        .min()
        .unwrap()
}

/// Asserts that `make(4n)` takes at most eight times as long as `make(n)`.
fn assert_linear(name: &str, n: usize, make: &dyn Fn(usize) -> String, run: &dyn Fn(&str)) {
    let small = make(n);
    let large = make(4 * n);
    let t1 = time(&|| run(&small));
    let t4 = time(&|| run(&large));
    // Below a millisecond the clock and allocator dominate.
    let t1 = t1.max(Duration::from_millis(1));
    let ratio = t4.as_secs_f64() / t1.as_secs_f64();
    assert!(ratio <= 8.0, "{name}: {t1:?} for {} bytes, {t4:?} for {} bytes", small.len(), large.len());
}

/// pulldown-cmark fills every short row of a table with empty cells up to the
/// header's columns (up to 2^18 of them), so a few typed bytes could ask for
/// thousands of cells. With FIDELITY the filled cells are left out: the output
/// grows with the input.
#[test]
fn short_table_rows_are_not_filled() {
    let input = format!("{}|\n{}|\n{}", "|a".repeat(2_000), "|-".repeat(2_000), "x\n".repeat(2_000));
    let out = render_markdown(&input, FIDELITY);
    assert!(out.len() < 20 * input.len(), "{} bytes for {} bytes", out.len(), input.len());
    assert!(!out.contains("<td></td>"), "{out}");
    Checker::new().check("short rows", &out);
    // Typed empty cells stay, wherever they are.
    assert_eq!(
        render_markdown("| a | b | c |\n|---|---|---|\n| | x ||\n|y\n", FIDELITY),
        concat!(
            r#"<div class="ql-table"><table><thead><tr><th>a</th><th>b</th><th>c</th></tr></thead>"#,
            r#"<tbody><tr><td></td><td>x</td><td></td></tr><tr><td>y</td></tr></tbody></table></div>"#
        )
    );
}

#[test]
fn pathological_inputs_take_linear_time() {
    let render = |flags: u32| move |s: &str| {
        render_markdown(s, flags);
    };
    let rows: &[(&str, u32, fn(usize) -> String)] = &[
        // No GIF and no mention among many URLs: each pattern is searched
        // once, not once per URL.
        ("urls", ALL, |n| "https://e.com/x ".repeat(n)),
        ("mentions", ALL, |n| "@a ".repeat(n)),
        ("provider urls", ALL, |n| "https://youtu.be/dQw4w9WgXcQ ".repeat(n)),
        ("preview urls", ALL | PREVIEW, |n| "https://vimeo.com/1 ".repeat(n)),
        ("gif urls", ALL, |n| "https://giphy.com/gifs/a-B1 x ".repeat(n)),
        ("broken urls", ALL, |n| "https://youtu.be/dQw4w9WgXcQ%22).".repeat(n)),
        ("at signs", ALL, |n| "@".repeat(n * 8)),
        ("long word", ALL, |n| "a".repeat(n * 16)),
        ("fences", ALL, |n| "```js\n/* x \" ' `\n```\n".repeat(n)),
        ("open fences", ALL, |n| "```\n".repeat(n)),
        ("quotes", ALL, |n| format!("{} x", ">".repeat(n * 4))),
        ("brackets", ALL, |n| format!("{}x{}", "[".repeat(n * 2), "]".repeat(n * 2))),
        // FIDELITY (task 8.4): the containers it writes, nested and repeated.
        ("fidelity quotes", ALL | FIDELITY, |n| format!("{} x", ">".repeat(n * 4))),
        ("fidelity lists", ALL | FIDELITY, |n| (0..n / 8).map(|i| format!("{}- x\n", "  ".repeat(i % 64))).collect()),
        ("quote lists", ALL | FIDELITY, |n| format!("{}x", "> - ".repeat(n))),
        ("table rows", ALL | FIDELITY, |n| format!("| a | b |\n|---|---|\n{}", "| x | @a https://e.com |\n".repeat(n / 4))),
        ("table columns", ALL | FIDELITY, |n| format!("{}|\n{}|\n|x\n", "| a ".repeat(n), "|---".repeat(n))),
        ("task lists", ALL | FIDELITY, |n| "- [x] a\n".repeat(n)),
        ("callouts", ALL | FIDELITY, |n| "> [!NOTE]\n> a\n\n".repeat(n)),
        ("footnotes", ALL | FIDELITY, |n| format!("{}\n\n{}", "a[^1] ".repeat(n), "[^1]: b\n".repeat(n / 4))),
        ("typed tags", ALL | FIDELITY, |n| "<b>&lt;i&gt;</b> ".repeat(n)),
        ("html blocks", ALL | FIDELITY, |n| "<div>\n<b>x</b>\n</div>\n\n".repeat(n / 4)),
        ("entities", ALL | FIDELITY, |n| "&amp;lt;&#60;&#x3C; ".repeat(n)),
        ("soft breaks", ALL | FIDELITY, |n| "a\n".repeat(n * 2)),
    ];
    for &(name, flags, make) in rows {
        assert_linear(name, 2_000, &make, &render(flags));
    }
}

#[test]
fn the_highlighter_takes_linear_time_without_its_limits() {
    // Adversarial fragments for every language, beyond the 8 KiB limit, to
    // check the lexer itself: unclosed strings and comments, escapes, raw
    // string openers, char literals, sigils, tags and keys.
    const ATOMS: &[&str] = &[
        "\"", "'", "`", "\\", "/*", "*/", "//", "#", "--", "<!--", "<", ">", "</", "<a ", "=",
        "r#", "r##\"", "b'", "'\\", "'a", "$", "${", "@", "@@", ":", "x:", "- ", "\n", " ",
        "0x", "1.", ".5", "e", "'''", "\"\"\"", "?>", "<?php", "#[", "!", "+", "@@ ", "~", "ab",
    ];
    for lang in LANGS {
        let make = |n: usize| -> String {
            let mut seed = 0x9e37_79b9_7f4a_7c15u64;
            let mut s = String::new();
            while s.len() < n * 8 {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                s.push_str(ATOMS[(seed % ATOMS.len() as u64) as usize]);
            }
            s
        };
        let run = |code: &str| {
            let mut out = String::new();
            highlight(lang, code, &mut out);
        };
        assert_linear(lang.name, 4_000, &make, &run);
        // Repetitions of each atom alone (the longest runs of one token).
        for atom in ATOMS {
            let make = |n: usize| atom.repeat(n * 4);
            assert_linear(lang.name, 4_000, &make, &run);
        }
    }
}
