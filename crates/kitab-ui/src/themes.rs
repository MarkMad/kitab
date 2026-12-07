// SPDX-License-Identifier: AGPL-3.0-or-later

//! Themes of the user's own: `*.json` files in the `themes` folder of the
//! data folder, listed after the built-in ones. Their id is `user:` and the
//! file's name, so two files never clash with each other or a built-in.
//! A file that can't be used is reported by name, never loaded and never a
//! crash. docs/THEMES.md describes the file.

use std::path::{Path, PathBuf};

use kitab_theme::Theme;

/// What a user theme's id starts with.
pub const USER_PREFIX: &str = "user:";
/// Files read from the folder, and the largest one read.
const MAX_FILES: usize = 64;
const MAX_BYTES: u64 = 256 * 1024;

/// Put in the themes folder when it is made: a theme to copy from. Saved as
/// `.txt`, so it isn't a theme itself until copied to a `.json` name.
pub const SAMPLE: &str = r##"{
  "name": "My theme",
  "appearance": "dark",
  "base": "nord",
  "colors": {
    "accent": "#E0A86B",
    "bg": "#2B2A33"
  }
}

Copy this file to a name of your own ending in .json (letters, digits, - and _),
change it, then press Reload in Settings > Appearance.

"appearance" is "dark" or "light". "base" is the built-in theme any colour you
leave out comes from: dark, gray, light, paper, sand, linen, nord, noctua,
vampire or ink. Without it, Dark or Light.

Colours: bg, panel, desk, raised, hover, line, text, read, muted, faint, ring,
accent, highlight, ok, warn, bad, scrim. Write "#RRGGBB", "#RGB",
"#RRGGBBAA" or "rgba(r,g,b,a)". What each one colours:
https://github.com/t21dev/kitab/blob/main/docs/THEMES.md
"##;

/// The themes folder: `themes` in Kitab's data folder.
pub fn dir() -> Option<PathBuf> {
    kitab_os::data_dir().map(|d| d.join("themes"))
}

/// Every theme: the built-in ones, then the user's by name. The second list
/// says which files couldn't be used, and why.
pub fn all() -> (Vec<Theme>, Vec<String>) {
    let mut themes = kitab_theme::builtin_all().unwrap_or_default();
    let (mut mine, problems) = match dir() {
        Some(d) => load_from(&d),
        None => (Vec::new(), Vec::new()),
    };
    mine.sort_by_key(|t| t.name.to_lowercase());
    themes.append(&mut mine);
    (themes, problems)
}

/// The theme `id` names: a built-in one, or a user theme read from its file.
pub fn find(id: &str) -> Option<Theme> {
    if let Ok(t) = kitab_theme::builtin(id) {
        return Some(t);
    }
    let stem = id.strip_prefix(USER_PREFIX)?;
    let path = dir()?.join(format!("{stem}.json"));
    load_one(&path).ok()
}

/// An id `settings.json` may keep: a built-in one, or a user theme's (the
/// file may come back, so a missing one isn't dropped here).
pub fn is_known_id(id: &str) -> bool {
    kitab_theme::BUILTIN_IDS.contains(&id) || id.strip_prefix(USER_PREFIX).is_some_and(valid_stem)
}

/// A file name Kitab takes as a theme id: letters, digits, `-` and `_`.
fn valid_stem(stem: &str) -> bool {
    !stem.is_empty()
        && stem.len() <= 64
        && stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The user themes in `dir`, and a line for each file that couldn't be used.
fn load_from(dir: &Path) -> (Vec<Theme>, Vec<String>) {
    let mut themes = Vec::new();
    let mut problems = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (themes, problems);
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        })
        .collect();
    files.sort();
    if files.len() > MAX_FILES {
        problems.push(format!(
            "Only the first {MAX_FILES} of {} theme files were read.",
            files.len()
        ));
        files.truncate(MAX_FILES);
    }
    for path in files {
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match load_one(&path) {
            Ok(t) => themes.push(t),
            Err(why) => problems.push(format!("{file}: {why}")),
        }
    }
    (themes, problems)
}

/// One theme file, or why it can't be used.
fn load_one(path: &Path) -> Result<Theme, String> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    if !valid_stem(stem) {
        return Err("rename it to letters, digits, - and _ only".into());
    }
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("not a file".into());
    }
    if meta.len() > MAX_BYTES {
        return Err("larger than 256 KB".into());
    }
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    // A file saved by Notepad may start with a byte-order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    kitab_theme::user_theme(text, &format!("{USER_PREFIX}{stem}"), stem).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_files_load_and_bad_ones_are_named() {
        let dir = std::env::temp_dir().join(format!("kitab-themes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("folder.json")).unwrap();
        let write = |n: &str, s: &str| std::fs::write(dir.join(n), s).unwrap();
        write(
            "ocean.json",
            r##"{"name": "Ocean", "appearance": "dark", "colors": {"accent": "#3af"}}"##,
        );
        write("bom.json", "\u{feff}{\"appearance\": \"light\"}");
        write("broken.json", "{");
        write("bad colour.json", r#"{"appearance": "dark"}"#);
        write("notes.txt", "not a theme");
        let (themes, problems) = load_from(&dir);
        let ids: Vec<&str> = themes.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["user:bom", "user:ocean"]);
        assert_eq!(themes[1].name, "Ocean");
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems.iter().any(|p| p.starts_with("broken.json:")));
        assert!(problems.iter().any(|p| p.starts_with("bad colour.json:")));
        assert!(problems.iter().any(|p| p.starts_with("folder.json:")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_keep_built_in_and_user_ids_only() {
        assert!(is_known_id("nord"));
        assert!(is_known_id("user:my-theme_2"));
        for bad in ["", "user:", "user:../x", "user:a b", "user:c:\\x", "nope"] {
            assert!(!is_known_id(bad), "{bad}");
        }
    }

    #[test]
    fn a_missing_folder_is_no_themes() {
        let (t, p) = load_from(Path::new("Z:/no/such/kitab/themes"));
        assert!(t.is_empty() && p.is_empty());
    }
}
