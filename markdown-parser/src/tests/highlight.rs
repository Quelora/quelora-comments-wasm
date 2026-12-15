/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! The code highlighter (`rich-content.md` §5): one sample per language of
//! §5.2, the markup and limits of §5.4, whitespace (§5.3) and previews (§5.5).

use super::Checker;
use crate::highlight::{MAX_BYTES, MAX_LINES};
use crate::langs::{self, LANGS};
use crate::{parse_markdown, render_markdown, EMBEDS, HIGHLIGHT, PREVIEW};

/// One fenced block per language (and the `scss` and `jsonc` variants), and
/// its output with HIGHLIGHT.
const SAMPLES: &[(&str, &str)] = &[
    (
        "```bash\n# list\nfor f in *.txt; do echo \"$f\" '${x}' ${HOME} $1; done\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Bash\"><code class=\"language-bash\"><span class=\"qlc-com\"># list</span>\n<span class=\"qlc-kw\">for</span> f <span class=\"qlc-kw\">in</span> *.txt; <span class=\"qlc-kw\">do</span> echo <span class=\"qlc-str\">\"$f\"</span> <span class=\"qlc-str\">'${x}'</span> <span class=\"qlc-var\">${HOME}</span> <span class=\"qlc-var\">$1</span>; <span class=\"qlc-kw\">done</span>\n</code></pre>",
    ),
    (
        "```c\n#include <stdio.h>\nint main(void) { return 0x1F; } // end\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"C\"><code class=\"language-c\"><span class=\"qlc-meta\">#include &lt;stdio.h&gt;</span>\n<span class=\"qlc-kw\">int</span> main(<span class=\"qlc-kw\">void</span>) { <span class=\"qlc-kw\">return</span> <span class=\"qlc-num\">0x1F</span>; } <span class=\"qlc-com\">// end</span>\n</code></pre>",
    ),
    (
        "```cpp\nauto x = nullptr; /* c */ std::string s = \"a\";\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"C++\"><code class=\"language-cpp\"><span class=\"qlc-kw\">auto</span> x = <span class=\"qlc-lit\">nullptr</span>; <span class=\"qlc-com\">/* c */</span> std::string s = <span class=\"qlc-str\">\"a\"</span>;\n</code></pre>",
    ),
    (
        "```cs\n#region A\nvar s = @\"a\"\"b\"; bool t = true;\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"C#\"><code class=\"language-csharp\"><span class=\"qlc-meta\">#region A</span>\n<span class=\"qlc-kw\">var</span> s = <span class=\"qlc-str\">@\"a\"\"b\"</span>; <span class=\"qlc-kw\">bool</span> t = <span class=\"qlc-lit\">true</span>;\n</code></pre>",
    ),
    (
        "```css\n@media screen { .a { color: #fff; margin: -10px 1.5em; } } /* c */\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"CSS\"><code class=\"language-css\"><span class=\"qlc-kw\">@media</span> screen { .a { color: <span class=\"qlc-num\">#fff</span>; margin: -<span class=\"qlc-num\">10px</span> <span class=\"qlc-num\">1.5em</span>; } } <span class=\"qlc-com\">/* c */</span>\n</code></pre>",
    ),
    (
        "```scss\n// c\n.a { width: 50% !important; }\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"CSS\"><code class=\"language-css\"><span class=\"qlc-com\">// c</span>\n.a { width: <span class=\"qlc-num\">50%</span> <span class=\"qlc-kw\">!important</span>; }\n</code></pre>",
    ),
    (
        "```diff\n@@ -1 +1 @@\n-a\n+b\n c\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Diff\"><code class=\"language-diff\"><span class=\"qlc-meta\">@@ -1 +1 @@</span>\n<span class=\"qlc-del\">-a</span>\n<span class=\"qlc-add\">+b</span>\n c\n</code></pre>",
    ),
    (
        "```go\nfunc main() { s := `raw`; var p *int = nil }\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Go\"><code class=\"language-go\"><span class=\"qlc-kw\">func</span> main() { s := <span class=\"qlc-str\">`raw`</span>; <span class=\"qlc-kw\">var</span> p *int = <span class=\"qlc-lit\">nil</span> }\n</code></pre>",
    ),
    (
        "```html\n<!DOCTYPE html><a href=\"/x\" data-x='y' hidden>t</a><!-- c -->\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"HTML / XML\"><code class=\"language-html\"><span class=\"qlc-meta\">&lt;!DOCTYPE html&gt;</span><span class=\"qlc-tag\">&lt;a</span> <span class=\"qlc-attr\">href</span>=<span class=\"qlc-str\">\"/x\"</span> <span class=\"qlc-attr\">data-x</span>=<span class=\"qlc-str\">'y'</span> <span class=\"qlc-attr\">hidden</span><span class=\"qlc-tag\">&gt;</span>t<span class=\"qlc-tag\">&lt;/a</span><span class=\"qlc-tag\">&gt;</span><span class=\"qlc-com\">&lt;!-- c --&gt;</span>\n</code></pre>",
    ),
    (
        "```java\n@Override\npublic String s() { return \"\"\"\n  text\"\"\"; }\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Java\"><code class=\"language-java\"><span class=\"qlc-meta\">@Override</span>\n<span class=\"qlc-kw\">public</span> String s() { <span class=\"qlc-kw\">return</span> <span class=\"qlc-str\">\"\"\"\n  text\"\"\"</span>; }\n</code></pre>",
    ),
    (
        "```js\nconst a = 1; // one\nlet s = `t ${a}`, u = undefined;\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"JavaScript\"><code class=\"language-javascript\"><span class=\"qlc-kw\">const</span> a = <span class=\"qlc-num\">1</span>; <span class=\"qlc-com\">// one</span>\n<span class=\"qlc-kw\">let</span> s = <span class=\"qlc-str\">`t ${a}`</span>, u = <span class=\"qlc-lit\">undefined</span>;\n</code></pre>",
    ),
    (
        "```json\n{\"a\": 1, \"b\": [true, null, \"s\"]}\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"JSON\"><code class=\"language-json\">{<span class=\"qlc-key\">\"a\"</span>: <span class=\"qlc-num\">1</span>, <span class=\"qlc-key\">\"b\"</span>: [<span class=\"qlc-lit\">true</span>, <span class=\"qlc-lit\">null</span>, <span class=\"qlc-str\">\"s\"</span>]}\n</code></pre>",
    ),
    (
        "```jsonc\n{\"a\": 1 // c\n}\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"JSON\"><code class=\"language-json\">{<span class=\"qlc-key\">\"a\"</span>: <span class=\"qlc-num\">1</span> <span class=\"qlc-com\">// c</span>\n}\n</code></pre>",
    ),
    (
        "```kotlin\n@JvmStatic fun f(x: Int?): String = \"\"\"raw\"\"\" ?: null\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Kotlin\"><code class=\"language-kotlin\"><span class=\"qlc-meta\">@JvmStatic</span> <span class=\"qlc-kw\">fun</span> f(x: Int?): String = <span class=\"qlc-str\">\"\"\"raw\"\"\"</span> ?: <span class=\"qlc-lit\">null</span>\n</code></pre>",
    ),
    (
        "```php\n<?php\n$x = 'a'; # c\nECHO TRUE; ?>\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"PHP\"><code class=\"language-php\"><span class=\"qlc-meta\">&lt;?php</span>\n<span class=\"qlc-var\">$x</span> = <span class=\"qlc-str\">'a'</span>; <span class=\"qlc-com\"># c</span>\n<span class=\"qlc-kw\">ECHO</span> <span class=\"qlc-lit\">TRUE</span>; <span class=\"qlc-meta\">?&gt;</span>\n</code></pre>",
    ),
    (
        "```py\n@dec\ndef f(): return rb\"x\" + f'''y''' # c\nNone\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Python\"><code class=\"language-python\"><span class=\"qlc-meta\">@dec</span>\n<span class=\"qlc-kw\">def</span> f(): <span class=\"qlc-kw\">return</span> <span class=\"qlc-str\">rb\"x\"</span> + <span class=\"qlc-str\">f'''y'''</span> <span class=\"qlc-com\"># c</span>\n<span class=\"qlc-lit\">None</span>\n</code></pre>",
    ),
    (
        "```ruby\ndef f(x) = @a + $b + :sym # c\nnil\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Ruby\"><code class=\"language-ruby\"><span class=\"qlc-kw\">def</span> f(x) = <span class=\"qlc-var\">@a</span> + <span class=\"qlc-var\">$b</span> + <span class=\"qlc-lit\">:sym</span> <span class=\"qlc-com\"># c</span>\n<span class=\"qlc-lit\">nil</span>\n</code></pre>",
    ),
    (
        "```rust\n#[derive(Debug)]\nfn f<'a>(x: &'a str) -> char { println!(\"{}\", r#\"raw\"#); '\\n' }\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Rust\"><code class=\"language-rust\"><span class=\"qlc-meta\">#[derive(Debug)]</span>\n<span class=\"qlc-kw\">fn</span> f&lt;'a&gt;(x: &amp;'a str) -&gt; char { <span class=\"qlc-meta\">println!</span>(<span class=\"qlc-str\">\"{}\"</span>, <span class=\"qlc-str\">r#\"raw\"#</span>); <span class=\"qlc-str\">'\\n'</span> }\n</code></pre>",
    ),
    (
        "```sql\nSELECT name FROM users WHERE id = 'it''s' AND x IS NULL; -- c\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"SQL\"><code class=\"language-sql\"><span class=\"qlc-kw\">SELECT</span> name <span class=\"qlc-kw\">FROM</span> users <span class=\"qlc-kw\">WHERE</span> id = <span class=\"qlc-str\">'it''s'</span> <span class=\"qlc-kw\">AND</span> x <span class=\"qlc-kw\">IS</span> <span class=\"qlc-lit\">NULL</span>; <span class=\"qlc-com\">-- c</span>\n</code></pre>",
    ),
    (
        "```swift\n@MainActor func f() -> String? { let s = \"\"\"\nx\"\"\"; return nil }\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"Swift\"><code class=\"language-swift\"><span class=\"qlc-meta\">@MainActor</span> <span class=\"qlc-kw\">func</span> f() -&gt; String? { <span class=\"qlc-kw\">let</span> s = <span class=\"qlc-str\">\"\"\"\nx\"\"\"</span>; <span class=\"qlc-kw\">return</span> <span class=\"qlc-lit\">nil</span> }\n</code></pre>",
    ),
    (
        "```ts\ninterface A { b: number; } type C = keyof A; const d = 10n;\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"TypeScript\"><code class=\"language-typescript\"><span class=\"qlc-kw\">interface</span> A { b: <span class=\"qlc-kw\">number</span>; } <span class=\"qlc-kw\">type</span> C = <span class=\"qlc-kw\">keyof</span> A; <span class=\"qlc-kw\">const</span> d = <span class=\"qlc-num\">10n</span>;\n</code></pre>",
    ),
    (
        "```yaml\n# c\nkey: \"v\"\n- name: yes\n  other: ~\n```",
        "<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\" data-lang=\"YAML\"><code class=\"language-yaml\"><span class=\"qlc-com\"># c</span>\n<span class=\"qlc-key\">key</span>: <span class=\"qlc-str\">\"v\"</span>\n- <span class=\"qlc-key\">name</span>: <span class=\"qlc-lit\">yes</span>\n  <span class=\"qlc-key\">other</span>: <span class=\"qlc-lit\">~</span>\n</code></pre>",
    ),
];

const PRE: &str = r#"<pre class="ql-code" dir="ltr" tabindex="0""#;

#[test]
fn one_sample_per_language() {
    let checker = Checker::new();
    let mut names: Vec<String> = Vec::new();
    for (input, expected) in SAMPLES {
        let out = render_markdown(input, HIGHLIGHT);
        assert_eq!(&out, expected, "input: {input:?}");
        checker.check(input, &out);
        assert!(out.contains(r#"<span class="qlc-"#), "no token: {input:?}");
        let name = out.split("data-lang=\"").nth(1).unwrap().split('"').next().unwrap();
        if !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    // The twenty languages of §5.2.
    assert_eq!(names.len(), 20, "{names:?}");
    assert_eq!(LANGS.len(), 22);
}

#[test]
fn every_info_string_of_the_table() {
    let table = [
        ("Bash", "bash", "bash sh shell zsh"),
        ("C", "c", "c h"),
        ("C++", "cpp", "cpp c++ cc cxx hpp"),
        ("C#", "csharp", "cs csharp c#"),
        ("CSS", "css", "css scss less"),
        ("Diff", "diff", "diff patch"),
        ("Go", "go", "go golang"),
        ("HTML / XML", "html", "html xml svg"),
        ("Java", "java", "java"),
        ("JavaScript", "javascript", "js javascript jsx mjs cjs"),
        ("JSON", "json", "json jsonc"),
        ("Kotlin", "kotlin", "kt kotlin kts"),
        ("PHP", "php", "php"),
        ("Python", "python", "py python python3"),
        ("Ruby", "ruby", "rb ruby"),
        ("Rust", "rust", "rs rust"),
        ("SQL", "sql", "sql mysql postgresql postgres sqlite"),
        ("Swift", "swift", "swift"),
        ("TypeScript", "typescript", "ts typescript tsx mts"),
        ("YAML", "yaml", "yaml yml"),
    ];
    let mut count = 0;
    for (name, class, infos) in table {
        for info in infos.split(' ') {
            count += 1;
            let lang = langs::lookup(info).unwrap_or_else(|| panic!("{info}"));
            assert_eq!((lang.name, lang.class), (name, class), "{info}");
            // Case and what follows a space or `{` do not matter.
            let upper = info.to_ascii_uppercase();
            assert_eq!(langs::lookup(&format!("{upper} {{1,3}}")).unwrap().name, name);
            assert_eq!(langs::lookup(&format!("{info}{{.x}}")).unwrap().name, name);
            let out = render_markdown(&format!("```{info}\nx\n```"), HIGHLIGHT);
            assert_eq!(
                out,
                format!(r#"{PRE} data-lang="{name}"><code class="language-{class}">x
</code></pre>"#)
            );
        }
    }
    assert_eq!(count, langs::aliases().len());
    for info in ["", "javascriptx", "j s", "{js}", "text", "plaintext", "<script>", "js\"", "rust,ignore"] {
        assert!(langs::lookup(info).is_none(), "{info:?}");
    }
}

#[test]
fn unknown_language_echoes_nothing() {
    // R10, X30, X31: the member's info string is never echoed.
    let checker = Checker::new();
    for info in ["js\" onclick=\"x", "<script>", "unknownlang", "x' y"] {
        let input = format!("```{info}\ncode\n```");
        let out = render_markdown(&input, HIGHLIGHT);
        assert_eq!(out, format!("{PRE}><code>code\n</code></pre>"), "{input:?}");
        checker.check(&input, &out);
        assert!(!out.contains("onclick") && !out.contains("script"));
    }
    // Without HIGHLIGHT the legacy class stays (escaped, as today).
    assert_eq!(
        render_markdown("```<script>\ncode\n```", 0),
        parse_markdown("```<script>\ncode\n```")
    );
}

#[test]
fn whitespace_is_kept_in_fences() {
    // §5.3 and R5: indentation and blank lines survive with HIGHLIGHT.
    let input = "intro\n```js\nfunction f() {\n    return 1;\n\n\n\t}\n```\n\n\nafter";
    assert_eq!(
        render_markdown(input, HIGHLIGHT),
        format!(
            "<p>intro</p>\n{PRE} data-lang=\"JavaScript\"><code class=\"language-javascript\"><span class=\"qlc-kw\">function</span> f() {{\n    <span class=\"qlc-kw\">return</span> <span class=\"qlc-num\">1</span>;\n\n\n\t}}\n</code></pre>\n<p>after</p>"
        )
    );
    // Without HIGHLIGHT, code blocks are exactly as today.
    assert_eq!(render_markdown(input, EMBEDS), parse_markdown(input));
    assert_eq!(render_markdown(input, PREVIEW), parse_markdown(input));
    // Tildes, longer fences, a trailing `\r`, a fence never closed.
    let cases = [
        ("~~~py\n  x = 1\n\n  y = 2\n~~~", "  x = 1\n\n  y = 2\n"),
        ("````\n```\n  inner\n````", "```\n  inner\n"),
        ("```\n  a\r\n\r\n  b\r\n```", "  a\n\n  b\n"),
        ("```\n  open\n\n  to the end", "  open\n\n  to the end"),
        ("```\n  ~~~\n  x\n   ```  \ny", "  ~~~\n  x\n"),
    ];
    for (input, code) in cases {
        let out = render_markdown(input, HIGHLIGHT);
        let body = out.split("<code").nth(1).unwrap();
        let body = &body[body.find('>').unwrap() + 1..body.find("</code>").unwrap()];
        let plain = body
            .split('<')
            .enumerate()
            .map(|(i, s)| if i == 0 { s } else { &s[s.find('>').unwrap() + 1..] })
            .collect::<String>();
        assert_eq!(plain, code, "input: {input:?}\noutput: {out}");
    }
    // Fences in quotes keep today's line handling.
    let out = render_markdown("> ```js\n>     quoted\n> ```", HIGHLIGHT);
    assert!(out.contains(">quoted\n</code>"), "{out}");
    // Outside fences, lines are still trimmed and blank lines dropped.
    assert_eq!(render_markdown("  a  \n\n\n  b", HIGHLIGHT), "<p>a\nb</p>");
}

#[test]
fn limits() {
    // X36 and §5.4: over 8 KiB or 400 lines, escaped but not highlighted.
    // 256 lines of 32 bytes: exactly 8 KiB.
    let line = format!("let a = 1;{}\n", " ".repeat(21));
    let at_limit = line.repeat(256);
    assert_eq!(at_limit.len(), MAX_BYTES);
    let out = render_markdown(&format!("```js\n{at_limit}```"), HIGHLIGHT);
    assert!(out.contains("qlc-kw"), "8 KiB is highlighted");
    let over = format!("{}let a = 1;{}\n", line.repeat(255), " ".repeat(22));
    assert_eq!(over.len(), MAX_BYTES + 1);
    let out = render_markdown(&format!("```js\n{over}```"), HIGHLIGHT);
    assert!(!out.contains("qlc-"), "8,193 bytes are not highlighted");
    assert!(out.starts_with(&format!(r#"{PRE} data-lang="JavaScript"><code class="language-javascript">let a = 1;   "#)));
    assert!(out.ends_with(&format!("{}\n</code></pre>", " ".repeat(22))), "whitespace kept");

    let lines = |n: usize| format!("```js\n{}```", "a<1\n".repeat(n));
    assert!(render_markdown(&lines(MAX_LINES), HIGHLIGHT).contains("qlc-"));
    let out = render_markdown(&lines(MAX_LINES + 1), HIGHLIGHT);
    assert!(!out.contains("qlc-"));
    assert!(out.contains("a&lt;1\na&lt;1\n"), "escaped, whitespace kept");
}

#[test]
fn preview_blocks() {
    // §5.5: whitespace kept (with HIGHLIGHT), no spans, no language.
    let input = "```js\nif (a) {\n    b(\"<i>\");\n}\n```";
    let out = render_markdown(input, HIGHLIGHT | PREVIEW);
    assert_eq!(
        out,
        "<pre class=\"ql-code ql-code--preview\" dir=\"ltr\"><code>if (a) {\n    b(\"&lt;i&gt;\");\n}\n</code></pre>"
    );
    assert_eq!(render_markdown(input, PREVIEW), parse_markdown(input));
}

#[test]
fn code_is_escaped_inside_tokens() {
    let checker = Checker::new();
    let cases = [
        // X32
        ("```js\n</code></pre><img src=x onerror=alert(1)>\n```", "&lt;/code&gt;&lt;/pre&gt;&lt;img src=x onerror=alert(<span class=\"qlc-num\">1</span>)&gt;\n"),
        // X33: one string span.
        ("```js\n\"</span><img src=x onerror=1>\"\n```", "<span class=\"qlc-str\">\"&lt;/span&gt;&lt;img src=x onerror=1&gt;\"</span>\n"),
        // X34: an unterminated comment runs to the end and is closed.
        ("```js\n/* never closed\nx\n```", "<span class=\"qlc-com\">/* never closed\nx\n</span>"),
        // X35
        ("```html\n<img src=x onerror=alert(1)>\n```", "<span class=\"qlc-tag\">&lt;img</span> <span class=\"qlc-attr\">src</span>=x <span class=\"qlc-attr\">onerror</span>=alert(1)<span class=\"qlc-tag\">&gt;</span>\n"),
        // Unterminated strings run to the end.
        ("```py\ns = '''open\n\n<b>\n```", "s = <span class=\"qlc-str\">'''open\n\n&lt;b&gt;\n</span>"),
        ("```c\nchar *s = \"a\\\"<b>\n```", "<span class=\"qlc-kw\">char</span> *s = <span class=\"qlc-str\">\"a\\\"&lt;b&gt;\n</span>"),
        ("```html\n<a title=\"x\n```", "<span class=\"qlc-tag\">&lt;a</span> <span class=\"qlc-attr\">title</span>=<span class=\"qlc-str\">\"x\n</span>"),
        ("```rust\nlet s = r##\"a\"# \"##; '\\u{1F600}' 'a 'b\n```", "<span class=\"qlc-kw\">let</span> s = <span class=\"qlc-str\">r##\"a\"# \"##</span>; <span class=\"qlc-str\">'\\u{1F600}'</span> 'a 'b\n"),
        ("```diff\n+<b>&\n```", "<span class=\"qlc-add\">+&lt;b&gt;&amp;</span>\n"),
    ];
    for (input, body) in cases {
        let out = render_markdown(input, HIGHLIGHT);
        checker.check(input, &out);
        let start = out.find("\">").unwrap();
        let start = out[start + 2..].find('>').unwrap() + start + 3;
        assert_eq!(&out[start..out.len() - "</code></pre>".len()], body, "input: {input:?}");
    }
}

#[test]
fn numbers_and_words() {
    let body = |code: &str| {
        let out = render_markdown(&format!("```rs\n{code}\n```"), HIGHLIGHT);
        let start = out.find("language-rust\">").unwrap() + "language-rust\">".len();
        out[start..out.len() - "\n</code></pre>".len()].to_string()
    };
    let num = |n: &str| format!(r#"<span class="qlc-num">{n}</span>"#);
    for n in ["0", "42", "1_000", "0x1F", "0o17", "0b1010", "1.5", "1e10", "2.5E-3", "10u32", "1.5f32", ".5"] {
        assert_eq!(body(n), num(n), "{n}");
    }
    assert_eq!(body("x1 a2b"), "x1 a2b");
    assert_eq!(body("1..2"), format!("{}..{}", num("1"), num("2")));
    assert_eq!(body("Self self_ fnx"), r#"<span class="qlc-kw">Self</span> self_ fnx"#);
    assert_eq!(body("x != y; !z"), "x != y; !z");
    // SQL keywords without case; Python's with case.
    let sql = render_markdown("```sql\nselect Select SELECT selected\n```", HIGHLIGHT);
    assert_eq!(sql.matches("qlc-kw").count(), 3, "{sql}");
    let py = render_markdown("```py\nNone none NONE\n```", HIGHLIGHT);
    assert_eq!(py.matches("qlc-lit").count(), 1, "{py}");
}

#[test]
fn spans_never_nest_and_always_close() {
    let checker = Checker::new();
    let infos = ["js", "py", "rust", "html", "diff", "yaml", "json", "bash", "php", "css", "sql", "rb", "cs", "c"];
    for input in super::random_inputs(3_000, 0x6c0d_e5ee_d000_0003) {
        for info in infos {
            let text = format!("```{info}\n{input}\n```");
            let out = render_markdown(&text, HIGHLIGHT);
            checker.check(&text, &out);
            let mut open = false;
            let mut rest = out.as_str();
            while let Some(k) = rest.find("<span class=\"qlc-").into_iter().chain(rest.find("</span>")).min() {
                if rest[k..].starts_with("</span>") {
                    if !open {
                        // A `</span>` of the parser's own other markup.
                        rest = &rest[k + 7..];
                        continue;
                    }
                    open = false;
                    rest = &rest[k + 7..];
                } else {
                    assert!(!open, "nested span\ninput: {text:?}\noutput: {out}");
                    open = true;
                    rest = &rest[k + 1..];
                }
            }
            assert!(!open, "unclosed span\ninput: {text:?}\noutput: {out}");
        }
    }
}

/// For every language, the highlighted text with its spans removed and its
/// entities read back is the code as written: nothing is lost, added or
/// reordered, multibyte characters included next to every token opener.
#[test]
fn highlighting_keeps_the_text() {
    use crate::highlight::highlight;
    const ATOMS: &[&str] = &[
        "é", "🔗", "ж", "\"", "'", "`", "\\", "/*", "*/", "//", "#", "--", "<!--", "-->", "<", ">",
        "</", "<a ", "=", "&", "r#", "r#\"", "b'", "'\\", "'é'", "b'é'", "'\\u{1F600}'", "$", "${",
        "$é", "@", "@@", "@é", ":", ":é", "é:", "- ", "\n", " ", "\t", "\r", "0x", "1.", ".5",
        "1e", "'''", "\"\"\"", "?>", "<?php", "#[", "#![", "!", "+", "@@ ", "~", "ab", "fn", "if",
        "true", "None", "#fff", "!important", "-1px", "50%", "x!", "r\"", "f'",
    ];
    let mut seed = 0x1234_5678_9abc_def1u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let strip = |html: &str| -> String {
        let mut text = String::new();
        let mut rest = html;
        while let Some(k) = rest.find('<') {
            text.push_str(&rest[..k]);
            rest = &rest[k + rest[k..].find('>').unwrap() + 1..];
        }
        text.push_str(rest);
        text.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
    };
    for lang in LANGS {
        for _ in 0..2_000 {
            let n = 1 + (next() % 24) as usize;
            let code: String = (0..n).map(|_| ATOMS[(next() % ATOMS.len() as u64) as usize]).collect();
            let mut out = String::new();
            highlight(lang, &code, &mut out);
            assert_eq!(strip(&out), code, "{}: {code:?}\n{out}", lang.name);
        }
    }
}
