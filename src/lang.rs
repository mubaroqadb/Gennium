//! Interface translations. The keys in the code are Indonesian; the dictionary is `assets/lang.txt`.
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

/// Language names and their regional codes, in the order of the columns of the dictionary, except that English comes
/// before Indonesian. Settings store this order, so new languages go at the end; 0 = English.
pub const LANGS: [(&str, &str); 23] = [
    ("English", "en-US"), ("Indonesia", "id-ID"), ("Español", "es-ES"), ("简体中文", "zh-CN"), ("العربية", "ar-AE"), ("Tiếng Việt", "vi-VN"),
    ("Русский", "ru-RU"), ("日本語", "ja-JP"), ("한국어", "ko-KR"), ("Français", "fr-FR"), ("Deutsch", "de-DE"), ("ไทย", "th-TH"),
    ("Português", "pt-BR"), ("Italiano", "it-IT"), ("Polski", "pl-PL"), ("Čeština", "cs-CZ"), ("Nederlands", "nl-NL"), ("Bahasa Melayu", "ms-MY"),
    ("עברית", "he-IL"), ("हिन्दी", "hi-IN"), ("繁體中文", "zh-TW"), ("Türkçe", "tr-TR"), ("Magyar", "hu-HU"),
];

/// The order they are shown in: English, then by name.
pub const ORDER: [usize; LANGS.len()] = [0, 17, 15, 10, 2, 9, 1, 13, 22, 16, 14, 12, 5, 21, 6, 4, 18, 19, 11, 8, 7, 3, 20];

static LANG: AtomicUsize = AtomicUsize::new(0);

pub fn set(i: usize) {
    LANG.store(i.min(LANGS.len() - 1), Ordering::Relaxed);
}

pub fn code() -> &'static str {
    LANGS[LANG.load(Ordering::Relaxed)].1
}

/// Place of language `i` in the order they are shown in.
pub fn shown(i: usize) -> usize {
    ORDER.iter().position(|o| *o == i).unwrap_or(0)
}

/// The language Windows speaks, such as `id-ID`. The region can be another one, so it is not asked.
#[cfg(windows)]
fn system() -> String {
    use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
    let mut b = [0u16; 85];
    let n = unsafe { LCIDToLocaleName(GetUserDefaultUILanguage() as u32, Some(&mut b), 0) }.max(1) as usize;
    String::from_utf16_lossy(&b[..n - 1])
}
#[cfg(not(windows))]
use crate::shell::system_language as system;

/// The number of the language for a name such as `pt-PT`, `zh-Hant-HK`, or `in`; English when Gennium does not speak it.
fn closest(name: &str) -> usize {
    let name = name.to_ascii_lowercase().replace('_', "-");
    let first = name.split('-').next().unwrap_or("");
    let want = match first {
        "zh" if ["-tw", "-hk", "-mo", "-hant"].iter().any(|t| name.contains(t)) => "zh-tw",
        "in" => "id", // the names that some systems still use for Indonesian and Hebrew
        "iw" => "he",
        f => f,
    };
    LANGS.iter().position(|l| l.1.to_ascii_lowercase().starts_with(want) && !want.is_empty()).unwrap_or(0)
}

/// The language of a fresh install: that of the system, or English.
pub fn first() -> usize {
    closest(&system())
}

/// A language written from right to left. The whole layout is mirrored for it.
pub fn rtl() -> bool {
    matches!(code(), "ar-AE" | "he-IL")
}

/// Column of language `i` in the dictionary.
fn column(i: usize) -> usize {
    match i {
        0 => 1,
        1 => 0,
        i => i,
    }
}

/// The texts of one language. Only languages that were in use are read.
fn table(lang: usize) -> &'static HashMap<&'static str, &'static str> {
    static T: [OnceLock<HashMap<&str, &str>>; LANGS.len()] = [const { OnceLock::new() }; LANGS.len()];
    T[lang].get_or_init(|| {
        #[cfg(windows)]
        let lines = include_str!("../assets/lang.txt").lines();
        // What only exists on macOS or Linux, or is different there, comes later and wins.
        #[cfg(target_os = "linux")]
        let lines = include_str!("../assets/lang.txt").lines().chain(include_str!("../mac/lang.txt").lines()).chain(include_str!("../linux/lang.txt").lines());
        #[cfg(target_os = "macos")]
        let lines = include_str!("../assets/lang.txt").lines().chain(include_str!("../mac/lang.txt").lines());
        lines
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let key = l.split('|').next()?;
                // The first column is also the Indonesian text, unless there is one more at the end.
                let own = (lang == 1).then(|| l.split('|').nth(LANGS.len())).flatten();
                let text = own.or_else(|| l.split('|').nth(column(lang)))?;
                #[cfg(not(windows))]
                let text = if own.is_some() { text } else { named_here(text) };
                Some((key, text))
            })
            .collect()
    })
}

/// The names this system uses for what the texts of Windows mention. The keys stay as they are in the code.
#[cfg(not(windows))]
fn named_here(s: &'static str) -> &'static str {
    if !["WebView2", "Windows"].iter().any(|w| s.contains(w)) {
        return s;
    }
    let system = if cfg!(target_os = "macos") { "macOS" } else { "Linux" };
    let s = s.replace("WebView2 Runtime", "WebKit").replace("WebView2", "WebKit").replace("Windows", system);
    Box::leak(s.into_boxed_str())
}

/// For whoever does not read the language of the interface, such as an AI agent.
pub fn english(s: &str) -> &str {
    table(0).get(s).copied().unwrap_or(s)
}

/// Translate fixed text. Text missing from the dictionary is returned as is.
pub fn tr(s: &str) -> &str {
    table(LANG.load(Ordering::Relaxed)).get(s).copied().unwrap_or(s)
}

/// Translate, then fill in every `{}` in order. A text about one thing, such as "1 visit", can have a line of its own in
/// the dictionary, because most languages use another word there than in "2 visits".
pub fn trf(s: &str, args: &[&dyn std::fmt::Display]) -> String {
    let (mut text, mut args) = (tr(s), args);
    if let [n, rest @ ..] = args {
        let one = table(LANG.load(Ordering::Relaxed)).get(s.replacen("{}", "1", 1).as_str());
        if let Some(one) = one.filter(|_| n.to_string() == "1") {
            (text, args) = (one, rest);
        }
    }
    let mut out = String::new();
    let mut parts = text.split("{}");
    out.push_str(parts.next().unwrap_or(""));
    for (i, p) in parts.enumerate() {
        if let Some(a) = args.get(i) {
            out.push_str(&a.to_string());
        }
        out.push_str(p);
    }
    out
}

/// Sizes such as "1.4 MB" inside right-to-left text. Without marks the number and its unit change places, and the unit
/// ends up next to the wrong number.
pub fn hold_units(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    let mut rest = s;
    while let Some(at) = [" KB", " MB", " GB"].iter().filter_map(|u| rest.find(u)).min() {
        let num = rest[..at].trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').len();
        let end = at + 3;
        if num < at {
            // left-to-right embedding, its end, and a right-to-left mark that keeps the neighbors apart
            out.push_str(&rest[..num]);
            out.push('\u{202A}');
            out.push_str(&rest[num..end]);
            out.push_str("\u{202C}\u{200F}");
        } else {
            out.push_str(&rest[..end]);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn satuan_tidak_terbalik() {
        assert_eq!(hold_units("1.4 MB من 3.8 MB"), "\u{202A}1.4 MB\u{202C}\u{200F} من \u{202A}3.8 MB\u{202C}\u{200F}");
        assert_eq!(hold_units("حد MB"), "حد MB");
        assert_eq!(hold_units("بلا وحدات 12"), "بلا وحدات 12");
    }

    #[test]
    fn kamus_lengkap() {
        for (n, l) in include_str!("../assets/lang.txt").lines().enumerate().filter(|(_, l)| !l.starts_with('#')) {
            let p: Vec<&str> = l.split('|').collect();
            assert_eq!(p.len(), LANGS.len(), "baris {}: {l}", n + 1);
            let holes = p[0].matches("{}").count();
            assert!(p.iter().all(|t| !t.is_empty() && t.matches("{}").count() == holes), "baris {}: {l}", n + 1);
        }
    }

    /// Every text passed to tr/trf in the code must be in the dictionary.
    #[test]
    fn semua_kunci_ada() {
        for src in [include_str!("app.rs"), include_str!("ui.rs"), include_str!("dl.rs"), include_str!("intro.rs"), include_str!("media.rs"), include_str!("moving.rs"), include_str!("ext.rs"), include_str!("agent.rs"), include_str!("finder.rs"), include_str!("rail.rs"), include_str!("shop_page.rs"), include_str!("../setup/src/main.rs")] {
            for part in src.split("tr(\"").skip(1).chain(src.split("trf(\"").skip(1)) {
                let key = part.split('"').next().unwrap_or("").replace("\\u{", "");
                assert!(table(0).contains_key(key.as_str()), "belum diterjemahkan: {key}");
            }
        }
        // The entries of menus, which are translated on their way there, and lists of names.
        let menus = include_str!("ui.rs").split("(\"\\u{").filter_map(|p| p.split_once("}\", \"")).filter(|p| p.0.len() == 4).map(|p| p.1);
        let list = |src: &'static str, from: &str| src.split(from).nth(1).and_then(|p| p.split("];").next()).unwrap().split('"').skip(1).step_by(2);
        let names = list(include_str!("ui.rs"), "const COLORS: [&str; 6] = [").chain(list(include_str!("jar.rs"), "const FIRST: [(&str, u8); 4] = ["));
        for key in menus.filter_map(|p| p.split('"').next()).chain(names).filter(|k| !k.is_empty() && !k.contains('+')) {
            assert!(table(0).contains_key(key), "belum diterjemahkan: {key}");
        }
        assert_eq!(trf("{} mnt {} dtk", &[&1, &2]), "1 min 2 s");
        let visits = |n: usize| trf("{} kunjungan tersimpan di komputer ini", &[&n]);
        assert_eq!((visits(1).as_str(), visits(2).as_str()), ("1 visit saved on this computer", "2 visits saved on this computer"));
        let added = |a: usize, b: usize| trf("{} bookmark dan {} riwayat ditambahkan. Yang sudah ada tidak digandakan.", &[&a, &b]);
        assert!(added(1, 40).starts_with("1 bookmark and 40 history") && added(2, 1).starts_with("2 bookmarks and 1 history"));
        assert_eq!(tr("https://contoh.id"), "https://contoh.id");
        let word = ["Settings", "Pengaturan", "Ajustes", "设置", "الإعدادات", "Cài đặt", "Настройки", "設定", "설정", "Paramètres", "Einstellungen", "การตั้งค่า", "Configurações",
            "Impostazioni", "Ustawienia", "Nastavení", "Instellingen", "Tetapan", "הגדרות", "सेटिंग", "設定", "Ayarlar", "Beállítások"];
        assert_eq!(std::array::from_fn(|i| table(i)["Pengaturan"]), word);
    }

    #[test]
    fn bahasa_sistem() {
        let of = |n: &str| LANGS[closest(n)].1;
        for (n, c) in [("id-ID", "id-ID"), ("en-ID", "en-US"), ("pt-PT", "pt-BR"), ("zh-Hant-HK", "zh-TW"), ("zh_TW", "zh-TW"), ("zh-Hans-SG", "zh-CN"), ("iw", "he-IL"), ("in", "id-ID"), ("hu", "hu-HU"), ("uk-UA", "en-US"), ("", "en-US")] {
            assert_eq!(of(n), c, "{n}");
        }
        let mut all = ORDER;
        all.sort();
        assert!(all.iter().enumerate().all(|(i, o)| i == *o) && ORDER[shown(20)] == 20);
    }
}
