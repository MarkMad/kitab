// SPDX-License-Identifier: AGPL-3.0-or-later

//! Page colour (Settings › Reading): PDFs, comics, DjVu and XPS drawn dark
//! for night reading, or in the theme's own page and text colours. Applied
//! to each rendered page off the UI thread; books and Markdown already take
//! the theme's colours.

use crate::settings::PageColour;

/// Page colour › Soft grey: the paper white becomes.
pub(crate) const SOFT_GREY: [u8; 3] = [0xDE, 0xDE, 0xDC];

/// Settings › Reading › Sharper text: how strongly the soft edges of letters
/// are darkened. Each channel goes through `255 · (v / 255)^GAMMA`, so white
/// paper and black ink stay as they are and the greys between (a letter's
/// anti-aliased edge) darken, much as Adobe's and Edge's PDF views draw text.
const DARKER_TEXT_GAMMA: f32 = 1.45;

/// Everything done to a rendered page's pixels: Sharper text, then the page
/// colour. Compared each frame; a change draws the pages again.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Look {
    pub tint: Option<Tint>,
    pub darken: bool,
}

impl Look {
    /// Apply to BGRA pixels in place, off the UI thread.
    pub(crate) fn apply(self, bgra: &mut [u8]) {
        if self.darken {
            darken_text(bgra);
        }
        if let Some(t) = self.tint {
            t.apply(bgra);
        }
    }
}

/// Sharper text: the curve above, on the colour channels (alpha kept).
pub(crate) fn darken_text(bgra: &mut [u8]) {
    static CURVE: std::sync::LazyLock<[u8; 256]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|v| ((v as f32 / 255.0).powf(DARKER_TEXT_GAMMA) * 255.0).round() as u8)
    });
    let curve = &*CURVE;
    for p in bgra.as_chunks_mut::<4>().0 {
        p[0] = curve[p[0] as usize];
        p[1] = curve[p[1] as usize];
        p[2] = curve[p[2] as usize];
    }
}

/// The ink for a custom paper colour: black on a light paper, a soft white
/// on a dark one (so a dark custom colour still reads).
pub(crate) fn custom_ink(paper: [u8; 3]) -> [u8; 3] {
    let [r, g, b] = paper.map(f32::from);
    if 0.2126 * r + 0.7152 * g + 0.0722 * b >= 128.0 {
        [0, 0, 0]
    } else {
        [0xE6, 0xE6, 0xE6]
    }
}

/// How a rendered page is recoloured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Tint {
    /// Lightness turned over, colours kept: white paper goes near black,
    /// black ink near white, a red stays red.
    Dark,
    /// White paper becomes `paper`, black ink becomes `ink`, the greys
    /// between in proportion; colours keep their hue.
    Theme { paper: [u8; 3], ink: [u8; 3] },
}

impl Tint {
    /// `paper` and `ink` are the theme's; `custom` is Page colour › Custom's paper.
    pub(crate) fn from_setting(
        c: PageColour,
        paper: [u8; 3],
        ink: [u8; 3],
        custom: [u8; 3],
    ) -> Option<Tint> {
        match c {
            PageColour::Original => None,
            PageColour::Grey => Some(Tint::Theme {
                paper: SOFT_GREY,
                ink: [0, 0, 0],
            }),
            PageColour::Dark => Some(Tint::Dark),
            PageColour::Theme => Some(Tint::Theme { paper, ink }),
            PageColour::Custom => Some(Tint::Theme {
                paper: custom,
                ink: custom_ink(custom),
            }),
        }
    }

    /// What white paper becomes: the sheet's colour before its picture
    /// arrives, so a Dark or Soft grey page doesn't flash white.
    pub(crate) fn paper(self) -> gpui::Rgba {
        let mut p = [255, 255, 255, 255];
        self.apply(&mut p);
        gpui::rgb(u32::from(p[2]) << 16 | u32::from(p[1]) << 8 | u32::from(p[0]))
    }

    /// Recolour BGRA pixels in place.
    pub(crate) fn apply(self, bgra: &mut [u8]) {
        for p in bgra.as_chunks_mut::<4>().0 {
            let (b, g, r) = (p[0] as i32, p[1] as i32, p[2] as i32);
            let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
            match self {
                Tint::Dark => {
                    // HSL lightness L becomes 1 - L, hue and saturation
                    // kept; then lifted off pure black, which glares less.
                    let shift = 255 - hi - lo;
                    let soft = |c: i32| (18 + (c + shift).clamp(0, 255) * 220 / 255) as u8;
                    p[0] = soft(b);
                    p[1] = soft(g);
                    p[2] = soft(r);
                }
                Tint::Theme { paper, ink } => {
                    // How light the pixel is (0 ink .. 255 paper), and how far
                    // each channel stands from its grey (its colour).
                    let l = (hi + lo) / 2;
                    let mix =
                        |k: usize| ink[k] as i32 + (paper[k] as i32 - ink[k] as i32) * l / 255;
                    let out = [mix(2) + (b - l), mix(1) + (g - l), mix(0) + (r - l)];
                    p[0] = out[0].clamp(0, 255) as u8;
                    p[1] = out[1].clamp(0, 255) as u8;
                    p[2] = out[2].clamp(0, 255) as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(t: Tint, rgb: [u8; 3]) -> [u8; 3] {
        let mut p = [rgb[2], rgb[1], rgb[0], 255];
        t.apply(&mut p);
        [p[2], p[1], p[0]]
    }

    #[test]
    fn dark_turns_paper_dark_and_ink_light_and_keeps_colour() {
        let white = px(Tint::Dark, [255, 255, 255]);
        let black = px(Tint::Dark, [0, 0, 0]);
        assert!(white[0] < 40 && black[0] > 200, "{white:?} {black:?}");
        let red = px(Tint::Dark, [220, 30, 30]);
        assert!(red[0] > red[1] + 100, "red stays red: {red:?}");
    }

    #[test]
    fn darker_text_keeps_paper_and_ink_and_darkens_the_edges() {
        let mut p = [255, 255, 255, 255, 0, 0, 0, 255, 160, 160, 160, 128];
        darken_text(&mut p);
        assert_eq!(&p[..8], &[255, 255, 255, 255, 0, 0, 0, 255]);
        assert!(p[8] < 140 && p[8] == p[9] && p[9] == p[10], "{p:?}");
        assert_eq!(p[11], 128, "alpha kept");
    }

    #[test]
    fn a_plain_look_changes_nothing() {
        let mut p = [10, 120, 200, 255];
        Look::default().apply(&mut p);
        assert_eq!(p, [10, 120, 200, 255]);
    }

    #[test]
    fn theme_maps_paper_and_ink() {
        let t = Tint::Theme {
            paper: [250, 240, 220],
            ink: [40, 30, 20],
        };
        assert_eq!(px(t, [255, 255, 255]), [250, 240, 220]);
        assert_eq!(px(t, [0, 0, 0]), [40, 30, 20]);
        let mut alpha = [0, 0, 0, 128];
        t.apply(&mut alpha);
        assert_eq!(alpha[3], 128);
    }

    #[test]
    fn soft_grey_dims_paper_and_keeps_ink() {
        let t =
            Tint::from_setting(PageColour::Grey, [9, 9, 9], [200, 200, 200], [1, 2, 3]).unwrap();
        assert_eq!(px(t, [255, 255, 255]), SOFT_GREY);
        assert_eq!(px(t, [0, 0, 0]), [0, 0, 0]);
        let red = px(t, [220, 30, 30]);
        assert!(red[0] > red[1] + 100, "red stays red: {red:?}");
    }

    #[test]
    fn custom_paper_takes_ink_that_reads_on_it() {
        let sepia =
            Tint::from_setting(PageColour::Custom, [0; 3], [0; 3], [0xF4, 0xEC, 0xD8]).unwrap();
        assert_eq!(px(sepia, [255, 255, 255]), [0xF4, 0xEC, 0xD8]);
        assert_eq!(px(sepia, [0, 0, 0]), [0, 0, 0]);
        let night = Tint::from_setting(PageColour::Custom, [0; 3], [0; 3], [30, 30, 34]).unwrap();
        assert_eq!(px(night, [255, 255, 255]), [30, 30, 34]);
        assert!(px(night, [0, 0, 0])[0] > 200, "light ink on dark paper");
    }

    #[test]
    fn the_sheet_before_its_picture_is_the_tinted_paper() {
        let rgb = |t: Tint| {
            let c = t.paper();
            [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8)
        };
        // Soft grey: its grey, not white.
        let grey = Tint::from_setting(PageColour::Grey, [0; 3], [0; 3], [0; 3]).unwrap();
        assert_eq!(rgb(grey), SOFT_GREY);
        // Dark: near black.
        let dark = rgb(Tint::Dark);
        assert!(dark.iter().all(|&v| v < 40), "{dark:?}");
        // Theme: the theme's paper.
        let theme = Tint::Theme {
            paper: [40, 44, 52],
            ink: [220, 220, 220],
        };
        assert_eq!(rgb(theme), [40, 44, 52]);
    }
}
