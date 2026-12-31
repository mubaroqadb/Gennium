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

/// Bar, field, text, dim text, hover, and page: a storm at sea, by night and by day.
const DARK: [u32; 6] = [0x07202a, 0x103440, 0xe6ecea, 0x9db8b4, 0x17404b, 0x041420];
const LIGHT: [u32; 6] = [0xdbe4e2, 0xf1f5f4, 0x0b2229, 0x3f5a63, 0xc9d6d3, 0xeef2f1];

/// The one color that stands out: chosen things, buttons, and links.
pub const fn accent(dark: bool) -> u32 {
    if dark { 0x86b9b1 } else { 0x1a6065 }
}
/// The tab in front: the ring of its planet, and its share of the memory.
pub const fn gold(dark: bool) -> u32 {
    if dark { 0xdcb14a } else { 0x96690a }
}
/// Text and icons on that color.
pub const fn ink(dark: bool) -> u32 {
    if dark { 0x041420 } else { 0xffffff }
}

/// Behind the first letter of a site that has no icon.
pub const LETTERS: [u32; 10] = [0x1a6065, 0x8a5a0c, 0x35608f, 0x8a3b4a, 0x4d6b2a, 0x5d4f92, 0x9a4a24, 0x2b6b4f, 0x4b5f6b, 0x7a4678];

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

pub fn colors(dark: bool, black: bool) -> [u32; 6] {
    let c = if dark { DARK } else { LIGHT };
    // Pure black: OLED pixels are really off.
    if black { [0, 0x04202a, c[2], c[3], c[4], 0] } else { c }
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

    /// Text can be read on every surface (WCAG AA), in dark, light, and black.
    #[test]
    fn teks_terbaca() {
        for (dark, black) in [(true, false), (false, false), (true, true)] {
            let [bar, field, text, dim, hover, page] = colors(dark, black);
            for back in [bar, field, hover, page] {
                assert!(contrast(text, back) >= 7.0 && contrast(dim, back) >= 4.5, "{back:06x} {:.1} {:.1}", contrast(text, back), contrast(dim, back));
                assert!(contrast(accent(dark), back) >= 4.5, "{back:06x} {:.1}", contrast(accent(dark), back));
            }
            assert!(contrast(ink(dark), accent(dark)) >= 4.5);
            // A shape, not a text.
            assert!([bar, field, page].iter().all(|b| contrast(gold(dark), *b) >= 3.0));
        }
        for c in LETTERS {
            assert!(contrast(0xffffff, c) >= 4.5, "{c:06x} {:.1}", contrast(0xffffff, c));
        }
    }
}
