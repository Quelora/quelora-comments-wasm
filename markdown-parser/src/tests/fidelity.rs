/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! `FIDELITY` (task 8.4, `rich-content.md` §13): findings R4, R5, R6 and R11,
//! and the XSS vectors F1 to F30 of §13.6.

use super::{random_inputs, Checker, FLAG_SETS};
use crate::{parse_markdown, render_markdown, EMBEDS, FIDELITY, HIGHLIGHT, PREVIEW};

const F: u32 = FIDELITY;
const LINK: &str = r#"class="ql-link-external ql-link-text" target="_blank" rel="noopener noreferrer""#;
const BOB: &str = r##"<a href="#mention:bob" data-callback="mention:bob">@bob</a>"##;

fn link(href: &str, text: &str) -> String {
    format!(r#"<a href="{href}" {LINK}>{text}</a>"#)
}

/// Every flag set that holds `FIDELITY`.
fn fidelity_sets() -> impl Iterator<Item = u32> {
    FLAG_SETS.iter().copied().filter(|f| f & FIDELITY != 0)
}

// ── R4: what was typed is shown as text ─────────────────────────────────────

#[test]
fn r4_entities_show_as_typed() {
    assert_eq!(render_markdown("x &lt;b&gt; y", F), "<p>x &amp;lt;b&amp;gt; y</p>");
    assert_eq!(render_markdown("&amp; &quot; &#039; &#60; &#x3C; &copy;", F), "<p>&amp;amp; &amp;quot; &amp;#039; &amp;#60; &amp;#x3C; &amp;copy;</p>");
    // Double-encoded: one more `&amp;`, shown as typed.
    assert_eq!(render_markdown("&amp;lt;b&amp;gt;", F), "<p>&amp;amp;lt;b&amp;amp;gt;</p>");
    // Not an entity: a bare `&` is text as before.
    assert_eq!(render_markdown("a & b &c d", F), "<p>a &amp; b &amp;c d</p>");
    // In code, as CommonMark has it: never decoded.
    assert_eq!(render_markdown("`&lt;b&gt;`", F), "<p><code>&amp;lt;b&amp;gt;</code></p>");
    assert_eq!(render_markdown("```\n&lt;b&gt;\n```", F), "<pre><code>&amp;lt;b&amp;gt;\n</code></pre>");
    // In the text of a link, beside a mention, in emphasis and in a table.
    assert_eq!(
        render_markdown("[a &lt;b&gt;](https://e.com)", F),
        format!("<p>{}</p>", link("https://e.com", "a &amp;lt;b&amp;gt;"))
    );
    assert_eq!(render_markdown("@bob &lt;img&gt;", F), format!("<p>{BOB} &amp;lt;img&amp;gt;</p>"));
    assert_eq!(render_markdown("*&lt;i&gt;*", F), "<p><em>&amp;lt;i&amp;gt;</em></p>");
    assert!(render_markdown("| a |\n|---|\n| &lt;b&gt; |", F).contains("<td>&amp;lt;b&amp;gt;</td>"));
    // A backslash escape still works as Markdown has it.
    assert_eq!(render_markdown(r"\*a\* \&lt;", F), "<p>*a* &amp;lt;</p>");
}

#[test]
fn r4_typed_tags_show_as_text() {
    assert_eq!(render_markdown("a <b>bold</b> c", F), "<p>a &lt;b&gt;bold&lt;/b&gt; c</p>");
    assert_eq!(render_markdown("<span>x</span>", F), "<p>&lt;span&gt;x&lt;/span&gt;</p>");
    // An HTML block: one paragraph, its lines kept.
    assert_eq!(
        render_markdown("<div>\nhi <b>x</b>\n</div>", F),
        "<p>&lt;div&gt;<br />\nhi &lt;b&gt;x&lt;/b&gt;<br />\n&lt;/div&gt;</p>"
    );
    assert_eq!(render_markdown("<!-- c -->", F), "<p>&lt;!-- c --&gt;</p>");
    // A typed tag is one piece of text: the URL in it is no link; the
    // mention between two tags is a mention.
    assert_eq!(
        render_markdown(r#"x <a href="https://e.com">@bob</a>"#, F),
        format!(r#"<p>x &lt;a href="https://e.com"&gt;{BOB}&lt;/a&gt;</p>"#)
    );
    // Without FIDELITY both are removed, as before.
    assert_eq!(parse_markdown("a <b>bold</b> c"), "<p>a bold c</p>");
    assert_eq!(parse_markdown("x &lt;b&gt; y"), "<p>x  y</p>");
}

// ── R5: lines, paragraphs, breaks, indented code, nested lists ──────────────

#[test]
fn r5_lines_and_paragraphs() {
    assert_eq!(render_markdown("para one\n\npara two", F), "<p>para one</p>\n<p>para two</p>");
    // A typed line break is a line break; two trailing spaces too.
    assert_eq!(
        render_markdown("one  \ntwo\nthree", F),
        "<p>one<br />\ntwo<br />\nthree</p>"
    );
    assert_eq!(render_markdown("one\r\ntwo", F), "<p>one<br />\ntwo</p>");
    assert_eq!(render_markdown("    indented code\n      kept\n", F), "<pre><code>indented code\n  kept\n</code></pre>");
    assert_eq!(
        render_markdown("```js\nfunction f() {\n    return 1;\n\n}\n```", F),
        "<pre><code class=\"language-js\">function f() {\n    return 1;\n\n}\n</code></pre>"
    );
    // Code is code: no link, no mention, no GIF.
    assert_eq!(
        render_markdown("```\n@bob https://e.com https://media.giphy.com/media/Ab1/giphy.gif\n```", F),
        "<pre><code>@bob https://e.com https://media.giphy.com/media/Ab1/giphy.gif\n</code></pre>"
    );
    // With HIGHLIGHT the block is highlighted with its whitespace.
    let out = render_markdown("```js\nif (a) {\n\n    b();\n}\n```", F | HIGHLIGHT);
    assert!(out.starts_with(r#"<pre class="ql-code" dir="ltr" tabindex="0" data-lang="JavaScript"><code class="language-javascript">"#), "{out}");
    assert!(out.contains("{\n\n    b();\n}"), "{out}");
    let out = render_markdown("    x = 1", F | HIGHLIGHT);
    assert_eq!(out, "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\"><code>x = 1</code></pre>");
}

#[test]
fn r5_lists_nest() {
    assert_eq!(
        render_markdown("- a\n  - b\n    - c", F),
        "<ul>\n<li>a<ul>\n<li>b<ul>\n<li>c</li>\n</ul>\n</li>\n</ul>\n</li>\n</ul>"
    );
    assert_eq!(render_markdown("1. a\n2. b", F), "<ol>\n<li>a</li>\n<li>b</li>\n</ol>");
    assert_eq!(render_markdown("3. a\n4. b", F), "<ol start=\"3\">\n<li>a</li>\n<li>b</li>\n</ol>");
    assert_eq!(render_markdown("0. a", F), "<ol start=\"0\">\n<li>a</li>\n</ol>");
    assert_eq!(render_markdown("1. a\n\n   b", F), "<ol>\n<li>\n<p>a</p>\n<p>b</p>\n</li>\n</ol>");
    // Deeper than five levels: lines of the fifth level's item.
    let deep: String = (0..8).map(|i| format!("{}- {}\n", "  ".repeat(i), (b'a' + i as u8) as char)).collect();
    let out = render_markdown(&deep, F);
    assert_eq!(out.matches("<ul>").count(), 5, "{out}");
    assert_eq!(out.matches("</ul>").count(), 5, "{out}");
    assert!(out.contains("<li>e<br />f<br />g<br />h</li>"), "{out}");
}

#[test]
fn quotes_nest_up_to_five_levels() {
    assert_eq!(render_markdown("> a\n>> b", F), "<blockquote class=\"ql-quote\">\n<p>a</p>\n<blockquote class=\"ql-quote\">\n<p>b</p>\n</blockquote>\n</blockquote>");
    let out = render_markdown(&format!("{} x", ">".repeat(1_000)), F);
    assert_eq!(out.matches("<blockquote").count(), 5, "{out}");
    assert_eq!(out.matches("</blockquote>").count(), 5, "{out}");
}

// ── R6: one link with its own text ───────────────────────────────────────────

#[test]
fn r6_links_show_their_text() {
    assert_eq!(
        render_markdown("see [docs](https://example.com) now", F),
        format!("<p>see {} now</p>", link("https://example.com", "docs"))
    );
    assert_eq!(render_markdown("<https://e.com/a>", F), format!("<p>{}</p>", link("https://e.com/a", "https://e.com/a")));
    assert_eq!(render_markdown("<a@b.co>", F), format!("<p>{}</p>", link("mailto:a@b.co", "a@b.co")));
    assert_eq!(
        render_markdown("go https://e.com/?a=1&b=2 now", F),
        format!("<p>go {} now</p>", link("https://e.com/?a=1&amp;b=2", "https://e.com/?a=1&amp;b=2"))
    );
    assert_eq!(
        render_markdown(r#"[x](https://e.com "a title")"#, F),
        format!(r#"<p><a href="https://e.com" {LINK} title="a title">x</a></p>"#)
    );
    assert_eq!(render_markdown("[x](javascript:alert(1))", F), format!("<p>{}</p>", link("#unsafe-link-blocked", "x")));
    // A URL that runs into a mention is one link (as with an embed flag).
    assert_eq!(
        render_markdown("https://e.com/@bob x", F),
        format!("<p>{} x</p>", link("https://e.com/@bob", "https://e.com/@bob"))
    );
    // The legacy label is unchanged without FIDELITY.
    assert!(parse_markdown("[docs](https://e.com)").contains("🔗 Open Linkdocs</a>"));
}

#[test]
fn embeds_and_previews_keep_their_markup() {
    let yt = "https://youtu.be/dQw4w9WgXcQ";
    let with = render_markdown(&format!("a {yt} b"), F | EMBEDS);
    let without = render_markdown(&format!("a {yt} b"), EMBEDS);
    assert_eq!(with, without);
    assert_eq!(render_markdown(yt, F | EMBEDS | PREVIEW), render_markdown(yt, EMBEDS | PREVIEW));
    // Quotes and table cells get links, not players.
    assert_eq!(
        render_markdown(&format!("> {yt}"), F | EMBEDS),
        format!("<blockquote class=\"ql-quote\">\n<p>{}</p>\n</blockquote>", link(yt, yt))
    );
    let table = render_markdown(&format!("| v |\n|---|\n| {yt} |"), F | EMBEDS);
    assert!(table.contains(&format!("<td>{}</td>", link(yt, yt))), "{table}");
    // GIFs as before, with the text around them kept.
    assert_eq!(
        render_markdown("a https://giphy.com/gifs/x-Ab1 b", F),
        r#"<p>a <div class="gif-container"><img src="https://media.giphy.com/media/Ab1/giphy.gif" alt="GIF" loading="lazy" style="max-width: 100%; height: auto; display: block; border-radius: 8px;" /></div> b</p>"#
    );
    assert_eq!(render_markdown("![GIF](giphy|abc123)", F), parse_markdown("![GIF](giphy|abc123)"));
}

// ── R11: tables, task lists, callouts, footnotes ─────────────────────────────

#[test]
fn r11_tables() {
    assert_eq!(
        render_markdown("| a | b | c |\n|:--|:-:|--:|\n| 1 | 2 | 3 |", F),
        concat!(
            r#"<div class="ql-table"><table><thead><tr><th class="ql-align-left">a</th><th class="ql-align-center">b</th><th class="ql-align-right">c</th></tr></thead>"#,
            r#"<tbody><tr><td class="ql-align-left">1</td><td class="ql-align-center">2</td><td class="ql-align-right">3</td></tr></tbody></table></div>"#
        )
    );
    assert_eq!(
        render_markdown("| a |\n|---|", F),
        r#"<div class="ql-table"><table><thead><tr><th>a</th></tr></thead></table></div>"#
    );
    // Cells hold inline Markdown, links and mentions; `\|` is a pipe.
    let out = render_markdown("| x | y |\n|---|---|\n| **b** @bob | a\\|b https://e.com |", F);
    assert!(out.contains(&format!("<td><strong>b</strong> {BOB}</td><td>a|b {}</td>", link("https://e.com", "https://e.com"))), "{out}");
    // Without FIDELITY the table stays text, as before.
    assert_eq!(parse_markdown("| a |\n|---|\n| 1 |"), "<p>| a |\n|---|\n| 1 |</p>");
}

#[test]
fn r11_task_lists() {
    assert_eq!(
        render_markdown("- [ ] todo\n- [x] done\n- [X] also", F),
        concat!(
            "<ul>\n<li><input type=\"checkbox\" disabled=\"\">todo</li>\n",
            "<li><input type=\"checkbox\" checked=\"\" disabled=\"\">done</li>\n",
            "<li><input type=\"checkbox\" checked=\"\" disabled=\"\">also</li>\n</ul>"
        )
    );
    assert_eq!(render_markdown("[ ] not in a list", F), "<p>[ ] not in a list</p>");
}

#[test]
fn r11_callouts() {
    for (marker, kind) in [("NOTE", "note"), ("TIP", "tip"), ("IMPORTANT", "important"), ("WARNING", "warning"), ("CAUTION", "caution")] {
        assert_eq!(
            render_markdown(&format!("> [!{marker}]\n> hi"), F),
            format!(r#"<blockquote class="ql-quote ql-callout" data-callout="{kind}"><p class="ql-callout__title"></p>{}"#, "\n<p>hi</p>\n</blockquote>")
        );
    }
    // Any other marker is the text of a plain quote.
    assert_eq!(render_markdown("> [!OTHER]\n> hi", F), "<blockquote class=\"ql-quote\">\n<p>[!OTHER]<br />\nhi</p>\n</blockquote>");
    // Without FIDELITY the marker still disappears (R11, unchanged).
    assert_eq!(parse_markdown("> [!NOTE]\n> hi"), "<blockquote class=\"ql-quote\">\n<p>hi</p>\n</blockquote>");
}

#[test]
fn r11_footnotes_have_no_ids_or_links() {
    assert_eq!(
        render_markdown("text[^1] and [^x]\n\n[^1]: a **note**", F),
        concat!(
            "<p>text<sup class=\"ql-footnote-ref\">1</sup> and [^x]</p>\n",
            "<div class=\"ql-footnote\"><sup class=\"ql-footnote__label\">1</sup>\n<p>a <strong>note</strong></p>\n</div>"
        )
    );
    let out = render_markdown("a[^\"><img src=x onerror=alert(1)>]\n\n[^\"><img src=x onerror=alert(1)>]: b", F);
    assert!(!out.contains(" id=") && !out.contains("<img"), "{out}");
}

// ── XSS vectors (§13.6) ──────────────────────────────────────────────────────

/// F1 to F30: every one, with every flag set holding FIDELITY, must be safe
/// (only the parser's tags) and hold none of the payload's elements or
/// attributes as markup.
const VECTORS: &[&str] = &[
    // F1–F4: R1 and the text paths.
    r"a\&lt;img src=x onerror=alert(1) https://e.com",
    r"a\&lt;img src=x onerror=alert(1)&gt; @bob",
    "a&lt;img src=x onerror=alert(1)&gt; https://e.com @bob",
    "&lt;script&gt;alert(1)&lt;/script&gt;",
    // F5–F8: double-encoded and numeric entities.
    "&amp;lt;img src=x onerror=alert(1)&amp;gt;",
    "&#60;img src=x onerror=alert(1)&#62; &#x3C;svg onload=alert(1)&#x3E;",
    "&amp;#60;script&amp;#62;",
    "\\&amp;lt;img src=x onerror=alert(1)&amp;gt; @bob",
    // F9–F14: typed tags, inline and as blocks, in every container.
    "a <img src=x onerror=alert(1)> b",
    "<script>alert(1)</script>",
    "<div onclick=\"alert(1)\">\n<img src=x onerror=alert(1)>\n</div>",
    "> <img src=x onerror=alert(1)>\n> - <svg onload=alert(1)>",
    "| <img src=x onerror=alert(1)> |\n|---|\n| <script>x</script> |",
    "- [ ] <img src=x onerror=alert(1)>\n- [x] &lt;img src=x onerror=alert(1)&gt;",
    // F15–F20: entities and payloads inside links, mentions and code.
    "[&lt;img src=x onerror=alert(1)&gt;](https://e.com)",
    "[x](&#106;avascript:alert(1)) [y](java&#x09;script:alert(1)) [z](&#x6A;avascript&#x3A;alert(1))",
    "[x](https://e.com/&quot;onmouseover=&quot;alert(1))",
    "@bob&lt;img src=x onerror=alert(1)&gt;",
    "`&lt;img src=x onerror=alert(1)&gt;` `<img src=x onerror=alert(1)>`",
    "```html\n&lt;img src=x onerror=alert(1)&gt;\n<img src=x onerror=alert(1)>\n```",
    // F21–F26: attribute-breaking quotes in every attribute the parser writes.
    r#"https://e.com/"onmouseover="alert(1)"#,
    r#"https://e.com/'onmouseover='alert(1)"#,
    r#"[x](https://e.com "a&quot; onmouseover=&quot;alert(1)")"#,
    r#"[x](<https://e.com/" onmouseover="alert(1)>)"#,
    r#"<https://e.com/"onmouseover="alert(1)>"#,
    r#"[x](<#" onmouseover="alert(1)>)"#,
    // F27–F30: the new containers' own inputs.
    "> [!NOTE]\n> <img src=x onerror=alert(1)> &lt;b&gt;",
    "a[^1]\n\n[^1]: <img src=x onerror=alert(1)> &lt;svg onload=alert(1)&gt;",
    "| a |\n|:-:|\n| [x](javascript:alert(1)) |",
    "1. https://youtu.be/dQw4w9WgXcQ\"onload=\"alert(1)\n   - &lt;iframe src=javascript:alert(1)&gt;",
];

#[test]
fn xss_vectors_are_text() {
    let checker = Checker::new();
    for input in VECTORS {
        for flags in fidelity_sets() {
            let out = render_markdown(input, flags);
            checker.check(input, &out);
            // The checker allows only the parser's own tags, so a payload's
            // attributes can only be text; its tags must not be there at all.
            for bad in ["<img src=x", "<script", "<svg", "<iframe", "<div onclick", "href=\"javascript:", "href=\"java"] {
                assert!(!out.contains(bad), "{bad} in {out}\ninput: {input:?}");
            }
        }
    }
    // R1 as the member typed it: the backslash escape and the entity as text.
    assert_eq!(
        render_markdown(VECTORS[0], F),
        format!("<p>a&amp;lt;img src=x onerror=alert(1) {}</p>", link("https://e.com", "https://e.com"))
    );
    // Quotes stay inside the attribute that holds them.
    assert_eq!(
        render_markdown(VECTORS[20], F),
        format!("<p>{}</p>", link("https://e.com/&quot;onmouseover=&quot;alert(1)", "https://e.com/\"onmouseover=\"alert(1)"))
    );
    assert_eq!(
        render_markdown(VECTORS[22], F),
        format!(r#"<p><a href="https://e.com" {LINK} title="a&quot; onmouseover=&quot;alert(1)">x</a></p>"#)
    );
    // Entity-encoded schemes are decoded, then blocked.
    assert_eq!(render_markdown(VECTORS[15], F).matches("href=\"#unsafe-link-blocked\"").count(), 3);
}

/// Random inputs built from Markdown syntax this flag turns on, with payloads.
fn fidelity_inputs(count: usize, seed: u64) -> Vec<String> {
    const ATOMS: &[&str] = &[
        "a", " ", "\n", "\n\n", "  \n", "@bob", "https://e.com/", "https://youtu.be/dQw4w9WgXcQ", "<", ">", "&",
        "\"", "'", "\\", "&lt;", "&gt;", "&amp;", "&quot;", "&#60;", "&#x3C;", "&amp;lt;", "<b>", "</b>",
        "<img src=x onerror=1>", "<div>", "\n<div>\n", "<!--", "-->", "<https://e.com/\">", "| a ", "|", "\n|---|---|\n",
        "|:-:", "\\|", "- ", "  - ", "    - ", "1. ", "3. ", "- [ ] ", "- [x] ", "> ", ">> ", "> [!NOTE]\n",
        "> [!WARNING]\n> ", "[^1]", "\n[^1]: ", "[^\"x]", "[", "]", "(", ")", "](", "[x](", "javascript:",
        "\"onmouseover=x", "```", "\n```js\n", "\n```\n", "    ", "`", "*", "_", "~~", "#", "# ", "---\n",
        "![GIF](giphy|abc)", "https://giphy.com/gifs/x-Ab1", "\r\n", "\t", "é", "🔗",
    ];
    let mut seed = seed;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    (0..count)
        .map(|_| {
            let n = 1 + (next() % 20) as usize;
            (0..n).map(|_| ATOMS[(next() % ATOMS.len() as u64) as usize]).collect()
        })
        .collect()
}

/// The safety property of §10.1 over random inputs, with every flag set that
/// holds FIDELITY; and no output is more than five lists or quotes deep.
#[test]
fn random_inputs_with_fidelity_produce_only_parser_markup() {
    let checker = Checker::new();
    let mut inputs = fidelity_inputs(20_000, 0x0008_4f1d_e117_0004);
    inputs.extend(random_inputs(5_000, 0x0008_4f1d_e117_0005));
    let mut seen = [0usize; 5]; // tables, task lists, callouts, footnotes, nesting
    for input in &inputs {
        for flags in fidelity_sets() {
            let out = render_markdown(input, flags);
            checker.check(input, &out);
            assert!(nesting(&out) <= 5, "input: {input:?}\noutput: {out}");
        }
        let out = render_markdown(input, F);
        for (i, mark) in ["<table>", "<input ", "ql-callout", "ql-footnote"].iter().enumerate() {
            seen[i] += usize::from(out.contains(mark));
        }
        seen[4] += usize::from(nesting(&out) >= 3);
    }
    // The generator does reach the new markup.
    assert!(seen.iter().all(|&n| n > 20), "{seen:?}");
}

/// The deepest nesting of lists and quotes in an output.
fn nesting(out: &str) -> usize {
    let (mut depth, mut max) = (0usize, 0usize);
    let mut i = 0;
    while let Some(off) = out[i..].find('<') {
        let rest = &out[i + off..];
        if rest.starts_with("<ul>") || rest.starts_with("<ol") || rest.starts_with("<blockquote") {
            depth += 1;
            max = max.max(depth);
        } else if rest.starts_with("</ul>") || rest.starts_with("</ol>") || rest.starts_with("</blockquote>") {
            depth = depth.saturating_sub(1);
        }
        i += off + 1;
    }
    max
}
