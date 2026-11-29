// SPDX-License-Identifier: AGPL-3.0-or-later

//! Wikipedia summaries and Wiktionary entries for Look up (GitHub #35),
//! shown in a card inside Kitab when Settings › Reading › Look up › Show
//! inside Kitab is on. One request to the wiki's own API (TextExtracts:
//! plain text, no HTML to clean), through the system's curl like the update
//! check. Only ever when the user picks the menu item; nothing about the
//! user goes with it but the selected text.

/// What the card shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The page's title ("Alan Turing", "lantern").
    pub title: String,
    /// The page, for Open in browser.
    pub url: String,
    pub sections: Vec<Section>,
}

/// A part of an entry: a heading ("Noun", "Etymology") over its lines.
/// Wikipedia's summary is one section with no heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub heading: String,
    pub lines: Vec<String>,
}

/// Wikimedia asks every client to say who it is and how to reach them.
const AGENT: &str = concat!(
    "User-Agent: KitabReader/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/t21dev/kitab)"
);

/// The summary of the article `text` names (or the best match for it) on
/// the `lang` Wikipedia. Blocks for up to 10 s: call it off the UI thread.
pub fn wikipedia(lang: &str, text: &str) -> Result<Entry, String> {
    let q = query(text);
    let base = format!(
        "https://{}.wikipedia.org/w/api.php?action=query&format=json&formatversion=2\
         &redirects=1&prop=extracts%7Cinfo&inprop=url&exintro=1&explaintext=1",
        subdomain(lang)
    );
    // The exact title first ("Alan turing" redirects to "Alan Turing"), then
    // the wiki's own search for anything else.
    let exact = get(&format!("{base}&titles={}", encode(&q)))?;
    if let Some(e) = parse_summary(&exact) {
        return Ok(e);
    }
    let found = get(&format!(
        "{base}&generator=search&gsrlimit=1&gsrsearch={}",
        encode(&q)
    ))?;
    parse_summary(&found).ok_or_else(|| format!("Wikipedia has no article on “{q}”"))
}

/// The `lang` Wiktionary's entry for the word `text`: as written, else in
/// lower case ("Lantern" at the start of a sentence is "lantern").
pub fn wiktionary(lang: &str, text: &str) -> Result<Entry, String> {
    let q = query(text);
    let lower = q.to_lowercase();
    let titles = if lower == q {
        encode(&q)
    } else {
        format!("{}%7C{}", encode(&q), encode(&lower))
    };
    let json = get(&format!(
        "https://{}.wiktionary.org/w/api.php?action=query&format=json&formatversion=2\
         &redirects=1&prop=extracts%7Cinfo&inprop=url&titles={titles}",
        subdomain(lang)
    ))?;
    parse_dictionary(&json).ok_or_else(|| format!("Wiktionary has no entry for “{q}”"))
}

/// A wiki's subdomain for a language code: "zh" for "zh-TW". Only letters
/// and "-" ever reach the URL.
fn subdomain(lang: &str) -> String {
    let base = lang.split('-').next().unwrap_or("en").to_ascii_lowercase();
    if !base.is_empty() && base.chars().all(|c| c.is_ascii_lowercase()) {
        base
    } else {
        "en".into()
    }
}

/// The selection as one line, at most 200 characters.
fn query(text: &str) -> String {
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    one.chars().take(200).collect()
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn get(url: &str) -> Result<String, String> {
    let mut cmd = std::process::Command::new(crate::update::curl());
    cmd.args([
        "--silent",
        "--fail",
        "--location",
        "--proto",
        "=https",
        "--max-time",
        "10",
        "--max-filesize",
        "2097152",
        "-H",
        "Accept: application/json",
        "-H",
        AGENT,
        url,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|_| "Look up needs curl, which isn't on this computer".to_string())?;
    if !out.status.success() {
        return Err("Couldn't reach the site. Check the connection and try again.".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The pages in an API answer that exist, in order.
fn pages(json: &str) -> Vec<serde_json::Value> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    v["query"]["pages"]
        .as_array()
        .map(|p| {
            p.iter()
                .filter(|p| p.get("missing").is_none() && p.get("invalid").is_none())
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

fn parse_summary(json: &str) -> Option<Entry> {
    let page = pages(json).into_iter().next()?;
    let extract = page["extract"].as_str()?.trim();
    if extract.is_empty() {
        return None;
    }
    let mut lines = Vec::new();
    let mut len = 0;
    for para in extract.lines().map(tidy).filter(|l| !l.is_empty()) {
        len += para.len();
        lines.push(para);
        // Enough for a card; the rest is a click away.
        if len > 900 || lines.len() >= 4 {
            break;
        }
    }
    Some(Entry {
        title: page["title"].as_str()?.to_string(),
        url: page["fullurl"].as_str().unwrap_or_default().to_string(),
        sections: vec![Section {
            heading: String::new(),
            lines,
        }],
    })
}

/// Sections of a Wiktionary entry not worth a small card.
const SKIP: &[&str] = &[
    "alternative forms",
    "anagrams",
    "antonyms",
    "collocations",
    "compounds",
    "conjugation",
    "coordinate terms",
    "declension",
    "derived terms",
    "descendants",
    "further reading",
    "holonyms",
    "hypernyms",
    "hyponyms",
    "inflection",
    "meronyms",
    "quotations",
    "references",
    "related terms",
    "see also",
    "statistics",
    "synonyms",
    "translations",
    "trivia",
    "usage notes",
];

/// The first language's part of the entry (the reader's own language comes
/// first on its own Wiktionary; "Translingual" only when it's alone): its
/// pronunciation, etymology and senses. Read from the entry's HTML, where a
/// definition is a top-level list item and its quotations, examples and
/// synonyms are lists nested inside it: only the definition itself is a
/// sense.
fn parse_dictionary(json: &str) -> Option<Entry> {
    let page = pages(json).into_iter().next()?;
    let parts = html_parts(page["extract"].as_str()?);
    let languages: Vec<usize> = parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.0 == 2)
        .map(|(i, _)| i)
        .collect();
    let start = languages
        .iter()
        .copied()
        .find(|&i| !parts[i].1.eq_ignore_ascii_case("translingual"))
        .or_else(|| languages.first().copied())?;
    let end = languages
        .iter()
        .copied()
        .find(|&i| i > start)
        .unwrap_or(parts.len());
    let mut sections = vec![Section {
        heading: parts[start].1.clone(),
        lines: Vec::new(),
    }];
    // What a word means comes first: each part of speech with its senses,
    // then how it's said, then where it comes from (in short).
    let (mut senses, mut said, mut origin) = (Vec::new(), None, None);
    let mut len = 0;
    for (_, heading, lines) in &parts[start + 1..end] {
        let low = heading.to_lowercase();
        if SKIP.iter().any(|s| low.starts_with(s)) || lines.is_empty() {
            continue;
        }
        if low.starts_with("pronunciation") {
            said.get_or_insert_with(|| Section {
                heading: heading.clone(),
                lines: vec![lines[0].clone()],
            });
        } else if low.starts_with("etymology") {
            origin.get_or_insert_with(|| Section {
                heading: heading.clone(),
                lines: vec![cut(&lines[0], 220)],
            });
        } else if len <= 1400 {
            let lines: Vec<String> = lines.iter().take(8).cloned().collect();
            len += lines.iter().map(String::len).sum::<usize>();
            senses.push(Section {
                heading: heading.clone(),
                lines,
            });
        }
    }
    if senses.is_empty() {
        return None;
    }
    sections.extend(senses);
    sections.extend(said);
    sections.extend(origin);
    Some(Entry {
        title: page["title"].as_str()?.to_string(),
        url: page["fullurl"].as_str().unwrap_or_default().to_string(),
        sections,
    })
}

/// An entry's HTML as (heading level, heading, lines) parts: each `<h2>`…
/// `<h5>` starts a part; its lines are its paragraphs and the text of its
/// top-level list items, in order, leaving out lists nested in an item.
fn html_parts(html: &str) -> Vec<(usize, String, Vec<String>)> {
    let mut parts: Vec<(usize, String, Vec<String>)> = Vec::new();
    // Open lists (ol, ul, dl) inside the current part.
    let mut lists: Vec<String> = Vec::new();
    let (mut heading, mut in_p, mut in_item) = (None::<usize>, false, false);
    let mut buf = String::new();
    let flush = |parts: &mut Vec<(usize, String, Vec<String>)>, buf: &mut String| {
        let line = tidy(&decode(buf));
        buf.clear();
        if !line.is_empty()
            && let Some(last) = parts.last_mut()
        {
            last.2.push(line);
        }
    };
    let mut rest = html;
    while let Some(lt) = rest.find('<') {
        let text = &rest[..lt];
        if heading.is_some() || in_p || (in_item && lists.len() == 1) {
            buf.push_str(text);
        }
        let Some(gt) = rest[lt..].find('>') else {
            break;
        };
        let tag = &rest[lt + 1..lt + gt];
        rest = &rest[lt + gt + 1..];
        let closing = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        match (name.as_str(), closing) {
            ("h2" | "h3" | "h4" | "h5", false) => {
                buf.clear();
                lists.clear();
                in_p = false;
                in_item = false;
                heading = name[1..].parse().ok();
            }
            ("h2" | "h3" | "h4" | "h5", true) => {
                if let Some(level) = heading.take() {
                    parts.push((level, tidy(&decode(&buf)), Vec::new()));
                }
                buf.clear();
            }
            ("p", false) if lists.is_empty() => {
                buf.clear();
                in_p = true;
            }
            ("p", true) if in_p => {
                in_p = false;
                flush(&mut parts, &mut buf);
            }
            ("ol" | "ul" | "dl", false) => lists.push(name),
            ("ol" | "ul" | "dl", true) => {
                lists.pop();
            }
            ("li", false) if lists.len() == 1 => {
                buf.clear();
                in_item = true;
            }
            ("li", true) if lists.len() == 1 => {
                in_item = false;
                flush(&mut parts, &mut buf);
            }
            ("br", _) if in_p || in_item => buf.push(' '),
            _ => {}
        }
    }
    parts
}

/// HTML's character references, as the wiki's extracts use them.
fn decode(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        let Some(semi) = rest.find(';').filter(|&i| i <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..semi];
        let ch = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => name
                .strip_prefix("#x")
                .or_else(|| name.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `text` cut to at most `max` characters at a word, with "…".
fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let head: String = text.chars().take(max).collect();
    let head = head.rsplit_once(' ').map_or(head.as_str(), |(a, _)| a);
    format!("{}…", head.trim_end_matches([',', ';', ' ']))
}

/// Text as the extract leaves it, tidied: the empty brackets left where a
/// pronunciation was taken out ("Turing (; 23 June 1912" → "Turing (23 June
/// 1912"), and runs of spaces.
fn tidy(line: &str) -> String {
    let mut s = line.split_whitespace().collect::<Vec<_>>().join(" ");
    for (from, to) in [
        ("(; ", "("),
        ("( ", "("),
        (" ()", ""),
        ("(, ", "("),
        ("IPA(key): ", "IPA "),
    ] {
        while s.contains(from) {
            s = s.replace(from, to);
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wikipedia_answer_becomes_a_summary() {
        let json = r#"{"query":{"pages":[{"title":"Alan Turing","fullurl":"https://en.wikipedia.org/wiki/Alan_Turing",
            "extract":"Alan Mathison Turing (; 23 June 1912 – 7 June 1954) was an English mathematician.\nBorn in London."}]}}"#;
        let e = parse_summary(json).expect("a summary");
        assert_eq!(e.title, "Alan Turing");
        assert_eq!(e.url, "https://en.wikipedia.org/wiki/Alan_Turing");
        assert_eq!(e.sections[0].lines.len(), 2);
        assert!(e.sections[0].lines[0].starts_with("Alan Mathison Turing (23 June 1912"));
        let missing = r#"{"query":{"pages":[{"title":"Zzz","missing":true}]}}"#;
        assert_eq!(parse_summary(missing), None);
        assert_eq!(parse_summary("not json"), None);
    }

    #[test]
    fn a_wiktionary_answer_keeps_the_first_language_and_its_senses() {
        // As Wiktionary sends it: quotations, examples and synonyms nested in
        // a definition's list item.
        let html = "<h2>Translingual</h2><h3>Symbol</h3><p>x</p>\
            <h2>English</h2><h3>Alternative forms</h3><ul><li>lanthorn</li></ul>\
            <h3>Etymology</h3><p>From Middle English <i>lanterne</i>.</p>\
            <h3>Pronunciation</h3><ul><li>IPA<sup>(key)</sup>: /ˈlæntən/<ul><li></li></ul></li></ul>\
            <h3>Noun</h3><p><strong>lantern</strong> (<i>plural</i> lanterns)</p>\
            <ol><li>A case for a light &amp; its flame.\
            <dl><dd><span>Antonyms:</span> darkness</dd></dl>\
            <ul><li><b>1754</b>, Horace Walpole, <i>Letters</i><dl><dd>A quoted <b>lantern</b>.</dd></dl></li></ul></li>\
            <li>(<i>architecture</i>) A structure on a roof.</li></ol>\
            <h4>Derived terms</h4><ul><li>x</li></ul>\
            <h2>French</h2><h3>Noun</h3><ol><li>lanterne</li></ol>";
        let json = serde_json::json!({"query": {"pages": [
            {"title": "Lantern", "missing": true},
            {"title": "lantern", "fullurl": "https://en.wiktionary.org/wiki/lantern", "extract": html}
        ]}})
        .to_string();
        let e = parse_dictionary(&json).expect("an entry");
        assert_eq!(e.title, "lantern");
        let heads: Vec<&str> = e.sections.iter().map(|s| s.heading.as_str()).collect();
        // Meanings first, then how it's said and where it comes from.
        assert_eq!(heads, ["English", "Noun", "Pronunciation", "Etymology"]);
        // The definitions only: no antonyms, quotation or example.
        assert_eq!(
            e.sections[1].lines,
            [
                "lantern (plural lanterns)",
                "A case for a light & its flame.",
                "(architecture) A structure on a roof."
            ]
        );
        assert_eq!(e.sections[2].lines, ["IPA /ˈlæntən/"]);
        assert_eq!(e.sections[3].lines, ["From Middle English lanterne."]);
    }

    #[test]
    fn only_safe_text_reaches_the_address() {
        assert_eq!(subdomain("zh-TW"), "zh");
        assert_eq!(subdomain("evil.com/"), "en");
        assert_eq!(subdomain(""), "en");
        assert_eq!(encode("a b/é"), "a%20b%2F%C3%A9");
        assert_eq!(query(" Alan\n turing "), "Alan turing");
        assert_eq!(
            decode("a &amp; b &#233; &#x263A; &bogus; &"),
            "a & b é ☺ &bogus; &"
        );
    }
}
