/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! Click-to-load embeds (`rich-content.md` §4). A bare URL becomes an embed
//! only when it matches a provider's anchored pattern; the markup is built
//! from the ids the pattern captures, never copied from the input.

use once_cell::sync::Lazy;
use regex_lite::Regex;

use crate::{EMBED_SOUNDCLOUD, EMBED_SPOTIFY, EMBED_TIKTOK, EMBED_VIMEO, EMBED_YOUTUBE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Provider {
    YouTube,
    Vimeo,
    Spotify,
    SoundCloud,
    TikTok,
}

impl Provider {
    pub fn key(self) -> &'static str {
        match self {
            Provider::YouTube => "youtube",
            Provider::Vimeo => "vimeo",
            Provider::Spotify => "spotify",
            Provider::SoundCloud => "soundcloud",
            Provider::TikTok => "tiktok",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Provider::YouTube => "YouTube",
            Provider::Vimeo => "Vimeo",
            Provider::Spotify => "Spotify",
            Provider::SoundCloud => "SoundCloud",
            Provider::TikTok => "TikTok",
        }
    }

    fn kind(self) -> &'static str {
        match self {
            Provider::Spotify | Provider::SoundCloud => "audio",
            _ => "video",
        }
    }

    fn allow(self) -> &'static str {
        match self {
            Provider::SoundCloud => "autoplay",
            Provider::TikTok => "fullscreen",
            _ => "autoplay; encrypted-media; fullscreen; picture-in-picture",
        }
    }
}

/// A matched embed: everything the markup needs, built from validated ids.
#[derive(Debug, PartialEq, Eq)]
pub struct Embed {
    pub provider: Provider,
    /// The canonical link (§4.4), unescaped.
    pub canonical: String,
    /// The player URL, unescaped.
    pub player: String,
    pub shape: &'static str,
    pub width: &'static str,
    pub height: &'static str,
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

static START: Lazy<Regex> =
    Lazy::new(|| re(r"^(?:([0-9]{1,2})h)?(?:([0-9]{1,4})m)?(?:([0-9]{1,6})s?)?$"));

static Y1: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://(?:www\.|m\.)?youtube\.com/watch\?(?:[^#&]*&)*v=([A-Za-z0-9_-]{11})(?:&[^#]*)?(?:#.*)?$")
});
static Y2: Lazy<Regex> =
    Lazy::new(|| re(r"^https?://youtu\.be/([A-Za-z0-9_-]{11})/?(?:\?[^#]*)?(?:#.*)?$"));
static Y3: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://(?:www\.|m\.)?youtube\.com/(shorts|live|embed)/([A-Za-z0-9_-]{11})/?(?:\?[^#]*)?(?:#.*)?$")
});
static Y4: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://(?:www\.)?youtube-nocookie\.com/embed/([A-Za-z0-9_-]{11})/?(?:\?[^#]*)?(?:#.*)?$")
});
static YT_START: Lazy<Regex> =
    Lazy::new(|| re(r"(?:^|[?&])(?:t|start)=([0-9hms]{1,12})(?:&|#|$)"));

static V1: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://(?:www\.)?vimeo\.com/([0-9]{1,12})(?:/([0-9a-f]{6,20}))?/?(?:\?[^#]*)?(?:#.*)?$")
});
static V2: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://(?:www\.)?vimeo\.com/channels/[A-Za-z0-9_-]{1,64}/([0-9]{1,12})/?(?:\?[^#]*)?(?:#.*)?$")
});
static V3: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://player\.vimeo\.com/video/([0-9]{1,12})/?(?:\?[^#]*)?(?:#.*)?$")
});
static VIMEO_HASH: Lazy<Regex> = Lazy::new(|| re(r"(?:^|[?&])h=([0-9a-f]{6,20})(?:&|#|$)"));
static VIMEO_START: Lazy<Regex> = Lazy::new(|| re(r"#t=([0-9hms]{1,12})$"));

static S1: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://open\.spotify\.com/(?:intl-[A-Za-z]{2}(?:-[A-Za-z]{2})?/)?(track|album|playlist|episode|show|artist)/([A-Za-z0-9]{22})/?(?:\?[^#]*)?(?:#.*)?$")
});

static C1: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://(?:www\.|m\.)?soundcloud\.com/([a-z0-9_-]{1,64})/(?:(sets)/)?([a-z0-9_-]{1,128})/?(?:\?[^#]*)?(?:#.*)?$")
});

static T1: Lazy<Regex> = Lazy::new(|| {
    re(r"^https?://(?:www\.|m\.)?tiktok\.com/@([A-Za-z0-9._]{2,24})/video/([0-9]{15,21})/?(?:\?[^#]*)?(?:#.*)?$")
});

/// SoundCloud paths that are pages of the site, not users (§4.4.4).
const SOUNDCLOUD_RESERVED_USERS: &str = "discover search stream upload you settings pages charts stations messages notifications people tags popular mobile jobs imprint connect signin logout terms-of-use feed home artists creators pro";
/// SoundCloud user pages that are not tracks (§4.4.4).
const SOUNDCLOUD_RESERVED_SLUGS: &str = "tracks likes reposts albums sets followers following popular-tracks comments spotlight toptracks playlists";

/// The characters removed from the end of a candidate before matching (§4.1).
pub fn trim_trailing(url: &str) -> &str {
    url.trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '"', ')', ']'])
}

/// Lower-cases the scheme and the host (§4.1); the rest stays as written.
fn normalize(url: &str) -> Option<String> {
    let scheme_end = url.find("://")? + 3;
    let host_end = url[scheme_end..]
        .find(['/', '?', '#'])
        .map_or(url.len(), |k| scheme_end + k);
    let mut out = url[..host_end].to_ascii_lowercase();
    out.push_str(&url[host_end..]);
    Some(out)
}

/// The query of a URL: from its `?` up to its `#` (empty when it has none).
fn query(url: &str) -> &str {
    let end = url.find('#').unwrap_or(url.len());
    url[..end].find('?').map_or("", |q| &url[q..end])
}

fn fragment(url: &str) -> &str {
    url.find('#').map_or("", |f| &url[f..])
}

/// A start time in seconds from the `START` grammar, 1 to 86,400 (§4.4).
fn start_seconds(value: &str) -> Option<u32> {
    let caps = START.captures(value)?;
    let part = |i: usize| caps.get(i).map_or(0, |m| m.as_str().parse::<u32>().unwrap_or(0));
    let total = part(1) * 3600 + part(2) * 60 + part(3);
    (1..=86_400).contains(&total).then_some(total)
}

fn group<'h>(re: &Regex, s: &'h str, i: usize) -> Option<&'h str> {
    re.captures(s).and_then(|c| c.get(i)).map(|m| m.as_str())
}

/// Matches a trimmed candidate against the providers whose bit is in `flags`.
pub fn match_url(candidate: &str, flags: u32) -> Option<Embed> {
    let url = normalize(candidate)?;
    let url = url.as_str();
    if flags & EMBED_YOUTUBE != 0 {
        if let Some(e) = youtube(url) {
            return Some(e);
        }
    }
    if flags & EMBED_VIMEO != 0 {
        if let Some(e) = vimeo(url) {
            return Some(e);
        }
    }
    if flags & EMBED_SPOTIFY != 0 {
        if let Some(e) = spotify(url) {
            return Some(e);
        }
    }
    if flags & EMBED_SOUNDCLOUD != 0 {
        if let Some(e) = soundcloud(url) {
            return Some(e);
        }
    }
    if flags & EMBED_TIKTOK != 0 {
        if let Some(e) = tiktok(url) {
            return Some(e);
        }
    }
    None
}

fn youtube(url: &str) -> Option<Embed> {
    let (id, shorts) = if let Some(c) = Y3.captures(url) {
        (c.get(2)?.as_str(), &c[1] == "shorts")
    } else {
        let id = group(&Y1, url, 1)
            .or_else(|| group(&Y2, url, 1))
            .or_else(|| group(&Y4, url, 1))?;
        (id, false)
    };
    if shorts {
        return Some(Embed {
            provider: Provider::YouTube,
            canonical: format!("https://www.youtube.com/shorts/{id}"),
            player: format!("https://www.youtube-nocookie.com/embed/{id}"),
            shape: "portrait",
            width: "315",
            height: "560",
        });
    }
    let start = group(&YT_START, query(url), 1).and_then(start_seconds);
    let (link_t, player_t) = match start {
        Some(s) => (format!("&t={s}s"), format!("?start={s}")),
        None => (String::new(), String::new()),
    };
    Some(Embed {
        provider: Provider::YouTube,
        canonical: format!("https://www.youtube.com/watch?v={id}{link_t}"),
        player: format!("https://www.youtube-nocookie.com/embed/{id}{player_t}"),
        shape: "landscape",
        width: "560",
        height: "315",
    })
}

fn vimeo(url: &str) -> Option<Embed> {
    let (id, path_hash) = if let Some(c) = V1.captures(url) {
        (c.get(1)?.as_str(), c.get(2).map(|m| m.as_str()))
    } else {
        (group(&V2, url, 1).or_else(|| group(&V3, url, 1))?, None)
    };
    let hash = path_hash.or_else(|| group(&VIMEO_HASH, query(url), 1));
    let start = group(&VIMEO_START, fragment(url), 1).and_then(start_seconds);
    let mut canonical = format!("https://vimeo.com/{id}");
    let mut player = format!("https://player.vimeo.com/video/{id}?dnt=1");
    if let Some(h) = hash {
        canonical.push('/');
        canonical.push_str(h);
        player.push_str("&h=");
        player.push_str(h);
    }
    if let Some(s) = start {
        let t = format!("#t={s}s");
        canonical.push_str(&t);
        player.push_str(&t);
    }
    Some(Embed {
        provider: Provider::Vimeo,
        canonical,
        player,
        shape: "landscape",
        width: "640",
        height: "360",
    })
}

fn spotify(url: &str) -> Option<Embed> {
    let c = S1.captures(url)?;
    let (kind, id) = (c.get(1)?.as_str(), c.get(2)?.as_str());
    Some(Embed {
        provider: Provider::Spotify,
        canonical: format!("https://open.spotify.com/{kind}/{id}"),
        player: format!("https://open.spotify.com/embed/{kind}/{id}"),
        shape: "strip",
        width: "100%",
        height: if kind == "track" || kind == "episode" { "152" } else { "352" },
    })
}

fn soundcloud(url: &str) -> Option<Embed> {
    let c = C1.captures(url)?;
    let user = c.get(1)?.as_str();
    let set = c.get(2).is_some();
    let slug = c.get(3)?.as_str();
    if SOUNDCLOUD_RESERVED_USERS.split(' ').any(|r| r == user)
        || (!set && SOUNDCLOUD_RESERVED_SLUGS.split(' ').any(|r| r == slug))
    {
        return None;
    }
    let (path, encoded) = if set {
        (format!("{user}/sets/{slug}"), format!("{user}%2Fsets%2F{slug}"))
    } else {
        (format!("{user}/{slug}"), format!("{user}%2F{slug}"))
    };
    Some(Embed {
        provider: Provider::SoundCloud,
        canonical: format!("https://soundcloud.com/{path}"),
        player: format!(
            "https://w.soundcloud.com/player/?url=https%3A%2F%2Fsoundcloud.com%2F{encoded}&auto_play=false&visual=false"
        ),
        shape: "strip",
        width: "100%",
        height: if set { "450" } else { "166" },
    })
}

fn tiktok(url: &str) -> Option<Embed> {
    let c = T1.captures(url)?;
    let (handle, id) = (c.get(1)?.as_str(), c.get(2)?.as_str());
    Some(Embed {
        provider: Provider::TikTok,
        canonical: format!("https://www.tiktok.com/@{handle}/video/{id}"),
        player: format!("https://www.tiktok.com/player/v1/{id}?rel=0"),
        shape: "portrait",
        width: "325",
        height: "578",
    })
}

/// Writes a value built from validated ids into an attribute or text.
fn push_value(out: &mut String, value: &str) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// The placeholder of §4.2: provider name, canonical link, an empty notice and
/// button for the widget to label, and the player inside an inert `<template>`.
pub fn push_placeholder(out: &mut String, e: &Embed) {
    let p = e.provider;
    out.push_str(r#"<span class="ql-embed" data-embed=""#);
    out.push_str(p.key());
    out.push_str(r#"" data-embed-kind=""#);
    out.push_str(p.kind());
    out.push_str(r#"" data-embed-shape=""#);
    out.push_str(e.shape);
    out.push_str(r#"" role="group" aria-label=""#);
    out.push_str(p.name());
    out.push_str(r#""><span class="ql-embed__head"><span class="ql-embed__provider">"#);
    out.push_str(p.name());
    out.push_str(r#"</span> <a class="ql-embed__link ql-link-external" href=""#);
    push_value(out, &e.canonical);
    out.push_str(r#"" target="_blank" rel="noopener noreferrer" dir="ltr">"#);
    push_value(out, e.canonical.strip_prefix("https://").unwrap_or(&e.canonical));
    out.push_str(r#"</a></span><span class="ql-embed__notice"></span><button type="button" class="ql-embed__load"></button><template class="ql-embed__player"><iframe class="ql-embed__frame" src=""#);
    push_value(out, &e.player);
    out.push_str(r#"" title=""#);
    out.push_str(p.name());
    out.push_str(r#"" width=""#);
    out.push_str(e.width);
    out.push_str(r#"" height=""#);
    out.push_str(e.height);
    out.push_str(r#"" allow=""#);
    out.push_str(p.allow());
    out.push_str(r#"" allowfullscreen="" sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox allow-presentation" referrerpolicy="strict-origin-when-cross-origin" loading="eager"></iframe></template></span>"#);
}

/// The labelled link of a preview (§4.1, `PREVIEW`).
pub fn push_preview_link(out: &mut String, e: &Embed) {
    out.push_str(r#"<a href=""#);
    push_value(out, &e.canonical);
    out.push_str(r#"" class="ql-link-external ql-embed-link" data-embed=""#);
    out.push_str(e.provider.key());
    out.push_str(r#"" target="_blank" rel="noopener noreferrer">🔗 "#);
    out.push_str(e.provider.name());
    out.push_str("</a>");
}
