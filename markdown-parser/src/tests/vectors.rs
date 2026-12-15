/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! The XSS vectors of `rich-content.md` §10.1, X1 to X37. "Safe" is
//! `Checker::check`: only the parser's own tags, no `on*` attribute, no
//! `javascript:`, `data:` or `vbscript:` link, no `<iframe>` outside a
//! placeholder's `<template>`.

use super::{Checker, FLAG_SETS, LINK_OPEN};
use crate::{parse_markdown, render_markdown, EMBEDS, HIGHLIGHT, PREVIEW};

const BOB: &str = r##"<a href="#mention:bob" data-callback="mention:bob">@bob</a>"##;
const GIF_XYZ1: &str = r#"<div class="gif-container"><img src="https://media.giphy.com/media/XyZ1/giphy.gif" alt="GIF" loading="lazy" style="max-width: 100%; height: auto; display: block; border-radius: 8px;" /></div>"#;
const GIF_ABC123: &str = r#"<p><div class="gif-container"><img src="https://media.giphy.com/media/abc123/giphy.gif" alt="GIF" loading="lazy" style="max-width: 100%; height: auto; display: block; border-radius: 8px;" /></div></p>"#;
const EMBED_START: &str = r#"<span class="ql-embed" data-embed=""#;

fn link(url: &str) -> String {
    format!(r#"<a href="{url}" {LINK_OPEN}"#)
}

fn fence(info: &str, body: &str) -> String {
    format!("```{info}\n{body}\n```")
}

/// Every input of the table, for X37 and the safety check in every mode.
pub(crate) fn all_inputs() -> Vec<String> {
    let mut v: Vec<String> = [
        r"a\&lt;img src=x onerror=alert(1) https://e.com",
        r"a\<img src=x onerror=alert(1) @bob",
        r"x\<img src=x onerror=alert(1)//@bob",
        r"\<svg onload=alert(1)\> @bob",
        r"a\&lt;img src=x onerror=alert(1) https://youtu.be/dQw4w9WgXcQ",
        "[x](javascript:alert(1))",
        "[x](JaVaScRiPt:alert(1))",
        "[x](data:text/html,x)",
        "[x](vbscript:x)",
        r#"https://e.com/"onmouseover=alert(1)"#,
        r#"https://www.youtube.com/watch?v=dQw4w9WgXcQ"onload="x"#,
        "https://www.youtube.com.evil.example/watch?v=dQw4w9WgXcQ",
        "https://evil.example/www.youtube.com/watch?v=dQw4w9WgXcQ",
        "https://www.youtube.com@evil.example/watch?v=dQw4w9WgXcQ",
        "https://www.youtube.com:8443/watch?v=dQw4w9WgXcQ",
        "https://www.youtub\u{0435}.com/watch?v=dQw4w9WgXcQ",
        "https://youtu.be/dQw4w9WgXcQ%22onerror=x",
        "https://WWW.YOUTUBE.COM/watch?v=dQw4w9WgXcQ",
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=999999",
        r#"https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=a"><img src=x onerror=1>"#,
        r#"https://soundcloud.com/forss/flickermood?x="><script>"#,
        "https://soundcloud.com/discover/sets/x",
        "https://soundcloud.com/forss/likes",
        "https://vimeo.com/76979871/zzzzzz",
        "[watch](https://youtu.be/dQw4w9WgXcQ)",
        "<https://youtu.be/dQw4w9WgXcQ>",
        "`https://youtu.be/dQw4w9WgXcQ`",
        "> https://youtu.be/dQw4w9WgXcQ",
        "https://youtu.be/aaaaaaaaaaa https://youtu.be/bbbbbbbbbbb https://youtu.be/ccccccccccc https://youtu.be/ddddddddddd",
        "see https://youtu.be/dQw4w9WgXcQ).",
        "a https://giphy.com/gifs/funny-cat-XyZ1 b https://youtu.be/dQw4w9WgXcQ c",
        "![GIF](giphy|abc123)",
        r#"![GIF](giphy|abc"x)"#,
        "https://vimeo.com/76979871",
        "https://open.spotify.com/album/4aawyAB9vmqN3uQ7FjRGTy",
        "https://soundcloud.com/forss/flickermood",
        "https://www.tiktok.com/@scout2015/video/6718335390845095173",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    v.extend([
        fence("js\" onclick=\"x", "code"),
        fence("<script>", "code"),
        fence("js", "</code></pre><img src=x onerror=alert(1)>"),
        fence("js", "\"</span><img src=x onerror=1>\""),
        fence("js", "/* never closed"),
        fence("html", "<img src=x onerror=alert(1)>"),
        x36(),
    ]);
    v
}

/// A fence of 8,193 bytes (§5.4 limit plus one), indented lines.
fn x36() -> String {
    let line = format!("  <i>{}\n", "x".repeat(26)); // 32 bytes
    fence("js", &format!("{}  <i>{}", line.repeat(255), "x".repeat(26 + 1)))
}

#[test]
fn x1_to_x4_text_around_mentions_and_links() {
    // X1 (legacy and embeds)
    for flags in [0, EMBEDS] {
        assert_eq!(
            render_markdown(r"a\&lt;img src=x onerror=alert(1) https://e.com", flags),
            format!("<p>a&lt;img src=x onerror=alert(1) {}</p>", link("https://e.com"))
        );
    }
    // X2, X3, X4 (legacy)
    assert_eq!(
        parse_markdown(r"a\<img src=x onerror=alert(1) @bob"),
        format!("<p>a&lt;img src=x onerror=alert(1) {BOB}</p>")
    );
    assert_eq!(
        parse_markdown(r"x\<img src=x onerror=alert(1)//@bob"),
        format!("<p>x&lt;img src=x onerror=alert(1)//{BOB}</p>")
    );
    assert_eq!(
        parse_markdown(r"\<svg onload=alert(1)\> @bob"),
        format!("<p>&lt;svg onload=alert(1)&gt; {BOB}</p>")
    );
    // The same with embeds.
    assert_eq!(
        render_markdown(r"x\<img src=x onerror=alert(1)//@bob", EMBEDS),
        format!("<p>x&lt;img src=x onerror=alert(1)//{BOB}</p>")
    );
}

#[test]
fn x5_escaped_text_and_one_placeholder() {
    let input = r"a\&lt;img src=x onerror=alert(1) https://youtu.be/dQw4w9WgXcQ";
    let out = render_markdown(input, EMBEDS);
    assert!(out.starts_with(&format!("<p>a&lt;img src=x onerror=alert(1) {EMBED_START}youtube\"")), "{out}");
    assert_eq!(Checker::new().check(input, &out), 1);
}

#[test]
fn x6_x7_links() {
    for input in ["[x](javascript:alert(1))", "[x](JaVaScRiPt:alert(1))", "[x](data:text/html,x)", "[x](vbscript:x)"] {
        assert!(parse_markdown(input).starts_with(r##"<p><a href="#unsafe-link-blocked" "##));
    }
    assert_eq!(
        parse_markdown(r#"https://e.com/"onmouseover=alert(1)"#),
        format!("<p>{}</p>", link("https://e.com/&quot;onmouseover=alert(1)"))
    );
}

#[test]
fn x8_to_x14_and_x19_x20_stay_links() {
    let cases = [
        (r#"https://www.youtube.com/watch?v=dQw4w9WgXcQ"onload="x"#, r#"https://www.youtube.com/watch?v=dQw4w9WgXcQ&quot;onload=&quot;x"#),
        ("https://www.youtube.com.evil.example/watch?v=dQw4w9WgXcQ", "https://www.youtube.com.evil.example/watch?v=dQw4w9WgXcQ"),
        ("https://evil.example/www.youtube.com/watch?v=dQw4w9WgXcQ", "https://evil.example/www.youtube.com/watch?v=dQw4w9WgXcQ"),
        ("https://www.youtube.com@evil.example/watch?v=dQw4w9WgXcQ", "https://www.youtube.com@evil.example/watch?v=dQw4w9WgXcQ"),
        ("https://www.youtube.com:8443/watch?v=dQw4w9WgXcQ", "https://www.youtube.com:8443/watch?v=dQw4w9WgXcQ"),
        ("https://www.youtub\u{0435}.com/watch?v=dQw4w9WgXcQ", "https://www.youtub\u{0435}.com/watch?v=dQw4w9WgXcQ"),
        ("https://youtu.be/dQw4w9WgXcQ%22onerror=x", "https://youtu.be/dQw4w9WgXcQ%22onerror=x"),
        ("https://soundcloud.com/discover/sets/x", "https://soundcloud.com/discover/sets/x"),
        ("https://soundcloud.com/forss/likes", "https://soundcloud.com/forss/likes"),
        ("https://vimeo.com/76979871/zzzzzz", "https://vimeo.com/76979871/zzzzzz"),
    ];
    for (input, href) in cases {
        assert_eq!(render_markdown(input, EMBEDS), format!("<p>{}</p>", link(href)), "{input}");
    }
}

#[test]
fn x15_to_x18_placeholders() {
    let checker = Checker::new();
    // X15
    let out = render_markdown("https://WWW.YOUTUBE.COM/watch?v=dQw4w9WgXcQ", EMBEDS);
    assert_eq!(checker.check("", &out), 1);
    assert!(out.contains(r#"href="https://www.youtube.com/watch?v=dQw4w9WgXcQ""#), "{out}");
    assert!(!out.contains("YOUTUBE.COM"));
    // X16
    let out = render_markdown("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=999999", EMBEDS);
    assert_eq!(checker.check("", &out), 1);
    assert!(out.contains(r#"src="https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ""#), "{out}");
    assert!(!out.contains("start=") && !out.contains("999999"), "{out}");
    // X17, X18
    for (input, leak) in [
        (r#"https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=a"><img src=x onerror=1>"#, "si=a"),
        (r#"https://soundcloud.com/forss/flickermood?x="><script>"#, "?x="),
    ] {
        let out = render_markdown(input, EMBEDS);
        assert_eq!(checker.check(input, &out), 1);
        assert!(!out.contains(leak) && !out.contains("onerror") && !out.contains("script>"), "{out}");
    }
}

#[test]
fn x21_to_x23_as_today() {
    for input in [
        "[watch](https://youtu.be/dQw4w9WgXcQ)",
        "<https://youtu.be/dQw4w9WgXcQ>",
        "`https://youtu.be/dQw4w9WgXcQ`",
        "> https://youtu.be/dQw4w9WgXcQ",
    ] {
        assert_eq!(render_markdown(input, EMBEDS), parse_markdown(input), "{input}");
        assert_eq!(render_markdown(input, EMBEDS | HIGHLIGHT), parse_markdown(input), "{input}");
    }
}

#[test]
fn x24_to_x26_sequences() {
    let checker = Checker::new();
    // X24
    let input = "https://youtu.be/aaaaaaaaaaa https://youtu.be/bbbbbbbbbbb https://youtu.be/ccccccccccc https://youtu.be/ddddddddddd";
    let out = render_markdown(input, EMBEDS);
    assert_eq!(checker.check(input, &out), 3);
    assert!(out.ends_with(&format!(" {}</p>", link("https://youtu.be/ddddddddddd"))), "{out}");
    // X25
    let out = render_markdown("see https://youtu.be/dQw4w9WgXcQ).", EMBEDS);
    assert!(out.starts_with(&format!("<p>see {EMBED_START}youtube\"")) && out.ends_with("</span>).</p>"), "{out}");
    // X26
    let out = render_markdown("a https://giphy.com/gifs/funny-cat-XyZ1 b https://youtu.be/dQw4w9WgXcQ c", EMBEDS);
    assert!(out.starts_with(&format!("<p>a {GIF_XYZ1} b {EMBED_START}youtube\"")), "{out}");
    assert!(out.ends_with("</template></span> c</p>"), "{out}");
    assert_eq!(checker.check("", &out), 1);
}

#[test]
fn x27_x28_gif_block() {
    for flags in [0, EMBEDS] {
        assert_eq!(render_markdown("![GIF](giphy|abc123)", flags), GIF_ABC123);
    }
    assert!(!parse_markdown(r#"![GIF](giphy|abc"x)"#).contains("gif-container"));
}

#[test]
fn x29_previews() {
    for input in [
        "https://youtu.be/dQw4w9WgXcQ",
        "https://vimeo.com/76979871",
        "https://open.spotify.com/album/4aawyAB9vmqN3uQ7FjRGTy",
        "https://soundcloud.com/forss/flickermood",
        "https://www.tiktok.com/@scout2015/video/6718335390845095173",
    ] {
        let out = render_markdown(input, EMBEDS | PREVIEW);
        assert!(out.contains("ql-embed-link"), "{out}");
        for tag in ["<template", "<button", "<iframe"] {
            assert!(!out.contains(tag), "{out}");
        }
    }
}

#[test]
fn x30_to_x36_code() {
    let checker = Checker::new();
    let pre = r#"<pre class="ql-code" dir="ltr" tabindex="0""#;
    // X30, X31: no class from the member's info string.
    for info in ["js\" onclick=\"x", "<script>"] {
        let out = render_markdown(&fence(info, "code"), HIGHLIGHT);
        assert_eq!(out, format!("{pre}><code>code\n</code></pre>"));
    }
    // X32
    let out = render_markdown(&fence("js", "</code></pre><img src=x onerror=alert(1)>"), HIGHLIGHT);
    assert!(out.contains("&lt;/code&gt;&lt;/pre&gt;&lt;img src=x onerror=alert("), "{out}");
    // X33
    let out = render_markdown(&fence("js", "\"</span><img src=x onerror=1>\""), HIGHLIGHT);
    assert!(out.contains(r#"<span class="qlc-str">"&lt;/span&gt;&lt;img src=x onerror=1&gt;"</span>"#), "{out}");
    // X34
    let out = render_markdown(&fence("js", "/* never closed"), HIGHLIGHT);
    assert!(out.ends_with(r#"<span class="qlc-com">/* never closed
</span></code></pre>"#), "{out}");
    // X35
    let out = render_markdown(&fence("html", "<img src=x onerror=alert(1)>"), HIGHLIGHT);
    assert!(out.contains(r#"<span class="qlc-tag">&lt;img</span> <span class="qlc-attr">src</span>=x <span class="qlc-attr">onerror</span>=alert(1)<span class="qlc-tag">&gt;</span>"#), "{out}");
    // X36
    let input = x36();
    let body = &input["```js\n".len()..input.len() - "\n```".len()];
    assert_eq!(body.len() + 1, 8_193);
    let out = render_markdown(&input, HIGHLIGHT);
    assert!(!out.contains("qlc-"), "not highlighted");
    assert!(out.contains("\n  &lt;i&gt;xx"), "escaped, indentation kept");
    for input in all_inputs().iter().filter(|i| i.starts_with("```")) {
        checker.check(input, &render_markdown(input, HIGHLIGHT));
    }
}

#[test]
fn x37_flag_zero_is_parse_markdown_and_every_mode_is_safe() {
    let checker = Checker::new();
    for input in all_inputs() {
        assert_eq!(render_markdown(&input, 0), parse_markdown(&input), "{input:?}");
        for &flags in FLAG_SETS {
            let out = render_markdown(&input, flags);
            checker.check(&input, &out);
            let lower = out.to_lowercase();
            for bad in [
                "<script", "<svg", "<img src=x", "href=\"javascript:", "href=\"data:",
                "href=\"vbscript:", "src=\"javascript:", "src=\"data:", " onerror=\"", " onload=\"",
            ] {
                assert!(!lower.contains(bad), "{bad} in {out}");
            }
        }
    }
}
