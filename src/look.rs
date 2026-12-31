//! The name of Gennium and the colors of its night sky, the same on Windows and macOS.

/// Addresses of the built-in pages.
macro_rules! own {
    ($p:literal) => {
        concat!("gennium://", $p)
    };
}
pub(crate) use own;

pub const SCHEME: &str = own!("");
pub const NAME: &str = "Gennium";
pub const DATA_NAME: &str = "Gennium";

/// The first theme and the default: name, both ends of the gradient, and the tint of bars and cards. The five colors of
/// Gennium are those of a storm at night: #041420, #042631, #4b7273, #86b9b1, and #cfd6d6.
pub const THEME: (&str, u32, u32, u32) = ("Badai", 0x4b7273, 0x86b9b1, 0x042631);
/// Bar, field, text, dim text, hover, and page of that theme.
const DARK: [u32; 6] = [0x1e1e1e, 0x2a2a2a, 0xf7f5ff, 0xb0b0b0, 0x333333, 0x121212];
const LIGHT: [u32; 6] = [0xf4f4f4, 0xffffff, 0x1d1d1f, 0x6e6e73, 0xf3f3f3, 0xffffff];
/// Accent of that theme for text and icons on light bars.
pub const ACCENT_LIGHT: u32 = 0x2b5559;
/// Text on the gradient of that theme.
const INK: u32 = 0x041420;
/// Search box, tiles, and buttons on the wallpaper, and quiet text there.
pub const BOX: u32 = 0xff06_2530;
pub const TILE: u32 = 0xff0a_303b;
pub const CHIP: u32 = 0xe604_1a26;
pub const SOFT: u32 = 0xa9c4c0;
/// Shadow of text on the wallpaper, and what shows before the wallpaper is painted.
pub const SHADOW: u32 = 0x020c14;
pub const DEEP: u32 = 0x041420;
pub const VEIL: u32 = 0x020c14;
pub const RISE: u32 = 0x042631;
/// The square behind the logo in the profile menu.
pub const PLATE: u32 = 0xf004_1420;

/// Colors of the default theme that are not mixed from its tint.
pub fn base(theme: usize, dark: bool, black: bool) -> Option<[u32; 6]> {
    if theme != 0 {
        return None;
    }
    let c = if dark { DARK } else { LIGHT };
    // Pure black: OLED pixels are really off.
    Some(if black { [0, 0x04202a, c[2], c[3], c[4], 0] } else { c })
}

/// Text and icons on the gradient of a theme.
pub fn ink(theme: usize) -> u32 {
    if theme == 0 { INK } else { 0xffffff }
}

/// The icon for the carbon footprint. No icon font of Windows has a leaf, so this number is free there and Gennium draws
/// it; macOS has a symbol for it.
pub const LEAF: &str = "\u{EFFF}";

#[cfg(test)]
mod tests {
    use super::*;

    fn light(c: u32) -> f64 {
        let f = |s: u32| {
            let v = (c >> s & 255) as f64 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0)
    }
    fn contrast(a: u32, b: u32) -> f64 {
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Text can be read on every surface of the default theme (WCAG AA), in dark, light, and black.
    #[test]
    fn teks_terbaca() {
        for (dark, black) in [(true, false), (false, false), (true, true)] {
            let Some([bar, field, text, dim, hover, page]) = base(0, dark, black) else { continue };
            for back in [bar, field, hover, page] {
                assert!(contrast(text, back) >= 7.0 && contrast(dim, back) >= 4.5, "{back:06x} {:.1} {:.1}", contrast(text, back), contrast(dim, back));
            }
            if !dark {
                assert!(contrast(ACCENT_LIGHT, bar) >= 4.5 && contrast(ACCENT_LIGHT, page) >= 4.5);
            }
        }
    }
}
