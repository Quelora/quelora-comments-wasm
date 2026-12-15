/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

use wasm_bindgen::prelude::*;
use pulldown_cmark::{
    html, Alignment, BlockQuoteKind, CodeBlockKind, CowStr, Event, LinkType, Options, Parser, Tag, TagEnd,
    TextMergeStream,
};
use regex_lite::Regex;
use once_cell::sync::Lazy;

mod embed;
mod highlight;
mod langs;

// ─────────────────────────────────────────────────────────────
// Flags of `render_markdown` (rich-content.md §3.3)
// ─────────────────────────────────────────────────────────────

/// YouTube URLs become placeholders.
pub const EMBED_YOUTUBE: u32 = 0x0001;
/// Vimeo URLs become placeholders.
pub const EMBED_VIMEO: u32 = 0x0002;
/// Spotify URLs become placeholders.
pub const EMBED_SPOTIFY: u32 = 0x0004;
/// SoundCloud URLs become placeholders.
pub const EMBED_SOUNDCLOUD: u32 = 0x0008;
/// TikTok URLs become placeholders.
pub const EMBED_TIKTOK: u32 = 0x0010;
/// Fenced code keeps its whitespace and is highlighted.
pub const HIGHLIGHT: u32 = 0x0100;
/// Preview rendering: embeds become labelled links, code is not highlighted.
pub const PREVIEW: u32 = 0x0200;
/// Parser fidelity (task 8.4, findings R4, R5, R6, R11): the text is parsed
/// as typed (no entity decoding, no line cleaning), typed HTML and entities
/// show as text, links show their own text, and tables, task lists and
/// callouts render.
pub const FIDELITY: u32 = 0x0400;

const EMBEDS: u32 = EMBED_YOUTUBE | EMBED_VIMEO | EMBED_SPOTIFY | EMBED_SOUNDCLOUD | EMBED_TIKTOK;
/// Every flag this binary understands. Bits 5–7 are reserved for deferred
/// providers and bits 11–31 for later features; both are ignored.
const FEATURES: u32 = EMBEDS | HIGHLIGHT | PREVIEW | FIDELITY;
/// Placeholders per call; later provider URLs render as links (§4.1).
const MAX_EMBEDS: u32 = 3;
/// With FIDELITY, lists and block quotes nested deeper than this (together)
/// are written flat, so a comment cannot build an arbitrarily deep tree in
/// the page.
const MAX_NESTING: usize = 5;

/// A list or block quote open with FIDELITY, and whether its tags were
/// written (false beyond `MAX_NESTING`).
#[derive(Clone, Copy)]
enum Nest {
    List { ordered: bool, written: bool },
    Quote { written: bool },
}

impl Nest {
    fn written(self) -> bool {
        match self {
            Nest::List { written, .. } | Nest::Quote { written } => written,
        }
    }
}

// ─────────────────────────────────────────────────────────────
// Static Regex
// ─────────────────────────────────────────────────────────────

static GIPHY_REGEX: Lazy<Regex> = Lazy::new(|| {
    // Captura IDs alfanuméricos solamente. Es seguro por definición.
    // Grupo 1: notación markdown  ![...](giphy|ID)
    // Grupo 2: URL directa        https://media.giphy.com/media/ID/giphy.gif
    // Grupo 3: URL de página      https://giphy.com/gifs/...-ID
    Regex::new(
        r"!\[[^\]]*\]\(giphy\|([a-zA-Z0-9]+)(?:\|[^)]*)?\)|https?://media\.giphy\.com/media/([a-zA-Z0-9]+)/giphy\.gif|https?://giphy\.com/(?:gifs|stickers)/(?:[a-zA-Z0-9\-]+-)?([a-zA-Z0-9]+)"
    ).unwrap()
});

static MENTION_REGEX: Lazy<Regex> = Lazy::new(|| {
    // Captura alfanuméricos y guión bajo. Seguro por definición.
    Regex::new(r"@([a-zA-Z0-9_]+)").unwrap()
});

static URL_REGEX: Lazy<Regex> = Lazy::new(|| {
    // [^\s] captura todo lo que no sea espacio, INCLUYENDO comillas.
    // Por eso es vital escapar las comillas en el reemplazo más abajo.
    Regex::new(r"(https?://[^\s]+)").unwrap()
});

// ─────────────────────────────────────────────────────────────
// Helpers de Seguridad
// ─────────────────────────────────────────────────────────────

/// Valida protocolo (Anti-Javascript:)
fn is_safe_href(href: &str) -> bool {
    let lower = href.trim().to_lowercase();
    lower.starts_with("http://") ||
    lower.starts_with("https://") ||
    lower.starts_with("mailto:") ||
    lower.starts_with("#")
}

/// Escapa comillas (Anti-Attribute Injection).
/// Convierte `"` en `&quot;` para que no rompan el atributo `href="..."`.
fn escape_attr(text: &str) -> String {
    text.replace("\"", "&quot;")
}

/// Escapes an attribute value completely (`&`, `"`, `<`, `>`), so the value
/// the browser reads is exactly `text`. Used with FIDELITY; the other paths
/// keep `escape_attr`, whose output they must not change.
fn push_escaped_attr(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
}

/// Escapes text for an HTML text node the way pulldown-cmark's renderer escapes
/// `Event::Text` (`escape_html_body_text`: `&`, `<` and `>`), so text that this
/// parser re-emits as HTML renders exactly like text it leaves to the renderer
/// and can never open a tag (finding R1).
fn push_escaped_text(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
}

/// A string under construction whose bytes are either parser markup (written
/// as is) or member text (escaped on output).
struct Marked {
    s: String,
    markup: Vec<bool>,
}

impl Marked {
    fn new() -> Self {
        Marked { s: String::new(), markup: Vec::new() }
    }

    fn push(&mut self, part: &str, is_markup: bool) {
        self.s.push_str(part);
        self.markup.resize(self.s.len(), is_markup);
    }

    /// Writes `self.s[start..end]`: markup bytes as they are, text escaped.
    /// Runs change only at boundaries of whole pushes, so they are char
    /// boundaries.
    fn write_range(&self, out: &mut String, start: usize, end: usize) {
        let mut i = start;
        while i < end {
            let is_markup = self.markup[i];
            let mut j = i;
            while j < end && self.markup[j] == is_markup {
                j += 1;
            }
            if is_markup {
                out.push_str(&self.s[i..j]);
            } else {
                push_escaped_text(out, &self.s[i..j]);
            }
            i = j;
        }
    }
}

/// Turns the mentions and bare URLs of a text event into anchors, as the
/// parser always did: mentions first, then URLs over the result. Returns
/// `None` when the text holds neither, so the caller leaves it as text.
///
/// Only the text outside the inserted anchors is escaped; the anchors and their
/// `href` values are written exactly as before. (A URL that runs into a mention,
/// as in `https://e.com/@bob`, still takes the start of the mention's anchor into
/// its quoted `href`, as before; the rest of that anchor stays parser markup.)
fn link_text(text: &str) -> Option<String> {
    let mut marked = Marked::new();
    if MENTION_REGEX.is_match(text) {
        let mut last = 0;
        for caps in MENTION_REGEX.captures_iter(text) {
            let whole = caps.get(0).unwrap();
            let username = caps.get(1).unwrap().as_str(); // [a-zA-Z0-9_]+
            let safe_user = escape_attr(username);
            marked.push(&text[last..whole.start()], false);
            marked.push(
                &format!(
                    r##"<a href="#mention:{}" data-callback="mention:{}">@{}</a>"##,
                    safe_user, safe_user, safe_user
                ),
                true,
            );
            last = whole.end();
        }
        marked.push(&text[last..], false);
    } else if URL_REGEX.is_match(text) {
        marked.push(text, false);
    } else {
        return None;
    }

    let mut out = String::with_capacity(marked.s.len() + marked.s.len() / 8);
    let mut last = 0;
    for caps in URL_REGEX.captures_iter(&marked.s) {
        let m = caps.get(1).unwrap();
        marked.write_range(&mut out, last, m.start());
        let url = m.as_str();
        if is_safe_href(url) {
            out.push_str(&format!(
                r#"<a href="{}" class="ql-link-external" target="_blank" rel="noopener noreferrer">🔗 Open Link</a>"#,
                escape_attr(url)
            ));
        } else {
            marked.write_range(&mut out, m.start(), m.end());
        }
        last = m.end();
    }
    marked.write_range(&mut out, last, marked.s.len());
    Some(out)
}

/// Construye el HTML canónico para un GIF de Giphy dado su ID alfanumérico.
/// Centraliza el formato para que `Tag::Image` y `Event::Text` produzcan
/// salida idéntica.
fn giphy_html(id: &str) -> String {
    format!(
        r#"<div class="gif-container"><img src="https://media.giphy.com/media/{}/giphy.gif" alt="GIF" loading="lazy" style="max-width: 100%; height: auto; display: block; border-radius: 8px;" /></div>"#,
        id
    )
}

// ─────────────────────────────────────────────────────────────
// Rich text: embeds (rich-content.md §4.1)
// ─────────────────────────────────────────────────────────────

/// A text event with an embed flag set, processed left to right as GIFs,
/// mentions, URLs (placeholder, labelled link or link) and escaped text. The
/// text around a GIF is kept (R7). Returns `None` when the text holds none of
/// them, so the caller leaves it as text.
fn rich_text(text: &str, flags: u32, embeds_left: &mut u32) -> Option<String> {
    // The next match of each pattern at or after `pos`: `None` until searched,
    // `Some(None)` once the pattern has no further match. A pattern is
    // searched again only after `pos` has passed the start of its match, so
    // each one scans the text about once (linear time).
    let mut pos = 0;
    let mut gif: Option<Option<(usize, usize, usize, usize)>> = None; // start, end, id range
    let mut mention: Option<Option<(usize, usize)>> = None;
    let mut url: Option<Option<(usize, usize)>> = None;
    let mut out = String::new();
    let mut found = false;
    loop {
        if gif.is_none_or(|g| g.is_some_and(|g| g.0 < pos)) {
            gif = Some(GIPHY_REGEX.captures_at(text, pos).and_then(|c| {
                let whole = c.get(0)?;
                let id = c.get(1).or(c.get(2)).or(c.get(3))?;
                Some((whole.start(), whole.end(), id.start(), id.end()))
            }));
        }
        if mention.is_none_or(|m| m.is_some_and(|m| m.0 < pos)) {
            mention = Some(MENTION_REGEX.find_at(text, pos).map(|m| (m.start(), m.end())));
        }
        if url.is_none_or(|u| u.is_some_and(|u| u.0 < pos)) {
            url = Some(URL_REGEX.find_at(text, pos).map(|m| (m.start(), m.end())));
        }
        let (gif, mention, url) = (gif.flatten(), mention.flatten(), url.flatten());
        let g = gif.map_or(usize::MAX, |g| g.0);
        let m = mention.map_or(usize::MAX, |m| m.0);
        let u = url.map_or(usize::MAX, |u| u.0);
        let first = g.min(m).min(u);
        if first == usize::MAX {
            break;
        }
        found = true;
        push_escaped_text(&mut out, &text[pos..first]);
        if g == first {
            let (_, end, a, b) = gif.unwrap();
            out.push_str(&giphy_html(&text[a..b]));
            pos = end;
        } else if m == first {
            let (start, end) = mention.unwrap();
            let user = &text[start + 1..end]; // [a-zA-Z0-9_]+
            out.push_str(&format!(
                r##"<a href="#mention:{}" data-callback="mention:{}">@{}</a>"##,
                user, user, user
            ));
            pos = end;
        } else {
            let (start, end) = url.unwrap();
            push_url(&mut out, &text[start..end], flags, embeds_left);
            pos = end;
        }
    }
    if !found {
        return None;
    }
    push_escaped_text(&mut out, &text[pos..]);
    Some(out)
}

/// A bare URL with an embed flag set: a placeholder (or, in a preview, a
/// labelled link) when its trimmed form matches an enabled provider, followed
/// by the trimmed punctuation; otherwise today's link for the whole URL.
fn push_url(out: &mut String, url: &str, flags: u32, embeds_left: &mut u32) {
    let trimmed = embed::trim_trailing(url);
    let preview = flags & PREVIEW != 0;
    if preview || *embeds_left > 0 {
        if let Some(e) = embed::match_url(trimmed, flags) {
            if preview {
                embed::push_preview_link(out, &e);
            } else {
                *embeds_left -= 1;
                embed::push_placeholder(out, &e);
            }
            push_escaped_text(out, &url[trimmed.len()..]);
            return;
        }
    }
    if flags & FIDELITY != 0 {
        // R6: the link shows the URL as it was typed, once.
        if is_safe_href(url) {
            out.push_str(r#"<a href=""#);
            push_escaped_attr(out, url);
            out.push_str(r#"" class="ql-link-external ql-link-text" target="_blank" rel="noopener noreferrer">"#);
            push_escaped_text(out, url);
            out.push_str("</a>");
        } else {
            push_escaped_text(out, url);
        }
        return;
    }
    if is_safe_href(url) {
        out.push_str(&format!(
            r#"<a href="{}" class="ql-link-external" target="_blank" rel="noopener noreferrer">🔗 Open Link</a>"#,
            escape_attr(url)
        ));
    } else {
        push_escaped_text(out, url);
    }
}

// ─────────────────────────────────────────────────────────────
// FIDELITY markup (task 8.4)
// ─────────────────────────────────────────────────────────────

/// The opening tag of a Markdown link or autolink with FIDELITY: the same
/// protocol check as the other paths, every attribute value fully escaped,
/// and the link's own text after it (R6).
fn fidelity_link_open(dest_url: &str, title: &str) -> String {
    let mut out = String::with_capacity(dest_url.len() + 96);
    out.push_str(r#"<a href=""#);
    push_escaped_attr(&mut out, if is_safe_href(dest_url) { dest_url } else { "#unsafe-link-blocked" });
    out.push_str(r#"" class="ql-link-external ql-link-text" target="_blank" rel="noopener noreferrer""#);
    if !title.is_empty() {
        out.push_str(r#" title=""#);
        push_escaped_attr(&mut out, title);
        out.push('"');
    }
    out.push('>');
    out
}

/// The callout kinds of `> [!NOTE]` and its siblings (R11): the parser writes
/// the kind, the widget writes the translated title.
fn callout_kind(kind: BlockQuoteKind) -> &'static str {
    match kind {
        BlockQuoteKind::Note => "note",
        BlockQuoteKind::Tip => "tip",
        BlockQuoteKind::Important => "important",
        BlockQuoteKind::Warning => "warning",
        BlockQuoteKind::Caution => "caution",
    }
}

/// A table cell's opening tag with its column's alignment as a class.
fn table_cell_open(head: bool, align: Option<&Alignment>) -> &'static str {
    match (head, align) {
        (true, Some(Alignment::Left)) => r#"<th class="ql-align-left">"#,
        (true, Some(Alignment::Center)) => r#"<th class="ql-align-center">"#,
        (true, Some(Alignment::Right)) => r#"<th class="ql-align-right">"#,
        (true, _) => "<th>",
        (false, Some(Alignment::Left)) => r#"<td class="ql-align-left">"#,
        (false, Some(Alignment::Center)) => r#"<td class="ql-align-center">"#,
        (false, Some(Alignment::Right)) => r#"<td class="ql-align-right">"#,
        (false, _) => "<td>",
    }
}

/// Typed HTML that CommonMark reads as an HTML block, shown as the text it is
/// (R4): one paragraph, its lines kept.
fn html_block_as_text(block: &str) -> String {
    let mut out = String::with_capacity(block.len() + 16);
    out.push_str("<p>");
    for (i, line) in block.trim_end().split('\n').enumerate() {
        if i > 0 {
            out.push_str("<br />\n");
        }
        push_escaped_text(&mut out, line);
    }
    out.push_str("</p>\n");
    out
}

/// A footnote reference: its label, raised, with no link (R11).
fn footnote_ref(label: &str) -> String {
    let mut out = String::from(r#"<sup class="ql-footnote-ref">"#);
    push_escaped_text(&mut out, label);
    out.push_str("</sup>");
    out
}

/// The start of a footnote definition: its label, raised, with no id (R11).
fn footnote_open(label: &str) -> String {
    let mut out = String::from(r#"<div class="ql-footnote"><sup class="ql-footnote__label">"#);
    push_escaped_text(&mut out, label);
    out.push_str("</sup>");
    out
}

/// True for a table cell pulldown-cmark added to fill a short row: it has no
/// source of its own and sits at the start of the next line (or the end of
/// the text). A typed cell, even an empty one, starts after its `|`.
fn is_filled_cell(text: &str, range: &std::ops::Range<usize>) -> bool {
    range.is_empty() && (range.start == text.len() || text.as_bytes().get(range.start.wrapping_sub(1)) == Some(&b'\n'))
}

/// True when `source` is an entity reference (`&lt;`, `&#60;`, `&#x3C;`):
/// pulldown-cmark reports each as a text event of its own whose source range
/// is the reference.
fn is_entity_source(source: &str) -> bool {
    source.len() > 2 && source.starts_with('&') && source.ends_with(';')
}

// ─────────────────────────────────────────────────────────────
// Code blocks with HIGHLIGHT (rich-content.md §5)
// ─────────────────────────────────────────────────────────────

/// A fenced code block being collected.
struct CodeBlock {
    lang: Option<&'static langs::Lang>,
    text: String,
}

fn code_block_html(block: &CodeBlock, preview: bool) -> String {
    let mut out = String::with_capacity(block.text.len() + 96);
    if preview {
        out.push_str(r#"<pre class="ql-code ql-code--preview" dir="ltr"><code>"#);
        push_escaped_text(&mut out, &block.text);
    } else if let Some(lang) = block.lang {
        out.push_str(r#"<pre class="ql-code" dir="ltr" tabindex="0" data-lang=""#);
        out.push_str(lang.name);
        out.push_str(r#""><code class="language-"#);
        out.push_str(lang.class);
        out.push_str(r#"">"#);
        if highlight::within_limits(&block.text) {
            highlight::highlight(lang, &block.text, &mut out);
        } else {
            push_escaped_text(&mut out, &block.text);
        }
    } else {
        out.push_str(r#"<pre class="ql-code" dir="ltr" tabindex="0"><code>"#);
        push_escaped_text(&mut out, &block.text);
    }
    out.push_str("</code></pre>\n");
    out
}

// ─────────────────────────────────────────────────────────────
// Markdown → HTML
// ─────────────────────────────────────────────────────────────

/// Phase 0: typed entities become characters (R4; safe because raw HTML is
/// removed after parsing).
fn decode(input_text: &str) -> String {
    input_text
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
}

/// Phase 1: every line trimmed, empty lines dropped, quote lines rewritten as
/// `> ` and their trimmed rest (R5).
fn clean_lines(text_decoded: &str) -> String {
    let lines: Vec<&str> = text_decoded.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();

    let mut clean_text = String::with_capacity(text_decoded.len());
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with('>') {
            let content = line.trim_start_matches('>').trim();
            clean_text.push_str("> ");
            clean_text.push_str(content);
        } else {
            clean_text.push_str(line);
        }
        if i < lines.len() - 1 {
            clean_text.push('\n');
        }
    }
    clean_text
}

/// An opening fence (§5.3): three or more `` ` `` with no `` ` `` in the info
/// string, or three or more `~`. Returns the character and the length.
fn opening_fence(line: &str) -> Option<(u8, usize)> {
    let b = line.as_bytes();
    let ch = *b.first()?;
    if ch != b'`' && ch != b'~' {
        return None;
    }
    let len = b.iter().take_while(|&&c| c == ch).count();
    if len < 3 || (ch == b'`' && b[len..].contains(&b'`')) {
        return None;
    }
    Some((ch, len))
}

/// Phase 1 with HIGHLIGHT: as `clean_lines`, except that the lines inside a
/// fenced code block, blank ones included, pass unchanged (a trailing `\r`
/// removed) up to its closing fence or the end of the text (§5.3).
fn clean_lines_keeping_fences(text_decoded: &str) -> String {
    let mut lines: Vec<std::borrow::Cow<str>> = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    for raw in text_decoded.lines() {
        let line = raw.trim();
        if let Some((ch, len)) = fence {
            if line.len() >= len && line.bytes().all(|c| c == ch) {
                fence = None;
                lines.push(line.into());
            } else {
                lines.push(raw.strip_suffix('\r').unwrap_or(raw).into());
            }
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if line.starts_with('>') {
            let content = line.trim_start_matches('>').trim();
            lines.push(format!("> {content}").into());
            continue;
        }
        fence = opening_fence(line);
        lines.push(line.into());
    }
    lines.join("\n")
}

/// The original entry point: today's output, byte for byte, except the
/// escaping of R1.
#[wasm_bindgen]
pub fn parse_markdown(input_text: &str) -> String {
    render(input_text, 0)
}

/// The rich content entry point (rich-content.md §3.1). `flags` selects the
/// behavior (§3.3); unknown bits are ignored, and
/// `render_markdown(t, 0) == parse_markdown(t)` for every `t`.
#[wasm_bindgen]
pub fn render_markdown(input_text: &str, flags: u32) -> String {
    render(input_text, flags & FEATURES)
}

/// The flags this binary understands; the widget sends only these.
#[wasm_bindgen]
pub fn render_features() -> u32 {
    FEATURES
}

fn render(input_text: &str, flags: u32) -> String {
    let embeds = flags & EMBEDS;
    let highlight = flags & HIGHLIGHT != 0;
    let preview = flags & PREVIEW != 0;
    let fidelity = flags & FIDELITY != 0;

    // With FIDELITY the text is parsed as it was typed: no decoding (R4) and
    // no line cleaning (R5). Otherwise phases 0 and 1 run as they always did.
    let clean_text = if fidelity {
        input_text.to_string()
    } else {
        // Phase 0: Decode (Seguro porque filtramos HTML crudo después)
        let text_decoded = decode(input_text);

        // Phase 1: Clean Lines
        if highlight {
            clean_lines_keeping_fences(&text_decoded)
        } else {
            clean_lines(&text_decoded)
        }
    };

    // Phase 2: Parse
    let mut options = Options::empty();
    options.insert(Options::ENABLE_GFM);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    if fidelity {
        // R11: tables, task lists and footnotes. Footnotes are written
        // without ids or links (`footnote_*`): their labels are the member's,
        // would collide between comments and would name elements of the page.
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_TASKLISTS);
        options.insert(Options::ENABLE_FOOTNOTES);
    }

    let parser = Parser::new_ext(&clean_text, options);
    // With an embed flag, adjacent text events are merged first: pulldown-cmark
    // splits text at a `_` or `*` that opens no emphasis, which would cut a URL
    // such as `https://youtu.be/_bcdefghijk` short. Without one, the events are
    // today's. With FIDELITY they are always merged, an entity reference is
    // first given back as typed (R4: the renderer then escapes its `&`), and
    // the empty cells pulldown-cmark adds to fill a short table row are left
    // out, so a few typed bytes cannot ask for thousands of cells.
    let source: Box<dyn Iterator<Item = Event<'_>> + '_> = if fidelity {
        let text = clean_text.as_str();
        Box::new(TextMergeStream::new(parser.into_offset_iter().filter_map(move |(event, range)| {
            match event {
                Event::Text(t) if is_entity_source(&text[range.clone()]) && *t != text[range.clone()] => {
                    Some(Event::Text(CowStr::Borrowed(&text[range])))
                }
                Event::Start(Tag::TableCell) | Event::End(TagEnd::TableCell) if is_filled_cell(text, &range) => None,
                other => Some(other),
            }
        })))
    } else if embeds != 0 {
        Box::new(TextMergeStream::new(parser))
    } else {
        Box::new(parser)
    };

    // ── Estado mutable ──────────────────────────────────────────────────────
    let mut inside_link      = false;
    let mut inside_giphy_img = false; // true mientras estamos dentro de Tag::Image con giphy|
    let mut list_depth: i32  = 0;
    const MAX_LIST_DEPTH: i32 = 5;
    // Where a URL must not become an embed (§4.1): quotes, image alt text and
    // code blocks keep today's text handling.
    let mut quote_depth: u32 = 0;
    let mut image_depth: u32 = 0;
    let mut inside_code_block = false;
    // With HIGHLIGHT, the fenced code block being collected.
    let mut code: Option<CodeBlock> = None;
    let mut embeds_left = MAX_EMBEDS;
    // FIDELITY state: list kinds by depth, the HTML block being collected and
    // the table being written.
    let mut nest: Vec<Nest> = Vec::new();
    let mut nest_written = 0usize;
    let mut html_block: Option<String> = None;
    let mut table_aligns: Vec<Alignment> = Vec::new();
    let mut table_cell = 0usize;
    let mut in_table = false;
    let mut in_table_head = false;
    let mut table_body_open = false;

    let events = source.map(|event| match event {

        // ─── Imágenes Giphy: intercepción temprana ────────────────────────────
        //
        // pulldown-cmark parsea `![GIF](giphy|ID)` como:
        //   Event::Start(Tag::Image { dest_url: "giphy|ID", .. })
        //   Event::Text("GIF")          ← texto alt
        //   Event::End(TagEnd::Image)
        //
        // Si lo dejamos pasar, el renderer emite `<img src="giphy%7CID">` —
        // la `|` URL-encoded — y GIPHY_REGEX nunca llega a ejecutarse porque
        // el evento nunca llega a Event::Text en este flujo.
        //
        // Solución: detectar `dest_url` que empieza con "giphy|" en
        // Tag::Image, emitir el HTML correcto de inmediato, y activar la
        // bandera `inside_giphy_img` para suprimir los dos eventos siguientes
        // (alt text y cierre) que el parser todavía va a emitir.

        Event::Start(Tag::Image { dest_url, .. }) => {
            let url_str = dest_url.as_ref();

            if url_str.starts_with("giphy|") {
                // Extraer el ID — todo lo que sigue al primer '|', ignorando
                // cualquier parámetro adicional separado por otro '|'.
                let raw_id = &url_str["giphy|".len()..];
                let id = raw_id.split('|').next().unwrap_or("").trim();

                // Validar que el ID sea estrictamente alfanumérico para evitar
                // cualquier inyección aunque el origen sea el propio cliente.
                if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric()) {
                    inside_giphy_img = true;
                    return Event::Html(CowStr::from(giphy_html(id)));
                }
            }

            // Imagen normal (no Giphy): suprimir para no exponer rutas de
            // archivo arbitrarias en src. Las imágenes externas se manejan
            // mediante las URLs capturadas por URL_REGEX en Event::Text.
            image_depth += 1;
            Event::Html(CowStr::from(""))
        }

        Event::End(TagEnd::Image) => {
            if inside_giphy_img {
                inside_giphy_img = false;
                // El HTML del gif ya fue emitido en Start; no emitir nada aquí.
                return Event::Html(CowStr::from(""));
            }
            image_depth = image_depth.saturating_sub(1);
            Event::Html(CowStr::from(""))
        }

        // ─── Limpieza y Seguridad HTML ───────────────────────────────────────
        Event::Start(Tag::Heading { .. }) => Event::Html(CowStr::from("<p><strong>")),
        Event::End(TagEnd::Heading(_))   => Event::Html(CowStr::from("</strong></p>")),
        // With FIDELITY typed HTML is shown as text (R4); otherwise removed.
        Event::Start(Tag::HtmlBlock) if fidelity => {
            html_block = Some(String::new());
            Event::Html(CowStr::from(""))
        }
        Event::End(TagEnd::HtmlBlock) if fidelity => {
            let block = html_block.take().unwrap_or_default();
            Event::Html(CowStr::from(html_block_as_text(&block)))
        }
        Event::Html(h) if fidelity => {
            if let Some(block) = html_block.as_mut() {
                block.push_str(&h);
                Event::Html(CowStr::from(""))
            } else {
                Event::Text(h)
            }
        }
        Event::InlineHtml(h) if fidelity => Event::Text(h),
        Event::Html(_) | Event::InlineHtml(_) => Event::Html(CowStr::from("")), // Borrar HTML crudo

        // ─── FIDELITY: line breaks, lists, tables, task lists (R5, R11) ──────
        // A line break typed in the comment is a line break on the page.
        Event::SoftBreak if fidelity => Event::HardBreak,
        Event::Start(Tag::List(start)) if fidelity => {
            let written = nest_written < MAX_NESTING;
            nest.push(Nest::List { ordered: start.is_some(), written });
            if !written {
                return Event::Html(CowStr::from(""));
            }
            nest_written += 1;
            Event::Html(CowStr::from(match start {
                None => "<ul>\n".to_string(),
                Some(1) => "<ol>\n".to_string(),
                Some(n) => format!("<ol start=\"{n}\">\n"),
            }))
        }
        Event::End(TagEnd::List(_)) if fidelity => match nest.pop() {
            Some(Nest::List { ordered, written: true }) => {
                nest_written -= 1;
                Event::Html(CowStr::from(if ordered { "</ol>\n" } else { "</ul>\n" }))
            }
            _ => Event::Html(CowStr::from("")),
        },
        // Items of a list beyond the limit become lines of the item around it.
        Event::Start(Tag::Item) if fidelity => {
            let written = nest.last().is_some_and(|n| n.written());
            Event::Html(CowStr::from(if written { "<li>" } else { "<br />" }))
        }
        Event::End(TagEnd::Item) if fidelity => {
            let written = nest.last().is_some_and(|n| n.written());
            Event::Html(CowStr::from(if written { "</li>\n" } else { "" }))
        }
        Event::TaskListMarker(checked) => Event::Html(CowStr::from(if checked {
            r#"<input type="checkbox" checked="" disabled="">"#
        } else {
            r#"<input type="checkbox" disabled="">"#
        })),
        Event::Start(Tag::Table(aligns)) => {
            table_aligns = aligns;
            in_table = true;
            table_body_open = false;
            Event::Html(CowStr::from(r#"<div class="ql-table"><table>"#))
        }
        Event::End(TagEnd::Table) => {
            in_table = false;
            Event::Html(CowStr::from(if table_body_open {
                "</tbody></table></div>\n"
            } else {
                "</table></div>\n"
            }))
        }
        Event::Start(Tag::TableHead) => {
            in_table_head = true;
            table_cell = 0;
            Event::Html(CowStr::from("<thead><tr>"))
        }
        Event::End(TagEnd::TableHead) => {
            in_table_head = false;
            Event::Html(CowStr::from("</tr></thead>"))
        }
        Event::Start(Tag::TableRow) => {
            table_cell = 0;
            if table_body_open {
                Event::Html(CowStr::from("<tr>"))
            } else {
                table_body_open = true;
                Event::Html(CowStr::from("<tbody><tr>"))
            }
        }
        Event::End(TagEnd::TableRow) => Event::Html(CowStr::from("</tr>")),
        Event::Start(Tag::TableCell) => {
            let open = table_cell_open(in_table_head, table_aligns.get(table_cell));
            table_cell += 1;
            Event::Html(CowStr::from(open))
        }
        Event::FootnoteReference(label) => Event::Html(CowStr::from(footnote_ref(&label))),
        Event::Start(Tag::FootnoteDefinition(label)) => Event::Html(CowStr::from(footnote_open(&label))),
        Event::End(TagEnd::FootnoteDefinition) => Event::Html(CowStr::from("</div>\n")),
        Event::End(TagEnd::TableCell) => {
            Event::Html(CowStr::from(if in_table_head { "</th>" } else { "</td>" }))
        }

        // ─── Estructura y Anti-DoS ───────────────────────────────────────────
        Event::Start(Tag::List(_)) => {
            list_depth += 1;
            Event::Html(CowStr::from(""))
        }
        Event::End(TagEnd::List(_)) => {
            list_depth -= 1;
            Event::Html(CowStr::from(""))
        }
        Event::Start(Tag::Item) => {
            if list_depth > MAX_LIST_DEPTH { Event::Html(CowStr::from("")) }
            else { Event::Html(CowStr::from("<span class='ql-list-item'>")) }
        }
        Event::End(TagEnd::Item) => {
            if list_depth > MAX_LIST_DEPTH { Event::Html(CowStr::from("")) }
            else { Event::Html(CowStr::from("</span><br>")) }
        }
        Event::Start(Tag::BlockQuote(kind)) => {
            quote_depth += 1;
            if fidelity {
                // Quotes beyond the limit continue the container around them;
                // a callout (`> [!NOTE]`) keeps its kind (R11).
                let written = nest_written < MAX_NESTING;
                nest.push(Nest::Quote { written });
                if !written {
                    return Event::Html(CowStr::from(""));
                }
                nest_written += 1;
                if let Some(kind) = kind {
                    return Event::Html(CowStr::from(format!(
                        r#"<blockquote class="ql-quote ql-callout" data-callout="{}"><p class="ql-callout__title"></p>"#,
                        callout_kind(kind)
                    )));
                }
            }
            Event::Html(CowStr::from(r#"<blockquote class="ql-quote">"#))
        }
        Event::End(TagEnd::BlockQuote(kind)) => {
            quote_depth = quote_depth.saturating_sub(1);
            if fidelity {
                match nest.pop() {
                    Some(Nest::Quote { written: true }) => nest_written -= 1,
                    _ => return Event::Html(CowStr::from("")),
                }
            }
            Event::End(TagEnd::BlockQuote(kind))
        }

        // ─── Bloques de código ───────────────────────────────────────────────
        Event::Start(Tag::CodeBlock(kind)) => {
            inside_code_block = true;
            if highlight {
                let lang = match &kind {
                    CodeBlockKind::Fenced(info) => langs::lookup(info),
                    CodeBlockKind::Indented => None,
                };
                code = Some(CodeBlock { lang, text: String::new() });
                return Event::Html(CowStr::from(""));
            }
            Event::Start(Tag::CodeBlock(kind))
        }
        Event::End(TagEnd::CodeBlock) => {
            inside_code_block = false;
            match code.take() {
                Some(block) => Event::Html(CowStr::from(code_block_html(&block, preview))),
                None => Event::End(TagEnd::CodeBlock),
            }
        }

        // ─── SEGURIDAD CRÍTICA: Enlaces Markdown ─────────────────────────────
        Event::Start(Tag::Link { link_type, dest_url, title, .. }) if fidelity => {
            inside_link = true;
            // An e-mail autolink (`<a@b.co>`) carries the bare address.
            let dest = if link_type == LinkType::Email {
                CowStr::from(format!("mailto:{dest_url}"))
            } else {
                dest_url
            };
            Event::Html(CowStr::from(fidelity_link_open(&dest, &title)))
        }
        Event::Start(Tag::Link { dest_url, title, .. }) => {
            inside_link = true;

            // 1. Validar Protocolo
            let url_checked = if is_safe_href(&dest_url) {
                dest_url
            } else {
                CowStr::from("#unsafe-link-blocked")
            };

            // 2. Escapar Comillas
            let url_safe   = escape_attr(&url_checked);
            let title_safe = escape_attr(&title);

            let title_attr = if title.is_empty() {
                String::new()
            } else {
                format!(" title=\"{}\"", title_safe)
            };

            let html = format!(
                r#"<a href="{}" class="ql-link-external" target="_blank" rel="noopener noreferrer"{}>🔗 Open Link"#,
                url_safe, title_attr
            );

            Event::Html(CowStr::from(html))
        }

        Event::End(TagEnd::Link) => {
            inside_link = false;
            Event::Html(CowStr::from("</a>"))
        }

        // ─── Procesamiento de Texto ──────────────────────────────────────────
        Event::Text(text) => {
            // With HIGHLIGHT the code block's text is collected and written
            // when the block ends.
            if let Some(block) = code.as_mut() {
                block.text.push_str(&text);
                return Event::Html(CowStr::from(""));
            }

            // Suprimir el texto alt que pulldown-cmark emite dentro de una
            // imagen Giphy ya procesada — el gif ya fue renderizado en Start.
            if inside_giphy_img {
                return Event::Html(CowStr::from(""));
            }

            if inside_link { return Event::Text(text); }

            // With FIDELITY: code is code, and everything else is read left to
            // right as GIFs, mentions, URLs and text; quotes, tables and image
            // alt text get links but no embeds.
            if fidelity {
                if inside_code_block {
                    return Event::Text(text);
                }
                let here = if quote_depth == 0 && image_depth == 0 && !in_table {
                    flags
                } else {
                    flags & !EMBEDS
                };
                return match rich_text(&text, here, &mut embeds_left) {
                    Some(html) => Event::Html(CowStr::from(html)),
                    None => Event::Text(text),
                };
            }

            // With an embed flag: GIFs, mentions, URLs and text left to right.
            if embeds != 0 && quote_depth == 0 && image_depth == 0 && !inside_code_block {
                return match rich_text(&text, flags, &mut embeds_left) {
                    Some(html) => Event::Html(CowStr::from(html)),
                    None => Event::Text(text),
                };
            }

            // Giphy via URL directa en texto plano (fallback para comentarios
            // migrados que usen la URL completa en lugar de la notación markdown).
            if let Some(caps) = GIPHY_REGEX.captures(&text) {
                if let Some(id_match) = caps.get(1).or(caps.get(2)).or(caps.get(3)) {
                    let id = id_match.as_str(); // Alphanum only
                    return Event::Html(CowStr::from(giphy_html(id)));
                }
            }

            // Mentions and bare URLs become anchors; the rest of the text is
            // escaped (R1).
            if let Some(html) = link_text(&text) {
                return Event::Html(CowStr::from(html));
            }

            Event::Text(text)
        }

        _ => event,
    });

    let mut html_output = String::new();
    html::push_html(&mut html_output, events);

    html_output.trim().to_string()
}

#[cfg(test)]
mod tests;
