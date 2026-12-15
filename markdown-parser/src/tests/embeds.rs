/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! The provider patterns of `rich-content.md` §4.4 (matching and refused
//! inputs), the URL rules of §4.1 and the markup of §4.2.

use super::{Checker, LINK_OPEN};
use crate::embed::{match_url, trim_trailing, Provider};
use crate::{
    render_markdown, EMBEDS, EMBED_SOUNDCLOUD, EMBED_SPOTIFY, EMBED_TIKTOK, EMBED_VIMEO,
    EMBED_YOUTUBE, FIDELITY, HIGHLIGHT, PREVIEW,
};

const ID: &str = "dQw4w9WgXcQ";

/// Asserts that `url` matches `provider` with this canonical link, player and
/// frame size.
fn accepts(url: &str, provider: Provider, canonical: &str, player: &str, size: (&str, &str)) {
    let e = match_url(url, EMBEDS).unwrap_or_else(|| panic!("refused: {url}"));
    assert_eq!(e.provider, provider, "{url}");
    assert_eq!(e.canonical, canonical, "{url}");
    assert_eq!(e.player, player, "{url}");
    assert_eq!((e.width, e.height), size, "{url}");
    // Only its own bit enables it.
    let bit = match provider {
        Provider::YouTube => EMBED_YOUTUBE,
        Provider::Vimeo => EMBED_VIMEO,
        Provider::Spotify => EMBED_SPOTIFY,
        Provider::SoundCloud => EMBED_SOUNDCLOUD,
        Provider::TikTok => EMBED_TIKTOK,
    };
    assert!(match_url(url, bit).is_some(), "{url}");
    assert!(match_url(url, EMBEDS & !bit).is_none(), "{url}");
}

fn refuses(url: &str) {
    assert_eq!(match_url(url, EMBEDS), None, "{url}");
    // As text it stays today's link for the whole URL.
    let out = render_markdown(url, EMBEDS);
    assert!(!out.contains("ql-embed"), "{url}: {out}");
}

const YT: (&str, &str) = ("560", "315");

fn yt(canonical_query: &str, player_query: &str) -> (String, String) {
    (
        format!("https://www.youtube.com/watch?v={ID}{canonical_query}"),
        format!("https://www.youtube-nocookie.com/embed/{ID}{player_query}"),
    )
}

#[test]
fn youtube_patterns() {
    let (c, p) = yt("", "");
    // Y1
    for url in [
        format!("https://www.youtube.com/watch?v={ID}"),
        format!("http://youtube.com/watch?v={ID}"),
        format!("https://m.youtube.com/watch?v={ID}"),
        format!("https://www.youtube.com/watch?feature=share&v={ID}"),
        format!("https://www.youtube.com/watch?v={ID}&list=PL1&index=2"),
        format!("https://www.youtube.com/watch?v={ID}#comments"),
    ] {
        accepts(&url, Provider::YouTube, &c, &p, YT);
    }
    // Y2
    for url in [
        format!("https://youtu.be/{ID}"),
        format!("https://youtu.be/{ID}/"),
        format!("https://youtu.be/{ID}?si=AbC"),
    ] {
        accepts(&url, Provider::YouTube, &c, &p, YT);
    }
    // Y3: live and embed are ordinary videos; Shorts are portrait.
    accepts(&format!("https://www.youtube.com/live/{ID}?si=x"), Provider::YouTube, &c, &p, YT);
    accepts(&format!("https://youtube.com/embed/{ID}"), Provider::YouTube, &c, &p, YT);
    let shorts = match_url(&format!("https://www.youtube.com/shorts/{ID}?t=5"), EMBEDS).unwrap();
    assert_eq!(shorts.canonical, format!("https://www.youtube.com/shorts/{ID}"));
    assert_eq!(shorts.player, p);
    assert_eq!((shorts.shape, shorts.width, shorts.height), ("portrait", "315", "560"));
    // Y4
    accepts(&format!("https://www.youtube-nocookie.com/embed/{ID}"), Provider::YouTube, &c, &p, YT);
    accepts(&format!("https://youtube-nocookie.com/embed/{ID}/"), Provider::YouTube, &c, &p, YT);

    for url in [
        "https://www.youtube.com/watch?v=dQw4w9WgXc",
        "https://www.youtube.com/watch?v=dQw4w9WgXcQx",
        "https://www.youtube.com/watch?vv=dQw4w9WgXcQ",
        "https://www.youtube.com/watch?x=1&v=dQw4w9WgX!Q",
        "https://www.youtube.com/WATCH?v=dQw4w9WgXcQ",
        "https://www.youtube.com/playlist?list=PL1",
        "https://www.youtube.com/@channel",
        "https://music.youtube.com/watch?v=dQw4w9WgXcQ",
        "https://www.youtu.be/dQw4w9WgXcQ",
        "https://youtu.be/dQw4w9WgXcQ/extra",
        "https://www.youtube.com/shorts/abc",
        "https://www.youtube.com/clip/dQw4w9WgXcQ",
        "https://www.youtube-nocookie.com/watch?v=dQw4w9WgXcQ",
        "ftp://youtu.be/dQw4w9WgXcQ",
        "https://youtu.be:443/dQw4w9WgXcQ",
        "https://user@youtu.be/dQw4w9WgXcQ",
    ] {
        refuses(url);
    }
}

#[test]
fn youtube_start_times() {
    let cases = [
        ("?t=42", Some(42)),
        ("?t=42s", Some(42)),
        ("?start=90", Some(90)),
        ("?t=1m30s", Some(90)),
        ("?t=1h2m3s", Some(3723)),
        ("?t=2h", Some(7200)),
        ("?si=x&t=10", Some(10)),
        ("?t=86400", Some(86_400)),
        ("?t=86401", None),
        ("?t=999999", None),
        ("?t=0", None),
        ("?t=abc", None),
        ("?t=1x", None),
        ("?t=1s2m", None),
        ("?tt=42", None),
        ("#t=42", None),
    ];
    for (query, start) in cases {
        let url = format!("https://youtu.be/{ID}{query}");
        let (c, p) = match start {
            Some(s) => yt(&format!("&t={s}s"), &format!("?start={s}")),
            None => yt("", ""),
        };
        accepts(&url, Provider::YouTube, &c, &p, YT);
    }
    let (c, p) = yt("&t=90s", "?start=90");
    accepts(&format!("https://www.youtube.com/watch?v={ID}&t=1m30s#x"), Provider::YouTube, &c, &p, YT);
}

#[test]
fn vimeo_patterns() {
    let size = ("640", "360");
    let plain = ("https://vimeo.com/76979871", "https://player.vimeo.com/video/76979871?dnt=1");
    // V1
    for url in ["https://vimeo.com/76979871", "https://www.vimeo.com/76979871/", "https://vimeo.com/76979871?share=copy"] {
        accepts(url, Provider::Vimeo, plain.0, plain.1, size);
    }
    accepts(
        "https://vimeo.com/76979871/abcdef1234",
        Provider::Vimeo,
        "https://vimeo.com/76979871/abcdef1234",
        "https://player.vimeo.com/video/76979871?dnt=1&h=abcdef1234",
        size,
    );
    accepts(
        "https://vimeo.com/76979871/abcdef1234#t=1m2s",
        Provider::Vimeo,
        "https://vimeo.com/76979871/abcdef1234#t=62s",
        "https://player.vimeo.com/video/76979871?dnt=1&h=abcdef1234#t=62s",
        size,
    );
    accepts(
        "https://vimeo.com/76979871?h=abcdef12#t=30",
        Provider::Vimeo,
        "https://vimeo.com/76979871/abcdef12#t=30s",
        "https://player.vimeo.com/video/76979871?dnt=1&h=abcdef12#t=30s",
        size,
    );
    // V2
    accepts("https://vimeo.com/channels/staffpicks/76979871", Provider::Vimeo, plain.0, plain.1, size);
    // V3
    accepts("https://player.vimeo.com/video/76979871", Provider::Vimeo, plain.0, plain.1, size);
    accepts(
        "https://player.vimeo.com/video/76979871?h=abcdef12&badge=0",
        Provider::Vimeo,
        "https://vimeo.com/76979871/abcdef12",
        "https://player.vimeo.com/video/76979871?dnt=1&h=abcdef12",
        size,
    );
    // Start times out of range or malformed are dropped.
    accepts("https://vimeo.com/76979871#t=0", Provider::Vimeo, plain.0, plain.1, size);
    accepts("https://vimeo.com/76979871#t=99999999", Provider::Vimeo, plain.0, plain.1, size);
    accepts("https://vimeo.com/76979871#t=30&x", Provider::Vimeo, plain.0, plain.1, size);

    for url in [
        "https://vimeo.com/76979871/zzzzzz",
        "https://vimeo.com/76979871/abcde",
        "https://vimeo.com/76979871/ABCDEF12",
        "https://vimeo.com/abc",
        "https://vimeo.com/1234567890123",
        "https://vimeo.com/channels/staffpicks/abc",
        "https://vimeo.com/channels/76979871",
        "https://player.vimeo.com/76979871",
        "https://vimeo.com/76979871/abcdef12/extra",
        "https://vimeo.com.evil.example/76979871",
    ] {
        refuses(url);
    }
}

#[test]
fn spotify_patterns() {
    let id = "0Lr4kGOYn9l83EjuK6cZFQ";
    for (kind, height) in [
        ("track", "152"),
        ("episode", "152"),
        ("album", "352"),
        ("playlist", "352"),
        ("show", "352"),
        ("artist", "352"),
    ] {
        let canonical = format!("https://open.spotify.com/{kind}/{id}");
        let player = format!("https://open.spotify.com/embed/{kind}/{id}");
        for url in [
            canonical.clone(),
            format!("{canonical}?si=abc123"),
            format!("https://open.spotify.com/intl-es/{kind}/{id}/"),
            format!("https://open.spotify.com/intl-pt-BR/{kind}/{id}#x"),
        ] {
            accepts(&url, Provider::Spotify, &canonical, &player, ("100%", height));
        }
    }
    for url in [
        "https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZF",
        "https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQx",
        "https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZ-Q",
        "https://open.spotify.com/user/someone",
        "https://open.spotify.com/embed/track/0Lr4kGOYn9l83EjuK6cZFQ",
        "https://spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ",
        "https://open.spotify.com/intl-spanish/track/0Lr4kGOYn9l83EjuK6cZFQ",
        "https://spotify.link/abc",
    ] {
        refuses(url);
    }
}

#[test]
fn soundcloud_patterns() {
    let track = (
        "https://soundcloud.com/forss/flickermood",
        "https://w.soundcloud.com/player/?url=https%3A%2F%2Fsoundcloud.com%2Fforss%2Fflickermood&auto_play=false&visual=false",
    );
    for url in [
        "https://soundcloud.com/forss/flickermood",
        "https://www.soundcloud.com/forss/flickermood/",
        "https://m.soundcloud.com/forss/flickermood?in=x&utm_source=y",
    ] {
        accepts(url, Provider::SoundCloud, track.0, track.1, ("100%", "166"));
    }
    accepts(
        "https://soundcloud.com/forss/sets/soulhack#top",
        Provider::SoundCloud,
        "https://soundcloud.com/forss/sets/soulhack",
        "https://w.soundcloud.com/player/?url=https%3A%2F%2Fsoundcloud.com%2Fforss%2Fsets%2Fsoulhack&auto_play=false&visual=false",
        ("100%", "450"),
    );
    // A set may have a name that is reserved for a user's pages.
    assert!(match_url("https://soundcloud.com/forss/sets/likes", EMBEDS).is_some());

    for url in [
        "https://soundcloud.com/discover/sets/x",
        "https://soundcloud.com/forss/likes",
        "https://soundcloud.com/forss/sets",
        "https://soundcloud.com/forss/tracks",
        "https://soundcloud.com/search/sounds",
        "https://soundcloud.com/forss",
        "https://soundcloud.com/Forss/Flickermood",
        "https://soundcloud.com/forss/flickermood/s-AbCdE",
        "https://on.soundcloud.com/AbCdE",
        "https://api.soundcloud.com/tracks/1",
    ] {
        refuses(url);
    }
    // Every reserved user and slug.
    for user in "discover search stream upload you settings pages charts stations messages notifications people tags popular mobile jobs imprint connect signin logout terms-of-use feed home artists creators pro".split(' ') {
        refuses(&format!("https://soundcloud.com/{user}/x"));
    }
    for slug in "tracks likes reposts albums sets followers following popular-tracks comments spotlight toptracks playlists".split(' ') {
        refuses(&format!("https://soundcloud.com/forss/{slug}"));
    }
}

#[test]
fn tiktok_patterns() {
    let id = "6718335390845095173";
    for url in [
        format!("https://www.tiktok.com/@scout2015/video/{id}"),
        format!("https://tiktok.com/@scout2015/video/{id}/"),
        format!("https://m.tiktok.com/@scout2015/video/{id}?lang=en&is_from_webapp=1"),
    ] {
        accepts(
            &url,
            Provider::TikTok,
            &format!("https://www.tiktok.com/@scout2015/video/{id}"),
            &format!("https://www.tiktok.com/player/v1/{id}?rel=0"),
            ("325", "578"),
        );
    }
    assert!(match_url("https://www.tiktok.com/@a.b_c/video/123456789012345", EMBEDS).is_some());
    assert!(match_url("https://www.tiktok.com/@ab/video/123456789012345678901", EMBEDS).is_some());
    for url in [
        "https://vm.tiktok.com/ZMabc123/",
        "https://www.tiktok.com/t/ZTabc123/",
        "https://www.tiktok.com/@a/video/6718335390845095173",
        "https://www.tiktok.com/@scout2015/video/12345678901234",
        "https://www.tiktok.com/@scout2015/video/1234567890123456789012",
        "https://www.tiktok.com/@scout2015/photo/6718335390845095173",
        "https://www.tiktok.com/@scout-2015/video/6718335390845095173",
        "https://www.tiktok.com/scout2015/video/6718335390845095173",
    ] {
        refuses(url);
    }
}

#[test]
fn deferred_services_stay_links() {
    // §4.6: X and Instagram have no pattern.
    for url in [
        "https://x.com/jack/status/20",
        "https://twitter.com/jack/status/20",
        "https://www.instagram.com/p/Cabc123/",
        "https://www.instagram.com/reel/Cabc123/",
    ] {
        refuses(url);
        assert_eq!(
            render_markdown(url, !FIDELITY),
            format!(r#"<p><a href="{url}" {LINK_OPEN}</p>"#)
        );
        assert_eq!(
            render_markdown(url, u32::MAX),
            format!(r#"<p><a href="{url}" class="ql-link-external ql-link-text" target="_blank" rel="noopener noreferrer">{url}</a></p>"#)
        );
    }
}

#[test]
fn host_and_case_rules() {
    // X9–X13: lookalike hosts, paths, user info, ports, homoglyphs.
    for url in [
        "https://www.youtube.com.evil.example/watch?v=dQw4w9WgXcQ",
        "https://evil.example/www.youtube.com/watch?v=dQw4w9WgXcQ",
        "https://www.youtube.com@evil.example/watch?v=dQw4w9WgXcQ",
        "https://www.youtube.com:8443/watch?v=dQw4w9WgXcQ",
        "https://www.youtub\u{0435}.com/watch?v=dQw4w9WgXcQ",
        "https://evil.example/?u=https://youtu.be/dQw4w9WgXcQ",
    ] {
        refuses(url);
    }
    // X15: the scheme and host are matched without case; the canonical link
    // is rebuilt in lower case. The path keeps its case (ids are
    // case-sensitive).
    let (c, p) = yt("", "");
    accepts("https://WWW.YOUTUBE.COM/watch?v=dQw4w9WgXcQ", Provider::YouTube, &c, &p, YT);
    accepts("HTTPS://YouTu.Be/dQw4w9WgXcQ", Provider::YouTube, &c, &p, YT);
    let upper = match_url("https://youtu.be/DQW4W9WGXCQ", EMBEDS).unwrap();
    assert_eq!(upper.canonical, "https://www.youtube.com/watch?v=DQW4W9WGXCQ");
}

#[test]
fn trailing_punctuation() {
    assert_eq!(trim_trailing("https://youtu.be/dQw4w9WgXcQ)."), "https://youtu.be/dQw4w9WgXcQ");
    assert_eq!(trim_trailing("https://e.com/a.,;:!?'\")]"), "https://e.com/a");
    assert_eq!(trim_trailing("https://e.com/a(b)"), "https://e.com/a(b");
    // X25: the punctuation is written after the placeholder, escaped.
    let out = render_markdown("see https://youtu.be/dQw4w9WgXcQ).", EMBEDS);
    assert!(out.starts_with(r#"<p>see <span class="ql-embed" data-embed="youtube""#), "{out}");
    assert!(out.ends_with("</template></span>).</p>"), "{out}");
    let out = render_markdown("https://youtu.be/dQw4w9WgXcQ\"'!", EMBEDS);
    assert!(out.ends_with("</template></span>\"'!</p>"), "{out}");
    // A URL that matches no provider keeps today's link for the whole URL.
    assert_eq!(
        render_markdown("see https://e.com/a). Next", EMBEDS),
        format!(r#"<p>see <a href="https://e.com/a)." {LINK_OPEN} Next</p>"#)
    );
}

/// The markup of §4.2, byte for byte.
#[test]
fn placeholder_markup() {
    let expected = r#"<span class="ql-embed" data-embed="youtube" data-embed-kind="video" data-embed-shape="landscape" role="group" aria-label="YouTube"><span class="ql-embed__head"><span class="ql-embed__provider">YouTube</span> <a class="ql-embed__link ql-link-external" href="https://www.youtube.com/watch?v=dQw4w9WgXcQ&amp;t=42s" target="_blank" rel="noopener noreferrer" dir="ltr">www.youtube.com/watch?v=dQw4w9WgXcQ&amp;t=42s</a></span><span class="ql-embed__notice"></span><button type="button" class="ql-embed__load"></button><template class="ql-embed__player"><iframe class="ql-embed__frame" src="https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?start=42" title="YouTube" width="560" height="315" allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen="" sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox allow-presentation" referrerpolicy="strict-origin-when-cross-origin" loading="eager"></iframe></template></span>"#;
    for url in [
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42s",
        "https://youtu.be/dQw4w9WgXcQ?t=42",
    ] {
        assert_eq!(render_markdown(url, EMBEDS), format!("<p>{expected}</p>"));
        assert_eq!(render_markdown(url, EMBED_YOUTUBE | HIGHLIGHT), format!("<p>{expected}</p>"));
    }
    let checker = Checker::new();
    let cases = [
        ("https://vimeo.com/76979871/abcdef1234", "vimeo", "video", "landscape", "Vimeo", "autoplay; encrypted-media; fullscreen; picture-in-picture"),
        ("https://open.spotify.com/album/4aawyAB9vmqN3uQ7FjRGTy", "spotify", "audio", "strip", "Spotify", "autoplay; encrypted-media; fullscreen; picture-in-picture"),
        ("https://soundcloud.com/forss/flickermood", "soundcloud", "audio", "strip", "SoundCloud", "autoplay"),
        ("https://www.tiktok.com/@scout2015/video/6718335390845095173", "tiktok", "video", "portrait", "TikTok", "fullscreen"),
        ("https://www.youtube.com/shorts/dQw4w9WgXcQ", "youtube", "video", "portrait", "YouTube", "autoplay; encrypted-media; fullscreen; picture-in-picture"),
    ];
    for (url, key, kind, shape, name, allow) in cases {
        let out = render_markdown(url, EMBEDS);
        assert_eq!(checker.check(url, &out), 1, "{out}");
        assert!(out.starts_with(&format!(
            r#"<p><span class="ql-embed" data-embed="{key}" data-embed-kind="{kind}" data-embed-shape="{shape}" role="group" aria-label="{name}"><span class="ql-embed__head"><span class="ql-embed__provider">{name}</span> "#
        )), "{out}");
        assert!(out.contains(&format!(r#" title="{name}" "#)), "{out}");
        assert!(out.contains(&format!(r#" allow="{allow}" "#)), "{out}");
    }
    // The SoundCloud player URL's `&` are written as `&amp;`.
    let out = render_markdown("https://soundcloud.com/forss/flickermood", EMBEDS);
    assert!(out.contains(r#"src="https://w.soundcloud.com/player/?url=https%3A%2F%2Fsoundcloud.com%2Fforss%2Fflickermood&amp;auto_play=false&amp;visual=false""#), "{out}");
    assert!(out.contains(r#"dir="ltr">soundcloud.com/forss/flickermood</a>"#), "{out}");
}

#[test]
fn query_and_fragment_never_reach_the_output() {
    // X17, X18
    for (url, leak) in [
        ("https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=a\"><img src=x onerror=1>", "onerror"),
        ("https://soundcloud.com/forss/flickermood?x=\"><script>", "script>"),
        ("https://youtu.be/dQw4w9WgXcQ?si=SECRET#frag", "SECRET"),
        ("https://vimeo.com/76979871?share=SECRET#frag", "SECRET"),
        ("https://www.tiktok.com/@scout2015/video/6718335390845095173?_r=SECRET", "SECRET"),
    ] {
        let out = render_markdown(url, EMBEDS);
        assert_eq!(Checker::new().check(url, &out), 1, "{out}");
        assert!(!out.contains(leak), "{url}: {out}");
    }
}

#[test]
fn at_most_three_placeholders_per_call() {
    // X24, also across paragraphs and list items.
    let urls: Vec<String> = ["aaaaaaaaaaa", "bbbbbbbbbbb", "ccccccccccc", "ddddddddddd"]
        .iter()
        .map(|id| format!("https://youtu.be/{id}"))
        .collect();
    let checker = Checker::new();
    for input in [urls.join(" "), urls.join("\n\n"), format!("- {}", urls.join("\n- "))] {
        let out = render_markdown(&input, EMBEDS);
        assert_eq!(checker.check(&input, &out), 3, "{out}");
        assert!(out.contains(&format!(r#"<a href="{}" {LINK_OPEN}"#, urls[3])), "{out}");
        // Previews have no limit: they are links.
        let preview = render_markdown(&input, EMBEDS | PREVIEW);
        assert_eq!(preview.matches("ql-embed-link").count(), 4, "{preview}");
    }
}

#[test]
fn disabled_providers_are_links() {
    let input = "https://youtu.be/dQw4w9WgXcQ https://vimeo.com/76979871";
    let out = render_markdown(input, EMBED_VIMEO);
    assert!(out.starts_with(&format!(r#"<p><a href="https://youtu.be/dQw4w9WgXcQ" {LINK_OPEN} <span class="ql-embed" data-embed="vimeo""#)), "{out}");
    // TikTok is off by default but has its own bit.
    let tiktok = "https://www.tiktok.com/@scout2015/video/6718335390845095173";
    assert!(!render_markdown(tiktok, EMBEDS & !EMBED_TIKTOK).contains("ql-embed"));
    assert!(render_markdown(tiktok, EMBED_TIKTOK).contains(r#"data-embed="tiktok""#));
}

#[test]
fn where_urls_stay_links() {
    let url = "https://youtu.be/dQw4w9WgXcQ";
    let cases = [
        // X21: Markdown links and autolinks.
        (format!("[watch]({url})"), format!(r#"<p><a href="{url}" class="ql-link-external" target="_blank" rel="noopener noreferrer">🔗 Open Linkwatch</a></p>"#)),
        (format!("<{url}>"), format!(r#"<p><a href="{url}" class="ql-link-external" target="_blank" rel="noopener noreferrer">🔗 Open Link{url}</a></p>"#)),
        // X22: code spans.
        (format!("`{url}`"), format!("<p><code>{url}</code></p>")),
        // X23: quotes.
        (format!("> {url}"), format!("<blockquote class=\"ql-quote\">\n<p><a href=\"{url}\" {LINK_OPEN}</p>\n</blockquote>")),
        // Image alt text.
        (format!("![{url}](https://e.com/a.png)"), format!(r#"<p><a href="{url}" {LINK_OPEN}</p>"#)),
        // Code blocks without HIGHLIGHT keep today's text handling.
        (format!("```\n{url}\n```"), format!(r#"<pre><code><a href="{url}" {LINK_OPEN}
</code></pre>"#)),
    ];
    for (input, expected) in cases {
        assert_eq!(render_markdown(&input, EMBEDS), expected, "input: {input:?}");
        assert_eq!(render_markdown(&input, 0), expected, "input: {input:?}");
    }
    // With HIGHLIGHT a code block's URL is code.
    assert_eq!(
        render_markdown(&format!("```\n{url}\n```"), EMBEDS | HIGHLIGHT),
        format!("<pre class=\"ql-code\" dir=\"ltr\" tabindex=\"0\"><code>{url}\n</code></pre>")
    );
    // Headings, emphasis and list items are text: placeholders appear there.
    for input in [format!("# {url}"), format!("**{url}**"), format!("- {url}")] {
        assert_eq!(Checker::new().check(&input, &render_markdown(&input, EMBEDS)), 1, "{input}");
    }
}

#[test]
fn text_events_left_to_right() {
    let gif = r#"<div class="gif-container"><img src="https://media.giphy.com/media/XyZ1/giphy.gif" alt="GIF" loading="lazy" style="max-width: 100%; height: auto; display: block; border-radius: 8px;" /></div>"#;
    let bob = r##"<a href="#mention:bob" data-callback="mention:bob">@bob</a>"##;
    // X26: the text around a GIF is kept (R7).
    let out = render_markdown("a https://giphy.com/gifs/funny-cat-XyZ1 b https://youtu.be/dQw4w9WgXcQ c @bob", EMBEDS);
    assert!(out.starts_with(&format!(r#"<p>a {gif} b <span class="ql-embed" data-embed="youtube""#)), "{out}");
    assert!(out.ends_with(&format!("</template></span> c {bob}</p>")), "{out}");
    // Text is escaped as pulldown-cmark escapes text nodes (R1).
    let out = render_markdown(r#"x \<b> "q" & 'y' @bob"#, EMBEDS);
    assert_eq!(out, format!(r#"<p>x &lt;b&gt; "q" &amp; 'y' {bob}</p>"#));
    // Without GIFs, mentions or URLs the text is left to the renderer.
    assert_eq!(render_markdown("plain <b>x</b> & y", EMBEDS), "<p>plain x &amp; y</p>");
    // A URL holding `@` is one link (the legacy path, flag 0, keeps its
    // old output, §3.2).
    assert_eq!(
        render_markdown("https://e.com/@bob", EMBEDS),
        format!(r#"<p><a href="https://e.com/@bob" {LINK_OPEN}</p>"#)
    );
    // Text events are merged first, so a `_` or `*` that opens no emphasis
    // does not cut a URL (the legacy path cuts it).
    let out = render_markdown("https://youtu.be/_bcdefghijk?si=a_b x", EMBEDS);
    assert!(out.contains(r#"src="https://www.youtube-nocookie.com/embed/_bcdefghijk""#), "{out}");
    assert!(out.ends_with("</template></span> x</p>"), "{out}");
    assert_eq!(
        render_markdown("https://e.com/?_r=1", EMBEDS),
        format!(r#"<p><a href="https://e.com/?_r=1" {LINK_OPEN}</p>"#)
    );
    assert_eq!(
        render_markdown("https://e.com/?_r=1", 0),
        format!(r#"<p><a href="https://e.com/?" {LINK_OPEN}_r=1</p>"#)
    );
    // GIF direct URLs.
    let out = render_markdown("x https://media.giphy.com/media/XyZ1/giphy.gif y", EMBEDS);
    assert_eq!(out, format!("<p>x {gif} y</p>"));
}

#[test]
fn preview_links() {
    // X29
    let checker = Checker::new();
    let cases = [
        ("https://youtu.be/dQw4w9WgXcQ?t=5", "https://www.youtube.com/watch?v=dQw4w9WgXcQ&amp;t=5s", "youtube", "YouTube"),
        ("https://vimeo.com/76979871", "https://vimeo.com/76979871", "vimeo", "Vimeo"),
        ("https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ?si=x", "https://open.spotify.com/track/0Lr4kGOYn9l83EjuK6cZFQ", "spotify", "Spotify"),
        ("https://soundcloud.com/forss/flickermood", "https://soundcloud.com/forss/flickermood", "soundcloud", "SoundCloud"),
        ("https://www.tiktok.com/@scout2015/video/6718335390845095173", "https://www.tiktok.com/@scout2015/video/6718335390845095173", "tiktok", "TikTok"),
    ];
    for (url, canonical, key, name) in cases {
        for flags in [EMBEDS | PREVIEW, EMBEDS | PREVIEW | HIGHLIGHT, u32::MAX] {
            let out = render_markdown(&format!("see {url}."), flags);
            assert_eq!(
                out,
                format!(r#"<p>see <a href="{canonical}" class="ql-link-external ql-embed-link" data-embed="{key}" target="_blank" rel="noopener noreferrer">🔗 {name}</a>.</p>"#)
            );
            assert_eq!(checker.check(url, &out), 0);
            for tag in ["<template", "<button", "<iframe"] {
                assert!(!out.contains(tag), "{out}");
            }
        }
    }
    // PREVIEW alone (no embed bit) keeps today's links.
    assert_eq!(
        render_markdown("https://youtu.be/dQw4w9WgXcQ", PREVIEW),
        format!(r#"<p><a href="https://youtu.be/dQw4w9WgXcQ" {LINK_OPEN}</p>"#)
    );
}
