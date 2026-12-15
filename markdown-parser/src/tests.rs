/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

use super::{parse_markdown, render_features, render_markdown};
use super::{EMBEDS, EMBED_TIKTOK, FIDELITY, HIGHLIGHT, PREVIEW};
use regex_lite::Regex;

mod embeds;
mod fidelity;
mod golden;
mod highlight;
mod perf;
mod regression;
mod vectors;

const LINK_OPEN: &str =
    r#"class="ql-link-external" target="_blank" rel="noopener noreferrer">🔗 Open Link</a>"#;

/// Every flag combination worth checking: none, each feature alone, all of
/// them, and every bit (reserved ones included).
pub(crate) const FLAG_SETS: &[u32] = &[
    0,
    EMBEDS,
    HIGHLIGHT,
    PREVIEW,
    EMBEDS | HIGHLIGHT,
    EMBEDS | PREVIEW,
    EMBEDS | HIGHLIGHT | PREVIEW,
    EMBED_TIKTOK | HIGHLIGHT,
    FIDELITY,
    FIDELITY | EMBEDS,
    FIDELITY | HIGHLIGHT,
    FIDELITY | PREVIEW,
    FIDELITY | EMBEDS | HIGHLIGHT,
    FIDELITY | EMBEDS | HIGHLIGHT | PREVIEW,
    u32::MAX,
];

/// For each provider: its `data-embed` key, the hosts its canonical link may
/// use, and the one host its player may load from (§4.3).
const PROVIDER_HOSTS: &[(&str, &[&str], &str)] = &[
    ("youtube", &["www.youtube.com"], "www.youtube-nocookie.com"),
    ("vimeo", &["vimeo.com"], "player.vimeo.com"),
    ("spotify", &["open.spotify.com"], "open.spotify.com"),
    ("soundcloud", &["soundcloud.com"], "w.soundcloud.com"),
    ("tiktok", &["www.tiktok.com"], "www.tiktok.com"),
];

fn provider_hosts(key: &str) -> (&'static [&'static str], &'static str) {
    let (_, links, player) = PROVIDER_HOSTS.iter().find(|(k, _, _)| *k == key).unwrap();
    (links, player)
}

/// The host of an `https://` URL as written in an attribute.
fn host_of(url: &str) -> &str {
    let rest = url.strip_prefix("https://").unwrap_or_else(|| panic!("not https: {url}"));
    &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())]
}

/// The whole placeholder of §4.2, the only place an `<iframe>` may appear:
/// inside its `<template>`, with the fixed frame attributes.
const PLACEHOLDER: &str = r#"^<span class="ql-embed" data-embed="(youtube|vimeo|spotify|soundcloud|tiktok)" data-embed-kind="(?:video|audio)" data-embed-shape="(?:landscape|portrait|strip)" role="group" aria-label="(?:YouTube|Vimeo|Spotify|SoundCloud|TikTok)"><span class="ql-embed__head"><span class="ql-embed__provider">(?:YouTube|Vimeo|Spotify|SoundCloud|TikTok)</span> <a class="ql-embed__link ql-link-external" href="(https://[^"<>]*)" target="_blank" rel="noopener noreferrer" dir="ltr">[^"<>]*</a></span><span class="ql-embed__notice"></span><button type="button" class="ql-embed__load"></button><template class="ql-embed__player"><iframe class="ql-embed__frame" src="(https://[^"<>]*)" title="(?:YouTube|Vimeo|Spotify|SoundCloud|TikTok)" width="(?:[0-9]+|100%)" height="[0-9]+" allow="(?:autoplay|fullscreen|autoplay; encrypted-media; fullscreen; picture-in-picture)" allowfullscreen="" sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox allow-presentation" referrerpolicy="strict-origin-when-cross-origin" loading="eager"></iframe></template></span>"#;

/// The labelled link of a preview.
const PREVIEW_LINK: &str = r#"^<a href="(https://[^"<>]*)" class="ql-link-external ql-embed-link" data-embed="(youtube|vimeo|spotify|soundcloud|tiktok)" target="_blank" rel="noopener noreferrer">🔗 (?:YouTube|Vimeo|Spotify|SoundCloud|TikTok)</a>"#;

/// Checks that an output holds only the markup the parser builds.
pub(crate) struct Checker {
    tags: Vec<Regex>,
    href: Regex,
    placeholder: Regex,
    preview: Regex,
}

impl Checker {
    pub(crate) fn new() -> Self {
        // The only tags the parser writes. A `<` in the output that does not
        // start one of these (or a placeholder, or a preview link) is markup
        // the parser did not build.
        let tags = [
            r"^</?(?:p|strong|em|del|code|pre|blockquote|span|a|div)>",
            r"^<br ?/?>",
            r"^<hr />",
            r#"^<code class="language-[^"<>]*">"#,
            r#"^<blockquote class="ql-quote">"#,
            r"^<span class='ql-list-item'>",
            r#"^<a href="[^"]*" class="ql-link-external" target="_blank" rel="noopener noreferrer"(?: title="[^"]*")?>"#,
            r##"^<a href="#mention:[A-Za-z0-9_]+" data-callback="mention:[A-Za-z0-9_]+">"##,
            r#"^<div class="gif-container"><img src="https://media\.giphy\.com/media/[A-Za-z0-9]+/giphy\.gif" alt="GIF" loading="lazy" style="max-width: 100%; height: auto; display: block; border-radius: 8px;" /></div>"#,
            r#"^<pre class="ql-code" dir="ltr" tabindex="0"(?: data-lang="[A-Za-z+#/ ]+")?>"#,
            r#"^<pre class="ql-code ql-code--preview" dir="ltr">"#,
            r#"^<span class="qlc-(?:kw|lit|str|com|num|meta|var|key|tag|attr|add|del)">"#,
            // FIDELITY (task 8.4)
            r"^</?(?:ul|ol|li|table|thead|tbody|tr|th|td|sup)>",
            r#"^<ol start="[0-9]{1,9}">"#,
            r#"^<a href="[^"]*" class="ql-link-external ql-link-text" target="_blank" rel="noopener noreferrer"(?: title="[^"]*")?>"#,
            r#"^<div class="ql-table"><table>"#,
            r#"^<t[hd] class="ql-align-(?:left|center|right)">"#,
            r#"^<input type="checkbox"(?: checked="")? disabled="">"#,
            r#"^<blockquote class="ql-quote ql-callout" data-callout="(?:note|tip|important|warning|caution)"><p class="ql-callout__title"></p>"#,
            r#"^<sup class="ql-footnote-ref">"#,
            r#"^<div class="ql-footnote"><sup class="ql-footnote__label">"#,
        ]
        .iter()
        .map(|p| Regex::new(p).unwrap())
        .collect();
        Checker {
            tags,
            href: Regex::new(r#"^<a href="([^"]*)""#).unwrap(),
            placeholder: Regex::new(PLACEHOLDER).unwrap(),
            preview: Regex::new(PREVIEW_LINK).unwrap(),
        }
    }

    /// Asserts the safety property: every tag in `out` is one the parser
    /// builds, every link points to an allowed protocol, every `<iframe>` sits
    /// in a placeholder's `<template>` and loads only from its provider's
    /// host, and an embed's link goes only to its provider. Returns the number
    /// of placeholders.
    pub(crate) fn check(&self, input: &str, out: &str) -> usize {
        let fail = |what: &str, at: usize| -> ! {
            panic!("{what} at byte {at}\ninput: {input:?}\noutput: {out}")
        };
        let mut placeholders = 0;
        let mut i = 0;
        while let Some(off) = out[i..].find('<') {
            let at = i + off;
            let rest = &out[at..];
            if let Some(c) = self.placeholder.captures(rest) {
                let (links, player) = provider_hosts(&c[1]);
                if !links.contains(&host_of(&c[2])) {
                    fail("embed link to another host", at);
                }
                if host_of(&c[3]) != player {
                    fail("player on another host", at);
                }
                placeholders += 1;
                i = at + c.get(0).unwrap().end();
                continue;
            }
            if let Some(c) = self.preview.captures(rest) {
                if !provider_hosts(&c[2]).0.contains(&host_of(&c[1])) {
                    fail("preview link to another host", at);
                }
                i = at + c.get(0).unwrap().end();
                continue;
            }
            let m = self
                .tags
                .iter()
                .find_map(|re| re.find(rest))
                .unwrap_or_else(|| fail("markup not built by the parser", at));
            if let Some(c) = self.href.captures(rest) {
                let value = c[1].replace("&quot;", "\"").replace("&amp;", "&").to_lowercase();
                if !["http://", "https://", "mailto:", "#"].iter().any(|p| value.starts_with(p)) {
                    fail("unsafe href", at);
                }
            }
            i = at + m.end();
        }
        placeholders
    }
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

#[test]
fn golden_vectors_match_the_shipped_parser_except_r1() {
    let checker = Checker::new();
    for g in golden::GOLDEN {
        let out = parse_markdown(g.input);
        let expected = g.r1.unwrap_or(g.legacy);
        assert_eq!(out, expected, "input: {:?}", g.input);
        assert_eq!(render_markdown(g.input, 0), out, "input: {:?}", g.input);
        checker.check(g.input, &out);
        if let Some(fixed) = g.r1 {
            // R1 changes only how `&`, `<` and `>` are written.
            assert_ne!(fixed, g.legacy, "input: {:?}", g.input);
            assert_eq!(unescape(fixed), unescape(g.legacy), "input: {:?}", g.input);
        }
        for &flags in FLAG_SETS {
            checker.check(g.input, &render_markdown(g.input, flags));
        }
    }
}

#[test]
fn r1_text_around_a_url_is_escaped() {
    // X1: the stored text holds no `<`, so tag stripping on save keeps it.
    assert_eq!(
        parse_markdown(r"a\&lt;img src=x onerror=alert(1) https://e.com"),
        format!(r#"<p>a&lt;img src=x onerror=alert(1) <a href="https://e.com" {LINK_OPEN}</p>"#)
    );
    assert_eq!(
        parse_markdown(r"x \<script>alert(1)\</script> https://e.com"),
        format!(
            r#"<p>x &lt;script&gt;alert(1)&lt;/script&gt; <a href="https://e.com" {LINK_OPEN}</p>"#
        )
    );
}

#[test]
fn r1_text_around_a_mention_is_escaped() {
    let bob = r##"<a href="#mention:bob" data-callback="mention:bob">@bob</a>"##;
    // X2
    assert_eq!(
        parse_markdown(r"a\<img src=x onerror=alert(1) @bob"),
        format!("<p>a&lt;img src=x onerror=alert(1) {bob}</p>")
    );
    // X3
    assert_eq!(
        parse_markdown(r"x\<img src=x onerror=alert(1)//@bob"),
        format!("<p>x&lt;img src=x onerror=alert(1)//{bob}</p>")
    );
    // X4
    assert_eq!(
        parse_markdown(r"\<svg onload=alert(1)\> @bob"),
        format!("<p>&lt;svg onload=alert(1)&gt; {bob}</p>")
    );
    assert_eq!(
        parse_markdown(r"a\&lt;img src=x onerror=alert(1)&gt; @bob"),
        format!("<p>a&lt;img src=x onerror=alert(1)&gt; {bob}</p>")
    );
}

#[test]
fn r1_every_text_path_is_escaped() {
    let checker = Checker::new();
    let payload = r"\&lt;img src=x onerror=alert(1)&gt;";
    let inputs = [
        format!("a{payload} @bob"),
        format!("a{payload} https://e.com"),
        format!("a{payload} https://youtu.be/dQw4w9WgXcQ"),
        format!("> a{payload} @bob"),
        format!("# a{payload} https://e.com"),
        format!("- a{payload} @bob"),
        format!("1. a{payload} https://e.com"),
        format!("**a{payload} @bob** _b{payload} https://e.com_ ~~c{payload} @x~~"),
        format!("[a{payload} @bob https://e.com](https://e.com)"),
        format!("![a{payload} @bob](https://e.com/a.png)"),
        format!("`a{payload} @bob`"),
        // In a fence the decode phase alone yields `<`.
        "```\n&lt;img src=x onerror=alert(1)&gt; @bob https://e.com\n```".to_string(),
        "```js\n&lt;/code&gt;&lt;/pre&gt;&lt;img src=x onerror=alert(1)&gt; @bob\n```".to_string(),
        "```html\n&lt;img src=x onerror=alert(1)&gt;\n```".to_string(),
    ];
    for input in &inputs {
        for &flags in FLAG_SETS {
            let out = render_markdown(input, flags);
            checker.check(input, &out);
            assert!(!out.contains("<img src=x"), "input: {input:?}\noutput: {out}");
        }
    }
}

#[test]
fn links_keep_their_attribute_escaping() {
    // X6
    for input in [
        "[x](javascript:alert(1))",
        "[x](JaVaScRiPt:alert(1))",
        "[x](data:text/html,x)",
        "[x](vbscript:x)",
    ] {
        for &flags in FLAG_SETS {
            assert!(
                render_markdown(input, flags).starts_with(r##"<p><a href="#unsafe-link-blocked" "##),
                "input: {input:?}"
            );
        }
    }
    // X7
    assert_eq!(
        parse_markdown(r#"https://e.com/"onmouseover=alert(1)"#),
        format!(r#"<p><a href="https://e.com/&quot;onmouseover=alert(1)" {LINK_OPEN}</p>"#)
    );
    assert!(parse_markdown(r#"[x](<#" onmouseover="alert(1)>)"#)
        .starts_with(r##"<p><a href="#&quot; onmouseover=&quot;alert(1)" "##));
}

#[test]
fn gif_block_is_the_shipped_one() {
    // X27 and X28
    let gif = r#"<p><div class="gif-container"><img src="https://media.giphy.com/media/abc123/giphy.gif" alt="GIF" loading="lazy" style="max-width: 100%; height: auto; display: block; border-radius: 8px;" /></div></p>"#;
    for &flags in FLAG_SETS {
        assert_eq!(render_markdown("![GIF](giphy|abc123)", flags), gif);
        assert!(!render_markdown(r#"![GIF](giphy|abc"x)"#, flags).contains("gif-container"));
    }
}

/// Random inputs from a seeded generator: Markdown syntax, escapes, entities,
/// mentions, URLs (provider ones included), fences and payload fragments.
pub(crate) fn random_inputs(count: usize, seed: u64) -> Vec<String> {
    const ATOMS: &[&str] = &[
        "a", "b", " ", "\n", "@bob", "@x_1", "https://e.com/", "http://x.y/?a=1&b=2", "<", ">",
        "&", "\"", "'", "\\", "\\<", "\\>", "\\&lt;", "\\&gt;", "&lt;", "&gt;", "&amp;", "&quot;",
        "&#039;", "&#60;", "*", "_", "~~", "`", "```", "> ", "- ", "1. ", "# ", "[", "]", "(",
        ")", "](", "![", "giphy|abc", "https://media.giphy.com/media/Ab1/giphy.gif",
        "img src=x onerror=alert(1)", "<b>", "</b>", "<img src=x>", "javascript:", "|", "\t",
        "é", "🔗", "\"onmouseover=x", "</code></pre>", "mailto:", "#",
        // 8.1: provider URLs, broken ones, fences and code.
        "https://youtu.be/dQw4w9WgXcQ", "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=1m",
        "https://WWW.YouTube.com/shorts/dQw4w9WgXcQ", "https://vimeo.com/76979871",
        "https://vimeo.com/76979871/abcdef12#t=30", "https://player.vimeo.com/video/1?h=abcdef",
        "https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=",
        "https://soundcloud.com/forss/flickermood", "https://soundcloud.com/a/sets/b",
        "https://www.tiktok.com/@a_b/video/123456789012345678", "https://youtu.be/",
        "dQw4w9WgXcQ", "?v=", "&t=", "#t=", ").", "\"><svg onload=x>",
        "https://www.youtube.com@evil.example/watch?v=dQw4w9WgXcQ", "https://giphy.com/gifs/x-Ab1",
        "\n```js\n", "\n```html\n", "\n```py\n", "\n```rust\n", "\n```diff\n", "\n~~~\n",
        "\n```\n", "    ", "/*", "*/", "//", "'''", "\"\"\"", "r#\"", "<!--", "-->", "${", "$x",
        "@@", "\n+", "\n-", "0x1F", "1.5e3", "\r\n",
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
            let n = 1 + (next() % 16) as usize;
            (0..n).map(|_| ATOMS[(next() % ATOMS.len() as u64) as usize]).collect()
        })
        .collect()
}

/// No output, with any flags, may hold markup the parser did not build, an
/// `<iframe>` outside a placeholder's `<template>`, or a player or embed link
/// on another host.
#[test]
fn random_inputs_produce_only_parser_markup() {
    let checker = Checker::new();
    let mut placeholders = 0;
    for input in random_inputs(20_000, 0x5eed_1234_abcd_0001) {
        for &flags in FLAG_SETS {
            let out = render_markdown(&input, flags);
            let n = checker.check(&input, &out);
            assert!(n <= 3, "input: {input:?}");
            if flags & PREVIEW != 0 || flags & EMBEDS == 0 {
                assert_eq!(n, 0, "input: {input:?}");
            }
            placeholders += n;
        }
    }
    // The generator does reach the embed paths.
    assert!(placeholders > 1_000, "{placeholders} placeholders");
}

/// `render_markdown(t, 0)` equals `parse_markdown(t)` (§3.1), and reserved
/// bits change nothing.
#[test]
fn flag_zero_and_reserved_bits_are_parse_markdown() {
    let reserved = !render_features();
    for input in random_inputs(20_000, 0x0dd_ba11_5eed_0002) {
        let legacy = parse_markdown(&input);
        assert_eq!(render_markdown(&input, 0), legacy, "input: {input:?}");
        assert_eq!(render_markdown(&input, reserved), legacy, "input: {input:?}");
        assert_eq!(render_markdown(&input, 0x00E0), legacy, "input: {input:?}");
        let all = render_markdown(&input, u32::MAX);
        assert_eq!(render_markdown(&input, render_features()), all, "input: {input:?}");
        let fidelity = render_markdown(&input, FIDELITY);
        assert_eq!(render_markdown(&input, FIDELITY | reserved), fidelity, "input: {input:?}");
    }
}

/// 8.1 understood `0x031F`; 8.4 adds `FIDELITY` (`0x0400`).
#[test]
fn render_features_is_the_value_of_this_release() {
    assert_eq!(render_features(), 0x071F);
    assert_eq!(FIDELITY, 0x0400);
}
