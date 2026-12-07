// SPDX-License-Identifier: AGPL-3.0-or-later

//! YouTube links shown as a card that opens the browser (`Block::Video`).
//! Kitab never plays a video or loads anything from YouTube itself: the card
//! is drawn from the address alone, so reading a note stays offline.

/// The watch address for a YouTube `url` (`youtube.com/watch?v=`,
/// `youtu.be/`, `/embed/`, `/shorts/`, `/live/`, youtube-nocookie.com), with
/// its start time (`t=` or `start=`) kept. `None` for anything else.
pub fn youtube_watch(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("//"))?;
    // Host, then the path and query.
    let (host, path) = match rest.find(['/', '?', '#']) {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let host = host.strip_prefix("m.").unwrap_or(host);
    let (path, query) = match path.split_once('?') {
        Some((p, q)) => (p, q),
        None => (path, ""),
    };
    let query = query.split('#').next().unwrap_or("");
    let path = path.split('#').next().unwrap_or("");
    let param = |name: &str| {
        query
            .split('&')
            .find_map(|kv| kv.strip_prefix(name)?.strip_prefix('='))
    };
    let id = match host {
        "youtu.be" => path.trim_start_matches('/').split('/').next()?,
        "youtube.com" | "music.youtube.com" | "youtube-nocookie.com" => {
            let mut parts = path.trim_start_matches('/').split('/');
            match parts.next()? {
                "watch" => param("v")?,
                "embed" | "shorts" | "live" | "v" => parts.next()?,
                _ => return None,
            }
        }
        _ => return None,
    };
    if !valid_id(id) {
        return None;
    }
    let mut out = format!("https://www.youtube.com/watch?v={id}");
    if let Some(t) = param("t")
        .or_else(|| param("start"))
        .filter(|t| valid_time(t))
    {
        out.push_str("&t=");
        out.push_str(t);
    }
    Some(out)
}

/// A video id: 11 characters of `A–Z a–z 0–9 - _`.
fn valid_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A start time YouTube reads: `90`, `90s`, `1m30s`, `1h2m3s`.
fn valid_time(t: &str) -> bool {
    !t.is_empty()
        && t.len() <= 12
        && t.bytes().next().is_some_and(|b| b.is_ascii_digit())
        && t.bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'h' | b'm' | b's'))
}

#[cfg(test)]
mod tests {
    use super::youtube_watch;

    const W: &str = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";

    #[test]
    fn every_youtube_form_gives_the_watch_address() {
        for url in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtube.com/watch?feature=share&v=dQw4w9WgXcQ",
            "http://m.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
            "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?rel=0",
            "https://youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/live/dQw4w9WgXcQ",
            "//www.youtube.com/embed/dQw4w9WgXcQ",
            "  https://youtu.be/dQw4w9WgXcQ  ",
        ] {
            assert_eq!(youtube_watch(url).as_deref(), Some(W), "{url}");
        }
    }

    #[test]
    fn the_start_time_is_kept() {
        assert_eq!(
            youtube_watch("https://youtu.be/dQw4w9WgXcQ?t=43").as_deref(),
            Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=43")
        );
        assert_eq!(
            youtube_watch("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=1m30s").as_deref(),
            Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=1m30s")
        );
        assert_eq!(
            youtube_watch("https://www.youtube.com/embed/dQw4w9WgXcQ?start=90").as_deref(),
            Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=90")
        );
        // Anything else in `t` is dropped, not passed on.
        assert_eq!(
            youtube_watch("https://youtu.be/dQw4w9WgXcQ?t=<b>").as_deref(),
            Some(W)
        );
    }

    #[test]
    fn other_addresses_are_not_videos() {
        for url in [
            "https://www.youtube.com/",
            "https://www.youtube.com/@channel",
            "https://www.youtube.com/watch?v=short",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ%22",
            "https://youtube.com.evil.example/watch?v=dQw4w9WgXcQ",
            "https://example.com/watch?v=dQw4w9WgXcQ",
            "javascript:alert(1)",
            "youtu.be/dQw4w9WgXcQ",
            "",
        ] {
            assert_eq!(youtube_watch(url), None, "{url}");
        }
    }
}
