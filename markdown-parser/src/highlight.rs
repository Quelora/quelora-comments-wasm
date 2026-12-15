/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! The code highlighter (`rich-content.md` §5): one forward pass over a code
//! block with the table of its language. Every step consumes at least one byte
//! and never moves back, look-aheads are bounded by the token they read, and no
//! regular expression is used, so the time is linear in the block's length.
//! Every piece of text is escaped; spans never nest and are always closed.

use crate::langs::{self, Esc, Lang, Mode};
use crate::push_escaped_text;

/// Blocks over these limits are escaped but not highlighted (§5.4).
pub const MAX_BYTES: usize = 8 * 1024;
pub const MAX_LINES: usize = 400;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Kw,
    Lit,
    Str,
    Com,
    Num,
    Meta,
    Var,
    Key,
    Tag,
    Attr,
    Add,
    Del,
}

impl Class {
    fn open(self) -> &'static str {
        match self {
            Class::Kw => r#"<span class="qlc-kw">"#,
            Class::Lit => r#"<span class="qlc-lit">"#,
            Class::Str => r#"<span class="qlc-str">"#,
            Class::Com => r#"<span class="qlc-com">"#,
            Class::Num => r#"<span class="qlc-num">"#,
            Class::Meta => r#"<span class="qlc-meta">"#,
            Class::Var => r#"<span class="qlc-var">"#,
            Class::Key => r#"<span class="qlc-key">"#,
            Class::Tag => r#"<span class="qlc-tag">"#,
            Class::Attr => r#"<span class="qlc-attr">"#,
            Class::Add => r#"<span class="qlc-add">"#,
            Class::Del => r#"<span class="qlc-del">"#,
        }
    }
}

/// Writes spans and the plain text between them, escaped.
struct Writer<'a> {
    src: &'a str,
    out: &'a mut String,
    /// Start of the plain text not yet written.
    plain: usize,
}

impl Writer<'_> {
    fn span(&mut self, start: usize, end: usize, class: Class) {
        if end <= start {
            return;
        }
        push_escaped_text(self.out, &self.src[self.plain..start]);
        self.out.push_str(class.open());
        push_escaped_text(self.out, &self.src[start..end]);
        self.out.push_str("</span>");
        self.plain = end;
    }

    fn finish(self) {
        push_escaped_text(self.out, &self.src[self.plain..]);
    }
}

/// Whether a block is small enough to highlight.
pub fn within_limits(code: &str) -> bool {
    code.len() <= MAX_BYTES && code.lines().count() <= MAX_LINES
}

/// Appends the highlighted, escaped `code` to `out`.
pub fn highlight(lang: &Lang, code: &str, out: &mut String) {
    let mut w = Writer { src: code, out, plain: 0 };
    match lang.mode {
        Mode::Diff => diff(code, &mut w),
        Mode::Markup => markup(code.as_bytes(), &mut w),
        Mode::Code => lex(lang, code.as_bytes(), &mut w),
    }
    w.finish();
}

// ─────────────────────────────────────────────────────────────
// Byte helpers
// ─────────────────────────────────────────────────────────────

fn at(b: &[u8], i: usize, pat: &str) -> bool {
    b.len() >= i + pat.len() && &b[i..i + pat.len()] == pat.as_bytes()
}

/// Index of the first `pat` at or after `from`, else `None`.
fn find(b: &[u8], from: usize, pat: &str) -> Option<usize> {
    let p = pat.as_bytes();
    if p.is_empty() || from >= b.len() {
        return None;
    }
    b[from..].windows(p.len()).position(|w| w == p).map(|k| from + k)
}

fn line_end(b: &[u8], i: usize) -> usize {
    b[i..].iter().position(|&c| c == b'\n').map_or(b.len(), |k| i + k)
}

fn is_space(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\r' || c == b'\n'
}

fn is_word_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c >= 0x80
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80
}

/// Whether `word` is in the space-separated `list`.
fn listed(list: &str, word: &[u8], nocase: bool) -> bool {
    if word.is_empty() || word.len() > 24 {
        return false;
    }
    list.split(' ').any(|k| {
        let k = k.as_bytes();
        if nocase { k.eq_ignore_ascii_case(word) } else { k == word }
    })
}

/// End of a string whose content starts at `i`: after the closing delimiter,
/// or the end of the block when it is never closed.
fn string_end(b: &[u8], mut i: usize, close: &str, esc: Esc) -> usize {
    while i < b.len() {
        if esc == Esc::Backslash && b[i] == b'\\' {
            i += 2;
            continue;
        }
        if at(b, i, close) {
            i += close.len();
            if esc == Esc::Double && at(b, i, close) {
                i += close.len();
                continue;
            }
            return i;
        }
        i += 1;
    }
    b.len()
}

/// End of a number starting at `i` (a digit, or `.` and a digit): decimal,
/// `0x`, `0o`, `0b`, `_` separators, a fraction, an exponent and an
/// alphabetic suffix (`10u32`, `1.5f`, `10n`, `10px`).
fn number_end(b: &[u8], mut i: usize, percent: bool) -> usize {
    let n = b.len();
    if b[i] == b'0' && i + 1 < n && matches!(b[i + 1], b'x' | b'X' | b'o' | b'O' | b'b' | b'B') {
        i += 2;
        while i < n && (b[i].is_ascii_hexdigit() || b[i] == b'_') {
            i += 1;
        }
    } else {
        while i < n && (b[i].is_ascii_digit() || b[i] == b'_') {
            i += 1;
        }
        if i + 1 < n && b[i] == b'.' && b[i + 1].is_ascii_digit() {
            i += 1;
            while i < n && (b[i].is_ascii_digit() || b[i] == b'_') {
                i += 1;
            }
        }
        if i + 1 < n && (b[i] == b'e' || b[i] == b'E') {
            let d = if matches!(b[i + 1], b'+' | b'-') { i + 2 } else { i + 1 };
            if d < n && b[d].is_ascii_digit() {
                i = d;
                while i < n && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
        }
    }
    while i < n && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
        i += 1;
    }
    if percent && i < n && b[i] == b'%' {
        i += 1;
    }
    i
}

// ─────────────────────────────────────────────────────────────
// Programming languages
// ─────────────────────────────────────────────────────────────

fn lex(lang: &Lang, b: &[u8], w: &mut Writer) {
    let f = lang.flags;
    let has = |flag: u32| f & flag != 0;
    let nocase = has(langs::NOCASE);
    let n = b.len();
    let mut i = 0;
    // Only spaces seen since the start of the line.
    let mut line_start = true;

    while i < n {
        let c = b[i];
        if c == b'\n' {
            line_start = true;
            i += 1;
            continue;
        }
        if is_space(c) {
            i += 1;
            continue;
        }
        let first = line_start;
        line_start = false;
        let prev = if i == 0 { b'\n' } else { b[i - 1] };

        // PHP open and close tags.
        if has(langs::PHP_TAGS) {
            let tag = ["<?php", "<?=", "?>"].into_iter().find(|t| at(b, i, t));
            if let Some(t) = tag {
                w.span(i, i + t.len(), Class::Meta);
                i += t.len();
                continue;
            }
        }

        // Comments.
        if lang
            .line_comments
            .iter()
            .any(|p| at(b, i, p) && (!has(langs::WORD_COMMENT) || is_space(prev) || prev == b';'))
        {
            let e = line_end(b, i);
            w.span(i, e, Class::Com);
            i = e;
            continue;
        }
        if let Some((open, close)) = lang.block_comment {
            if at(b, i, open) {
                let e = find(b, i + open.len(), close).map_or(n, |k| k + close.len());
                w.span(i, e, Class::Com);
                i = e;
                continue;
            }
        }

        // Directive lines (`#include`, `#region`).
        if has(langs::DIRECTIVE) && first && c == b'#' {
            let e = line_end(b, i);
            w.span(i, e, Class::Meta);
            i = e;
            continue;
        }

        // Rust attributes `#[…]` and `#![…]`, to the matching `]` or the line's end.
        if has(langs::RUST) && c == b'#' && (at(b, i + 1, "[") || at(b, i + 1, "![")) {
            let mut j = i + 1;
            let mut depth = 0usize;
            while j < n && b[j] != b'\n' {
                if b[j] == b'[' {
                    depth += 1;
                } else if b[j] == b']' {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        j += 1;
                        break;
                    }
                }
                j += 1;
            }
            w.span(i, j, Class::Meta);
            i = j;
            continue;
        }

        // YAML keys: `name:` at a line's start, after any `- `.
        if has(langs::YAML) && first {
            let mut s = i;
            while at(b, s, "- ") {
                s += 2;
                while s < n && b[s] == b' ' {
                    s += 1;
                }
            }
            let mut j = s;
            while j < n && (b[j].is_ascii_alphanumeric() || matches!(b[j], b'_' | b'-' | b'.' | b'/' | b' ') || b[j] >= 0x80) {
                j += 1;
            }
            if j > s && b[s] != b' ' && j < n && b[j] == b':' && (j + 1 == n || is_space(b[j + 1])) {
                w.span(s, j, Class::Key);
                i = j;
                continue;
            }
        }

        // Strings.
        let quote_ok = !has(langs::YAML) || is_space(prev) || matches!(prev, b'[' | b'{' | b',' | b':' | b'-');
        if quote_ok {
            if let Some(q) = lang.quotes.iter().find(|q| at(b, i, q.0)) {
                let e = string_end(b, i + q.0.len(), q.1, q.2);
                w.span(i, e, string_class(lang, b, e));
                i = e;
                continue;
            }
        }

        // Rust: char literals (`'a'`, `'\n'`, `'\u{1F600}'`); a lifetime is text.
        if has(langs::RUST) && c == b'\'' {
            if let Some(e) = rust_char_end(b, i) {
                w.span(i, e, Class::Str);
                i = e;
            } else {
                i += 1;
            }
            continue;
        }

        // Sigils.
        if c == b'$' && has(langs::DOLLAR_VAR) {
            if let Some(e) = dollar_end(b, i, has(langs::BASH)) {
                w.span(i, e, Class::Var);
                i = e;
                continue;
            }
        }
        if c == b'@' {
            let s = if has(langs::AT_VAR) && at(b, i, "@@") { i + 2 } else { i + 1 };
            if s < n && is_word_start(b[s]) && (has(langs::AT_META) || has(langs::AT_VAR) || has(langs::CSS)) {
                let mut e = s;
                while e < n && (is_word(b[e]) || (has(langs::CSS) && b[e] == b'-')) {
                    e += 1;
                }
                let class = if has(langs::AT_META) {
                    Class::Meta
                } else if has(langs::AT_VAR) {
                    Class::Var
                } else {
                    Class::Kw
                };
                w.span(i, e, class);
                i = e;
                continue;
            }
        }
        if c == b':' && has(langs::SYMBOL) && prev != b':' && i + 1 < n && is_word_start(b[i + 1]) {
            let mut e = i + 1;
            while e < n && is_word(b[e]) {
                e += 1;
            }
            w.span(i, e, Class::Lit);
            i = e;
            continue;
        }
        if has(langs::CSS) {
            if c == b'#' {
                let mut e = i + 1;
                while e < n && b[e].is_ascii_hexdigit() {
                    e += 1;
                }
                let digits = e - i - 1;
                if matches!(digits, 3 | 4 | 6 | 8) && !(e < n && (is_word(b[e]) || b[e] == b'-')) {
                    w.span(i, e, Class::Num);
                    i = e;
                    continue;
                }
            }
            if at(b, i, "!important") {
                w.span(i, i + 10, Class::Kw);
                i += 10;
                continue;
            }
        }
        if has(langs::YAML) && c == b'~' {
            w.span(i, i + 1, Class::Lit);
            i += 1;
            continue;
        }

        // Numbers.
        let word_char = |x: u8| is_word(x) || (has(langs::DOLLAR_WORD) && x == b'$') || (has(langs::CSS) && x == b'-');
        let after_word = is_word(prev) || (has(langs::DOLLAR_WORD) && prev == b'$');
        let leading_dot = c == b'.' && prev != b'.' && i + 1 < n && b[i + 1].is_ascii_digit();
        if (c.is_ascii_digit() || leading_dot) && !after_word {
            let e = number_end(b, i, has(langs::CSS));
            w.span(i, e, Class::Num);
            i = e;
            continue;
        }

        // Words.
        let starts_word = is_word_start(c)
            || (has(langs::DOLLAR_WORD) && c == b'$')
            || (has(langs::CSS) && c == b'-' && i + 1 < n && (is_word_start(b[i + 1]) || b[i + 1] == b'-'));
        if starts_word {
            let mut e = i + 1;
            while e < n && word_char(b[e]) {
                e += 1;
            }
            let word = &b[i..e];

            // String prefixes: Python `r"`, `f'''`, `rb"`; Rust `b"`, `r#"`, `br"`, `b'x'`.
            if let Some(end) = prefixed_string(lang, b, i, e) {
                w.span(i, end, Class::Str);
                i = end;
                continue;
            }
            // Rust macros: `name!` (not `!=`).
            if has(langs::RUST) && at(b, e, "!") && !at(b, e, "!=") {
                w.span(i, e + 1, Class::Meta);
                i = e + 1;
                continue;
            }
            if listed(lang.keywords, word, nocase) {
                w.span(i, e, Class::Kw);
            } else if listed(lang.literals, word, nocase) {
                w.span(i, e, Class::Lit);
            }
            i = e;
            continue;
        }

        i += 1;
    }
}

/// A string is a key when `:` follows it (JSON).
fn string_class(lang: &Lang, b: &[u8], end: usize) -> Class {
    if lang.flags & langs::JSON_KEY != 0 {
        let mut j = end;
        while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
            j += 1;
        }
        if j < b.len() && b[j] == b':' {
            return Class::Key;
        }
    }
    Class::Str
}

/// End of a string with a prefix word `b[i..e]`, if the word is one and a
/// quote follows it.
fn prefixed_string(lang: &Lang, b: &[u8], i: usize, e: usize) -> Option<usize> {
    let word = &b[i..e];
    if lang.flags & langs::PY_PREFIX != 0 {
        let prefix = word.len() <= 2 && word.iter().all(|c| b"rbfuRBFU".contains(c));
        if prefix && e < b.len() && (b[e] == b'"' || b[e] == b'\'') {
            let q = lang.quotes.iter().find(|q| at(b, e, q.0))?;
            return Some(string_end(b, e + q.0.len(), q.1, q.2));
        }
    }
    if lang.flags & langs::RUST != 0 {
        if word == b"r" || word == b"br" {
            let mut j = e;
            while j < b.len() && b[j] == b'#' && j - e < 255 {
                j += 1;
            }
            if j < b.len() && b[j] == b'"' {
                let hashes = j - e;
                let mut k = j + 1;
                while k < b.len() {
                    if b[k] == b'"' && b.len() - k > hashes && b[k + 1..k + 1 + hashes].iter().all(|&c| c == b'#') {
                        return Some(k + 1 + hashes);
                    }
                    k += 1;
                }
                return Some(b.len());
            }
        }
        if word == b"b" && e < b.len() {
            if b[e] == b'"' {
                return Some(string_end(b, e + 1, "\"", Esc::Backslash));
            }
            if b[e] == b'\'' {
                return rust_char_end(b, e);
            }
        }
    }
    None
}

/// End of a Rust char literal starting at the `'` at `i`, or `None` for a
/// lifetime or a label.
fn rust_char_end(b: &[u8], i: usize) -> Option<usize> {
    let n = b.len();
    if i + 1 >= n {
        return None;
    }
    if b[i + 1] == b'\\' {
        // `'\n'`, `'\''`, `'\x7f'`, `'\u{10FFFF}'`: at most 12 bytes.
        let mut j = i + 3;
        while j < n && j < i + 12 {
            if b[j] == b'\'' {
                return Some(j + 1);
            }
            if b[j] == b'\n' {
                return None;
            }
            j += 1;
        }
        return None;
    }
    // One character, possibly several bytes, then `'`.
    let len = match b[i + 1] {
        0x00..=0x7f => 1,
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        _ => 4,
    };
    let close = i + 1 + len;
    if b[i + 1] != b'\'' && b[i + 1] != b'\n' && close < n && b[close] == b'\'' {
        Some(close + 1)
    } else {
        None
    }
}

/// End of a `$` variable at `i`: `$name`; in Bash also `${…}` (to the line's
/// end at most) and `$1`, `$?`, `$#`, `$@`, `$$`, `$!`, `$*`, `$-`.
fn dollar_end(b: &[u8], i: usize, bash: bool) -> Option<usize> {
    let n = b.len();
    let s = i + 1;
    if s >= n {
        return None;
    }
    if is_word_start(b[s]) {
        let mut e = s + 1;
        while e < n && is_word(b[e]) {
            e += 1;
        }
        return Some(e);
    }
    if !bash {
        return None;
    }
    if b[s] == b'{' {
        let mut e = s + 1;
        while e < n && b[e] != b'}' && b[e] != b'\n' {
            e += 1;
        }
        return Some(if e < n && b[e] == b'}' { e + 1 } else { e });
    }
    if b[s].is_ascii_digit() || matches!(b[s], b'?' | b'#' | b'@' | b'$' | b'!' | b'*' | b'-') {
        return Some(s + 1);
    }
    None
}

// ─────────────────────────────────────────────────────────────
// HTML and XML
// ─────────────────────────────────────────────────────────────

fn markup(b: &[u8], w: &mut Writer) {
    let n = b.len();
    let mut i = 0;
    while i < n {
        if at(b, i, "<!--") {
            let e = find(b, i + 4, "-->").map_or(n, |k| k + 3);
            w.span(i, e, Class::Com);
            i = e;
            continue;
        }
        if at(b, i, "<!") || at(b, i, "<?") {
            let e = find(b, i + 2, ">").map_or(n, |k| k + 1);
            w.span(i, e, Class::Meta);
            i = e;
            continue;
        }
        let name_at = if at(b, i, "</") { i + 2 } else { i + 1 };
        if b[i] == b'<' && name_at < n && b[name_at].is_ascii_alphabetic() {
            i = tag(b, i, name_at, w);
            continue;
        }
        i += 1;
    }
}

/// Lexes one tag from its `<` at `i`; returns the index after it.
fn tag(b: &[u8], i: usize, name_at: usize, w: &mut Writer) -> usize {
    let n = b.len();
    let mut j = name_at;
    while j < n && (b[j].is_ascii_alphanumeric() || matches!(b[j], b':' | b'_' | b'.' | b'-')) {
        j += 1;
    }
    w.span(i, j, Class::Tag);
    let mut after_eq = false;
    while j < n {
        let c = b[j];
        if is_space(c) {
            j += 1;
        } else if c == b'>' {
            w.span(j, j + 1, Class::Tag);
            return j + 1;
        } else if at(b, j, "/>") {
            w.span(j, j + 2, Class::Tag);
            return j + 2;
        } else if c == b'"' || c == b'\'' {
            let close = if c == b'"' { "\"" } else { "'" };
            let e = string_end(b, j + 1, close, Esc::None);
            w.span(j, e, Class::Str);
            j = e;
            after_eq = false;
        } else if c == b'=' {
            after_eq = true;
            j += 1;
        } else {
            let mut e = j;
            while e < n && !is_space(b[e]) && !matches!(b[e], b'>' | b'=' | b'"' | b'\'') && !(b[e] == b'/' && at(b, e, "/>")) {
                e += 1;
            }
            let e = e.max(j + 1);
            if !after_eq && c != b'/' && c != b'<' {
                w.span(j, e, Class::Attr);
            }
            after_eq = false;
            j = e;
        }
    }
    n
}

// ─────────────────────────────────────────────────────────────
// Diffs
// ─────────────────────────────────────────────────────────────

fn diff(code: &str, w: &mut Writer) {
    let b = code.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let e = line_end(b, i);
        let class = if at(b, i, "@@") {
            Some(Class::Meta)
        } else if b[i] == b'+' {
            Some(Class::Add)
        } else if b[i] == b'-' {
            Some(Class::Del)
        } else {
            None
        };
        if let Some(class) = class {
            // A trailing `\r` stays outside the span.
            let end = if e > i && b[e - 1] == b'\r' { e - 1 } else { e };
            w.span(i, end, class);
        }
        i = e + 1;
    }
}
