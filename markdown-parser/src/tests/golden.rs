/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! Golden vectors of `parse_markdown`.
//!
//! `legacy` is the output of the parser binary shipped before the R1 fix
//! (`quelora_markdown_parser_bg.wasm`, sha256
//! `d970eab5fd491e244e3b63982ba68836cae4921d6c38ed056dd1876bcec1cdcd`), recorded
//! with its own wasm-bindgen glue in Node. `r1` is set where the fix changes the
//! bytes: the text around mentions and bare URLs is now escaped. Every other
//! row must stay byte for byte. `render_markdown(t, 0)` must give the same
//! bytes as `parse_markdown(t)` for every row.

pub struct Golden {
    pub input: &'static str,
    pub legacy: &'static str,
    pub r1: Option<&'static str>,
}

pub const GOLDEN: &[Golden] = &[
    Golden {
        input: "Hello **bold** _it_ ~~del~~",
        legacy: "<p>Hello <strong>bold</strong> <em>it</em> <del>del</del></p>",
        r1: None,
    },
    Golden {
        input: "para one\n\npara two",
        legacy: "<p>para one\npara two</p>",
        r1: None,
    },
    Golden {
        input: "```js\nfunction f() {\n    return 1;\n}\n```",
        legacy: "<pre><code class=\"language-js\">function f() {\nreturn 1;\n}\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "text\n```\ncode\n\n\n  more\n```",
        legacy: "<p>text</p>\n<pre><code>code\nmore\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "    indented code",
        legacy: "<p>indented code</p>",
        r1: None,
    },
    Golden {
        input: "`inline <b>code</b>`",
        legacy: "<p><code>inline &lt;b&gt;code&lt;/b&gt;</code></p>",
        r1: None,
    },
    Golden {
        input: "a <b>bold</b> c",
        legacy: "<p>a bold c</p>",
        r1: None,
    },
    Golden {
        input: "x &lt;b&gt; y",
        legacy: "<p>x  y</p>",
        r1: None,
    },
    Golden {
        input: "see [docs](https://example.com) now",
        legacy: "<p>see <a href=\"https://example.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linkdocs</a> now</p>",
        r1: None,
    },
    Golden {
        input: "[x](javascript:alert(1))",
        legacy: "<p><a href=\"#unsafe-link-blocked\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linkx</a></p>",
        r1: None,
    },
    Golden {
        input: "go https://www.youtube.com/watch?v=dQw4w9WgXcQ now",
        legacy: "<p>go <a href=\"https://www.youtube.com/watch?v=dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> now</p>",
        r1: None,
    },
    Golden {
        input: "see https://e.com/a). Next",
        legacy: "<p>see <a href=\"https://e.com/a).\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> Next</p>",
        r1: None,
    },
    Golden {
        input: "- a\n  - b\n    - c",
        legacy: "<span class='ql-list-item'>a</span><br><span class='ql-list-item'>b</span><br><span class='ql-list-item'>c</span><br>",
        r1: None,
    },
    Golden {
        input: "# Title",
        legacy: "<p><strong>Title</strong></p>",
        r1: None,
    },
    Golden {
        input: "![GIF](giphy|abc123)",
        legacy: "<p><div class=\"gif-container\"><img src=\"https://media.giphy.com/media/abc123/giphy.gif\" alt=\"GIF\" loading=\"lazy\" style=\"max-width: 100%; height: auto; display: block; border-radius: 8px;\" /></div></p>",
        r1: None,
    },
    Golden {
        input: "text https://media.giphy.com/media/abc123/giphy.gif and https://e.com",
        legacy: "<p><div class=\"gif-container\"><img src=\"https://media.giphy.com/media/abc123/giphy.gif\" alt=\"GIF\" loading=\"lazy\" style=\"max-width: 100%; height: auto; display: block; border-radius: 8px;\" /></div></p>",
        r1: None,
    },
    Golden {
        input: "![x](https://e.com/a.png)",
        legacy: "<p>x</p>",
        r1: None,
    },
    Golden {
        input: "| a | b |\n|---|---|\n| 1 | 2 |",
        legacy: "<p>| a | b |\n|---|---|\n| 1 | 2 |</p>",
        r1: None,
    },
    Golden {
        input: "> [!NOTE]\n> hi",
        legacy: "<blockquote class=\"ql-quote\">\n<p>hi</p>\n</blockquote>",
        r1: None,
    },
    Golden {
        input: "a\\&lt;img src=x onerror=alert(1) https://e.com",
        legacy: "<p>a<img src=x onerror=alert(1) <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: Some("<p>a&lt;img src=x onerror=alert(1) <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>"),
    },
    Golden {
        input: "a\\<img src=x onerror=alert(1) @bob",
        legacy: "<p>a<img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: Some("<p>a&lt;img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>"),
    },
    Golden {
        input: "x\\<img src=x onerror=alert(1)//@bob",
        legacy: "<p>x<img src=x onerror=alert(1)//<a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: Some("<p>x&lt;img src=x onerror=alert(1)//<a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>"),
    },
    Golden {
        input: "\\<svg onload=alert(1)\\> @bob",
        legacy: "<p>&lt;svg onload=alert(1)> <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: Some("<p>&lt;svg onload=alert(1)&gt; <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>"),
    },
    Golden {
        input: "a\\&lt;img src=x onerror=alert(1) https://youtu.be/dQw4w9WgXcQ",
        legacy: "<p>a<img src=x onerror=alert(1) <a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: Some("<p>a&lt;img src=x onerror=alert(1) <a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>"),
    },
    Golden {
        input: "[x](JaVaScRiPt:alert(1))",
        legacy: "<p><a href=\"#unsafe-link-blocked\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linkx</a></p>",
        r1: None,
    },
    Golden {
        input: "[x](data:text/html,x)",
        legacy: "<p><a href=\"#unsafe-link-blocked\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linkx</a></p>",
        r1: None,
    },
    Golden {
        input: "[x](vbscript:x)",
        legacy: "<p><a href=\"#unsafe-link-blocked\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linkx</a></p>",
        r1: None,
    },
    Golden {
        input: "https://e.com/\"onmouseover=alert(1)",
        legacy: "<p><a href=\"https://e.com/&quot;onmouseover=alert(1)\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com/watch?v=dQw4w9WgXcQ\"onload=\"x",
        legacy: "<p><a href=\"https://www.youtube.com/watch?v=dQw4w9WgXcQ&quot;onload=&quot;x\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com.evil.example/watch?v=dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://www.youtube.com.evil.example/watch?v=dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://evil.example/www.youtube.com/watch?v=dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://evil.example/www.youtube.com/watch?v=dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com@evil.example/watch?v=dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://www.youtube.com<a\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> href=\"#mention:evil\" data-callback=\"mention:evil\">@evil</a>.example/watch?v=dQw4w9WgXcQ</p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com:8443/watch?v=dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://www.youtube.com:8443/watch?v=dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtubе.com/watch?v=dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://www.youtubе.com/watch?v=dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://youtu.be/dQw4w9WgXcQ%22onerror=x",
        legacy: "<p><a href=\"https://youtu.be/dQw4w9WgXcQ%22onerror=x\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://WWW.YOUTUBE.COM/watch?v=dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://WWW.YOUTUBE.COM/watch?v=dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=999999",
        legacy: "<p><a href=\"https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=999999\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=a\"><img src=x onerror=1>",
        legacy: "<p><a href=\"https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=a&quot;>\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://soundcloud.com/forss/flickermood?x=\"><script>",
        legacy: "<p><a href=\"https://soundcloud.com/forss/flickermood?x=&quot;>\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://soundcloud.com/discover/sets/x",
        legacy: "<p><a href=\"https://soundcloud.com/discover/sets/x\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://soundcloud.com/forss/likes",
        legacy: "<p><a href=\"https://soundcloud.com/forss/likes\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://vimeo.com/76979871/zzzzzz",
        legacy: "<p><a href=\"https://vimeo.com/76979871/zzzzzz\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "[watch](https://youtu.be/dQw4w9WgXcQ)",
        legacy: "<p><a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linkwatch</a></p>",
        r1: None,
    },
    Golden {
        input: "<https://youtu.be/dQw4w9WgXcQ>",
        legacy: "<p><a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linkhttps://youtu.be/dQw4w9WgXcQ</a></p>",
        r1: None,
    },
    Golden {
        input: "`https://youtu.be/dQw4w9WgXcQ`",
        legacy: "<p><code>https://youtu.be/dQw4w9WgXcQ</code></p>",
        r1: None,
    },
    Golden {
        input: "> https://youtu.be/dQw4w9WgXcQ",
        legacy: "<blockquote class=\"ql-quote\">\n<p><a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>\n</blockquote>",
        r1: None,
    },
    Golden {
        input: "https://youtu.be/aaaaaaaaaaa https://youtu.be/bbbbbbbbbbb https://youtu.be/ccccccccccc https://youtu.be/ddddddddddd",
        legacy: "<p><a href=\"https://youtu.be/aaaaaaaaaaa\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> <a href=\"https://youtu.be/bbbbbbbbbbb\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> <a href=\"https://youtu.be/ccccccccccc\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> <a href=\"https://youtu.be/ddddddddddd\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "see https://youtu.be/dQw4w9WgXcQ).",
        legacy: "<p>see <a href=\"https://youtu.be/dQw4w9WgXcQ).\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "a https://giphy.com/gifs/funny-cat-XyZ1 b https://youtu.be/dQw4w9WgXcQ c",
        legacy: "<p><div class=\"gif-container\"><img src=\"https://media.giphy.com/media/XyZ1/giphy.gif\" alt=\"GIF\" loading=\"lazy\" style=\"max-width: 100%; height: auto; display: block; border-radius: 8px;\" /></div></p>",
        r1: None,
    },
    Golden {
        input: "![GIF](giphy|abc\"x)",
        legacy: "<p>GIF</p>",
        r1: None,
    },
    Golden {
        input: "```js\" onclick=\"x\ncode\n```",
        legacy: "<pre><code class=\"language-js&quot;\">code\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```<script>\ncode\n```",
        legacy: "<pre><code class=\"language-&lt;script&gt;\">code\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```js\n</code></pre><img src=x onerror=alert(1)>\n```",
        legacy: "<pre><code class=\"language-js\">&lt;/code&gt;&lt;/pre&gt;&lt;img src=x onerror=alert(1)&gt;\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```js\n\"</span><img src=x onerror=1>\"\n```",
        legacy: "<pre><code class=\"language-js\">\"&lt;/span&gt;&lt;img src=x onerror=1&gt;\"\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```js\n/* never closed\n```",
        legacy: "<pre><code class=\"language-js\">/* never closed\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```html\n<img src=x onerror=alert(1)>\n```",
        legacy: "<pre><code class=\"language-html\">&lt;img src=x onerror=alert(1)&gt;\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "a\\&lt;img src=x onerror=alert(1)&gt; @bob",
        legacy: "<p>a<img src=x onerror=alert(1)> <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: Some("<p>a&lt;img src=x onerror=alert(1)&gt; <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>"),
    },
    Golden {
        input: "x \\<script>alert(1)\\</script> https://e.com",
        legacy: "<p>x &lt;script&gt;alert(1)</script> <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: Some("<p>x &lt;script&gt;alert(1)&lt;/script&gt; <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>"),
    },
    Golden {
        input: "&#60;img src=x onerror=alert(1) https://e.com",
        legacy: "<p>&lt;img src=x onerror=alert(1) <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "a &lt;img src=x onerror=alert(1)&gt; https://e.com",
        legacy: "<p>a  <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "hey @bob <b>x</b>",
        legacy: "<p>hey <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a> x</p>",
        r1: None,
    },
    Golden {
        input: "```\n&lt;img src=x onerror=alert(1)&gt; @bob\n```",
        legacy: "<pre><code><img src=x onerror=alert(1)> <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a>\n</code></pre>",
        r1: Some("<pre><code>&lt;img src=x onerror=alert(1)&gt; <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a>\n</code></pre>"),
    },
    Golden {
        input: "```\n&lt;img src=x onerror=alert(1)&gt; https://e.com\n```",
        legacy: "<pre><code><img src=x onerror=alert(1)> <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a>\n</code></pre>",
        r1: Some("<pre><code>&lt;img src=x onerror=alert(1)&gt; <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a>\n</code></pre>"),
    },
    Golden {
        input: "> a\\&lt;img src=x onerror=alert(1) @bob",
        legacy: "<blockquote class=\"ql-quote\">\n<p>a<img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>\n</blockquote>",
        r1: Some("<blockquote class=\"ql-quote\">\n<p>a&lt;img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>\n</blockquote>"),
    },
    Golden {
        input: "# a\\&lt;img src=x onerror=alert(1) @bob",
        legacy: "<p><strong>a<img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></strong></p>",
        r1: Some("<p><strong>a&lt;img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></strong></p>"),
    },
    Golden {
        input: "- a\\&lt;img src=x onerror=alert(1) https://e.com",
        legacy: "<span class='ql-list-item'>a<img src=x onerror=alert(1) <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></span><br>",
        r1: Some("<span class='ql-list-item'>a&lt;img src=x onerror=alert(1) <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></span><br>"),
    },
    Golden {
        input: "[a\\&lt;img src=x onerror=alert(1) @bob](https://e.com)",
        legacy: "<p><a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linka&lt;img src=x onerror=alert(1) @bob</a></p>",
        r1: None,
    },
    Golden {
        input: "[x](https://e.com \"t\\\"onmouseover=alert(1)\")",
        legacy: "<p><a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\" title=\"t&quot;onmouseover=alert(1)\">🔗 Open Linkx</a></p>",
        r1: None,
    },
    Golden {
        input: "[x](<#\" onmouseover=\"alert(1)>)",
        legacy: "<p><a href=\"#&quot; onmouseover=&quot;alert(1)\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Linkx</a></p>",
        r1: None,
    },
    Golden {
        input: "![a\\&lt;img src=x onerror=alert(1) @bob](https://e.com/a.png)",
        legacy: "<p>a<img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: Some("<p>a&lt;img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>"),
    },
    Golden {
        input: "~~a\\&lt;img src=x onerror=alert(1) @bob~~",
        legacy: "<p><del>a<img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></del></p>",
        r1: Some("<p><del>a&lt;img src=x onerror=alert(1) <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></del></p>"),
    },
    Golden {
        input: "**a\\&lt;img src=x onerror=alert(1) https://e.com**",
        legacy: "<p><strong>a<img src=x onerror=alert(1) <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></strong></p>",
        r1: Some("<p><strong>a&lt;img src=x onerror=alert(1) <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></strong></p>"),
    },
    Golden {
        input: "https://e.com/@bob",
        legacy: "<p><a href=\"https://e.com/<a\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: None,
    },
    Golden {
        input: "https://e.com/\"@bob",
        legacy: "<p><a href=\"https://e.com/&quot;<a\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: None,
    },
    Golden {
        input: "hi @bob and @alice see https://e.com/?a=1&b=2 & \"quoted\" <b>",
        legacy: "<p>hi <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a> and <a href=\"#mention:alice\" data-callback=\"mention:alice\">@alice</a> see <a href=\"https://e.com/?a=1&b=2\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> & \"quoted\" </p>",
        r1: Some("<p>hi <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a> and <a href=\"#mention:alice\" data-callback=\"mention:alice\">@alice</a> see <a href=\"https://e.com/?a=1&b=2\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> &amp; \"quoted\" </p>"),
    },
    Golden {
        input: "Tom & Jerry @bob \"q\" 's'",
        legacy: "<p>Tom & Jerry <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a> \"q\" 's'</p>",
        r1: Some("<p>Tom &amp; Jerry <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a> \"q\" 's'</p>"),
    },
    Golden {
        input: "Tom &amp; Jerry https://e.com \"q\"",
        legacy: "<p>Tom & Jerry <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> \"q\"</p>",
        r1: Some("<p>Tom &amp; Jerry <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> \"q\"</p>"),
    },
    Golden {
        input: "mail me@example.com or @x_y",
        legacy: "<p>mail me<a href=\"#mention:example\" data-callback=\"mention:example\">@example</a>.com or <a href=\"#mention:x_y\" data-callback=\"mention:x_y\">@x_y</a></p>",
        r1: None,
    },
    Golden {
        input: "plain \"quotes\" & ampersand",
        legacy: "<p>plain \"quotes\" &amp; ampersand</p>",
        r1: None,
    },
    Golden {
        input: "a\\>b @bob",
        legacy: "<p>a>b <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: Some("<p>a&gt;b <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>"),
    },
    Golden {
        input: "\\& @bob",
        legacy: "<p>& <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: Some("<p>&amp; <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>"),
    },
    Golden {
        input: "url https://e.com/<x> @bob",
        legacy: "<p>url <a href=\"https://e.com/\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: None,
    },
    Golden {
        input: "https://e.com/a&quot;b",
        legacy: "<p><a href=\"https://e.com/a&quot;b\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "x\\&quot;y https://e.com",
        legacy: "<p>x\"y <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "line1  \nline2 @bob",
        legacy: "<p>line1\nline2 <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: None,
    },
    Golden {
        input: "1. one @a\n2. two https://e.com",
        legacy: "<span class='ql-list-item'>one <a href=\"#mention:a\" data-callback=\"mention:a\">@a</a></span><br><span class='ql-list-item'>two <a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></span><br>",
        r1: None,
    },
    Golden {
        input: "nested **bold @bob** and _https://e.com_",
        legacy: "<p>nested <strong>bold <a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></strong> and <em><a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></em></p>",
        r1: None,
    },
    Golden {
        input: "@bob",
        legacy: "<p><a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: None,
    },
    Golden {
        input: "https://e.com",
        legacy: "<p><a href=\"https://e.com\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "",
        legacy: "",
        r1: None,
    },
    Golden {
        input: "   ",
        legacy: "",
        r1: None,
    },
    // Added in 8.1: one fenced block per highlighted language, fence
    // whitespace cases and provider URLs, recorded from the same binary.
    Golden {
        input: "```bash\n# list\nfor f in *.txt; do echo \"$f\" '${x}' ${HOME} $1; done\n```",
        legacy: "<pre><code class=\"language-bash\"># list\nfor f in *.txt; do echo \"$f\" '${x}' ${HOME} $1; done\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```c\n#include <stdio.h>\nint main(void) { return 0x1F; } // end\n```",
        legacy: "<pre><code class=\"language-c\">#include &lt;stdio.h&gt;\nint main(void) { return 0x1F; } // end\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```cpp\nauto x = nullptr; /* c */ std::string s = \"a\";\n```",
        legacy: "<pre><code class=\"language-cpp\">auto x = nullptr; /* c */ std::string s = \"a\";\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```cs\n#region A\nvar s = @\"a\"\"b\"; bool t = true;\n```",
        legacy: "<pre><code class=\"language-cs\">#region A\nvar s = @\"a\"\"b\"; bool t = true;\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```css\n@media screen { .a { color: #fff; margin: -10px 1.5em; } } /* c */\n```",
        legacy: "<pre><code class=\"language-css\"><a href=\"#mention:media\" data-callback=\"mention:media\">@media</a> screen { .a { color: #fff; margin: -10px 1.5em; } } /* c */\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```scss\n// c\n.a { width: 50% !important; }\n```",
        legacy: "<pre><code class=\"language-scss\">// c\n.a { width: 50% !important; }\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```diff\n@@ -1 +1 @@\n-a\n+b\n c\n```",
        legacy: "<pre><code class=\"language-diff\">@@ -1 +1 @@\n-a\n+b\nc\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```go\nfunc main() { s := `raw`; var p *int = nil }\n```",
        legacy: "<pre><code class=\"language-go\">func main() { s := `raw`; var p *int = nil }\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```html\n<!DOCTYPE html><a href=\"/x\" data-x='y' hidden>t</a><!-- c -->\n```",
        legacy: "<pre><code class=\"language-html\">&lt;!DOCTYPE html&gt;&lt;a href=\"/x\" data-x='y' hidden&gt;t&lt;/a&gt;&lt;!-- c --&gt;\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```java\n@Override\npublic String s() { return \"\"\"\n  text\"\"\"; }\n```",
        legacy: "<pre><code class=\"language-java\"><a href=\"#mention:Override\" data-callback=\"mention:Override\">@Override</a>\npublic String s() { return \"\"\"\ntext\"\"\"; }\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```js\nconst a = 1; // one\nlet s = `t ${a}`, u = undefined;\n```",
        legacy: "<pre><code class=\"language-js\">const a = 1; // one\nlet s = `t ${a}`, u = undefined;\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```json\n{\"a\": 1, \"b\": [true, null, \"s\"]}\n```",
        legacy: "<pre><code class=\"language-json\">{\"a\": 1, \"b\": [true, null, \"s\"]}\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```jsonc\n{\"a\": 1 // c\n}\n```",
        legacy: "<pre><code class=\"language-jsonc\">{\"a\": 1 // c\n}\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```kotlin\n@JvmStatic fun f(x: Int?): String = \"\"\"raw\"\"\" ?: null\n```",
        legacy: "<pre><code class=\"language-kotlin\"><a href=\"#mention:JvmStatic\" data-callback=\"mention:JvmStatic\">@JvmStatic</a> fun f(x: Int?): String = \"\"\"raw\"\"\" ?: null\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```php\n<?php\n$x = 'a'; # c\nECHO TRUE; ?>\n```",
        legacy: "<pre><code class=\"language-php\">&lt;?php\n$x = 'a'; # c\nECHO TRUE; ?&gt;\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```py\n@dec\ndef f(): return rb\"x\" + f'''y''' # c\nNone\n```",
        legacy: "<pre><code class=\"language-py\"><a href=\"#mention:dec\" data-callback=\"mention:dec\">@dec</a>\ndef f(): return rb\"x\" + f'''y''' # c\nNone\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```ruby\ndef f(x) = @a + $b + :sym # c\nnil\n```",
        legacy: "<pre><code class=\"language-ruby\">def f(x) = <a href=\"#mention:a\" data-callback=\"mention:a\">@a</a> + $b + :sym # c\nnil\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```rust\n#[derive(Debug)]\nfn f<'a>(x: &'a str) -> char { println!(\"{}\", r#\"raw\"#); '\\n' }\n```",
        legacy: "<pre><code class=\"language-rust\">#[derive(Debug)]\nfn f&lt;'a&gt;(x: &amp;'a str) -&gt; char { println!(\"{}\", r#\"raw\"#); '\\n' }\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```sql\nSELECT name FROM users WHERE id = 'it''s' AND x IS NULL; -- c\n```",
        legacy: "<pre><code class=\"language-sql\">SELECT name FROM users WHERE id = 'it''s' AND x IS NULL; -- c\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```swift\n@MainActor func f() -> String? { let s = \"\"\"\nx\"\"\"; return nil }\n```",
        legacy: "<pre><code class=\"language-swift\"><a href=\"#mention:MainActor\" data-callback=\"mention:MainActor\">@MainActor</a> func f() -> String? { let s = \"\"\"\nx\"\"\"; return nil }\n</code></pre>",
        r1: Some("<pre><code class=\"language-swift\"><a href=\"#mention:MainActor\" data-callback=\"mention:MainActor\">@MainActor</a> func f() -&gt; String? { let s = \"\"\"\nx\"\"\"; return nil }\n</code></pre>"),
    },
    Golden {
        input: "```ts\ninterface A { b: number; } type C = keyof A; const d = 10n;\n```",
        legacy: "<pre><code class=\"language-ts\">interface A { b: number; } type C = keyof A; const d = 10n;\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```yaml\n# c\nkey: \"v\"\n- name: yes\n  other: ~\n```",
        legacy: "<pre><code class=\"language-yaml\"># c\nkey: \"v\"\n- name: yes\nother: ~\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```js\nfunction f() {\n    return 1;\n\n\n}\n```\nafter",
        legacy: "<pre><code class=\"language-js\">function f() {\nreturn 1;\n}\n</code></pre>\n<p>after</p>",
        r1: None,
    },
    Golden {
        input: "~~~py\n  x = 1\n\n  y = 2\n~~~",
        legacy: "<pre><code class=\"language-py\">x = 1\ny = 2\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "````\n```\n  inner\n````",
        legacy: "<pre><code>```\ninner\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```js\nnot closed\n\n  indented",
        legacy: "<pre><code class=\"language-js\">not closed\nindented</code></pre>",
        r1: None,
    },
    Golden {
        input: "> ```js\n> quoted\n> ```",
        legacy: "<blockquote class=\"ql-quote\">\n<pre><code class=\"language-js\">quoted\n</code></pre>\n</blockquote>",
        r1: None,
    },
    Golden {
        input: "text\n  ```js  \n  a\r\n```",
        legacy: "<p>text</p>\n<pre><code class=\"language-js\">a\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```unknownlang\n  a <b> & c\n```",
        legacy: "<pre><code class=\"language-unknownlang\">a &lt;b&gt; &amp; c\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```JS {1,3}\nx\n```",
        legacy: "<pre><code class=\"language-JS\">x\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "- item\n```\ncode\n```",
        legacy: "<span class='ql-list-item'>item</span><br>\n<pre><code>code\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "```\n@bob https://youtu.be/dQw4w9WgXcQ\n```",
        legacy: "<pre><code><a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a> <a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a>\n</code></pre>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://www.youtube.com/watch?v=dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://m.youtube.com/watch?feature=share&v=dQw4w9WgXcQ&t=1m30s#x",
        legacy: "<p><a href=\"https://m.youtube.com/watch?feature=share&v=dQw4w9WgXcQ&t=1m30s#x\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://youtube.com/watch?v=dQw4w9WgXcQ&start=90",
        legacy: "<p><a href=\"https://youtube.com/watch?v=dQw4w9WgXcQ&start=90\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://youtu.be/dQw4w9WgXcQ?t=42",
        legacy: "<p><a href=\"https://youtu.be/dQw4w9WgXcQ?t=42\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com/shorts/dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://www.youtube.com/shorts/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com/live/dQw4w9WgXcQ?si=abc",
        legacy: "<p><a href=\"https://www.youtube.com/live/dQw4w9WgXcQ?si=abc\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube.com/embed/dQw4w9WgXcQ",
        legacy: "<p><a href=\"https://www.youtube.com/embed/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?start=10",
        legacy: "<p><a href=\"https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?start=10\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://vimeo.com/76979871",
        legacy: "<p><a href=\"https://vimeo.com/76979871\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://vimeo.com/76979871/abcdef1234#t=1m2s",
        legacy: "<p><a href=\"https://vimeo.com/76979871/abcdef1234#t=1m2s\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://vimeo.com/channels/staffpicks/76979871",
        legacy: "<p><a href=\"https://vimeo.com/channels/staffpicks/76979871\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://player.vimeo.com/video/76979871?h=abcdef12",
        legacy: "<p><a href=\"https://player.vimeo.com/video/76979871?h=abcdef12\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=abc",
        legacy: "<p><a href=\"https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=abc\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://open.spotify.com/intl-es/album/4aawyAB9vmqN3uQ7FjRGTy",
        legacy: "<p><a href=\"https://open.spotify.com/intl-es/album/4aawyAB9vmqN3uQ7FjRGTy\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://open.spotify.com/episode/0Lr4kGOYn9l83EjuK6cZFQ",
        legacy: "<p><a href=\"https://open.spotify.com/episode/0Lr4kGOYn9l83EjuK6cZFQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://soundcloud.com/forss/flickermood",
        legacy: "<p><a href=\"https://soundcloud.com/forss/flickermood\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://soundcloud.com/forss/sets/soulhack",
        legacy: "<p><a href=\"https://soundcloud.com/forss/sets/soulhack\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://m.soundcloud.com/forss/flickermood?in=x",
        legacy: "<p><a href=\"https://m.soundcloud.com/forss/flickermood?in=x\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.tiktok.com/@scout2015/video/6718335390845095173",
        legacy: "<p><a href=\"https://www.tiktok.com/<a\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> href=\"#mention:scout2015\" data-callback=\"mention:scout2015\">@scout2015</a>/video/6718335390845095173</p>",
        r1: None,
    },
    Golden {
        input: "https://m.tiktok.com/@a.b_c/video/123456789012345?lang=en",
        legacy: "<p><a href=\"https://m.tiktok.com/<a\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> href=\"#mention:a\" data-callback=\"mention:a\">@a</a>.b_c/video/123456789012345?lang=en</p>",
        r1: None,
    },
    Golden {
        input: "https://vm.tiktok.com/ZMabc/",
        legacy: "<p><a href=\"https://vm.tiktok.com/ZMabc/\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://on.soundcloud.com/abc",
        legacy: "<p><a href=\"https://on.soundcloud.com/abc\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://x.com/jack/status/20",
        legacy: "<p><a href=\"https://x.com/jack/status/20\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "https://www.instagram.com/p/Cabc123/",
        legacy: "<p><a href=\"https://www.instagram.com/p/Cabc123/\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "watch https://youtu.be/dQw4w9WgXcQ, then https://vimeo.com/76979871. ok?",
        legacy: "<p>watch <a href=\"https://youtu.be/dQw4w9WgXcQ,\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> then <a href=\"https://vimeo.com/76979871.\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> ok?</p>",
        r1: None,
    },
    Golden {
        input: "**bold https://youtu.be/dQw4w9WgXcQ** and - https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ",
        legacy: "<p><strong>bold <a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></strong> and - <a href=\"https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "- https://youtu.be/dQw4w9WgXcQ\n- https://soundcloud.com/forss/flickermood",
        legacy: "<span class='ql-list-item'><a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></span><br><span class='ql-list-item'><a href=\"https://soundcloud.com/forss/flickermood\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></span><br>",
        r1: None,
    },
    Golden {
        input: "# https://youtu.be/dQw4w9WgXcQ",
        legacy: "<p><strong><a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></strong></p>",
        r1: None,
    },
    Golden {
        input: "![https://youtu.be/dQw4w9WgXcQ](https://e.com/a.png)",
        legacy: "<p><a href=\"https://youtu.be/dQw4w9WgXcQ\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a></p>",
        r1: None,
    },
    Golden {
        input: "@bob https://youtu.be/dQw4w9WgXcQ@bob",
        legacy: "<p><a href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a> <a href=\"https://youtu.be/dQw4w9WgXcQ<a\" class=\"ql-link-external\" target=\"_blank\" rel=\"noopener noreferrer\">🔗 Open Link</a> href=\"#mention:bob\" data-callback=\"mention:bob\">@bob</a></p>",
        r1: None,
    },
];
