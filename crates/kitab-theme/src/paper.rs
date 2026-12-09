// SPDX-License-Identifier: AGPL-3.0-or-later

//! Page colour › Custom (Settings › Reading): the paper colours offered to
//! start from. A PDF's white paper takes the chosen colour; its ink turns
//! black on a light paper and light on a dark one.

/// The custom paper until another is picked: a warm sepia.
pub const DEFAULT: &str = "#F4ECD8";

/// The papers offered, by name.
pub const PRESETS: [(&str, &str); 5] = [
    ("Sepia", DEFAULT),
    ("Cream", "#FAF4E4"),
    ("Sage", "#E4EBDD"),
    ("Mist", "#E2E8F0"),
    ("Slate", "#2B2F36"),
];

#[cfg(test)]
mod tests {
    #[test]
    fn every_preset_is_a_colour() {
        for (name, hex) in super::PRESETS {
            assert!(crate::markup::parse_hex(hex).is_some(), "{name}");
        }
    }
}
