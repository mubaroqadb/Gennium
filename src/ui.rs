//! Everything visible: toolbar, start page, settings, lists, menus, and dialogs. There are no native Windows
//! widgets here except the address box.
use super::*;
#[path = "arc.rs"]
pub(super) mod arc;
use crate::orbs::{self, Orb};

/// `group` marker on the Rename popup that means "create a new profile" instead of renaming a group.
const PROFILE_NEW: u8 = 255;
pub(super) const FOLDER_NEW: u8 = 254;
const AWAKE_NEW: u8 = 252;
/// Add one of the user's own search engines, or edit it when `search_for` is set.
pub(super) const SEARCH_NEW: u8 = 250;
pub(super) const SEARCH_MAX: usize = 20;
/// The most sites allowed on the list that is never put to sleep.
pub(super) const AWAKE_MAX: usize = 100;
pub(super) const FOLDER_NAME: u8 = 253;
pub(super) const MARK_NAME: u8 = 251;
/// This much of a folder shows in its menu; the rest is on the Bookmarks page.
const FOLDER_SHOW: usize = 14;
/// The `tag` of the panel about a site.
const SITE_TAG: u8 = 22;
/// Height of the sky on a page that has nothing to list.
pub(super) const SKY_H: i32 = 320;

/// Themes: name, both ends of the gradient, and the color that tints bars, cards, and background.
pub const THEMES: [(&str, u32, u32, u32); 12] = [
    look::THEME,
    ("Ungu", 0x7b3cff, 0xff6ac8, 0x7b3cff),
    ("Laut", 0x2468ff, 0x2ee6d0, 0x2468d0),
    ("Hutan", 0x12996a, 0xb6e34a, 0x1a9a62),
    ("Emas", 0xb4631a, 0xffdc80, 0xb88020),
    ("Mawar", 0xff2f74, 0xffa9a0, 0xe03a78),
    ("Es", 0x1c8fd6, 0x9be8ff, 0x4aa8d8),
    ("Neon", 0xff2bd6, 0x22e0ff, 0x9a2be8),
    ("Senja", 0xf0562a, 0x9a4dff, 0xc84a60),
    ("Matcha", 0x5a8f3c, 0xd9e8a0, 0x7a9a4a),
    ("Kopi", 0x7a4a2c, 0xe0b083, 0x9a5f38),
    ("Grafit", 0x5a6472, 0xb9c2cf, 0x78828f),
];

/// Encrypted DNS servers (DoH): name, description, address. The first is the system default, the last a custom
/// address.
pub const DNS: [(&str, &str, &str); 8] = [
    ("Sistem", "Ikut pengaturan Windows", ""),
    ("Google", "8.8.8.8", "https://dns.google/dns-query"),
    ("Cloudflare", "1.1.1.1", "https://cloudflare-dns.com/dns-query"),
    ("Quad9", "Blokir situs berbahaya", "https://dns.quad9.net/dns-query"),
    ("AdGuard", "Blokir iklan", "https://dns.adguard-dns.com/dns-query"),
    ("OpenDNS", "208.67.222.222", "https://doh.opendns.com/dns-query"),
    ("CleanBrowsing", "Aman untuk keluarga", "https://doh.cleanbrowsing.org/doh/family-filter/"),
    ("Alamat sendiri", "", ""),
];

/// Sections of the settings: name, description, icon, and the title of the group that starts there.
const SECTIONS: [(&str, &str, &str, &str); 10] = [
    ("Umum", "Bahasa, pencarian, dan browser default", "\u{E713}", "Sehari-hari"),
    ("Tampilan", "Tema, wallpaper, dan bentuk jendela", "\u{E790}", ""),
    ("Tab", "Susunan tab, tab yang tidur, dan Tab Meteor", "\u{E737}", ""),
    ("Unduhan", "Tempat berkas disimpan", "\u{E896}", ""),
    ("Privasi", "Iklan, pelacak, dan jejak", "\u{EA18}", "Perlindungan"),
    ("DNS", "Server alamat yang dipakai Gennium", "\u{E774}", ""),
    ("Performa", "Memori, cache, dan akselerasi", "\u{EC4A}", "Lainnya"),
    ("Pintasan", "Semua tombol cepat", "\u{E765}", ""),
    ("Profil dan data", "Profil, impor, dan ekspor", "\u{E77B}", ""),
    ("Tentang", "Versi dan mesin", "\u{E946}", ""),
];
/// What stands in the sky above each of them.
const ORBS: [Orb; SECTIONS.len()] = [Orb::Rings, Orb::Aurora, Orb::Moons, Orb::Comet, Orb::Eclipse, Orb::Lines, Orb::Pulsar, Orb::Shower, Orb::Moon, Orb::Galaxy];
const GENERAL: usize = 0;
pub(super) const LOOK: usize = 1;
const TABS: usize = 2;
const LOADS_SEC: usize = 3;
pub(super) const PRIVACY: usize = 4;
pub(super) const DNS_SEC: usize = 5;
const SPEED: usize = 6;
const KEYS: usize = 7;
const DATA: usize = 8;

/// Where the next setting is drawn, and what is searched for.
#[derive(Default)]
struct Flow {
    x: i32,
    y: i32,
    w: i32,
    /// Nothing has been drawn yet.
    first: bool,
    /// Lowercase words that a setting must contain; empty when nothing is searched for.
    words: Vec<String>,
    /// Section and group being drawn. Both count as part of every setting in them.
    place: String,
    sub: String,
    /// Title waiting for its first setting.
    head: Option<String>,
    /// More words that find the next setting.
    also: &'static str,
    found: usize,
}

// Setting keys carried by Hit::Set.
const WALL: u8 = 0;
const PLAIN: &str = "polos";
/// Places in the wallpaper gallery after the built-in themes.
const OWN_TILE: usize = scene::NAMES.len();
const PLAIN_TILE: usize = OWN_TILE + 1;
const ACCENT: u8 = 1;
const MODE: u8 = 2;
const SLEEP: u8 = 3;
const DISCARD: u8 = 4;
pub(super) const ENGINE: u8 = 5;
const TOGGLE: u8 = 6;
pub(super) const BUTTON: u8 = 7;
/// Toolbar buttons that can be hidden: icon and name. `Settings::tools` depends on this order, so do not change it.
pub(super) const TOOLS: [(&str, &str); 13] = [
    ("\u{E72A}", "Maju"), ("\u{E72C}", "Muat ulang"), ("\u{E80F}", "Home page"), ("\u{F2B7}", "Terjemahkan halaman"), ("\u{E734}", "Simpan bookmark"),
    ("\u{ECAD}", "Pemakaian memori"), ("\u{EA86}", "Ekstensi"), ("\u{E81C}", "Riwayat"), ("\u{E8A4}", "Halaman bookmark"), ("\u{E896}", "Unduhan"),
    ("\u{E71B}", "Salin alamat"), ("\u{E714}", "Unduh media"), (look::LEAF, "Jejak karbon"),
];
/// Parts of the start page that can be hidden. `Settings::home` depends on this order, so do not change it.
const HOMES: [(&str, &str); 5] = [("\u{E823}", "Jam"), ("\u{E916}", "Format 12 jam"), ("\u{E77B}", "Sapaan dan tanggal"), ("\u{E734}", "Bookmark"), ("\u{E700}", "Tombol di bawah")];
const CLOCK: usize = 0;
const HALF: usize = 1;
const HELLO: usize = 2;
const TILES: usize = 3;
const CHIPS: usize = 4;
const FORWARD: usize = 0;
const RELOAD: usize = 1;
const HOME: usize = 2;
const TRANSLATE: usize = 3;
const STAR: usize = 4;
const METER: usize = 5;
pub(super) const EXTS: usize = 6;
pub(super) const HISTORY: usize = 7;
pub(super) const MARKS: usize = 8;
const LOADS: usize = 9;
/// Shown unless its bit is set, so that it also appears for people who chose their buttons earlier.
const MEDIA: usize = 11;
/// The same.
pub(super) const CARBON: usize = 12;
/// Special number for restoring the default choices.
pub(super) const LINK: usize = 10;
pub(super) const TOOL_RESET: u8 = 99;
const LIMIT: u8 = 8;
const BURN: u8 = 9;
pub(super) const LANG: u8 = 10;
const DNSKEY: u8 = 11;
/// Remove one site from the list that is never put to sleep.
const UNWAKE: u8 = 12;
/// Use, edit, or remove one of the user's own search engines.
const OWN_USE: u8 = 14;
const OWN_EDIT: u8 = 15;
const OWN_DROP: u8 = 16;
/// Change one keyboard shortcut; the number is its place in `keys::ACTS`.
const KEY: u8 = 17;

/// Size of the interface.
const SCALE: u8 = 13;
/// How the vertical tabs open.
const SIDE: u8 = 18;

const SCALES: [u32; 5] = [90, 100, 110, 125, 150];
const SLEEPS: [u64; 4] = [15, 30, 60, 300];
pub(super) const DISCARDS: [u64; 4] = [0, 5, 15, 30];
pub(super) const LIMITS: [u64; 4] = [0, 500, 800, 1500];
const BURNS: [u64; 4] = [5, 10, 30, 60];

/// Heights on the pages of Gennium: the strip of sky with the title, from its top to the first row, a row with one line of
/// text, and a row with two.
pub(super) const HERO: i32 = 64;
pub(super) const BELOW: i32 = HERO + 8;
pub(super) const LINE_ROW: i32 = 34;
pub(super) const TWO_ROW: i32 = 46;
/// Height of buttons and choices in such rows.
pub(super) const KNOB: i32 = 30;
/// Height of a suggestion below the address box.
pub(super) const SUGG_ROW: i32 = 30;

/// Height of a row in a menu, of a line between rows, and the room above and below all of them.
const ROW: i32 = 28;
const LINE: i32 = 9;
const EDGE: i32 = 5;

#[derive(Clone, Copy, PartialEq)]
enum Look {
    ArcQuick,
    ArcTile,
    ArcControl,
    ArcPermission,
    ArcMetric,
    Row,
    /// How much memory is in use, with a bar.
    Gauge,
    /// The gradient ribbon at the top of the main menu.
    Banner,
    /// A row of the main menu, with its icon a little further in.
    Slim,
    /// Two of these share a row. The shortcut appears at the bottom of the menu while one is selected.
    Half,
    /// An entry that cannot be used right now.
    Off,
    /// Something to read, that cannot be pressed.
    Info,
    /// The site a panel is about, in two lines: its name, and how safe the connection is.
    Site,
    /// Zoom buttons; consecutive ones share a row and do not close the menu.
    Zoom,
    /// The bottom line of the main menu: memory use first, then icons whose name takes its place when selected.
    Foot,
}

/// Icon, shortcut, and Gennium's own wording (or none) for an entry of the page's right-click menu.
fn page_look(name: &str) -> (&'static str, &'static str, &'static str) {
    match name {
        "back" => ("\u{E72B}", "", ""),
        "forward" => ("\u{E72A}", "", ""),
        "reload" => ("\u{E72C}", "", ""),
        "saveAs" => ("\u{E74E}", "", ""),
        "print" => ("\u{E749}", "Ctrl+P", ""),
        "copy" => ("\u{E8C8}", "Ctrl+C", ""),
        "cut" => ("\u{E8C6}", "Ctrl+X", ""),
        "paste" => ("\u{E77F}", "Ctrl+V", ""),
        "pasteAndMatchStyle" => ("\u{E77F}", "Ctrl+Shift+V", ""),
        "undo" => ("\u{E7A7}", "Ctrl+Z", ""),
        "redo" => ("\u{E7A6}", "Ctrl+Y", ""),
        "selectAll" => ("\u{E8B3}", "Ctrl+A", ""),
        "copyLinkLocation" => ("\u{E71B}", "", "Salin alamat"),
        "saveLinkAs" => ("\u{E896}", "", ""),
        "saveImageAs" | "saveMediaAs" => ("\u{E74E}", "", ""),
        "copyImage" | "copyVideoFrame" => ("\u{E8C8}", "", ""),
        "copyImageLocation" => ("\u{E71B}", "", ""),
        "inspectElement" => ("\u{E943}", "Ctrl+Shift+I", ""),
        "emoji" => ("\u{E76E}", "Win+.", ""),
        _ => ("", "", ""),
    }
}

pub struct Item {
    look: Look,
    glyph: &'static str,
    text: String,
    key: String,
    on: bool,
    ev: Option<Ev>,
}

enum Kind {
    Menu(Vec<Item>),
    /// Text, label of the main button, action, and whether there is a Cancel button.
    Ask(String, &'static str, Option<Ev>, bool),
    /// Dialog for adding a bookmark by hand, with two input boxes.
    AddMark { title: HWND, url: HWND },
    /// Dialog that waits for a new shortcut: the place in `keys::ACTS`, the chord so far, and why the last one
    /// was refused.
    Keys { act: usize, chord: u32, note: String },
    /// Dialog for renaming a tab group, with one input box.
    Rename { edit: HWND, group: u8 },
    /// An extension of the store, and what counts before it is installed.
    Card(Card),
}

/// See `App::open_facts`. `facts`: a word for each, and what there is to say, which may take several lines.
pub(super) struct Card {
    pub name: String,
    pub by: String,
    pub facts: Vec<(&'static str, String)>,
    pub source: String,
    pub id: String,
    /// It is installed already.
    pub done: bool,
}

/// Left edge of the facts on a card, and the room their words take.
const FACT: i32 = 126;

pub struct Pop {
    kind: Kind,
    sel: i32,
    tag: u8,
    w: i32,
    h: i32,
    base_w: i32,
    folder_palette: Option<FolderPalette>,
    /// DPI and fonts for a menu that would otherwise be taller than the screen.
    small: Option<(i32, Fonts)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FolderPalette {
    id: u64,
    row: usize,
    hover: i32,
}

pub fn lerp(a: u32, b: u32, t: f32) -> u32 {
    let f = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * t.clamp(0.0, 1.0)) as u32) << s
    };
    f(16) | f(8) | f(0)
}

pub(super) const fn op(c: u32) -> u32 {
    0xff00_0000 | c
}

/// An address in a list, without what nearly all of them start with. One without encryption still says so.
pub(super) fn short(url: &str) -> &str {
    let u = url.strip_prefix("https://").map_or(url, |u| u.strip_prefix("www.").unwrap_or(u));
    u.strip_suffix('/').unwrap_or(u)
}

pub(super) fn inset(r: &RECT, d: i32) -> RECT {
    RECT { left: r.left + d, top: r.top + d, right: r.right - d, bottom: r.bottom - d }
}

pub(super) const TOGGLES: usize = 23;

/// Every switch in the settings, in the order of the numbers used by `toggle_row`.
pub(super) fn toggles(s: &Settings) -> [bool; TOGGLES] {
    [
        s.adblock, s.bookmark_bar, s.restore, s.live_wall, s.updates, s.side_tabs, s.ram_cache, s.https_first, s.bar_home, s.side_slim, s.compact, s.mark_icons,
        s.no_autoplay, s.ask_dl, !s.no_gpu, s.web_dark, s.plain_icons, !s.no_notes, !s.no_complete, s.warn_sites, s.dl_sidebar_default, s.torrent_links, s.open_new_downloads,
    ]
}

/// Windows draws no buttons on the tab bar, so Gennium does. On macOS they are part of the window, on the left.
pub(super) const WINDOW_BUTTONS: usize = if cfg!(target_os = "macos") { 0 } else { 3 };

/// How much was blocked. WebKitGTK blocks without telling, so there is no number for it.
fn blocked(n: u64) -> String {
    if cfg!(target_os = "linux") { tr("Iklan dan pelacak diblokir").into() } else { trf("{} iklan dan pelacak diblokir", &[&n]) }
}

impl App {
    /// Room for the buttons of macOS where the layout begins, and where it ends when it is mirrored.
    fn lead(&self) -> i32 {
        #[cfg(target_os = "macos")]
        if !lang::rtl() {
            return crate::lights_w(self.screen_dpi);
        }
        0
    }
    /// Width of the window buttons at the end of the topmost row.
    fn tail(&self) -> i32 {
        #[cfg(target_os = "macos")]
        if lang::rtl() {
            return crate::lights_w(self.screen_dpi);
        }
        self.s(46 * WINDOW_BUTTONS as i32)
    }
    /// The middle line of the window buttons, in points: that of the tabs, or of the toolbar when it is on top.
    #[cfg(target_os = "macos")]
    pub(super) fn lights(&self) -> f64 {
        let y = match (self.intro.is_some(), self.set.side_tabs, self.set.compact) {
            (true, ..) => self.s(20),
            (_, true, _) => self.tool_y() + self.s(17),
            (_, _, true) => self.s(18),
            _ => self.s(22),
        };
        y as f64 * 96.0 / self.screen_dpi.max(1) as f64
    }

    pub(super) fn grad(&self) -> (u32, u32) {
        let a = THEMES[self.set.accent.min(THEMES.len() - 1)];
        (op(a.1), op(a.2))
    }
    /// Plain accent color for text and icons.
    pub(super) fn ac(&self) -> u32 {
        if !self.dark && self.set.accent == 0 {
            return look::ACCENT_LIGHT;
        }
        let (a, b) = self.grad();
        lerp(a & 0xffffff, b & 0xffffff, if self.dark { 0.7 } else { 0.15 })
    }
    /// Text and icons on the theme's gradient.
    pub(super) fn on_grad(&self) -> u32 {
        look::ink(self.set.accent)
    }
    /// The first theme color, dark enough for white on top of it.
    pub(super) fn deep(&self) -> u32 {
        lerp(self.grad().0 & 0xffffff, 0, 0.18)
    }
    pub(super) fn glow(&self, h: Hit) -> f32 {
        self.anim.get(&h).copied().unwrap_or(0.0)
    }

    // ---- animation ----

    fn toggles(&self) -> [bool; TOGGLES] {
        toggles(&self.set)
    }

    pub(super) fn moving(&self) -> bool {
        !self.minimized && (self.easing() || self.intro.is_some() || self.tabs.iter().any(|t| t.loading))
    }
    /// A button or switch is changing.
    pub(super) fn easing(&self) -> bool {
        self.intro_moving()
            || self.hover.is_some_and(|h| self.glow(h) < 1.0)
            || self.anim.keys().any(|h| Some(*h) != self.hover)
            || self.toggles().iter().zip(self.tog).any(|(t, v)| v != *t as u8 as f32)
    }

    /// One animation step. The timer only runs while something moves.
    pub(super) fn step(&mut self) {
        if let Some(h) = self.hover {
            self.anim.entry(h).or_insert(0.0);
        }
        let hover = self.hover;
        self.anim.retain(|h, v| {
            let to = if Some(*h) == hover { 1.0 } else { 0.0 };
            *v += (to - *v) * 0.34;
            if (to - *v).abs() < 0.03 {
                *v = to;
            }
            *v > 0.0
        });
        let on = self.toggles();
        for (v, t) in self.tog.iter_mut().zip(on) {
            let to = t as u8 as f32;
            *v += (to - *v) * 0.30;
            if (to - *v).abs() < 0.03 {
                *v = to;
            }
        }
        self.spin = (self.spin + if self.anim_ms > 20 { 14.0 } else { 7.0 }) % 360.0;
    }

    // ---- components ----

    /// Width of the toolbar. With vertical tabs, the window buttons and a gap for dragging are on this row too.
    fn bar_w(&self, w: i32) -> i32 {
        if self.set.side_tabs { w - self.tail() - self.s(32) } else { w }
    }

    /// Whether this toolbar button was chosen to be visible.
    pub(super) fn tool(&self, i: usize) -> bool {
        (self.set.tools & 1 << i != 0) != matches!(i, MEDIA | CARBON)
    }
    /// Whether this part of the start page was chosen to be visible.
    fn part(&self, i: usize) -> bool {
        self.set.home & 1 << i != 0
    }
    /// Additional buttons on the right. Narrow windows keep as many as fit beside a usable address box.
    fn extra_tools(&self, w: i32) -> Vec<usize> {
        let mut v: Vec<usize> = [LINK, HISTORY, MARKS, LOADS].into_iter().filter(|i| self.tool(*i)).collect();
        if w < self.s(760) {
            let free = w - self.omni_x() - self.s(44 + 10 + 200) - self.meters_w(w) - self.dl_pill_w(w) - self.ext_w();
            let n = (free.max(0) / self.s(37)) as usize;
            v.drain(..v.len().saturating_sub(n)); // the last ones are used the most
        }
        v
    }
    /// Left edge of the address box.
    fn omni_x(&self) -> i32 {
        let left = [FORWARD, RELOAD, HOME].into_iter().filter(|i| self.tool(*i)).count() as i32;
        self.s(55 + 37 * (left + self.set.side_tabs as i32)) + if self.set.side_tabs { self.lead() } else { 0 }
    }
    /// The carbon footprint gives way in a narrow window.
    fn carbon_shown(&self, w: i32) -> bool {
        self.tool(CARBON) && w >= self.s(820)
    }
    /// Width of the memory meter and the carbon footprint.
    fn meters_w(&self, w: i32) -> i32 {
        let gap = self.s(2);
        (if self.tool(METER) { self.meters.1.0 + gap } else { 0 }) + if self.carbon_shown(w) { self.meters.1.1 + gap } else { 0 }
    }
    /// Both are as wide as what they say now. Digits have one width, so the toolbar only moves when there is one more.
    pub(super) fn fit_meters(&mut self) {
        let same = |t: String| -> String { t.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect() };
        let now = (same(self.memory_label()), same(self.carbon_label()), self.dpi, self.set.scale);
        if self.meters.0 != now {
            let dc = unsafe { GetDC(Some(self.hwnd)) };
            let c = Canvas::measure(dc);
            let wide = |t: &str| self.s(42) + c.text_width(t, &self.fonts.small);
            let sizes = (wide(&now.0), wide(&now.1));
            drop(c);
            unsafe { ReleaseDC(Some(self.hwnd), dc) };
            self.meters = (now, sizes);
        }
    }
    pub(super) fn memory_label(&self) -> String {
        match &self.doused {
            Some((_, Some(mb), _)) if *mb > 0 => format!("−{mb} MB"),
            Some((_, Some(_), _)) => tr("Sudah hemat").into(),
            Some(_) => tr("Padam…").into(),
            None => format!("{} MB", self.mem_total()),
        }
    }
    pub(super) fn carbon_label(&self) -> String {
        format!("{} CO₂", carbon::weight(self.carbon.today().0))
    }
    /// Width of the toolbar's right end: menu, additional buttons, memory meter, and carbon footprint.
    fn tail_w(&self, w: i32) -> i32 {
        self.s(44) + self.extra_tools(w).len() as i32 * self.s(37) + self.meters_w(w)
    }
    /// Whether the address bar shows the media button.
    pub(super) fn has_media(&self) -> bool {
        let t = &self.tabs[self.active];
        t.page == Page::Web && self.tool(MEDIA) && !t.media.is_empty()
    }
    /// Width of the space for icons at the right end of the address box.
    pub(super) fn omni_icons(&self) -> i32 {
        let web = self.tabs[self.active].page == Page::Web;
        let n = (web && self.tool(TRANSLATE)) as i32 + (web && !self.private && self.tool(STAR)) as i32 + (web && self.tabs[self.active].readable) as i32 + self.has_media() as i32;
        self.s(8 + 30 * n)
    }

    pub(super) fn omni_rect(&self, whole_w: i32) -> RECT {
        if self.set.arc.enabled { return self.arc_address(whole_w); }
        let x = self.omni_x();
        let bw = self.bar_w(whole_w);
        let w = (bw - x - self.tail_w(bw) - self.s(10) - self.dl_pill_w(bw) - self.ext_w()).max(self.s(60));
        let h = self.s(31);
        let y = self.tool_y() + (self.s(34) - h) / 2;
        rect(x, y, w, h)
    }

    /// Color of the comet that stands for memory use: green while there is room, red near the limit.
    pub(super) fn comet(&self) -> u32 {
        let heat = self.heat();
        let hot = if heat > 0.5 { lerp(0xffa63a, 0xff3b4e, heat * 2.0 - 1.0) } else { lerp(0x3cc98a, 0xffa63a, heat * 2.0) };
        // Bright colors disappear on a light bar.
        if self.dark { hot } else { lerp(hot, 0, 0.45) }
    }

    fn paint_meter(&mut self, c: &Canvas, m: RECT) {
        let (k, dpi) = (self.col(), self.dpi);
        let s = move |v: i32| v * dpi / 96;
        let g = self.glow(Hit::Meter);
        if g > 0.0 {
            c.round(&m, s(16), ((g * 255.0) as u32) << 24 | k.hover);
        }
        let d = rect(m.left + s(7), m.top + s(6), s(20), s(20));
        c.text("\u{ECAD}", &d, &self.fonts.icon, self.comet(), CENTER);
        c.text(&self.memory_label(), &RECT { left: m.left + s(32), ..m }, &self.fonts.small, k.text, LEFT);
        self.hits.push((m, Hit::Meter));
    }

    /// Grams of CO2 for what was loaded today.
    fn paint_carbon(&mut self, c: &Canvas, m: RECT) {
        let (k, g) = (self.col(), self.glow(Hit::Carbon));
        if g > 0.0 {
            c.round(&m, self.s(16), ((g * 255.0) as u32) << 24 | k.hover);
        }
        let green = if self.dark { 0x3cc98a } else { lerp(0x3cc98a, 0, 0.45) };
        c.text(look::LEAF, &rect(m.left + self.s(7), m.top + self.s(6), self.s(20), self.s(20)), &self.fonts.icon, green, CENTER);
        c.text(&self.carbon_label(), &RECT { left: m.left + self.s(32), ..m }, &self.fonts.small, k.text, LEFT);
        self.hits.push((m, Hit::Carbon));
    }

    pub(super) fn button(&mut self, c: &Canvas, r: RECT, glyph: &str, h: Hit, enabled: bool, color: Option<u32>) {
        let k = self.col();
        if enabled {
            let g = self.glow(h);
            if g > 0.0 {
                let press = if self.pressed == Some(h) { self.s(2) } else { 0 };
                c.round(&inset(&r, press), self.s(11), ((g * 255.0) as u32) << 24 | k.hover);
            }
            self.hits.push((r, h));
        }
        let fg = if enabled { lerp(color.unwrap_or(k.text), self.ac(), self.glow(h) * 0.55) } else { lerp(k.bar, k.dim, 0.45) };
        c.text(glyph, &r, &self.fonts.icon, fg, CENTER);
    }

    /// Icon of one pinned extension on the toolbar: a background when hovered, then its real icon.
    pub(super) fn paint_ext_pin(&mut self, c: &Canvas, r: RECT, i: usize, on: bool) {
        let k = self.col();
        let hit = Hit::Ext(i, super::ext::OPEN);
        let g = self.glow(hit);
        if g > 0.0 {
            let press = if self.pressed == Some(hit) { self.s(2) } else { 0 };
            c.round(&inset(&r, press), self.s(11), ((g * 255.0) as u32) << 24 | k.hover);
        }
        self.hits.push((r, hit));
        let cy = (r.top + r.bottom) / 2;
        let d = self.s(20);
        let ir = rect(r.left + (r.right - r.left - d) / 2, cy - d / 2, d, d);
        match self.ext_icon(i) {
            Some(m) => c.image_round(m, &ir, self.s(5)),
            None => c.text("\u{EA86}", &r, &self.fonts.icon, if on { k.text } else { k.dim }, CENTER),
        }
        // Disabled extensions look dimmed.
        if !on {
            c.round(&ir, self.s(5), 0x9e << 24 | (k.bar & 0xffffff));
        }
    }

    /// Pill button. `main` uses the accent gradient.
    pub(super) fn pill(&mut self, c: &Canvas, r: RECT, glyph: &str, text: &str, h: Hit, main: bool) {
        let text = tr(text);
        let k = self.col();
        let g = self.glow(h);
        let (a, b) = self.grad();
        let rad = self.s(10);
        let r = if self.pressed == Some(h) { inset(&r, self.s(1)) } else { r };
        if main {
            if g > 0.0 {
                let e = self.s(3);
                c.round2(&inset(&r, -e), rad + e, ((g * 70.0) as u32) << 24 | a & 0xffffff, ((g * 70.0) as u32) << 24 | b & 0xffffff);
            }
            c.round2(&r, rad, a, b);
        } else {
            c.round(&r, rad, op(lerp(k.hover, self.ac(), g * 0.35)));
            c.round(&inset(&r, 1), rad, op(lerp(lerp(k.field, k.hover, 0.5), k.hover, g)));
        }
        let fg = if main { self.on_grad() } else { k.text };
        let tw = c.text_width(text, &self.fonts.semi);
        let gw = if glyph.is_empty() { 0 } else { self.s(24) };
        let x = (r.left + r.right - tw - gw) / 2;
        if gw > 0 {
            c.text(glyph, &rect(x, r.top, self.s(16), r.bottom - r.top), &self.fonts.icon, fg, CENTER);
        }
        c.text(text, &rect(x + gw, r.top, tw + self.s(4), r.bottom - r.top), &self.fonts.semi, fg, LEFT);
        self.hits.push((r, h));
    }

    /// A switch, 40 by 22; `v` from 0 for off to 1 for on.
    pub(super) fn toggle(&self, c: &Canvas, right: i32, cy: i32, v: f32) {
        let k = self.col();
        let s = |n: i32| self.s(n);
        let r = rect(right - s(40), cy - s(11), s(40), s(22));
        c.round(&r, s(11), op(lerp(k.hover, k.dim, 0.35)));
        c.round(&r, s(11), ((v * 255.0) as u32) << 24 | self.deep());
        let x = r.left + s(3) + (s(18) as f32 * v) as i32;
        c.round(&rect(x, r.top + s(4), s(16), s(16)), s(8), 0x33000000);
        c.round(&rect(x, r.top + s(3), s(16), s(16)), s(8), 0xffff_ffff);
    }

    /// Segmented choice. Returns its left edge.
    pub(super) fn segments(&mut self, c: &Canvas, right: i32, cy: i32, labels: &[&str], sel: usize, key: u8) -> i32 {
        self.segments_from(c, right, cy, labels, sel, key, 0)
    }

    /// One line of a longer choice, `from` = the number of its first option.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn segments_from(&mut self, c: &Canvas, right: i32, cy: i32, labels: &[&str], sel: usize, key: u8, from: usize) -> i32 {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let ws: Vec<i32> = labels.iter().map(|l| c.text_width(tr(l), &self.fonts.semi) + s(22)).collect();
        let total: i32 = ws.iter().sum::<i32>() + s(6);
        let r = rect(right - total, cy - s(KNOB / 2), total, s(KNOB));
        c.round(&r, s(10), op(if self.flat.get() { lerp(k.page, k.field, 0.6) } else { k.page }));
        let mut x = r.left + s(3);
        for (i, l) in labels.iter().enumerate() {
            let h = Hit::Set(key, (from + i) as u8);
            let p = rect(x, r.top + s(3), ws[i], s(KNOB - 6));
            let g = self.glow(h);
            let on = from + i == sel;
            if on {
                c.round(&p, s(8), op(k.hover));
            } else if g > 0.0 {
                c.round(&p, s(8), ((g * 110.0) as u32) << 24 | k.hover);
            }
            c.text(tr(l), &p, &self.fonts.semi, if on { k.text } else { lerp(k.dim, k.text, g) }, CENTER);
            self.hits.push((p, h));
            x += ws[i];
        }
        r.left
    }

    pub(super) fn card(&self, c: &Canvas, r: &RECT, g: f32) {
        let k = self.col();
        c.round(r, self.s(16), op(lerp(k.hover, self.ac(), g * 0.4)));
        c.round(&inset(r, 1), self.s(15), op(lerp(k.field, k.hover, g * 0.35)));
    }

    /// An icon in a rounded box with a translucent accent color.
    pub(super) fn chip(&self, c: &Canvas, x: i32, cy: i32, d: i32, glyph: &str) {
        let (a, b) = self.grad();
        let r = rect(x, cy - d / 2, d, d);
        c.round2(&r, d / 3, 0x38 << 24 | a & 0xffffff, 0x38 << 24 | b & 0xffffff);
        c.text(glyph, &r, &self.fonts.icon, self.ac(), CENTER);
    }

    /// A settings row: title and description. `end` = right limit of the text. Rows that touch share one card, with
    /// a thin line between them.
    pub(super) fn row_card(&self, c: &Canvas, r: RECT, title: &str, sub: &str, end: i32, g: f32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (rad, w) = (s(16), r.right - r.left);
        if self.flat.get() {
            // In the settings: straight on the page, with a thin line between rows that touch.
            self.flat_row(c, &r, g);
            return self.two_lines(c, r.left + s(18), end - s(12), (r.top + r.bottom) / 2, tr(title), tr(sub), k.text);
        }
        let color = lerp(k.field, k.hover, g * 0.35);
        c.round(&r, rad, op(k.hover));
        c.round(&inset(&r, 1), rad - 1, op(color));
        let (bottom, above) = self.last_row.replace((r.bottom, color));
        if bottom == r.top {
            // Square off the corners where the two rows meet.
            for (y, h, col) in [(r.top - rad, rad, above), (r.top, rad, color)] {
                c.fill(&rect(r.left, y, 1, h), k.hover);
                c.fill(&rect(r.right - 1, y, 1, h), k.hover);
                c.fill(&rect(r.left + 1, y, rad, h), col);
                c.fill(&rect(r.right - 1 - rad, y, rad, h), col);
            }
            c.fill(&rect(r.left + 1, r.top - 1, w - 2, 1), above);
            c.fill(&rect(r.left + 1, r.top, w - 2, 1), color);
            c.fill(&rect(r.left + s(18), r.top, w - s(36), 1), k.hover);
        }
        self.two_lines(c, r.left + s(18), end - s(12), (r.top + r.bottom) / 2, tr(title), tr(sub), k.text);
    }

    /// The background of a row that lies on the page itself: a thin line when another row ends right above it, and the
    /// hover color.
    pub(super) fn flat_row(&self, c: &Canvas, r: &RECT, g: f32) {
        let (k, s) = (self.col(), |v: i32| self.s(v));
        if self.last_row.replace((r.bottom, 0)).0 == r.top {
            c.fill(&RECT { left: r.left + s(18), right: r.right - s(18), bottom: r.top + 1, ..*r }, k.hover);
        }
        if g > 0.0 {
            c.round(&RECT { left: r.left + s(6), top: r.top + s(2), right: r.right - s(6), bottom: r.bottom - s(1) }, s(10), ((g * 200.0) as u32) << 24 | k.field);
        }
    }

    /// A name and what belongs to it, close together around the line `cy`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn two_lines(&self, c: &Canvas, left: i32, right: i32, cy: i32, title: &str, sub: &str, ink: u32) {
        let s = |v: i32| self.s(v);
        c.text(title, &RECT { left, top: cy - s(20), right, bottom: cy + s(2) }, &self.fonts.bold, ink, LEFT);
        c.text(sub, &RECT { left, top: cy - s(1), right, bottom: cy + s(19) }, &self.fonts.small, self.col().dim, LEFT);
    }

    pub(super) fn badge(&self, c: &Canvas, url: &str, title: &str, x: i32, y: i32, d: i32, icon: Option<&Rc<Image>>) {
        let r = rect(x, y, d, d);
        if let Some(i) = icon {
            if i.is_black() {
                c.round(&inset(&r, -(d / 12).max(1)), d / 4, op(0xf2f0f6));
            }
            c.image(i, &r);
            return;
        }
        let sum: usize = host_of(url).bytes().map(usize::from).sum();
        let (_, a, b, _) = THEMES[sum % THEMES.len()];
        c.round2(&r, d / 3, op(a), op(lerp(a, b, 0.6)));
        let ch: String = title.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().collect();
        c.text(&ch, &r, if d > self.s(24) { &self.fonts.bold } else { &self.fonts.small }, 0xffffff, CENTER);
    }

    /// Width of one item on the bookmarks bar, including the gap to the next one.
    fn mark_w(&self, c: &Canvas, e: &Entry) -> i32 {
        let name = match *e {
            Entry::Folder(i, _) => &self.marks[i].folder,
            Entry::Mark(_) if self.set.mark_icons => return self.s(32 + 4),
            Entry::Mark(i) => &self.marks[i].title,
            Entry::Up => return 0,
        };
        (c.text_width(name, &self.fonts.small) + self.s(40)).min(self.s(180)) + self.s(4)
    }

    /// Site logo, or a folder symbol.
    fn mark_badge(&self, c: &Canvas, e: Entry, x: i32, y: i32, d: i32) {
        match e {
            Entry::Mark(i) => {
                let m = &self.marks[i];
                self.badge(c, &m.url, &m.title, x, y, d, self.logo(host_of(&m.url)).as_ref());
            }
            _ => {
                let (ga, gb) = self.grad();
                let r = rect(x, y, d, d);
                c.round2(&r, d / 3, ga, gb);
                // The symbol is drawn here so that it stays sharp at every size.
                let u = |n: i32| (d * n + 15) / 30;
                if e == Entry::Up {
                    c.text("\u{E72B}", &r, &self.fonts.icon, self.on_grad(), CENTER);
                } else {
                    c.round(&rect(x + u(7), y + u(8), u(8), u(6)), u(2), op(self.on_grad()));
                    c.round(&rect(x + u(7), y + u(10), u(16), u(12)), u(2), op(self.on_grad()));
                }
            }
        }
    }

    // ---- main painting ----

    pub fn paint(&mut self, dc: HDC) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        if r.right <= 0 || r.bottom <= 0 {
            return;
        }
        if self.intro.is_some() {
            let buf = Surface::new(dc, r.right, r.bottom);
            self.hits.clear();
            self.paint_intro(&buf);
            buf.copy_to(dc, 0, 0);
            return;
        }
        let web = self.tabs[self.active].shown;
        let top = self.chrome_h();
        let h = if web && !self.downloads_sidebar { top } else { r.bottom };
        if h == 0 {
            if self.set.arc.enabled {
                self.hits.clear();
                self.paint_arc(dc,r,0);
            }
            return;
        }
        let buf = Surface::new(dc, r.right, h);
        self.hits.clear();
        let side = self.content.left;
        if !web {
            self.scroll_max = 0;
            // A page is always drawn from zero on the left, then moved to the right of the side tab bar.
            let real = self.content;
            let part = (side > 0).then(|| Surface::new(dc, real.right - side, h));
            let whole = &buf;
            let buf = part.as_ref().unwrap_or(whole);
            self.content = RECT { left: 0, right: real.right - side, ..real };
            match self.tabs[self.active].page {
                Page::Home => self.paint_home(buf),
                Page::Settings => self.paint_settings(buf),
                Page::Downloads => self.paint_downloads(buf),
                Page::Extensions => self.paint_exts(buf),
                Page::Store => self.paint_shop(buf),
                Page::Web if self.tabs[self.active].err.is_some() => {
                    let (t, u) = self.tabs[self.active].err.unwrap_or_default();
                    self.paint_error(buf, t, u);
                }
                Page::Web => {
                    let c = Canvas::new(&buf);
                    let a = self.content;
                    c.fill(&a, self.col().page);
                    let (cx, cy, d) = (a.right / 2, (a.top + a.bottom) / 2, self.s(76));
                    c.logo(cx - self.s(19), cy - self.s(20), self.s(38));
                    c.arc(&rect(cx - d / 2, cy - d / 2, d, d), self.s(3), op(self.ac()), self.spin, 100.0);
                }
                _ => self.paint_list(buf),
            }
            self.paint_bar(buf);
            self.content = real;
            if let Some(p) = &part {
                self.hits.iter_mut().for_each(|(r, _)| (r.left, r.right) = (r.left + side, r.right + side));
                p.place(whole, side, 0);
            }
        }
        if top > 0 {
            // Parts of the page scrolled under the toolbar must not catch clicks.
            self.hits.iter_mut().for_each(|(r, _)| r.top = r.top.max(top));
            self.paint_chrome(&buf, r.right);
        }
        if self.set.arc.enabled {
            self.paint_arc(if web && !self.downloads_sidebar { dc } else { buf.dc }, r, top);
        } else if side > 0 {
            let bar = Surface::new(dc, side, r.bottom - top);
            self.paint_side(&bar, top);
            bar.copy_to(if web && !self.downloads_sidebar { dc } else { buf.dc }, side_x(0, side, r.right), top);
        }
        if self.downloads_sidebar {
            self.paint_download_sidebar(&buf, top);
        }
        buf.copy_to(dc, 0, 0);
        if self.scroll > self.scroll_max {
            // The page became shorter (a row was deleted, the window grew): paint again at a valid position.
            self.scroll = self.scroll_max;
            post(Ev::Anim);
        }
    }

    pub(super) fn paint_download_sidebar(&mut self, whole: &Surface, top: i32) {
        let width = self.download_panel_w(whole.w);
        let panel_x = self.download_panel_x(whole.w);
        let height = (whole.h - top).max(0);
        if width <= 0 || height <= 0 { return; }
        let pane = Surface::new(whole.dc, width, height);
        let c = Canvas::new(&pane);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let resizing = self.hover == Some(Hit::DownloadsResize) || self.pressed == Some(Hit::DownloadsResize);
        c.fill(&rect(0, 0, width, height), k.bar);
        let border_x = if panel_x == 0 {
            width - s(if resizing { 2 } else { 1 })
        } else {
            0
        };
        c.fill(&rect(border_x, 0, s(if resizing { 2 } else { 1 }), height), if resizing { self.ac() } else { k.hover });
        let switcher = rect(s(10), s(10), width - s(20), s(38));
        c.round(&switcher, s(9), op(k.field));
        c.ring(&switcher, s(9), s(1), op(k.hover), op(k.hover));
        let tab_inner_w = ((switcher.right - switcher.left - s(8)) / 3).max(1);
        let all_downloads = self.sidebar_downloads();
        let has_active_dl = all_downloads.iter().any(|item| item.4 < 2);
        let has_lb_notice = self.yt_notice.is_some();
        for (i, (label, icon, dot)) in [
            ("Capture", "\u{E7C1}", None),
            ("FMD", "\u{E945}", has_lb_notice.then_some(0xF59E0B)),
            ("Library", "\u{E8F1}", has_active_dl.then_some(self.ac())),
        ].into_iter().enumerate() {
            let x = switcher.left + s(4) + i as i32 * tab_inner_w;
            let r = rect(x, switcher.top + s(4), tab_inner_w - s(2), s(30));
            let active = self.downloads_tab == i as u8;
            c.round(&r, s(7), if active { op(self.ac()) } else { op(k.field) });
            let icon_col = if active { self.on_grad() } else { k.dim };
            let text_col = if active { self.on_grad() } else { k.text };
            let iw = s(18);
            let label_x = r.left + s(8) + iw;
            c.text(icon, &rect(r.left + s(6), r.top, iw, r.bottom - r.top), &self.fonts.icon, icon_col, CENTER);
            c.text(label, &rect(label_x, r.top, (r.right - label_x - s(8)).max(1), r.bottom - r.top), &self.fonts.small, text_col, LEFT);
            if let Some(col) = dot {
                c.round(&rect(r.right - s(13), (r.top + r.bottom) / 2 - s(3), s(6), s(6)), s(3), op(col));
            }
            self.hits.push((rect(panel_x + r.left, top + r.top, r.right - r.left, r.bottom - r.top), Hit::DownloadsTab(i as u8)));
        }

        let category = if self.downloads_tab == 1 { self.downloads_category[1] } else { self.downloads_category[0] } as usize;
        let category_names = ["AUDIO", "VIDEO", "IMAGES", "OTHERS"];
        let category_icons = ["\u{E8D6}", "\u{E768}", "\u{E8B9}", "\u{E8B7}"];
        let all_downloads = (self.downloads_tab == 2).then_some(all_downloads);
        let notice_h = if self.downloads_tab == 1 && self.yt_notice.is_some() { s(34) } else { 0 };
        if self.downloads_tab == 1 {
            if let Some(msg) = &self.yt_notice {
                let nr = rect(s(10), s(56), width - s(20), s(28));
                c.round(&nr, s(7), op(lerp(k.field, self.ac(), 0.2)));
                c.ring(&nr, s(7), s(1), op(self.ac()), op(self.ac()));
                c.text(msg, &rect(nr.left + s(10), nr.top, nr.right - nr.left - s(20), nr.bottom - nr.top), &self.fonts.tiny, k.text, LEFT);
            }
        }
        let cat_top = s(58) + notice_h;
        if self.downloads_tab < 2 {
            let (count, selected_count) = if self.downloads_tab == 0 {
                let items: Vec<_> = self.tabs[self.active].media.iter().filter(|m| m.kind.sidebar_index() == category).collect();
                (items.len(), items.iter().filter(|m| self.capture_selected.contains(&m.canonical)).count())
            } else {
                let items: Vec<_> = self.yt_formats.iter().filter(|m| m.category.sidebar_index() == category).collect();
                let url = self.yt_url.clone();
                (items.len(), items.iter().filter(|m| self.yt_selected.contains(&ytdlp_key(&url, m))).count())
            };
            let name = category_names[category];
            c.text(&format!("{name} ({count})"), &rect(s(14), cat_top, width - s(156), s(28)), &self.fonts.small, k.dim, LEFT);
            let mut tool_x = width - s(138);
            if self.downloads_tab == 0 {
                let toggle = rect(tool_x, cat_top, s(27), s(26));
                let on = self.capture_enabled[category];
                c.round(&toggle, s(6), if on { op(self.ac()) } else { op(k.field) });
                c.ring(&toggle, s(6), s(1), if on { op(self.ac()) } else { op(k.hover) }, if on { op(self.ac()) } else { op(k.hover) });
                c.text("\u{E714}", &toggle, &self.fonts.icon, if on { self.on_grad() } else { k.dim }, CENTER);
                self.hits.push((rect(panel_x + toggle.left, top + toggle.top, s(27), s(26)), Hit::DownloadsCaptureToggle));
                tool_x += s(31);
            }
            if category < 3 {
                for (grid, icon) in [(false, "\u{E8A5}"), (true, "\u{E80A}")] {
                    let r = rect(tool_x, cat_top, s(28), s(26));
                    let selected = self.downloads_grid[self.downloads_tab as usize] == grid;
                    c.round(&r, s(6), if selected { op(k.field) } else { op(k.bar) });
                    c.ring(&r, s(6), s(1), if selected { op(self.ac()) } else { op(k.hover) }, if selected { op(self.ac()) } else { op(k.hover) });
                    c.text(icon, &r, &self.fonts.icon, if selected { self.ac() } else { k.dim }, CENTER);
                    self.hits.push((rect(panel_x + r.left, top + r.top, r.right - r.left, r.bottom - r.top), Hit::DownloadsView(grid)));
                    tool_x += s(31);
                }
            }
            let all = rect(tool_x, cat_top, s(28), s(26));
            c.round(&all, s(6), if selected_count > 0 { op(self.ac()) } else { op(k.field) });
            c.text("\u{E74D}", &all, &self.fonts.icon, if selected_count > 0 { self.on_grad() } else { k.dim }, CENTER);
            self.hits.push((rect(panel_x + all.left, top + all.top, all.right - all.left, all.bottom - all.top), Hit::DownloadsClearSelect));

            let cats_y = cat_top + s(32);
            let gap = s(5);
            let cat_w = ((width - s(24) - gap * 3) / 4).max(1);
            for i in 0..4 {
                let r = rect(s(12) + i as i32 * (cat_w + gap), cats_y, cat_w, s(62));
                let active = i == category;
                c.round(&r, s(9), if active { op(self.ac()) } else { op(k.field) });
                c.ring(&r, s(9), s(1), if active { op(self.ac()) } else { op(k.hover) }, if active { op(self.ac()) } else { op(k.hover) });
                c.text(category_icons[i], &rect(r.left, r.top + s(8), r.right - r.left, s(26)), &self.fonts.icon, if active { self.on_grad() } else { k.dim }, CENTER);
                c.text(category_names[i], &rect(r.left + s(2), r.top + s(36), r.right - r.left - s(4), s(18)), &self.fonts.tiny, if active { self.on_grad() } else { k.dim }, CENTER);
                self.hits.push((rect(panel_x + r.left, top + r.top, r.right - r.left, r.bottom - r.top), Hit::DownloadsCategory(i as u8)));
            }
        } else {
            let all_downloads = all_downloads.as_ref().cloned().unwrap_or_default();
            let active_count = all_downloads.iter().filter(|item| item.4 < 2).count();
            let history_count = all_downloads.len().saturating_sub(active_count);
            c.text("DOWNLOADS", &rect(s(14), cat_top, width - s(148), s(28)), &self.fonts.small, k.dim, LEFT);
            let add = rect(width - s(130), cat_top, s(30), s(28));
            c.round(&add, s(6), op(k.field));
            c.ring(&add, s(6), s(1), op(k.hover), op(k.hover));
            c.text("\u{E710}", &add, &self.fonts.icon, self.ac(), CENTER);
            self.hits.push((rect(panel_x + add.left, top + add.top, add.right-add.left, add.bottom-add.top), Hit::TorrentAdd));
            let choose = rect(width - s(94), cat_top, s(30), s(28));
            c.round(&choose, s(6), op(k.field));
            c.ring(&choose, s(6), s(1), op(k.hover), op(k.hover));
            c.text("\u{E8B7}", &choose, &self.fonts.icon, self.ac(), CENTER);
            self.hits.push((rect(panel_x + choose.left, top + choose.top, choose.right - choose.left, choose.bottom - choose.top), Hit::DownloadsChoosePath));
            let clear = rect(width - s(58), cat_top, s(30), s(28));
            c.round(&clear, s(6), if self.downloads_history { op(k.field) } else { op(k.bar) });
            c.text("\u{E74D}", &clear, &self.fonts.icon, if self.downloads_history { k.dim } else { k.bar }, CENTER);
            if self.downloads_history {
                self.hits.push((rect(panel_x + clear.left, top + clear.top, clear.right - clear.left, clear.bottom - clear.top), Hit::DownloadsClear));
            }
            let sub_y = cat_top + s(34);
            let sub_w = (width - s(28)) / 2;
            for (i, (label, history)) in [("Active", false), ("History", true)].into_iter().enumerate() {
                let r = rect(s(14) + i as i32 * sub_w, sub_y, sub_w - s(4), s(32));
                let active = self.downloads_history == history;
                c.round(&r, s(7), if active { op(self.ac()) } else { op(k.field) });
                c.ring(&r, s(7), s(1), if active { op(self.ac()) } else { op(k.hover) }, if active { op(self.ac()) } else { op(k.hover) });
                let count = if history { history_count } else { active_count };
                c.text(&format!("{label} ({count})"), &r, &self.fonts.small, if active { self.on_grad() } else { k.text }, CENTER);
                self.hits.push((rect(panel_x + r.left, top + r.top, r.right - r.left, r.bottom - r.top), Hit::DownloadsHistory(history)));
            }
        }

        let footer_h = s(50);
        let footer_y = (height - footer_h).max(s(200));
        let list_top = if self.downloads_tab == 2 { cat_top + s(76) } else { cat_top + s(106) };
        let list_h = (footer_y - list_top).max(0);
        let selected_cat = category;
        if self.downloads_tab == 0 {
            let items: Vec<_> = self.tabs[self.active].media.iter().enumerate()
                .filter(|(_, item)| item.kind.sidebar_index() == selected_cat).map(|(i, item)| (i, item.clone())).collect();
            if items.is_empty() {
                let message = if self.capture_status.is_empty() { "Media found on this page will appear here." } else { &self.capture_status };
                let cy = list_top + (list_h - s(72)).max(0) / 2;
                c.text("\u{E714}", &rect(0, cy, width, s(34)), &self.fonts.big, k.dim, CENTER);
                c.text(message, &rect(s(16), cy + s(40), (width - s(32)).max(1), s(28)), &self.fonts.ui, k.dim, CENTER);
            } else if self.downloads_grid[0] && selected_cat != 3 {
                let gap = s(6);
                let cols = ((width - s(24) + gap) / s(96).max(1)).clamp(2, 6) as usize;
                let cell_w = ((width - s(24) - gap * (cols as i32 - 1)) / cols as i32).max(1);
                let thumb_side = (cell_w - s(8)).max(s(24));
                let cell_h = thumb_side + s(44);
                let rows_full = (list_h / cell_h.max(1)).max(1) as usize;
                let rows_draw = ((list_h + cell_h - 1) / cell_h.max(1)).max(1) as usize;
                let visible = rows_draw * cols;
                let scroll = self.downloads_scroll.min(items.len().div_ceil(cols).saturating_sub(rows_full));
                for (offset, (index, item)) in items.iter().skip(scroll * cols).take(visible).enumerate() {
                    let x = s(12) + (offset % cols) as i32 * (cell_w + gap);
                    let y = list_top + (offset / cols) as i32 * cell_h;
                    let r = rect(x, y, cell_w, cell_h - gap);
                    let selected = self.capture_selected.contains(&item.canonical);
                    let thumb_rect = rect(r.left + s(4), r.top + s(4), thumb_side, thumb_side);
                    c.round(&r, s(8), if selected { op(lerp(k.field, self.ac(), 0.25)) } else { op(k.field) });
                    c.round(&thumb_rect, s(6), op(k.bar));
                    let preview_url = if !item.thumbnail.is_empty() { &item.thumbnail } else if item.kind == crate::media::Kind::Image { &item.url } else { "" };
                    let drew_thumb = if let Some(img) = self.media_thumb(preview_url) {
                        c.image_fit_round(img, &thumb_rect, s(6));
                        true
                    } else { false };
                    if !drew_thumb {
                        c.text(category_icons[selected_cat], &thumb_rect, &self.fonts.icon, if selected { self.ac() } else { k.dim }, CENTER);
                    }
                    c.ring(&r, s(8), s(1), if selected { op(self.ac()) } else { op(k.hover) }, if selected { op(self.ac()) } else { op(k.hover) });
                    c.text(&item.title, &rect(r.left + s(4), thumb_rect.bottom + s(3), cell_w - s(8), s(15)), &self.fonts.tiny, k.text, CENTER);
                    let mut sub = item.badge().to_string();
                    if !item.quality.is_empty() { sub = format!("{sub} · {}", item.quality); }
                    if item.size > 0 { sub = format!("{sub} · {}", dl::size(item.size as f64)); }
                    c.text(&sub, &rect(r.left + s(4), thumb_rect.bottom + s(18), cell_w - s(8), s(14)), &self.fonts.tiny, k.dim, CENTER);
                    let hit_b = r.bottom.min(footer_y);
                    if hit_b > r.top {
                        self.hits.push((rect(panel_x + r.left, top + r.top, r.right-r.left, hit_b - r.top), Hit::CaptureSelect(*index)));
                    }
                }
            } else {
                let row_h = s(52).max(1);
                let visible_full = (list_h / row_h) as usize;
                let visible_draw = ((list_h + row_h - 1) / row_h) as usize;
                let scroll = self.downloads_scroll.min(items.len().saturating_sub(visible_full));
                for (row_index, (index, item)) in items.iter().skip(scroll).take(visible_draw).enumerate() {
                    let y = list_top + row_index as i32 * row_h;
                    let r = rect(s(12), y, width - s(24), row_h - s(5));
                    let selected = self.capture_selected.contains(&item.canonical);
                    c.round(&r, s(8), if selected { op(lerp(k.field, self.ac(), 0.2)) } else { op(k.field) });
                    c.ring(&r, s(8), s(1), if selected { op(self.ac()) } else { op(k.hover) }, if selected { op(self.ac()) } else { op(k.hover) });
                    let preview_url = if !item.thumbnail.is_empty() { &item.thumbnail } else if item.kind == crate::media::Kind::Image { &item.url } else { "" };
                    let tr = rect(r.left + s(6), r.top + s(5), s(38), r.bottom - r.top - s(10));
                    c.round(&tr, s(5), op(k.bar));
                    if let Some(img) = self.media_thumb(preview_url) {
                        c.image_fit_round(img, &tr, s(5));
                    } else {
                        c.text(category_icons[selected_cat], &tr, &self.fonts.icon, if selected { self.ac() } else { k.dim }, CENTER);
                    }
                    let text_left = tr.right + s(8);
                    let text_w = (r.right - s(48) - text_left).max(s(24));
                    c.text(&item.title, &rect(text_left, r.top + s(5), text_w, s(20)), &self.fonts.semi, k.text, LEFT);
                    c.text(&format!("{}  ·  {}", item.badge(), item.display_label()), &rect(text_left, r.top + s(27), text_w, s(16)), &self.fonts.tiny, k.dim, LEFT);
                    let save = rect(r.right - s(42), r.top + s(9), s(34), s(28));
                    c.round(&save, s(6), op(self.ac()));
                    c.text("\u{E896}", &save, &self.fonts.icon, self.on_grad(), CENTER);
                    let hit_b = r.bottom.min(footer_y);
                    if hit_b > r.top {
                        self.hits.push((rect(panel_x + r.left, top + r.top, r.right-r.left, hit_b - r.top), Hit::CaptureSelect(*index)));
                    }
                    let save_b = save.bottom.min(footer_y);
                    if save_b > save.top {
                        self.hits.push((rect(panel_x + save.left, top + save.top, save.right-save.left, save_b - save.top), Hit::CaptureDownload(*index)));
                    }
                }
            }
        } else if self.downloads_tab == 1 {
            let items: Vec<_> = self.yt_formats.iter().enumerate()
                .filter(|(_, item)| item.category.sidebar_index() == selected_cat).map(|(i, item)| (i, item.clone())).collect();
            if let Some((pct, label)) = self.yt_install_progress.clone() {
                let card_w = (width - s(36)).clamp(s(160), s(320));
                let card_h = s(86);
                let cx = (width - card_w) / 2;
                let cy = list_top + (list_h - card_h).max(0) / 2;
                let card = rect(cx, cy, card_w, card_h);
                c.round(&card, s(10), op(k.field));
                c.ring(&card, s(10), s(1), op(k.hover), op(k.hover));
                c.text("\u{E945}", &rect(card.left, card.top + s(10), card_w, s(22)), &self.fonts.icon, self.ac(), CENTER);
                c.text(&label, &rect(card.left + s(12), card.top + s(34), card_w - s(24), s(20)), &self.fonts.small, k.text, CENTER);
                let track = rect(card.left + s(16), card.top + s(60), card_w - s(32), s(8));
                c.round(&track, s(4), op(k.hover));
                let fill_w = ((track.right - track.left) as f32 * pct.clamp(0.05, 1.0)) as i32;
                c.round(&rect(track.left, track.top, fill_w.max(s(8)), s(8)), s(4), op(self.ac()));
            } else if items.is_empty() {
                let message = if self.yt_status.is_empty() { "Click Fetch to load media formats." } else { &self.yt_status };
                let cy = list_top + (list_h - s(72)).max(0) / 2;
                c.text("\u{E945}", &rect(0, cy, width, s(38)), &self.fonts.big, k.dim, CENTER);
                c.text(message, &rect(s(16), cy + s(42), (width - s(32)).max(1), s(28)), &self.fonts.ui, k.dim, CENTER);
            } else if self.downloads_grid[1] && selected_cat != 3 {
                let gap = s(6);
                let cols = ((width - s(24) + gap) / s(96).max(1)).clamp(2, 6) as usize;
                let cell_w = ((width - s(24) - gap * (cols as i32 - 1)) / cols as i32).max(1);
                let thumb_side = (cell_w - s(8)).max(s(24));
                let cell_h = thumb_side + s(44);
                let rows_full = (list_h / cell_h.max(1)).max(1) as usize;
                let rows_draw = ((list_h + cell_h - 1) / cell_h.max(1)).max(1) as usize;
                let visible = rows_draw * cols;
                let scroll = self.downloads_scroll.min(items.len().div_ceil(cols).saturating_sub(rows_full));
                for (offset, (index, item)) in items.iter().skip(scroll * cols).take(visible).enumerate() {
                    let x = s(12) + (offset % cols) as i32 * (cell_w + gap);
                    let y = list_top + (offset / cols) as i32 * cell_h;
                    let r = rect(x, y, cell_w, cell_h - gap);
                    let selected = self.yt_selected.contains(&ytdlp_key(&self.yt_url, item));
                    let thumb_rect = rect(r.left + s(4), r.top + s(4), thumb_side, thumb_side);
                    c.round(&r, s(8), if selected { op(lerp(k.field, self.ac(), 0.25)) } else { op(k.field) });
                    c.round(&thumb_rect, s(6), op(k.bar));
                    let drew_thumb = if let Some(img) = self.media_thumb(&item.thumbnail) {
                        c.image_fit_round(img, &thumb_rect, s(6));
                        true
                    } else { false };
                    if !drew_thumb {
                        c.text(category_icons[selected_cat], &thumb_rect, &self.fonts.icon, if selected { self.ac() } else { k.dim }, CENTER);
                    }
                    c.ring(&r, s(8), s(1), if selected { op(self.ac()) } else { op(k.hover) }, if selected { op(self.ac()) } else { op(k.hover) });
                    c.text(&item.title, &rect(r.left + s(4), thumb_rect.bottom + s(3), cell_w - s(8), s(15)), &self.fonts.tiny, k.text, CENTER);
                    let ext = item.extension.to_uppercase();
                    let sub = match (item.category, item.size > 0) {
                        (crate::media::Kind::Video | crate::media::Kind::Audio, true) if !item.specs.is_empty() => format!("{ext} · {} · {}", item.specs.split(" · ").next().unwrap_or(&item.specs), dl::size(item.size as f64)),
                        (crate::media::Kind::Video | crate::media::Kind::Audio, false) if !item.specs.is_empty() => format!("{ext} · {}", item.specs.split(" · ").next().unwrap_or(&item.specs)),
                        (_, true) => format!("{ext} · {}", dl::size(item.size as f64)),
                        _ => ext,
                    };
                    c.text(&sub, &rect(r.left + s(4), thumb_rect.bottom + s(18), cell_w - s(8), s(14)), &self.fonts.tiny, k.dim, CENTER);
                    let hit_b = r.bottom.min(footer_y);
                    if hit_b > r.top {
                        self.hits.push((rect(panel_x + r.left, top + r.top, r.right-r.left, hit_b - r.top), Hit::YtSelect(*index)));
                    }
                }
            } else {
                let row_h = s(52).max(1);
                let visible_full = (list_h / row_h) as usize;
                let visible_draw = ((list_h + row_h - 1) / row_h) as usize;
                let scroll = self.downloads_scroll.min(items.len().saturating_sub(visible_full));
                for (row_index, (index, item)) in items.iter().skip(scroll).take(visible_draw).enumerate() {
                    let y = list_top + row_index as i32 * row_h;
                    let r = rect(s(12), y, width - s(24), row_h - s(5));
                    let selected = self.yt_selected.contains(&ytdlp_key(&self.yt_url, item));
                    c.round(&r, s(8), if selected { op(lerp(k.field, self.ac(), 0.2)) } else { op(k.field) });
                    c.ring(&r, s(8), s(1), if selected { op(self.ac()) } else { op(k.hover) }, if selected { op(self.ac()) } else { op(k.hover) });
                    let tr = rect(r.left + s(6), r.top + s(5), s(38), r.bottom - r.top - s(10));
                    c.round(&tr, s(5), op(k.bar));
                    if let Some(img) = self.media_thumb(&item.thumbnail) {
                        c.image_fit_round(img, &tr, s(5));
                    } else {
                        c.text(category_icons[selected_cat], &tr, &self.fonts.icon, if selected { self.ac() } else { k.dim }, CENTER);
                    }
                    let text_left = tr.right + s(8);
                    let text_w = (r.right - s(48) - text_left).max(s(24));
                    c.text(&item.title, &rect(text_left, r.top + s(5), text_w, s(20)), &self.fonts.semi, k.text, LEFT);
                    c.text(&format!("{}  ·  {}", item.specs, if item.size > 0 { dl::size(item.size as f64) } else { item.extension.to_uppercase() }), &rect(text_left, r.top + s(27), text_w, s(16)), &self.fonts.tiny, k.dim, LEFT);
                    let save = rect(r.right - s(42), r.top + s(9), s(34), s(28));
                    c.round(&save, s(6), op(self.ac()));
                    c.text("\u{E896}", &save, &self.fonts.icon, self.on_grad(), CENTER);
                    let hit_b = r.bottom.min(footer_y);
                    if hit_b > r.top {
                        self.hits.push((rect(panel_x + r.left, top + r.top, r.right-r.left, hit_b - r.top), Hit::YtSelect(*index)));
                    }
                    let save_b = save.bottom.min(footer_y);
                    if save_b > save.top {
                        self.hits.push((rect(panel_x + save.left, top + save.top, save.right-save.left, save_b - save.top), Hit::YtDownload(*index)));
                    }
                }
            }
        } else {
            let items: Vec<_> = all_downloads.clone().unwrap_or_default().into_iter()
                .filter(|item| if self.downloads_history { item.4 >= 2 } else { item.4 < 2 }).collect();
            if items.is_empty() {
                c.para(if self.downloads_history { "Completed and stopped downloads will appear here." } else { "Active downloads will appear here." }, &rect(s(22), list_top, width - s(44), list_h), &self.fonts.ui, k.dim);
            }
            let row_h = s(62).max(1);
            let visible_full = (list_h / row_h) as usize;
            let visible_draw = ((list_h + row_h - 1) / row_h) as usize;
            let scroll = self.downloads_scroll.min(items.len().saturating_sub(visible_full));
            let mut history_menu = None;
            for (row_index, (i, name, info, part, state)) in items.iter().skip(scroll).take(visible_draw).enumerate() {
                let y = list_top + row_index as i32 * row_h;
                let r = rect(s(12), y, width - s(24), row_h - s(5));
                c.round(&r, s(8), op(k.field));
                c.ring(&r, s(8), s(1), op(k.hover), op(k.hover));
                let right_reserve = s(82);
                c.text(name, &rect(r.left + s(10), r.top + s(5), r.right-r.left-right_reserve, s(20)), &self.fonts.semi, k.text, LEFT);
                c.text(info, &rect(r.left + s(10), r.top + s(27), r.right-r.left-right_reserve, s(18)), &self.fonts.tiny, k.dim, LEFT);
                if self.downloads_history {
                    let open = rect(r.right-s(70), r.top+s(13), s(28), s(28));
                    c.round(&open, s(6), op(k.hover));
                    c.text("\u{E8A7}", &open, &self.fonts.icon, k.text, CENTER);
                    self.hits.push((rect(panel_x+open.left, top+open.top, open.right-open.left, open.bottom-open.top), Hit::Dl(*i, 0)));

                    let delete = rect(r.right-s(36), r.top+s(13), s(28), s(28));
                    let delete_hover = self.hover == Some(Hit::DlHistoryDelete(*i));
                    c.round(&delete, s(6), op(if delete_hover { k.field } else { k.hover }));
                    c.text("\u{E74D}", &delete, &self.fonts.icon, if delete_hover { k.text } else { k.dim }, CENTER);
                    self.hits.push((rect(panel_x+delete.left, top+delete.top, delete.right-delete.left, delete.bottom-delete.top), Hit::DlHistoryDelete(*i)));
                    if delete_hover || self.hover == Some(Hit::DlHistoryRemove(*i)) || self.hover == Some(Hit::DlHistoryDeleteFile(*i)) {
                        history_menu = Some((*i, r));
                    }
                } else {
                    let action = rect(r.right-s(70), r.top+s(13), s(28), s(28));
                    c.round(&action, s(6), op(k.hover));
                    c.text(if *state == 0 { "\u{E769}" } else if *state == 1 { "\u{E768}" } else { "\u{E8A7}" }, &action, &self.fonts.icon, k.text, CENTER);
                    let what = if *state < 2 { 1 } else { 0 };
                    self.hits.push((rect(panel_x+action.left, top+action.top, action.right-action.left, action.bottom-action.top), Hit::Dl(*i, what)));
                    let delete = rect(r.right-s(36), r.top+s(13), s(28), s(28));
                    let delete_hover = self.hover == Some(Hit::DlHistoryDelete(*i));
                    c.round(&delete, s(6), op(if delete_hover { k.field } else { k.hover }));
                    c.text("\u{E74D}", &delete, &self.fonts.icon, if delete_hover { k.text } else { k.dim }, CENTER);
                    self.hits.push((rect(panel_x+delete.left, top+delete.top, delete.right-delete.left, delete.bottom-delete.top), Hit::DlHistoryDelete(*i)));
                    if delete_hover || self.hover == Some(Hit::DlHistoryRemove(*i)) || self.hover == Some(Hit::DlHistoryDeleteFile(*i)) {
                        history_menu = Some((*i, r));
                    }
                }
                if *state < 2 {
                    let bar = rect(r.left+s(10), r.bottom-s(7), r.right-r.left-s(20), s(3));
                    c.round(&bar, s(2), op(k.hover));
                    c.round(&rect(bar.left, bar.top, ((bar.right-bar.left) as f32 * *part) as i32, bar.bottom-bar.top), s(2), op(self.ac()));
                }
            }
            if let Some((i, row)) = history_menu {
                let menu_w = s(214);
                let menu_h = s(72);
                let menu_x = (row.right - s(36) - menu_w).max(s(8));
                let menu_y = row.top + s(13) + (s(28) - menu_h) / 2;
                let menu = rect(menu_x, menu_y, menu_w, menu_h);
                c.round(&menu, s(9), op(k.bar));
                c.ring(&menu, s(9), s(1), op(k.hover), op(k.hover));
                self.hits.push((rect(panel_x+menu.left, top+menu.top, menu.right-menu.left, menu.bottom-menu.top), Hit::DlHistoryDelete(i)));
                for (n, (label, hit)) in [
                    (if self.downloads_history { "Remove from History" } else { "Stop and remove from Active" }, Hit::DlHistoryRemove(i)),
                    ("Delete file permanently", Hit::DlHistoryDeleteFile(i)),
                ].into_iter().enumerate() {
                    let item = rect(menu.left + s(4), menu.top + s(4) + n as i32 * s(32), menu_w - s(8), s(30));
                    let hovered = self.hover == Some(hit);
                    c.round(&item, s(6), op(if hovered { k.field } else { k.bar }));
                    c.text("\u{E74D}", &rect(item.left + s(8), item.top, s(20), item.bottom-item.top), &self.fonts.icon, if hovered { k.text } else { k.dim }, CENTER);
                    c.text(label, &rect(item.left + s(34), item.top, item.right-item.left-s(40), item.bottom-item.top), &self.fonts.tiny, k.text, LEFT);
                    self.hits.push((rect(panel_x+item.left, top+item.top, item.right-item.left, item.bottom-item.top), hit));
                }
            }
        }

        let footer = rect(0, footer_y, width, height - footer_y);
        c.fill(&footer, k.bar);
        c.fill(&rect(0, footer_y, width, s(1)), k.hover);
        let button_y = footer_y + s(8);
        let button_h = s(34);
        if self.downloads_tab < 2 {
            let first_w = s(92);
            let icon_w = s(38);
            let bulk_w = (width - s(24) - first_w - icon_w - s(12)).max(s(72));
            let first = rect(s(12), button_y, first_w, button_h);
            c.round(&first, s(8), self.grad().0);
            c.text(if self.downloads_tab == 0 { "Scan" } else { "Fetch" }, &first, &self.fonts.small, self.on_grad(), CENTER);
            self.hits.push((rect(panel_x+first.left, top+first.top, first.right-first.left, first.bottom-first.top), if self.downloads_tab == 0 { Hit::DownloadsScan } else { Hit::YtFetch }));
            let bulk = rect(first.right+s(6), button_y, bulk_w, button_h);
            c.round(&bulk, s(8), self.grad().0);
            let has_selected = if self.downloads_tab == 0 { self.capture_selected.iter().any(|key| self.tabs[self.active].media.iter().any(|m| m.canonical == *key && m.kind.sidebar_index() == self.downloads_category[0] as usize)) }
                else { self.yt_selected.iter().any(|key| self.yt_formats.iter().any(|m| ytdlp_key(&self.yt_url,m) == *key && m.category.sidebar_index() == self.downloads_category[1] as usize)) };
            c.text(if has_selected { "Download selected" } else { "Download All" }, &bulk, &self.fonts.small, self.on_grad(), CENTER);
            self.hits.push((rect(panel_x+bulk.left, top+bulk.top, bulk.right-bulk.left, bulk.bottom-bulk.top), Hit::DownloadsBulk));
            let clear = rect(bulk.right+s(6), button_y, icon_w, button_h);
            c.round(&clear, s(8), op(k.field));
            c.ring(&clear, s(8), s(1), op(k.hover), op(k.hover));
            c.text("\u{E74D}", &clear, &self.fonts.icon, k.dim, CENTER);
            self.hits.push((rect(panel_x+clear.left, top+clear.top, clear.right-clear.left, clear.bottom-clear.top), Hit::DownloadsClear));
        } else {
            let path = rect(s(12), button_y, width - s(78), button_h);
            c.round(&path, s(8), op(k.field));
            c.ring(&path, s(8), s(1), op(k.hover), op(k.hover));
            let destination = if self.set.downloads.is_empty() { crate::media::default_dir().display().to_string() } else { self.set.downloads.clone() };
            c.text(&format!("Save to  {destination}"), &rect(path.left+s(8), path.top, path.right-path.left-s(16), path.bottom-path.top), &self.fonts.tiny, k.text, LEFT);
            self.hits.push((rect(panel_x+path.left, top+path.top, path.right-path.left, path.bottom-path.top), Hit::DownloadsChoosePath));
            let clear = rect(path.right+s(6), button_y, s(48), button_h);
            c.round(&clear, s(8), op(k.field));
            c.ring(&clear, s(8), s(1), op(k.hover), op(k.hover));
            c.text(if self.downloads_history { "Clear" } else { "History" }, &clear, &self.fonts.tiny, k.text, CENTER);
            self.hits.push((rect(panel_x+clear.left, top+clear.top, clear.right-clear.left, clear.bottom-clear.top), if self.downloads_history { Hit::DownloadsClear } else { Hit::DownloadsHistory(true) }));
        }
        pane.place(whole, panel_x, top);
        let resize_x = if panel_x == 0 { width - s(6) } else { 0 };
        self.hits.push((rect(panel_x + resize_x, top, s(6), height), Hit::DownloadsResize));
    }

    /// Scroll bar of Gennium's own pages, only when there is more than fits.
    fn paint_bar(&mut self, buf: &Surface) {
        let Some((_, top, size)) = self.bar() else { return };
        let a = self.content;
        let g = if self.pressed == Some(Hit::Bar) { 1.0 } else { self.glow(Hit::Bar) };
        let w = self.s(6) + (self.s(4) as f32 * g) as i32;
        let k = self.col();
        let r = rect(a.right - self.s(4) - w, a.top + top, w, size);
        Canvas::new(buf).round(&r, w / 2, op(lerp(lerp(k.page, k.dim, 0.45), k.dim, g)));
        self.hits.push((RECT { left: a.right - self.s(16), ..a }, Hit::Bar));
    }

    /// Search box above the bookmarks and the store. It stays in place while the list scrolls under it.
    pub(super) fn paint_seek(&mut self, c: &Canvas, from: usize, hint: &str) {
        let k = self.col();
        let b = self.seek_rect();
        let a = self.content;
        let end = b.bottom + self.s(8);
        for (r, _) in &mut self.hits[from..] {
            r.top = r.top.max(end);
        }
        c.fill(&RECT { bottom: end, ..a }, k.page);
        self.paint_seek_box(c, b, hint);
    }

    pub(super) fn paint_seek_box(&mut self, c: &Canvas, b: RECT, hint: &str) {
        let k = self.col();
        let (ga, gb) = self.grad();
        let typing = unsafe { GetFocus() } == self.seek_box;
        if typing {
            c.round2(&inset(&b, -self.s(2)), self.s(14), ga, gb);
        } else {
            c.round(&inset(&b, -1), self.s(13), op(lerp(k.hover, self.ac(), self.glow(Hit::Seek) * 0.6)));
        }
        c.round(&b, self.s(12), op(k.field));
        c.text("\u{E721}", &rect(b.left + self.s(10), b.top, self.s(24), b.bottom - b.top), &self.fonts.icon, k.dim, CENTER);
        if !typing && self.seek.is_empty() {
            c.text(tr(hint), &rect(b.left + self.s(40), b.top, b.right - b.left - self.s(80), b.bottom - b.top), &self.fonts.bold, k.dim, LEFT);
        }
        self.hits.push((b, Hit::Seek));
        if !self.seek.is_empty() {
            self.button(c, rect(b.right - self.s(35), b.top + self.s(2), self.s(28), self.s(28)), "\u{E8BB}", Hit::SeekClear, true, Some(k.dim));
        }
    }

    fn paint_chrome(&mut self, buf: &Surface, w: i32) {
        let c = Canvas::new(&buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let h = self.chrome_h();
        let (ga, gb) = self.grad();
        let ac = self.ac();
        let base = if self.private { lerp(k.bar, 0x4a2a86, 0.45) } else { k.bar };
        c.fill(&rect(0, 0, w, h), base);

        // card announcing a new version
        if let Some(v) = self.news.as_ref().map(|n| n.version.clone()) {
            let r = rect(s(10), h - s(NOTICE) + s(4), w - s(20), s(NOTICE - 12));
            c.round2(&r, s(16), ga, gb);
            c.round(&inset(&r, s(1)), s(15), op(lerp(k.field, ga & 0xffffff, 0.10)));
            c.logo(r.left + s(16), r.top + s(11), s(32));
            let close = rect(r.right - s(42), r.top + s(11), s(32), s(32));
            self.button(&c, close, "\u{E8BB}", Hit::NoNews, true, Some(k.dim));
            let label = if self.fetching { "Mengunduh…" } else if self.renews { "Perbarui" } else { "Unduh" };
            let bw = c.text_width(tr(label), &self.fonts.semi) + s(62);
            let b = rect(close.left - s(8) - bw, r.top + s(9), bw, s(36));
            self.pill(&c, b, "\u{E896}", label, Hit::Upgrade, !self.fetching);
            let l = r.left + s(62);
            c.text(&trf("Gennium {} sudah tersedia", &[&v]), &RECT { left: l, top: r.top + s(8), right: b.left - s(10), bottom: r.top + s(29) }, &self.fonts.bold, k.text, LEFT);
            let sub = tr(if self.renews { "Gennium dibuka ulang setelah diperbarui, tab kamu tetap ada" } else { "Unduh, lalu ganti aplikasi yang lama di folder Aplikasi" });
            c.text(sub, &RECT { left: l, top: r.top + s(28), right: b.left - s(10), bottom: r.top + s(47) }, &self.fonts.small, k.dim, LEFT);
        }

        // window buttons
        let zoomed = unsafe { IsZoomed(self.hwnd) }.as_bool();
        for (i, (g, hit)) in [("\u{E8BB}", Hit::Close), (if zoomed || self.full() { "\u{E923}" } else { "\u{E922}" }, Hit::Max), ("\u{E921}", Hit::Min)].into_iter().enumerate().take(if self.set.arc.enabled {0} else {WINDOW_BUTTONS}) {
            let r = rect(w - s(46) * (i as i32 + 1), 0, s(46), s(if self.set.compact { 33 } else { 36 }));
            let v = self.glow(hit);
            if v > 0.0 {
                c.fill(&r, lerp(base, if hit == Hit::Close { 0xe0263c } else { k.hover }, v));
            }
            c.text(g, &r, &self.fonts.tiny, k.text, CENTER);
            self.hits.push((r, hit));
        }

        // Compact mode: tabs are shorter and closer to the top.
        let (ty, th) = if self.set.compact { (s(3), s(30)) } else { (s(6), s(33)) };
        if !self.set.arc.enabled && !self.set.side_tabs {
            let avail = w - s(10 + 44 + 24) - self.tail() - self.lead();
            let pin_w = s(44);
            enum Slot { Head(u8), Tab(usize) }
            let mut slots: Vec<Slot> = Vec::new();
            let (mut headw, mut vis, mut prev) = (0, 0, 0u8);
            for i in 0..self.tabs.len() {
                let g = self.tabs[i].group;
                if g != 0 && g != prev {
                    headw += self.head_w(&c, g);
                    slots.push(Slot::Head(g));
                }
                prev = g;
                if g != 0 && self.groups.get(g as usize - 1).is_some_and(|gr| gr.collapsed) {
                    continue;
                }
                if !self.tabs[i].pinned {
                    vis += 1;
                }
                slots.push(Slot::Tab(i));
            }
            let pins = slots.iter().filter(|sl| matches!(sl, Slot::Tab(i) if self.tabs[*i].pinned)).count() as i32;
            self.tab_w = ((avail - pins * pin_w - headw) / vis.max(1)).clamp(1, s(224));
            let mut x = s(10) + self.lead();
            for sl in &slots {
                match *sl {
                    Slot::Head(g) => {
                        let hw = self.head_w(&c, g);
                        self.paint_group_head(&c, g, rect(x, ty, hw - s(4), th), 0);
                        x += hw;
                    }
                    Slot::Tab(i) => {
                        let tw = if self.tabs[i].pinned { pin_w } else { self.tab_w };
                        self.paint_tab(&c, i, rect(x, ty, (tw - s(4)).max(1), th), tw, 0);
                        x += tw;
                    }
                }
            }
            self.button(&c, rect(x + s(2), ty + s(1), s(32), th - s(2)), "\u{E710}", Hit::NewTab, true, None);
        }

        let t = &self.tabs[self.active];
        let (page, loading, burn, failed) = (t.page, t.loading, t.burn.is_some(), t.err.is_some());
        if !self.set.arc.enabled {
        let back = page != Page::Home;
        let fwd = if page == Page::Web { t.fwd } else { !t.url.is_empty() };
        let url = t.url.clone();
        // With vertical tabs the toolbar takes the topmost row, to the left of the window buttons.
        let (full_w, w, y) = (w, self.bar_w(w), self.tool_y());
        let mut x = s(10) + if self.set.side_tabs { self.lead() } else { 0 };
        if self.set.side_tabs {
            // Opens and closes the vertical tabs; colored while they are open.
            let glyph = if lang::rtl() { "\u{E90D}" } else { "\u{E90C}" };
            self.button(&c, rect(x, y, s(34), s(34)), glyph, Hit::Side, true, (!self.set.side_shut).then_some(ac));
            x += s(37);
        }
        self.button(&c, rect(x, y, s(34), s(34)), "\u{E72B}", Hit::Back, back, None);
        let g = if loading && page == Page::Web { "\u{E711}" } else { "\u{E72C}" };
        x += s(37);
        for (i, g, hit, on) in [(FORWARD, "\u{E72A}", Hit::Forward, fwd), (RELOAD, g, Hit::Reload, true), (HOME, "\u{E80F}", Hit::Home, true)] {
            if self.tool(i) {
                self.button(&c, rect(x, y, s(34), s(34)), g, hit, on, None);
                x += s(37);
            }
        }

        let o = self.omni_rect(full_w);
        let focused = unsafe { GetFocus() } == self.edit;
        if focused {
            c.round2(&inset(&o, -s(5)), s(22), 0x30 << 24 | ga & 0xffffff, 0x30 << 24 | gb & 0xffffff);
            c.round2(&inset(&o, -s(2)), s(19), ga, gb);
        } else {
            let g = self.glow(Hit::Omni);
            c.round(&inset(&o, -1), s(18), op(lerp(k.hover, ac, g * 0.6)));
        }
        c.round(&o, s(17), op(k.field));
        self.hits.push((o, Hit::Omni));
        let (g, fg) = match page {
            Page::Web if failed => ("\u{E7BA}", 0xffb03a),
            Page::Web if burn => ("\u{ECAD}", ac),
            Page::Web if url.starts_with("https://") => ("\u{E72E}", ac),
            Page::Web if url.starts_with("chrome-extension://") => ("\u{E721}", k.dim),
            Page::Web => ("\u{E7BA}", 0xffb03a),
            _ => ("\u{E721}", k.dim),
        };
        if page == Page::Web && !failed && !url.starts_with("chrome-extension://") {
            self.button(&c, rect(o.left + s(5), o.top + s(3), s(28), s(28)), g, Hit::Lock, true, Some(fg));
        } else {
            c.text(g, &rect(o.left + s(9), o.top, s(22), s(34)), &self.fonts.icon, fg, CENTER);
        }
        let starred = !self.private && self.tool(STAR);
        if page == Page::Web && self.tool(TRANSLATE) {
            let x = o.right - s(if starred { 64 } else { 34 });
            let on = self.tabs[self.active].translated || self.tabs[self.active].translating;
            self.button(&c, rect(x, o.top + s(3), s(28), s(28)), "\u{F2B7}", Hit::Translate, true, Some(if on { ac } else { k.dim }));
        }
        if self.has_media() {
            let x = o.right - self.omni_icons() + s(4);
            let busy = self.tabs[self.active].media_wait > 0;
            self.button(&c, rect(x, o.top + s(3), s(28), s(28)), if busy { "\u{E916}" } else { "\u{E714}" }, Hit::Media, true, Some(ac));
        }
        if page == Page::Web && self.tabs[self.active].readable {
            let x = o.right - self.omni_icons() + s(if self.has_media() { 34 } else { 4 });
            self.button(&c, rect(x, o.top + s(3), s(28), s(28)), "\u{E736}", Hit::Reader, true, Some(k.dim));
        }
        if page == Page::Web && starred {
            let marked = self.marks.iter().any(|m| m.url == url);
            let (g, col) = if marked { ("\u{E735}", ac) } else { ("\u{E734}", k.dim) };
            self.button(&c, rect(o.right - s(34), o.top + s(3), s(28), s(28)), g, Hit::Star, true, Some(col));
        }

        let offer = std::mem::take(&mut self.offer_w);
        if let Some(label) = self.ext_offer() {
            let bw = c.text_width(tr(label), &self.fonts.semi) + s(28);
            // In narrow windows the address matters more than the button.
            if o.right - o.left > bw + s(170) {
                let r = rect(o.right - self.omni_icons() - bw, o.top + s(4), bw, s(26));
                let hit = Hit::Ext(0, super::ext::INSTALL);
                let main = label != "Terpasang";
                if main {
                    c.round2(&inset(&r, -(s(2) as f32 * self.glow(hit)) as i32), s(14), ga, gb);
                } else {
                    c.round(&r, s(13), op(k.hover));
                }
                c.text(tr(label), &r, &self.fonts.semi, if main { self.on_grad() } else { k.text }, CENTER);
                self.hits.push((r, hit));
                self.offer_w = bw + s(8);
            }
        }
        if offer != self.offer_w {
            post(Ev::Anim); // the address box adjusts its width as well
        }

        let pw = self.dl_pill_w(w);
        let tail = self.tail_w(w);
        if self.ext_w() > 0 {
            let px = w - tail - pw - s(40);
            let bar = self.ext_bar();
            let n = bar.len() as i32;
            for (idx, (i, on)) in bar.into_iter().enumerate() {
                let bx = px - (n - idx as i32) * s(34);
                self.paint_ext_pin(&c, rect(bx, y, s(34), s(34)), i, on);
            }
            self.button(&c, rect(px, y, s(34), s(34)), "\u{EA86}", Hit::Ext(0, super::ext::PUZZLE), true, None);
        }
        if pw > 0 {
            self.paint_dl_pill(&c, rect(w - tail - pw, y + s(1), pw - s(8), s(32)));
        }
        if self.tool(METER) {
            self.paint_meter(&c, rect(w - tail, y + s(1), self.meters.1.0, s(32)));
        }
        if self.carbon_shown(w) {
            let wide = self.meters.1.1;
            self.paint_carbon(&c, rect(w - tail + self.meters_w(w) - wide - s(2), y + s(1), wide, s(32)));
        }
        for (n, i) in self.extra_tools(w).into_iter().rev().enumerate() {
            self.button(&c, rect(w - s(44) - s(37) * (n as i32 + 1), y, s(34), s(34)), if i == LINK && self.copied { "\u{E73E}" } else { TOOLS[i].0 }, Hit::Tool(i as u8), true, None);
        }
        self.button(&c, rect(w - s(44), y, s(34), s(34)), "\u{E712}", Hit::Menu, true, None);

        }
        if self.bar_on() {
            let mut x = s(10);
            let all = entries(&self.marks, "");
            // Do they all fit? Measuring stops at the first one that does not: there may be thousands.
            let mut end = x;
            let more = all.iter().any(|e| {
                end += self.mark_w(&c, e);
                end - s(4) > w - s(8)
            });
            for (n, e) in all.into_iter().enumerate() {
                let (name, hit) = match e {
                    Entry::Folder(i, _) => (&self.marks[i].folder, Hit::Folder(i)),
                    Entry::Mark(i) => (&self.marks[i].title, Hit::Mark(i)),
                    Entry::Up => continue,
                };
                let bw = self.mark_w(&c, &e) - s(4);
                // Leave room for the arrow when the rest does not fit.
                if x + bw > w - s(8) || more && x + bw > w - s(46) {
                    let r = rect(w - s(40), self.base_h(), s(32), s(27));
                    self.button(&c, r, "\u{E76C}", Hit::MoreMarks(n), true, None);
                    break;
                }
                let r = rect(x, self.base_h(), bw, s(27));
                let g = self.glow(hit);
                if g > 0.0 {
                    c.round(&r, s(9), ((g * 255.0) as u32) << 24 | k.hover);
                }
                self.mark_badge(&c, e, x + s(8), r.top + s(5), s(16));
                if !(self.set.mark_icons && matches!(e, Entry::Mark(_))) {
                    c.text(name, &rect(x + s(30), r.top, bw - s(36), s(27)), &self.fonts.small, lerp(k.dim, k.text, 0.5 + g * 0.5), LEFT);
                }
                self.hits.push((r, hit));
                x += bw + s(4);
            }
        }
        if loading && page == Page::Web {
            // the running loading line
            let seg = w / 3;
            let x = ((self.spin / 360.0) * (w + seg) as f32) as i32 - seg;
            c.fill(&rect(0, h - s(2), w, s(2)), k.hover);
            c.round2(&rect(x, h - s(2), seg, s(3)), s(1), ga, gb);
        } else if page != Page::Home {
            c.fill(&rect(0, h - 1, w, 1), k.field);
        }
    }

    fn group_label(&self, g: u8) -> String {
        match self.groups.get(g as usize - 1) {
            Some(info) if info.collapsed => {
                let n = self.tabs.iter().filter(|t| t.group == g).count();
                format!("{} {}", info.name, n)
            }
            Some(info) => info.name.clone(),
            None => String::new(),
        }
    }

    fn head_w(&self, c: &Canvas, g: u8) -> i32 {
        self.s(34) + c.text_width(&self.group_label(g), &self.fonts.ui)
    }

    /// Group header on the tab bar: a colored dot plus the name; click to collapse or expand.
    fn paint_group_head(&mut self, c: &Canvas, g: u8, r: RECT, dy: i32) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let k = self.col();
        let Some(col) = self.groups.get(g as usize - 1).map(|g| Self::GROUP_COLS[(g.color as usize - 1) % 6]) else { return };
        let label = self.group_label(g);
        let v = self.glow(Hit::Group(g));
        if v > 0.0 {
            c.round(&r, (r.bottom - r.top) / 2, ((v * 150.0) as u32) << 24 | k.field);
        }
        // A star, from which a line runs to the tabs of the group: together they are a constellation.
        let star = (r.left as f32 + s(13) as f32, (r.top + r.bottom) as f32 / 2.0);
        c.outline(&[mark::star(star, s(7) as f32)], op(col));
        let open = self.groups.get(g as usize - 1).is_some_and(|g| !g.collapsed);
        if open && dy == 0 {
            c.round(&rect(r.left + s(24), r.bottom - s(2), r.right - r.left - s(24), s(1).max(1)), 0, 0xb0 << 24 | col & 0xff_ffff);
        }
        c.text(&label, &RECT { left: r.left + s(24), top: r.top, right: r.right - s(6), bottom: r.bottom }, &self.fonts.ui, k.text, LEFT);
        self.hits.push((RECT { top: if dy == 0 { 0 } else { r.top + dy }, bottom: r.bottom + dy, ..r }, Hit::Group(g)));
    }

    /// Strip color for tab groups 1..=6.
    const GROUP_COLS: [u32; 6] = [0x00e0_263c, 0x00ff_8a2a, 0x00f2_c230, 0x003e_c46d, 0x003a_88ff, 0x009b_6bff];

    /// One tab in `r`. `tw` = its share of the width; `dy` = distance of the canvas from the top of the window
    /// (zero for the top tab bar).
    fn paint_tab(&mut self, c: &Canvas, i: usize, r: RECT, tw: i32, dy: i32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (ga, gb) = self.grad();
        let ac = self.ac();
        let down = |r: RECT| RECT { top: r.top + dy, bottom: r.bottom + dy, ..r };
        let t = &self.tabs[i];
        let (id, on) = (t.id, i == self.active);
        let v = self.glow(Hit::Tab(id)).max(self.glow(Hit::TabClose(id))).max(self.glow(Hit::TabAudio(id)));
        let rad = (r.bottom - r.top) / 2;
        if on {
            // Lit from the side of its planet.
            c.round(&r, rad, op(k.field));
            c.round2(&r, rad, 0x66 << 24 | ga & 0xff_ffff, gb & 0xff_ffff);
        } else if v > 0.0 {
            c.round(&r, rad, ((v * 150.0) as u32) << 24 | k.field);
        }
        // The icon of the site is the planet of its tab.
        let mid = ((r.left + s(20)) as f32, (r.top + r.bottom) as f32 / 2.0);
        if let Some(col) = (t.group != 0).then(|| self.groups.get(t.group as usize - 1)).flatten().map(|g| Self::GROUP_COLS[(g.color as usize - 1) % 6]) {
            // The line of the constellation, with a small star at every tab.
            let (line, dot) = (0xb0 << 24 | col & 0xff_ffff, s(3) as f32);
            if dy == 0 {
                c.round(&rect(r.left - s(4), r.bottom - s(2), r.right - r.left + s(4), s(1).max(1)), 0, line);
                c.outline(&[mark::star((mid.0, r.bottom as f32 - s(1) as f32), dot)], op(col));
            } else {
                c.round(&rect(r.left + s(1), r.top - s(4), s(1).max(1), r.bottom - r.top + s(4)), 0, line);
                c.outline(&[mark::star((r.left as f32 + s(1) as f32, mid.1), dot)], op(col));
            }
        }
        // On the top tab bar, the screen's top edge belongs to the tab: a cursor pushed all the way up still hits
        // it.
        self.hits.push((if dy == 0 { RECT { top: 0, ..r } } else { down(r) }, Hit::Tab(id)));
        let sleeping = t.sleeps();
        let mut x = r.left + s(12);
        let mut right = r.right - s(8);
        if tw >= s(40) {
            let iy = (r.top + r.bottom - s(16)) / 2;
            let ir = rect(x, iy, s(16), s(16));
            // Burn ring for Meteor tabs only; no oval ring around regular website icons.
            if let Some(end) = t.burn {
                // What is left of a Meteor tab: the ring burns down.
                let total = (self.set.burn_min * 60).max(1) as f32;
                let left = (end.saturating_duration_since(Instant::now()).as_secs_f32() / total).clamp(0.0, 1.0);
                let o = inset(&ir, -s(5));
                c.arc(&o, s(2), op(lerp(k.bar, k.dim, 0.35)), 0.0, 360.0);
                c.arc(&o, s(2), op(ac), -90.0, (360.0 * left).clamp(4.0, 359.9));
            }
            if on && t.burn.is_none() && t.page != Page::Web {
                // Gennium's own pages have no icon of a site; in front they are a planet of their own.
                c.round2(&inset(&ir, s(1)), s(7), ga, gb);
            } else if t.burn.is_some() && t.page != Page::Web {
                c.text("\u{ECAD}", &ir, &self.fonts.icon, ac, CENTER);
            } else if t.page == Page::Web {
                self.badge(c, &t.url, t.label(), x, iy, s(16), t.icon.as_ref());
            } else {
                let g = match t.page {
                    Page::History => "\u{E81C}",
                    Page::Bookmarks => "\u{E734}",
                    Page::Settings => "\u{E713}",
                    Page::Memory => "\u{E950}",
                    Page::Downloads => "\u{E896}",
                    Page::Extensions => "\u{EA86}",
                    Page::Store => "\u{E719}",
                    _ => "",
                };
                if g.is_empty() {
                    c.logo(x - s(1), iy - s(1), s(18));
                } else {
                    c.text(g, &ir, &self.fonts.icon, ac, CENTER);
                }
            }
            if sleeping && !on && !t.loading {
                // Its page is asleep and takes little memory: the icon is dim, with a moon beside it.
                c.round(&inset(&ir, -s(1)), s(4), 0x80 << 24 | if v > 0.0 { lerp(k.bar, k.field, v * 0.6) } else { k.bar });
                let moon = ((ir.right - s(1)) as f32, (ir.bottom - s(2)) as f32);
                c.outline(&[mark::disc(moon, s(6) as f32)], op(k.bar));
                c.outline(&[mark::crescent(moon, dpi as f32 / 96.0 * 4.6)], op(k.dim));
            }
            x += s(27);
        }
        let close = tw >= s(90) || (on && tw >= s(64));
        let audio = (t.audio || t.muted).then_some(t.muted);
        if close {
            let cr = rect(right - s(21), (r.top + r.bottom - s(21)) / 2, s(21), s(21));
            if on || v > 0.0 {
                let g = self.glow(Hit::TabClose(id));
                if g > 0.0 {
                    c.round(&cr, s(11), ((g * 255.0) as u32) << 24 | 0xe0263c);
                }
                c.text("\u{E8BB}", &cr, &self.fonts.tiny, lerp(k.dim, 0xffffff, g), CENTER);
            }
            self.hits.push((down(cr), Hit::TabClose(id)));
            right -= s(25);
        }
        if let (Some(m), true) = (audio, tw >= s(110)) {
            let ar = rect(right - s(20), r.top + s(6), s(20), s(21));
            c.text(if m { "\u{E74F}" } else { "\u{E767}" }, &ar, &self.fonts.icon, ac, CENTER);
            self.hits.push((down(ar), Hit::TabAudio(id)));
            right -= s(24);
        }
        if right > x + s(12) {
            let fg = if on { k.text } else if sleeping { lerp(k.bar, k.dim, 0.6) } else { lerp(k.dim, k.text, v) };
            c.text(t.label(), &RECT { left: x, top: r.top, right, bottom: r.bottom - s(1) }, if on { &self.fonts.semi } else { &self.fonts.ui }, fg, LEFT);
        }
    }

    /// The side tab bar, drawn on its own canvas that starts at `dy`.
    fn paint_side(&mut self, buf: &Surface, dy: i32) {
        let c = Canvas::new(&buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let base = if self.private { lerp(k.bar, 0x4a2a86, 0.45) } else { k.bar };
        c.fill(&rect(0, 0, buf.w, buf.h), base);
        if buf.w < s(40) {
            // Closed until the cursor touches it: only a strip with a small grip.
            c.round(&rect((buf.w - s(3)) / 2, buf.h / 2 - s(22), s(3), s(44)), s(1), op(lerp(k.hover, k.dim, 0.5)));
            return;
        }
        let (w, step, top) = (buf.w - s(16), s(37), s(46));
        enum Slot { Head(u8), Tab(usize) }
        let mut slots: Vec<Slot> = Vec::new();
        let mut prev = 0u8;
        for i in 0..self.tabs.len() {
            let g = self.tabs[i].group;
            if g != 0 && g != prev {
                slots.push(Slot::Head(g));
            }
            prev = g;
            if g != 0 && self.groups.get(g as usize - 1).is_some_and(|gr| gr.collapsed) {
                continue;
            }
            slots.push(Slot::Tab(i));
        }
        let n = slots.len() as i32;
        let act = slots.iter().position(|sl| matches!(sl, Slot::Tab(i) if *i == self.active)).unwrap_or(0) as i32;
        let view = (buf.h - top - s(6)).max(step);
        let id = self.tabs[self.active].id;
        if id != self.side_seen {
            self.side_seen = id;
            let y = act * step;
            self.side_scroll = self.side_scroll.min(y).max(y + step - view);
        }
        self.side_scroll = self.side_scroll.clamp(0, (n * step - view).max(0));
        for (si, sl) in slots.iter().enumerate() {
            let y = top + si as i32 * step - self.side_scroll;
            if y + step > top && y < buf.h {
                match *sl {
                    Slot::Head(g) => self.paint_group_head(&c, g, rect(s(8), y, w, s(33)), dy),
                    Slot::Tab(i) => self.paint_tab(&c, i, rect(s(8), y, w, s(33)), w + s(4), dy),
                }
            }
        }
        // The header is drawn last so that scrolled tabs do not show through it.
        c.fill(&rect(0, 0, buf.w, top), base);
        let r = rect(s(8), s(6), w, s(33));
        let real = RECT { top: r.top + dy, bottom: r.bottom + dy, ..r };
        self.hits.iter_mut().filter(|(_, h)| matches!(h, Hit::Tab(_) | Hit::TabClose(_) | Hit::TabAudio(_) | Hit::Group(_))).for_each(|(r, _)| r.top = r.top.max(dy + top));
        let g = self.glow(Hit::NewTab);
        c.round(&r, s(11), op(lerp(lerp(k.field, base, 0.35), k.hover, g)));
        let wide = w > s(100);
        c.text("\u{E710}", &rect(r.left + if wide { s(9) } else { (w - s(20)) / 2 }, r.top, s(20), s(33)), &self.fonts.icon, self.ac(), CENTER);
        if wide {
            c.text(tr("Tab baru"), &RECT { left: r.left + s(36), right: r.right - s(8), ..r }, &self.fonts.semi, k.text, LEFT);
        }
        self.hits.push((real, Hit::NewTab));
        c.fill(&rect(buf.w - 1, 0, 1, buf.h), k.field);
    }

    // ---- start page ----

    /// The start page without a wallpaper: one flat color that follows the theme.
    fn plain_wall(&self) -> bool {
        self.set.wallpaper == PLAIN
    }

    /// Wallpaper key; the first scene changes with the memory use and the time of day.
    fn wall_key(&self) -> String {
        if self.set.wallpaper == "tema:0" && self.set.live_wall {
            let hour = unsafe { GetLocalTime() }.wHour;
            return format!("tema:0|{}|{}|{}", self.glow_at, scene::phase(hour), self.sky_room());
        }
        if self.set.wallpaper == "tema:0" { format!("tema:0|2|3|{}", self.sky_room()) } else { self.set.wallpaper.clone() }
    }

    /// Half the width of the time and date, in steps of 40 points, so that the planet of the first scene stays clear of
    /// them. The steps keep the picture from being painted again every minute.
    fn sky_room(&self) -> i32 {
        let dc = unsafe { GetDC(Some(self.hwnd)) };
        let c = Canvas::measure(dc);
        let mut w = 0;
        if self.part(CLOCK) {
            w = c.text_width("00:00", &self.fonts.clock) / 2 + if self.part(HALF) { self.s(68) } else { 0 };
        }
        if self.part(HELLO) || self.tabs[self.active].burn.is_some() {
            w = w.max(c.text_width(&self.hello(), &self.fonts.bold) / 2);
        }
        drop(c);
        unsafe { ReleaseDC(Some(self.hwnd), dc) };
        if w == 0 { 0 } else { (w * 96 / self.dpi + 16) / 40 * 40 + 40 }
    }

    /// Prepare the wallpaper bitmap. Built-in themes are painted on another thread so that the interface does not
    /// stutter.
    pub(super) fn prepare_wall(&mut self, dc: HDC, w: i32, h: i32) {
        let key = self.wall_key();
        if self.wall.as_ref().is_some_and(|(k, s)| *k == key && s.w == w && s.h == h) {
            return;
        }
        if let Some(i) = key.strip_prefix("file:").and_then(|n| Image::from_file(&self.dir.join(n))) {
            let sf = Surface::new(dc, w, h);
            let c = Canvas::hq(sf.dc);
            c.cover(&i, w, h);
            c.round(&rect(-9, -9, w + 18, h + 18), 1, 0x4d000000); // darken it so that text stays readable
            drop(c);
            self.wall = Some((key, sf));
        } else if self.painting.is_none() {
            let mut p = key.strip_prefix("tema:").unwrap_or("0").split('|').map(|n| n.parse::<usize>().unwrap_or(0));
            let (n, heat, phase) = (p.next().unwrap_or(0), p.next().unwrap_or(2), p.next().unwrap_or(3));
            let room = self.s(p.next().unwrap_or(0) as i32) as f32 / h as f32;
            if self.wall.is_none() {
                // A version at one eighth of the size, ready in an instant, so that the screen is never empty.
                let (sw, sh) = ((w / 8).max(1), (h / 8).max(1));
                let px = scene::render(n, heat as f32 / 4.0, phase, room, sw as usize, sh as usize);
                self.wall = Some(("kecil".into(), Surface::from_pixels(dc, &px, sw, sh)));
            }
            let (tx, rx) = std::sync::mpsc::channel();
            self.painting = Some(rx);
            let hwnd = self.hwnd.0 as isize;
            std::thread::spawn(move || {
                let px = scene::render(n, heat as f32 / 4.0, phase, room, w as usize, h as usize);
                let _ = tx.send((key, w, h, px));
                let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_SCENE, WPARAM(0), LPARAM(0)) };
            });
        }
    }

    /// The line below the time: a greeting and the date, or the time left in a Meteor tab.
    fn hello(&self) -> String {
        let t = unsafe { GetLocalTime() };
        match self.tabs[self.active].burn {
            Some(end) => {
                let left = end.saturating_duration_since(Instant::now()).as_secs();
                trf("Tab Meteor  ·  habis terbakar dalam {} menit  ·  tanpa riwayat", &[&left.div_ceil(60)])
            }
            None => {
                let hello = match t.wHour {
                    4..=10 => tr("Selamat pagi"),
                    11..=14 => tr("Selamat siang"),
                    15..=17 => tr("Selamat sore"),
                    _ => tr("Selamat malam"),
                };
                format!("{hello}  ·  {}", date(&t, false))
            }
        }
    }

    fn paint_home(&mut self, buf: &Surface) {
        let (w, h) = (self.content.right.max(1), (self.content.bottom - self.content.top).max(1));
        let top = self.content.top;
        let (plain, k) = (self.plain_wall(), self.col());
        if plain {
            self.wall = None;
        } else {
            self.prepare_wall(buf.dc, w, h);
        }
        let c = Canvas::new(&buf);
        match &self.wall {
            _ if plain => c.fill(&self.content, k.page),
            Some((_, sf)) if sf.w == w && sf.h == h => sf.copy_to(buf.dc, 0, top),
            Some((_, sf)) => sf.stretch_to(buf.dc, 0, top, w, h),
            None => c.fill(&self.content, look::DEEP),
        }
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (ga, gb) = self.grad();
        let ink = if plain { k.text } else { 0xffffff };
        // Text with a shadow, readable on any wallpaper. A flat background needs no shadow.
        let shadow = |t: &str, r: RECT, f: &Font| {
            let d = s(1);
            if !plain {
                c.text(t, &RECT { top: r.top + d, bottom: r.bottom + d, ..r }, f, look::SHADOW, CENTER);
            }
            c.text(t, &r, f, ink, CENTER);
        };
        let t = unsafe { GetLocalTime() };
        let y = top + (h / 2 - s(216)).max(s(4));
        let burn = self.tabs[self.active].burn;
        let line = self.hello();
        if self.part(CLOCK) {
            let time = if self.part(HALF) { format!("{}:{:02}", (t.wHour + 11) % 12 + 1, t.wMinute) } else { format!("{:02}:{:02}", t.wHour, t.wMinute) };
            shadow(&time, rect(0, y, w, s(112)), &self.fonts.clock);
            if self.part(HALF) {
                let half = c.text_width(&time, &self.fonts.clock) / 2;
                let r = rect(w / 2 + half + s(8), y + s(62), s(60), s(32));
                let (am, f) = (if t.wHour < 12 { "AM" } else { "PM" }, &self.fonts.title);
                if !plain {
                    c.text(am, &RECT { top: r.top + s(1), bottom: r.bottom + s(1), ..r }, f, look::SHADOW, LEFT);
                }
                c.text(am, &r, f, ink, LEFT);
            }
        }
        // The time left in a Meteor tab is always visible.
        if self.part(HELLO) || burn.is_some() {
            shadow(&line, rect(0, y + s(112), w, s(26)), &self.fonts.bold);
        }

        let bw = s(600).min(w - s(40));
        let b = rect((w - bw) / 2, y + s(154), bw, s(52));
        let v = self.glow(Hit::Omni);
        let al = |lo: f32, hi: f32| ((lo + (hi - lo) * v) as u32) << 24;
        c.round2(&inset(&b, -s(6)), s(32), al(0.0, 70.0) | ga & 0xffffff, al(0.0, 70.0) | gb & 0xffffff);
        let line = (dpi * 3 / 192).max(1);
        c.round2(&inset(&b, -line), s(26) + line, op(ga), op(gb));
        c.round(&b, s(26), if plain { op(k.field) } else { look::BOX });
        c.logo(b.left + s(17), b.top + s(13), s(26));
        c.text(tr("Cari di web atau ketik alamat"), &rect(b.left + s(58), b.top, bw - s(120), s(52)), &self.fonts.bold, lerp(if plain { k.dim } else { look::SOFT }, ink, v), LEFT);
        let go = rect(b.right - s(48), b.top + s(6), s(40), s(40));
        c.text("\u{E721}", &go, &self.fonts.icon, ink, CENTER);
        self.hits.push((b, Hit::Omni));

        let tiles = entries(&self.marks, "");
        let n = if self.part(TILES) { tiles.len().min(12) } else { 0 };
        let per = ((w - s(20)) / s(100)).clamp(1, 6) as usize;
        for i in 0..n {
            let row = i / per;
            let cols = per.min(n - row * per) as i32;
            let x = (w - cols * s(100)) / 2 + (i % per) as i32 * s(100);
            let r = rect(x + s(2), b.bottom + s(16) + row as i32 * s(94), s(96), s(94));
            if r.bottom > top + h {
                break;
            }
            let (name, hit) = match tiles[i] {
                Entry::Folder(i, _) => (&self.marks[i].folder, Hit::Folder(i)),
                Entry::Mark(i) => (&self.marks[i].title, Hit::Mark(i)),
                Entry::Up => continue,
            };
            let v = self.glow(hit);
            let lift = (s(4) as f32 * v) as i32;
            let tile = rect(x + s(20), r.top + s(6) - lift, s(60), s(60));
            if v > 0.0 {
                let a = ((v * 255.0) as u32) << 24;
                c.round2(&inset(&tile, -s(2)), s(18), a | ga & 0xffffff, a | gb & 0xffffff);
            }
            c.round(&tile, s(16), if plain { op(k.field) } else { look::TILE });
            self.mark_badge(&c, tiles[i], tile.left + s(15), tile.top + s(15), s(30));
            shadow(name, rect(x + s(2), r.top + s(68), s(96), s(20)), &self.fonts.small);
            self.hits.push((r, hit));
        }

        if !self.part(CHIPS) {
            return;
        }
        // the row of buttons at the bottom
        let by = top + h - s(52);
        let mut x = s(16);
        let count = engine::BLOCK_COUNT.get();
        let mut chips: Vec<(&str, String, Hit)> = vec![("\u{ECAD}", tr("Tab Meteor").into(), Hit::Burn)];
        if count > 0 {
            chips.push(("\u{EA18}", blocked(count), Hit::Shield));
        }
        chips.push(("\u{E790}", tr("Wallpaper").into(), Hit::Wall));
        for (g, text, hit) in chips {
            let tw = c.text_width(&text, &self.fonts.semi);
            let cw = tw + s(54);
            if hit == Hit::Wall {
                x = w - cw - s(16);
            }
            let r = rect(x, by, cw, s(38));
            let v = self.glow(hit);
            if v > 0.0 {
                let a = ((v * 255.0) as u32) << 24;
                c.round2(&inset(&r, -s(2)), s(14), a | ga & 0xffffff, a | gb & 0xffffff);
            }
            c.round(&r, s(12), if plain { op(k.field) } else { look::CHIP });
            c.text(g, &rect(r.left + s(14), r.top, s(20), s(38)), &self.fonts.icon, if plain { self.ac() } else { gb & 0xffffff }, CENTER);
            c.text(&text, &rect(r.left + s(40), r.top, tw + s(6), s(38)), &self.fonts.semi, ink, LEFT);
            self.hits.push((r, hit));
            x += cw + s(10);
        }
    }

    // ---- settings ----

    // ---- settings ----

    /// True when the texts of a setting contain every word searched for, or when nothing is searched for.
    fn want(&self, f: &mut Flow, texts: &[&str]) -> bool {
        let also = std::mem::take(&mut f.also);
        if f.words.is_empty() {
            return true;
        }
        let mut all = format!("{} {} {also}", f.place, f.sub);
        for t in texts {
            all.push(' ');
            all.push_str(tr(t));
        }
        let all = all.to_lowercase();
        let ok = f.words.iter().all(|w| all.contains(w.as_str()));
        f.found += ok as usize;
        ok
    }

    /// Starts a group of settings. The title is drawn together with the first setting in the group.
    fn group(&self, f: &mut Flow, title: &str) {
        f.sub = tr(title).into();
        if f.words.is_empty() {
            f.head = Some(f.sub.clone());
        }
    }

    /// Room for the next setting, as wide as the column plus a margin on both sides for the hover color.
    fn next(&self, c: &Canvas, f: &mut Flow, h: i32) -> RECT {
        let s = |v: i32| self.s(v);
        if let Some(t) = f.head.take() {
            f.y += if f.first { 0 } else { s(14) };
            c.text(&t, &rect(f.x, f.y, f.w, s(26)), &self.fonts.title, self.col().text, LEFT);
            f.y += s(28);
            self.last_row.set((i32::MIN, 0));
        }
        f.first = false;
        let r = rect(f.x - s(18), f.y, f.w + s(36), h);
        f.y += h;
        r
    }

    fn set_toggle(&mut self, c: &Canvas, f: &mut Flow, title: &str, sub: &str, i: usize) {
        if self.want(f, &[title, sub]) {
            let r = self.next(c, f, self.s(TWO_ROW));
            self.toggle_row(c, r, title, sub, i);
        }
    }

    fn set_button(&mut self, c: &Canvas, f: &mut Flow, title: &str, sub: &str, label: &str, id: u8, main: bool) {
        if self.want(f, &[title, sub, label]) {
            let r = self.next(c, f, self.s(TWO_ROW));
            self.button_row(c, r, title, sub, label, id, main);
        }
    }

    fn set_note(&mut self, c: &Canvas, f: &mut Flow, title: &str, sub: &str) {
        if self.want(f, &[title, sub]) {
            let r = self.next(c, f, self.s(TWO_ROW));
            self.row_card(c, r, title, sub, r.right - self.s(18), 0.0);
        }
    }

    /// A choice next to its title, or below it when there is no room for both.
    #[allow(clippy::too_many_arguments)]
    fn set_pick(&mut self, c: &Canvas, f: &mut Flow, title: &str, sub: &str, labels: &[&str], sel: usize, key: u8) {
        let mut texts = vec![title, sub];
        texts.extend(labels);
        if !self.want(f, &texts) {
            return;
        }
        let s = |v: i32| self.s(v);
        let (row, line, need) = (s(TWO_ROW), s(KNOB + 4), s(240).max(c.text_width(tr(title), &self.fonts.bold).max(c.text_width(tr(sub), &self.fonts.small)) + s(16)));
        if self.probe(c, f.x + f.w, labels) - f.x >= need {
            let r = self.next(c, f, row);
            return self.pick_row(c, r, title, sub, labels, sel, key);
        }
        // As many choices per line as fit.
        let mut lines: Vec<(usize, usize)> = vec![(0, 0)];
        for i in 0..labels.len() {
            let (from, to) = *lines.last().unwrap();
            if to > from && f.x + f.w - self.probe(c, f.x + f.w, &labels[from..=i]) > f.w {
                lines.push((i, i + 1));
            } else {
                lines.last_mut().unwrap().1 = i + 1;
            }
        }
        let r = self.next(c, f, row + lines.len() as i32 * line + self.s(4));
        self.row_card(c, RECT { bottom: r.top + row, ..r }, title, sub, f.x + f.w, 0.0);
        self.last_row.set((r.bottom, 0));
        for (n, (from, to)) in lines.into_iter().enumerate() {
            let part = &labels[from..to];
            let right = f.x + f.x + f.w - self.probe(c, f.x + f.w, part);
            let cy = r.top + row + n as i32 * line + line / 2 - self.s(2);
            self.segments_from(c, right, cy, part, sel, key, from);
        }
    }

    /// Theme choices as strips in their own gradient.
    fn set_themes(&mut self, c: &Canvas, f: &mut Flow) {
        if !self.want(f, &THEMES.map(|t| t.0)) {
            return;
        }
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let n = THEMES.len() as i32;
        let cols = if f.w >= s(560) { 6 } else if f.w >= s(380) { 4 } else { 3 };
        let tw = (f.w - (cols - 1) * s(14)) / cols;
        let step = s(54);
        let top = self.next(c, f, (n + cols - 1) / cols * step).top + s(4);
        for (i, t) in THEMES.iter().enumerate() {
            let r = rect(f.x + i as i32 % cols * (tw + s(14)), top + i as i32 / cols * step, tw, s(28));
            let hit = Hit::Set(ACCENT, i as u8);
            let (on, g, a, b) = (self.set.accent == i, self.glow(hit), op(t.1), op(t.2));
            if on {
                c.ring(&inset(&r, -s(4)), s(12), s(2), a, b);
            } else if g > 0.0 {
                c.ring(&inset(&r, -s(3)), s(11), s(2), ((g * 160.0) as u32) << 24 | t.1, ((g * 160.0) as u32) << 24 | t.2);
            }
            c.round2(&r, s(8), a, b);
            c.text(tr(t.0), &rect(r.left, r.bottom + s(4), tw, s(18)), &self.fonts.semi, if on { k.text } else { lerp(k.dim, k.text, g) }, CENTER);
            self.hits.push((RECT { bottom: r.bottom + s(22), ..r }, hit));
        }
    }

    /// Wallpapers: three of them, or all when asked for. The one in use is always among them.
    fn set_walls(&mut self, c: &Canvas, buf: &Surface, f: &mut Flow) {
        let mut texts = scene::NAMES.to_vec();
        texts.extend(["Wallpaper home page", "Gambar sendiri", "Polos"]);
        if !self.want(f, &texts) {
            return;
        }
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (more, pick) = (if self.walls_all { "Tampilkan sedikit" } else { "Lihat semua" }, "Pilih gambar");
        let bw = [more, pick].map(|t| c.text_width(tr(t), &self.fonts.semi) + s(40));
        let beside = f.w >= s(520) + bw[0].max(bw[1]);
        let room = if beside { f.w - bw[0].max(bw[1]) - s(32) } else { f.w };
        // All of them fill the whole width.
        let cols = if self.walls_all { ((f.w + s(14)) / s(194)).max(2) } else { 3 };
        let tw = if self.walls_all { (f.w - (cols - 1) * s(14)) / cols } else { ((room - s(28)) / 3).min(s(210)) };
        let (th, step) = (tw * 9 / 16, tw * 9 / 16 + s(28));
        let used = if self.set.wallpaper.starts_with("file:") {
            OWN_TILE
        } else if self.plain_wall() {
            PLAIN_TILE
        } else {
            (0..OWN_TILE).find(|i| self.set.wallpaper == format!("tema:{i}")).unwrap_or(0)
        };
        let tiles: Vec<usize> = if self.walls_all { (0..=PLAIN_TILE).collect() } else { vec![0, 1, used.max(2)] };
        let side = beside && !self.walls_all;
        let h = (tiles.len() as i32 + cols - 1) / cols * step;
        let top = self.next(c, f, h + if side { 0 } else { s(KNOB + 10) }).top + s(4);
        self.make_thumbs(buf.dc, tw, th);
        let own = self.set.wallpaper.strip_prefix("file:").map(str::to_string);
        if own.is_some() && self.own_thumb.as_ref().is_none_or(|(n, t)| Some(n) != own.as_ref() || t.w != tw) {
            let sf = Surface::new(buf.dc, tw, th);
            let name = own.unwrap_or_default();
            if let Some(i) = Image::from_file(&self.dir.join(&name)) {
                Canvas::hq(sf.dc).cover(&i, tw, th);
            }
            self.own_thumb = Some((name, sf));
        }
        for (n, i) in tiles.into_iter().enumerate() {
            let n = n as i32;
            self.wall_tile(c, buf, rect(f.x + n % cols * (tw + s(14)), top + n / cols * step, tw, th), i, k.page);
        }
        let (a, b) = if side {
            let x = f.x + 3 * (tw + s(14)) + s(4);
            (rect(x, top + th / 2 - s(KNOB + 4), bw[0], s(KNOB)), rect(x, top + th / 2 + s(4), bw[1], s(KNOB)))
        } else {
            (rect(f.x, top + h, bw[0], s(KNOB)), rect(f.x + bw[0] + s(10), top + h, bw[1], s(KNOB)))
        };
        self.pill(c, a, "", more, Hit::Set(BUTTON, 18), false);
        self.pill(c, b, "", pick, Hit::Set(BUTTON, 19), false);
    }

    /// Every setting of one section.
    fn paint_section(&mut self, c: &Canvas, buf: &Surface, f: &mut Flow, sec: usize) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        let (ga, ac) = (self.grad().0, self.ac());
        let right = f.x + f.w;
        match sec {
            GENERAL => {
                self.set_pick(c, f, "Bahasa", "Bahasa halaman web ikut berubah setelah Gennium dibuka ulang", &lang::ORDER.map(|i| lang::LANGS[i].0), lang::shown(self.set.lang), LANG);
                if crate::store::package().is_none() {
                    if self.is_default {
                        self.set_note(c, f, "Browser default", "Tautan dari aplikasi lain dibuka di Gennium");
                    } else {
                        self.set_button(c, f, "Browser default", "Buka pengaturan Windows, lalu pilih Gennium", "Jadikan default", 8, false);
                    }
                }
                self.group(f, "Pencarian");
                self.set_pick(c, f, "Mesin pencari", "Dipakai saat ketikan bukan alamat", &ENGINE_ORDER.map(|e| ENGINES[e].0), self.engine_shown(), ENGINE);
                self.set_button(c, f, "Mesin pencari sendiri", "Misalnya SearXNG, lewat alamat pencariannya", "Tambah", 16, false);
                for (i, u) in self.set.searches.clone().iter().enumerate() {
                    if !self.want(f, &[u, "Mesin pencari sendiri"]) {
                        continue;
                    }
                    let r = self.next(c, f, s(TWO_ROW));
                    if r.bottom > area.top && r.top < area.bottom {
                        let (h, on) = (Hit::Set(OWN_USE, i as u8), self.set.own_search() == Some(i));
                        let end = right - s(76);
                        self.flat_row(c, &r, self.glow(h));
                        self.hits.push((r, h));
                        if on {
                            c.text("\u{E73E}", &RECT { left: f.x, right: f.x + s(20), ..r }, &self.fonts.icon, ac, CENTER);
                        }
                        let cy = (r.top + r.bottom) / 2;
                        self.two_lines(c, f.x + s(30), end, cy, host_of(u).trim_start_matches("www."), u, k.text);
                        self.button(c, rect(right - s(66), cy - s(15), s(30), s(30)), "\u{E70F}", Hit::Set(OWN_EDIT, i as u8), true, Some(k.dim));
                        self.button(c, rect(right - s(30), cy - s(15), s(30), s(30)), "\u{E74D}", Hit::Set(OWN_DROP, i as u8), true, Some(k.dim));
                    }
                }
                self.set_toggle(c, f, "Lengkapi alamat saat mengetik", "Dari bookmark dan situs yang pernah kamu buka, lalu tekan Enter", 18);
            }
            LOOK => {
                self.group(f, "Tema");
                self.set_themes(c, f);
                self.group(f, "Wallpaper");
                self.set_walls(c, buf, f);
                self.set_toggle(c, f, "Langit Hidup", "Planet di wallpaper Semesta makin bercahaya saat memori naik, langitnya ikut jam", 3);
                self.group(f, "Jendela");
                self.set_pick(c, f, "Mode warna", "Otomatis mengikuti Windows. AMOLED memakai hitam pekat", &["Otomatis", "Gelap", "Terang", "AMOLED"], self.set.mode.min(3) as usize, MODE);
                let sel = SCALES.iter().position(|v| *v == self.set.scale).unwrap_or(1);
                self.set_pick(c, f, "Ukuran tampilan", "Tab, toolbar, dan menu. Halaman web tidak ikut", &["90%", "100%", "110%", "125%", "150%"], sel, SCALE);
                self.set_toggle(c, f, "Tampilan ringkas", "Bar tab dan toolbar lebih pendek, halaman lebih luas", 10);
                self.set_toggle(c, f, "Gelapkan situs", "Situs tanpa mode gelap ikut gelap selama Gennium memakai warna gelap", 15);
                self.set_button(c, f, "Tombol toolbar", "Pilih tombol yang tampil, atau klik kanan di toolbar", "Atur", 11, false);
                self.set_button(c, f, "Halaman awal", "Pilih yang tampil: jam, sapaan, bookmark, dan tombol", "Atur", 12, false);
                self.set_toggle(c, f, "Bar bookmark", "Deretan bookmark di bawah kotak alamat", 1);
                if self.set.bookmark_bar {
                    self.set_toggle(c, f, "Bar bookmark hanya di tab baru", "Disembunyikan saat membuka situs", 8);
                    self.set_toggle(c, f, "Bar bookmark hanya ikon", "Logo situs tanpa nama, jadi muat lebih banyak", 11);
                }
            }
            TABS => {
                self.arc_settings(c, f);
                if !self.set.arc.enabled && self.set.side_tabs {
                    let sel = if self.set.side_shut { 0 } else if self.set.side_slim { 2 } else { 1 };
                    self.set_pick(c, f, "Panel tab vertikal", "Arahkan kursor ke tepi kiri jendela untuk membukanya", &["Buka saat disentuh", "Selalu terbuka", "Hanya ikon"], sel, SIDE);
                }
                self.set_toggle(c, f, "Pulihkan tab saat Gennium dibuka", "Halaman baru dimuat ketika tabnya diklik", 2);
                self.group(f, "Tab yang tidur");
                let sel = SLEEPS.iter().position(|v| *v == self.set.sleep_secs).unwrap_or(1);
                self.set_pick(c, f, "Tidurkan tab", "Kecuali yang bersuara atau mengunduh", &["15 dtk", "30 dtk", "1 mnt", "5 mnt"], sel, SLEEP);
                let sel = DISCARDS.iter().position(|v| *v == self.set.discard_min).unwrap_or(0);
                self.set_pick(c, f, "Lepas dari memori", "Paling hemat, tapi isian formulir hilang", &["Tidak", "5 mnt", "15 mnt", "30 mnt"], sel, DISCARD);
                self.set_button(c, f, "Situs yang tidak ditidurkan", "Tetap jalan di belakang, misalnya musik atau obrolan", "Tambah", 13, false);
                for (i, d) in self.set.awake.clone().iter().enumerate() {
                    if !self.want(f, &[d, "Situs yang tidak ditidurkan"]) {
                        continue;
                    }
                    let r = self.next(c, f, s(LINE_ROW));
                    if r.bottom > area.top && r.top < area.bottom {
                        self.flat_row(c, &r, 0.0);
                        c.text(d, &RECT { left: f.x + s(30), right: right - s(40), ..r }, &self.fonts.ui, k.text, LEFT);
                        self.button(c, rect(right - s(30), r.top + s(2), s(30), s(30)), "\u{E74D}", Hit::Set(UNWAKE, i as u8), true, Some(k.dim));
                    }
                }
                self.set_button(c, f, "Padamkan tab lain", "Tidurkan semua tab lain sekarang, tanpa menutupnya", "Padamkan", 5, false);
                self.group(f, "Tab Meteor");
                let sel = BURNS.iter().position(|v| *v == self.set.burn_min).unwrap_or(1);
                self.set_pick(c, f, "Tab Meteor: waktu terbakar habis", "Tab privat yang menutup dirinya sendiri", &["5 menit", "10 menit", "30 menit", "1 jam"], sel, BURN);
                self.set_button(c, f, "Buka Tab Meteor", &trf("Riwayat dan cookie-nya ikut lenyap. {}", &[&keys::text(Cmd::Burn)]), "Luncurkan", 4, false);
            }
            LOADS_SEC => {
                let to = if self.set.downloads.is_empty() { crate::media::default_dir().display().to_string() } else { self.set.downloads.clone() };
                self.set_button(c, f, "Folder unduhan", &to, "Ganti", 14, false);
                self.set_toggle(c, f, "Tanya lokasi setiap mengunduh", "Pilih folder dan nama berkas sebelum unduhan dimulai", 13);
                self.set_toggle(c, f, "Open downloads in sidebar", "Show active downloads in the side panel instead of gennium://downloads", 20);
                self.set_toggle(c, f, "Open torrent links in Gennium", "Add clicked magnet and .torrent links directly to Library and start downloading", 21);
                self.set_toggle(c, f, "Open downloads automatically", "Show the selected downloads view when a new download starts", 22);
            }
            PRIVACY => {
                let n = engine::BLOCK_COUNT.get();
                let news = if cfg!(target_os = "linux") { tr("Berlaku juga di jendela privat").into() } else { trf("{} permintaan diblokir sejak Gennium dibuka", &[&n]) };
                self.set_toggle(c, f, "Blokir iklan dan pelacak", &news, 0);
                self.set_toggle(c, f, "HTTPS lebih dulu", "Situs tanpa koneksi aman hanya dibuka setelah kamu setuju", 7);
                if cfg!(not(target_os = "linux")) {
                    self.set_toggle(c, f, "Peringatan situs berbahaya", "SmartScreen memeriksa situs dan unduhan, dan untuk itu mengirim data ke Microsoft", 19);
                }
                self.set_toggle(c, f, "Tahan video otomatis", "Video dan suara menunggu sampai kamu mengeklik halamannya", 12);
                self.set_toggle(c, f, "Notifikasi Windows", "Pesan dari situs yang kamu izinkan, unduhan selesai, dan versi baru", 17);
                self.set_button(c, f, "Riwayat", &trf("{} halaman tersimpan di komputer ini", &[&self.history.len()]), "Hapus riwayat", 0, false);
                self.set_button(c, f, "Cookie, cache, dan data situs", "Kamu akan keluar dari semua akun di Gennium", "Hapus data", 1, false);
            }
            DNS_SEC => {
                if self.want(f, &DNS.map(|d| d.0)) {
                    let top = self.next(c, f, 0).top;
                    f.y = self.paint_dns(c, f.x, top, f.w);
                }
            }
            SPEED => {
                if self.want(f, &["Pemakaian memori", "Rincian"]) {
                    let y = self.next(c, f, s(86)).top;
                    let total = self.mem_total();
                    let ring = rect(f.x, y + s(4), s(70), s(70));
                    c.arc(&ring, s(7), op(k.hover), 0.0, 360.0);
                    c.arc(&ring, s(7), ga, -90.0, (360.0 * self.heat()).max(4.0));
                    c.text(&format!("{:.0}%", self.heat() * 100.0), &ring, &self.fonts.bold, k.text, CENTER);
                    let bw = c.text_width(tr("Rincian"), &self.fonts.semi) + s(64);
                    let (tx, tw) = (f.x + s(88), f.w - s(100) - bw);
                    c.text(&format!("{total} MB"), &rect(tx, y + s(1), tw, s(34)), &self.fonts.head, k.text, LEFT);
                    let asleep = self.tabs.iter().filter(|t| t.view.as_ref().is_some_and(|v| v.suspended)).count();
                    let unloaded = self.tabs.iter().filter(|t| t.page == Page::Web && t.view.is_none()).count();
                    let own = self.mem.first().map_or(0.0, |m| m.bytes as f64 / 1048576.0);
                    c.text(&trf("Aplikasi Gennium {} MB, sisanya mesin web", &[&format!("{own:.1}")]), &rect(tx, y + s(35), tw, s(20)), &self.fonts.ui, k.dim, LEFT);
                    c.text(&trf("{} tab tidur  ·  {} tab belum dimuat", &[&asleep, &unloaded]), &rect(tx, y + s(53), tw, s(20)), &self.fonts.ui, k.dim, LEFT);
                    self.pill(c, rect(right - bw, y + s(39 - KNOB / 2), bw, s(KNOB)), "\u{E950}", "Rincian", Hit::Set(BUTTON, 2), false);
                }
                let sel = LIMITS.iter().position(|v| *v == self.set.mem_limit).unwrap_or(2);
                self.set_pick(c, f, "Batas memori", "Lewat batas, tab lain langsung ditidurkan", &["Mati", "500 MB", "800 MB", "1.5 GB"], sel, LIMIT);
                let about = trf("Perkiraan: {} g CO₂e tiap GB data, untuk pusat data, jaringan, dan perangkat", &[&format!("{:.0}", carbon::PER_GB)]);
                self.set_button(c, f, "Jejak karbon", &about, "Metode", 20, false);
                // WebKit decides both by itself.
                if cfg!(windows) {
                    self.set_toggle(c, f, "Kurangi penulisan ke SSD", "Cache web hanya di memori. Halaman yang pernah dibuka bisa dimuat lebih lama", 6);
                    self.set_toggle(c, f, "Akselerasi hardware", "Matikan jika video buram atau tampilan situs rusak", 14);
                }
            }
            KEYS => {
                let sub = "Klik salah satu di bawah, lalu tekan kombinasi tombol yang baru";
                if self.set.keys.is_empty() {
                    self.set_note(c, f, "Ubah pintasan", sub);
                } else {
                    self.set_button(c, f, "Ubah pintasan", sub, "Kembalikan bawaan", 17, false);
                }
                // Find in page belongs to the web engine, so it comes last and cannot be changed.
                let shown: Vec<usize> = (0..=keys::ACTS.len()).filter(|i| self.want(f, &[keys::ACTS.get(*i).map_or("Cari di halaman", |a| a.label)])).collect();
                if shown.is_empty() {
                    return;
                }
                let gap = s(28);
                let cols = if f.w >= s(620) { 2 } else { 1 };
                let cw = (f.w - (cols - 1) * gap) / cols;
                let top = self.next(c, f, (shown.len() as i32 + cols - 1) / cols * s(LINE_ROW)).top;
                for (n, i) in shown.into_iter().enumerate() {
                    let n = n as i32;
                    let r = rect(f.x + n % cols * (cw + gap), top + n / cols * s(LINE_ROW), cw, s(LINE_ROW));
                    if r.bottom < area.top || r.top > area.bottom {
                        continue;
                    }
                    let (name, names, h) = match keys::ACTS.get(i) {
                        Some(a) => (a.label, keys::names(keys::now(i)), Some(Hit::Set(KEY, i as u8))),
                        None => ("Cari di halaman", keys::find_names(), None),
                    };
                    self.last_row.set((r.top, 0));
                    self.flat_row(c, &RECT { left: r.left - s(18), right: r.right + s(18), ..r }, h.map_or(0.0, |h| self.glow(h)));
                    if let Some(h) = h {
                        self.hits.push((r, h));
                    }
                    let mut kx = r.right;
                    for key in names.iter().rev() {
                        let kw = (c.text_width(key, &self.fonts.semi) + s(14)).max(s(26));
                        self.key_cap(c, rect(kx - kw, r.top + s(5), kw, s(22)), key, &self.fonts.semi);
                        kx -= kw + s(5);
                    }
                    c.text(tr(name), &RECT { right: kx, ..r }, &self.fonts.ui, if h.is_some() { k.text } else { k.dim }, LEFT);
                }
            }
            DATA => {
                self.set_button(c, f, "Profil", "Tiap profil punya bookmark, riwayat, dan login situs sendiri", "Ganti", 22, false);
                if !self.private {
                    self.group(f, "Pindah komputer");
                    self.set_button(c, f, "Ekspor data Gennium", "Bookmark, riwayat, dan pengaturan dalam satu berkas", "Ekspor", 23, false);
                    self.set_button(c, f, "Impor data Gennium", "Berkas hasil ekspor dari Gennium lain", "Impor", 21, false);
                }
                self.group(f, "Data");
                f.also = "Chrome Edge Firefox";
                self.set_button(c, f, "Impor bookmark dan riwayat", "Dari browser lain di komputer ini, atau dari berkas HTML", "Impor", 9, false);
                if !self.private && cfg!(windows) {
                    self.set_button(c, f, "Impor kata sandi", "Berkas CSV hasil ekspor dari browser atau pengelola kata sandi lain", "Impor", 15, false);
                }
                self.set_button(c, f, "Ekspor bookmark", "Berkas HTML yang bisa dibuka browser lain", "Ekspor", 10, false);
                let dir = self.dir.display().to_string();
                self.set_button(c, f, "Folder data", &dir, "Buka folder", 3, false);
            }
            _ => {
                f.also = "Gennium WebView2";
                let v = trf("Versi {}", &[&env!("CARGO_PKG_VERSION")]);
                if self.want(f, &[&v]) {
                    let y = self.next(c, f, s(84)).top;
                    c.logo(f.x, y + s(6), s(64));
                    c.text(look::NAME, &rect(f.x + s(84), y + s(2), f.w - s(84), s(34)), &self.fonts.head, k.text, LEFT);
                    c.text(&v, &rect(f.x + s(84), y + s(35), f.w - s(84), s(20)), &self.fonts.bold, ac, LEFT);
                    let e = trf("Aplikasi ditulis dengan Rust  ·  Mesin web: WebView2 {}", &[&engine::version()]);
                    c.text(&e, &rect(f.x + s(84), y + s(54), f.w - s(84), s(20)), &self.fonts.ui, k.dim, LEFT);
                }
                if crate::store::package().is_none() && crate::update::source().is_some() {
                    self.set_toggle(c, f, "Beri tahu versi baru", "Gennium menanyakan rilis terbaru ke GitHub", 4);
                }
                self.set_button(c, f, "Putar ulang sambutan", "Animasi pembuka dan pilihan awal", "Putar", 6, false);
            }
        }
    }

    /// Width of the settings menu on the left. In a narrow window only its icons are left.
    fn nav_w(&self, w: i32) -> (bool, i32) {
        let wide = w >= self.s(820);
        (wide, self.s(if wide { 232 } else { 56 }))
    }

    /// Box around the search in the settings: in the menu, or above the settings when the menu is narrow.
    pub(super) fn find_rect(&self) -> RECT {
        let s = |v: i32| self.s(v);
        let w = self.content.right - self.content.left;
        let (wide, nw) = self.nav_w(w);
        if wide {
            rect(s(12), self.content.top + s(14), nw - s(24), s(32))
        } else {
            rect(nw + s(28), self.content.top + s(10), (w - nw - s(56)).max(s(120)), s(32))
        }
    }

    fn paint_settings(&mut self, buf: &Surface) {
        let c = Canvas::new(&buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        let (ga, gb) = self.grad();
        let ac = self.ac();
        c.fill(&area, k.page);

        let (wide, nw) = self.nav_w(area.right);
        let side = if area.right >= s(1040) { s(48) } else { s(28) };
        let x = nw + side;
        let w = (area.right - x - side).clamp(s(200), s(860));
        let sec = self.section.min(SECTIONS.len() - 1);
        let words: Vec<String> = self.seek.to_lowercase().split_whitespace().map(str::to_string).collect();
        let finding = !words.is_empty();
        let pin = if wide { 0 } else { s(46) };
        let y0 = area.top + pin + s(14) - self.scroll;

        self.flat.set(true);
        self.last_row.set((i32::MIN, 0));
        let mut f = Flow { x, w, y: y0 + s(BELOW), first: true, words, ..Default::default() };
        let hero = rect(x, y0, w, s(HERO));
        let (title, sub, none) = if finding {
            for (i, (name, ..)) in SECTIONS.iter().enumerate() {
                (f.place, f.sub, f.head) = (tr(name).into(), String::new(), Some(tr(name).into()));
                self.paint_section(&c, buf, &mut f, i);
            }
            let none = if f.found == 0 { tr("Tidak ada pengaturan dengan kata itu") } else { "" };
            if f.found == 0 {
                f.y = hero.top + s(SKY_H);
            }
            (tr("Cari pengaturan").to_string(), trf("{} pengaturan cocok", &[&f.found]), none)
        } else {
            self.paint_section(&c, buf, &mut f, sec);
            (tr(SECTIONS[sec].0).to_string(), tr(SECTIONS[sec].1).to_string(), "")
        };
        self.flat.set(false);
        self.last_row.set((i32::MIN, 0));

        self.hero(&c, buf, hero, &title, &sub, 0, if finding { Orb::Hole } else { ORBS[sec] }, none);
        self.scroll_max = (f.y + self.scroll + s(20) - area.bottom).max(0);

        // the menu and the search box, drawn last so that they are always on top
        if !wide {
            c.fill(&RECT { bottom: area.top + pin, ..area }, k.page);
            self.hits.iter_mut().for_each(|(r, _)| r.top = r.top.max(area.top + pin));
        }
        c.fill(&RECT { right: nw, ..area }, k.page);
        c.fill(&RECT { left: nw - 1, right: nw, ..area }, k.hover);
        // In short windows the spacing tightens so that every entry stays visible.
        let top = area.top + if wide { s(54) } else { s(12) };
        let groups = SECTIONS.iter().filter(|x| !x.3.is_empty()).count() as i32;
        let full = area.bottom - top - s(12);
        let head = if wide && full >= groups * s(28) + SECTIONS.len() as i32 * s(26) { s(28) } else { 0 };
        let step = ((full - groups * head) / SECTIONS.len() as i32).clamp(s(20), s(32));
        let mut y = top;
        for (i, (name, _, g, group)) in SECTIONS.iter().enumerate() {
            if !group.is_empty() && head > 0 {
                c.text(tr(group), &rect(s(22), y, nw - s(34), head), &self.fonts.small, k.dim, LEFT);
                y += head;
            }
            let hit = Hit::Nav(i);
            let edge = if wide { s(12) } else { s(8) };
            let r = rect(edge, y, nw - 2 * edge, step - s(2).min(step / 8));
            y += step;
            let v = self.glow(hit);
            let on = i == sec && !finding;
            if on {
                c.round2(&r, s(9), 0x59 << 24 | ga & 0xffffff, 0x2b << 24 | gb & 0xffffff);
            } else if v > 0.0 {
                c.round(&r, s(10), ((v * 255.0) as u32) << 24 | k.field);
            }
            let fg = if on { k.text } else { lerp(k.dim, k.text, v.max(0.5)) };
            c.text(g, &rect(r.left + s(9), r.top, s(22), r.bottom - r.top), &self.fonts.icon, if on { ac } else { lerp(k.dim, k.text, v) }, CENTER);
            if wide {
                c.text(tr(name), &rect(r.left + s(40), r.top, r.right - r.left - s(46), r.bottom - r.top), &self.fonts.ui, fg, LEFT);
            }
            self.hits.push((r, hit));
        }
        self.paint_seek_box(&c, self.find_rect(), "Cari pengaturan");
    }

    /// A piece of the night sky with round corners, with a celestial body of this `size` at `mid`, counted from the corner
    /// of `r`. It is painted once and kept.
    fn sky(&self, c: &Canvas, buf: &Surface, r: &RECT, orb: Orb, mid: (i32, i32), size: i32) {
        let (w, h, page) = (r.right - r.left, r.bottom - r.top, self.col().page);
        let ground = h > self.s(200);
        // The body of a strip stays at its far end, so a narrow window shows less of the same picture.
        let full = if ground { w } else { w.max(self.s(860)) };
        let x = mid.0 + full - w;
        let want = orbs::Sky { orb, w: full, h, mid: (side_x(x, 0, full), mid.1), size, scale: self.dpi as f32 / 96.0, tint: self.grad().0 & 0xffffff, ground };
        let mut kept = self.sky.borrow_mut();
        if kept.as_ref().is_none_or(|k| k.0 != want) {
            *kept = Some((want, Surface::from_pixels(buf.dc, &orbs::render(want), full, h)));
        }
        if let Some((_, sf)) = &*kept {
            sf.place(buf, r.right - full, r.top);
        }
        c.fill(&RECT { left: r.right - full, right: r.left, ..*r }, page);
        c.corners(r, self.s(16), op(page));
    }

    /// The title of a page on a strip of sky, `HERO` high. `taken` = width used by buttons at its far end. When there is
    /// nothing to list, `none` says so, and the sky opens up to a height of `SKY_H`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hero(&self, c: &Canvas, buf: &Surface, r: RECT, title: &str, sub: &str, taken: i32, orb: Orb, none: &str) {
        let s = |v: i32| self.s(v);
        let mut w = r.right - r.left - s(20) - taken;
        if none.is_empty() {
            let roomy = w >= s(440);
            self.sky(c, buf, &r, orb, (w - s(88), s(HERO / 2)), if roomy { s(23) } else { 0 });
            w -= if roomy { s(180) } else { 0 };
        } else {
            let wide = r.right - r.left;
            self.sky(c, buf, &RECT { bottom: r.top + s(SKY_H), ..r }, orb, (wide / 2, s(172)), s(50));
            c.text(none, &rect(r.left + s(24), r.top + s(262), wide - s(48), s(28)), &self.fonts.bold, 0xffffff, CENTER);
        }
        c.text(title, &rect(r.left + s(20), r.top + s(4), w - s(20), s(34)), &self.fonts.head, 0xffffff, LEFT);
        c.text(sub, &rect(r.left + s(20), r.top + s(39), w - s(20), s(20)), &self.fonts.ui, look::SOFT, LEFT);
    }

    /// One key of a shortcut, drawn as a key cap.
    fn key_cap(&self, c: &Canvas, r: RECT, name: &str, font: &Font) {
        let (k, s) = (self.col(), |v: i32| self.s(v));
        c.round(&RECT { bottom: r.bottom + s(2), ..r }, s(7), op(lerp(k.hover, self.ac(), 0.35)));
        c.round(&r, s(7), op(k.hover));
        c.text(name, &r, font, k.text, CENTER);
    }

    /// Thumbnails of every theme, rebuilt when their size changes.
    pub(super) fn make_thumbs(&mut self, dc: HDC, w: i32, h: i32) {
        if self.thumbs.first().is_none_or(|t| t.w != w || t.h != h) {
            self.thumbs = (0..scene::NAMES.len())
                .map(|i| Surface::from_pixels(dc, &scene::render(i, 0.5, 3, 0.0, w as usize, h as usize), w, h))
                .collect();
        }
    }

    /// One wallpaper tile; the index after the last theme means the user's own image. `bg` = the color behind it.
    pub(super) fn wall_tile(&mut self, c: &Canvas, buf: &Surface, r: RECT, i: usize, bg: u32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (ga, gb) = self.grad();
        let ac = self.ac();
        let hit = Hit::Set(WALL, i as u8);
        let (last, plain) = (i == OWN_TILE, i == PLAIN_TILE);
        let own = self.set.wallpaper.starts_with("file:");
        let on = if last { own } else if plain { self.plain_wall() } else { self.set.wallpaper == format!("tema:{i}") };
        let g = self.glow(hit);
        if plain {
            c.fill(&r, k.page);
        } else if last && !own {
            c.fill(&r, k.page);
            c.text("\u{E710}", &r, &self.fonts.big, lerp(k.dim, ac, g), CENTER);
        } else if last {
            if let Some((_, t)) = &self.own_thumb {
                t.place(buf, r.left, r.top);
            }
        } else {
            self.thumbs[i].place(buf, r.left, r.top);
        }
        c.corners(&r, s(14), op(bg));
        if plain || last && !own {
            // These two have the color of the page, so an outline shows where they are.
            c.ring(&r, s(14), 1, op(k.hover), op(k.hover));
        }
        if on {
            c.ring(&inset(&r, -s(3)), s(17), s(3), ga, gb);
            let b = rect(r.right - s(32), r.top + s(8), s(24), s(24));
            c.round2(&b, s(12), ga, gb);
            c.text("\u{E73E}", &b, &self.fonts.tiny, self.on_grad(), CENTER);
        } else if g > 0.0 {
            let a = ((g * 255.0) as u32) << 24;
            c.ring(&inset(&r, -s(2)), s(16), s(2), a | ga & 0xffffff, a | gb & 0xffffff);
        }
        let name = if last { "Gambar sendiri" } else if plain { "Polos" } else { scene::NAMES[i] };
        c.text(tr(name), &rect(r.left + s(4), r.bottom + s(4), r.right - r.left - s(8), s(18)), &self.fonts.semi, if on { k.text } else { lerp(k.dim, k.text, g) }, LEFT);
        self.hits.push((RECT { bottom: r.bottom + s(22), ..r }, hit));
    }

    pub(super) fn accent_row(&mut self, c: &Canvas, r: RECT) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let left = r.right - s(14) - THEMES.len() as i32 * s(37);
        self.row_card(c, r, "Tema", THEMES[self.set.accent.min(THEMES.len() - 1)].0, left, 0.0);
        for (i, a) in THEMES.iter().enumerate() {
            let hit = Hit::Set(ACCENT, i as u8);
            let d = rect(left + i as i32 * s(37) + s(6), (r.top + r.bottom) / 2 - s(13), s(26), s(26));
            let g = self.glow(hit);
            if self.set.accent == i {
                c.ring(&inset(&d, -s(4)), s(18), s(2), op(a.1), op(a.2));
            }
            let p = inset(&d, s(2) - (g * s(2) as f32) as i32);
            c.round2(&p, (p.right - p.left) / 2, op(a.1), op(a.2));
            if self.set.accent == i {
                c.text("\u{E73E}", &d, &self.fonts.icon, look::ink(i), CENTER);
            }
            self.hits.push((d, hit));
        }
    }

    // ---- DNS ----

    /// The chosen DoH address; empty means the system default.
    pub(super) fn dns_url(&self) -> String {
        match self.set.dns {
            0 => String::new(),
            i if i < DNS.len() - 1 => DNS[i].2.into(),
            _ => self.set.dns_own.clone(),
        }
    }

    fn pick_dns(&mut self, i: usize) {
        let own = DNS.len() - 1;
        if i >= own && (self.set.dns_own.is_empty() || self.set.dns == own) {
            // The address is typed into the address box, the only permanent input box in Gennium.
            self.set_edit("dns:https://");
            self.typed = true;
            unsafe {
                let _ = SetFocus(Some(self.edit));
                SendMessageW(self.edit, 0x00B1, Some(WPARAM(99)), Some(LPARAM(99))); // EM_SETSEL: cursor at the end
            }
            return;
        }
        self.set.dns = i.min(own);
    }

    /// Handle "dns:https://…" typed by the user. True when it really was a DNS command.
    pub(super) fn typed_dns(&mut self, t: &str) -> bool {
        let Some(v) = t.trim().strip_prefix("dns:") else { return false };
        match store::doh_url(v) {
            Some(u) => {
                self.set.dns_own = u;
                self.set.dns = DNS.len() - 1;
                self.save_settings();
            }
            None => self.modals.push(Modal::Msg(tr("Alamat DNS harus berupa server DoH, contohnya dns:https://dns.google/dns-query").into())),
        }
        self.typed = false;
        self.shown_url.1 = "\0".into();
        self.section = DNS_SEC;
        self.open_page(Page::Settings);
        true
    }

    fn paint_dns(&mut self, c: &Canvas, x: i32, mut y: i32, w: i32) -> i32 {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (gap, th) = (s(8), s(50));
        let (ga, gb) = self.grad();
        let cols = if w >= s(640) { 4 } else { 2 };
        let tw = (w - (cols - 1) * gap) / cols;
        for (i, d) in DNS.iter().enumerate() {
            let r = rect(x + (i as i32 % cols) * (tw + gap), y + (i as i32 / cols) * (th + gap), tw, th);
            let hit = Hit::Set(DNSKEY, i as u8);
            let on = self.set.dns == i;
            let g = self.glow(hit);
            if on {
                c.round2(&inset(&r, -s(2)), s(16), ga, gb);
                c.round(&r, s(14), op(lerp(k.field, k.hover, g * 0.35)));
            } else {
                self.card(c, &r, g);
            }
            let glyph = match i { _ if on => "\u{E73E}", 0 => "\u{E7F8}", 3 => "\u{EA18}", 4 => "\u{E733}", 6 => "\u{E716}", 7 => "\u{E70F}", _ => "\u{E774}" };
            self.chip(c, r.left + s(11), r.top + th / 2, s(30), glyph);
            let sub = if i + 1 < DNS.len() { tr(d.1) } else if self.set.dns_own.is_empty() { tr("Server DoH pilihanmu") } else { host_of(&self.set.dns_own) };
            self.two_lines(c, r.left + s(50), r.right - s(8), r.top + th / 2, tr(d.0), sub, k.text);
            self.hits.push((r, hit));
        }
        y += (DNS.len() as i32 + cols - 1) / cols * (th + gap);
        let r = rect(x - s(18), y, w + s(36), s(TWO_ROW));
        if self.env.is_some() && engine::dns_active() != self.dns_url() {
            self.button_row(c, r, "Terapkan sekarang", "Semua halaman yang terbuka akan dimuat ulang", "Terapkan", 7, true);
        } else {
            let safe = if self.set.dns == 0 { "DNS Windows kamu tidak diubah" } else { "Terenkripsi, dan hanya berlaku di Gennium" };
            let t = if self.set.dns == 0 { "DNS bawaan sistem dipakai" } else { "DNS pilihanmu dipakai" };
            self.row_card(c, r, t, safe, r.right - s(18), 0.0);
        }
        y + s(TWO_ROW)
    }

    // ---- error page ----

    fn paint_error(&mut self, buf: &Surface, title: &str, sub: &str) {
        let c = &Canvas::new(buf);
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let a = self.content;
        c.fill(&a, self.col().page);
        let w = s(720).min(a.right - s(40));
        let x = (a.right - w) / 2;
        let y = ((a.top + a.bottom - s(440)) / 2).max(a.top + s(16));
        let orb = match title {
            "Alamat ini tidak ditemukan" => Orb::Hole,
            "Situs ini terlalu lama menjawab" => Orb::Trails,
            "Koneksi ke situs ini tidak aman" | "Situs ini tidak mendukung koneksi aman" => Orb::Eclipse,
            _ => Orb::Pulsar,
        };
        self.sky(c, buf, &rect(x, y, w, s(440)), orb, (w / 2, s(132)), s(64));
        c.text(tr(title), &rect(x + s(16), y + s(234), w - s(32), s(40)), &self.fonts.head, 0xffffff, CENTER);
        let host = host_of(&self.tabs[self.active].url).to_string();
        c.text(&host, &rect(x + s(16), y + s(275), w - s(32), s(24)), &self.fonts.semi, 0xffffff, CENTER);
        c.text(tr(sub), &rect(x + s(16), y + s(300), w - s(32), s(24)), &self.fonts.ui, look::SOFT, CENTER);
        let bw = c.text_width(tr("Coba lagi"), &self.fonts.semi) + s(70);
        // Another DNS does not give a site encryption.
        let (icon, other, hit) = if self.tabs[self.active].plain { ("\u{E7BA}", "Buka tanpa enkripsi", Hit::Bare) } else { ("\u{E774}", "Pilih DNS", Hit::PickDns) };
        let dw = c.text_width(tr(other), &self.fonts.semi) + s(70);
        let l = a.right / 2 - (bw + dw + s(10)) / 2;
        self.pill(c, rect(l, y + s(354), bw, s(42)), "\u{E72C}", "Coba lagi", Hit::Reload, true);
        self.pill(c, rect(l + bw + s(10), y + s(354), dw, s(42)), icon, other, hit, false);
    }

    pub(super) fn mode_row(&mut self, c: &Canvas, r: RECT) {
        let sel = self.set.mode.min(3) as usize;
        self.pick_row(c, r, "Mode warna", "Otomatis mengikuti Windows. AMOLED memakai hitam pekat", &["Otomatis", "Gelap", "Terang", "AMOLED"], sel, MODE);
    }

    pub(super) fn limit_row(&mut self, c: &Canvas, r: RECT) {
        let sel = LIMITS.iter().position(|v| *v == self.set.mem_limit).unwrap_or(2);
        self.pick_row(c, r, "Batas memori", "Lewat batas, tab lain langsung ditidurkan", &["Mati", "500 MB", "800 MB", "1.5 GB"], sel, LIMIT);
    }

    /// A row with a segmented choice on the right.
    #[allow(clippy::too_many_arguments)]
    /// The built-in search engine to mark as chosen; past the end when the user's own is in use.
    /// Place of the search engine in use among those shown.
    pub(super) fn engine_shown(&self) -> usize {
        let own = self.set.own_search().is_some();
        ENGINE_ORDER.iter().position(|e| !own && *e == self.set.engine).unwrap_or(ENGINES.len())
    }

    pub(super) fn pick_row(&mut self, c: &Canvas, r: RECT, title: &str, sub: &str, labels: &[&str], sel: usize, key: u8) {
        let right = r.right - self.s(18);
        let l = self.probe(c, right, labels);
        self.row_card(c, r, title, sub, l, 0.0);
        self.segments(c, right, (r.top + r.bottom) / 2, labels, sel, key);
    }

    /// Left edge of a segmented choice, without drawing it.
    pub(super) fn probe(&self, c: &Canvas, right: i32, labels: &[&str]) -> i32 {
        right - self.s(6) - labels.iter().map(|l| c.text_width(tr(l), &self.fonts.semi) + self.s(22)).sum::<i32>()
    }

    pub(super) fn toggle_row(&mut self, c: &Canvas, r: RECT, title: &str, sub: &str, i: usize) {
        let hit = Hit::Set(TOGGLE, i as u8);
        let right = r.right - self.s(18);
        self.row_card(c, r, title, sub, right - self.s(44), self.glow(hit));
        self.toggle(c, right, (r.top + r.bottom) / 2, self.tog[i]);
        self.hits.push((r, hit));
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn button_row(&mut self, c: &Canvas, r: RECT, title: &str, sub: &str, label: &str, id: u8, main: bool) {
        let bw = c.text_width(tr(label), &self.fonts.semi) + self.s(32);
        let right = r.right - self.s(18);
        self.row_card(c, r, title, sub, right - bw, 0.0);
        let cy = (r.top + r.bottom) / 2;
        self.pill(c, rect(right - bw, cy - self.s(KNOB / 2), bw, self.s(KNOB)), "", label, Hit::Set(BUTTON, id), main);
    }

    pub(super) fn set_option(&mut self, key: u8, v: u8) {
        let i = v as usize;
        match key {
            WALL if i < scene::NAMES.len() => self.handle(Ev::Wallpaper(format!("tema:{i}"))),
            WALL if i == PLAIN_TILE => self.handle(Ev::Wallpaper(PLAIN.into())),
            WALL => self.modals.push(Modal::PickImage),
            ACCENT => {
                self.set.accent = i.min(THEMES.len() - 1);
                self.apply_mode();
            }
            UNWAKE if i < self.set.awake.len() => {
                self.set.awake.remove(i);
            }
            UNWAKE => {}
            DNSKEY => self.pick_dns(i),
            MODE => {
                self.set.mode = v;
                self.apply_mode();
            }
            SCALE => {
                self.set.scale = SCALES[i.min(4)];
                self.rescale();
            }
            SLEEP => self.set.sleep_secs = SLEEPS[i.min(3)],
            DISCARD => self.set.discard_min = DISCARDS[i.min(3)],
            arc::LAYOUT | arc::POSITION | arc::VISIBLE => self.arc_preference(key, i),
            SIDE => {
                (self.set.side_shut, self.set.side_slim) = (i == 0, i == 2);
                self.side_show(false);
            }
            LIMIT => self.set.mem_limit = LIMITS[i.min(3)],
            BURN => self.set.burn_min = BURNS[i.min(3)],
            LANG => {
                self.set.lang = lang::ORDER[i.min(lang::LANGS.len() - 1)];
                lang::set(self.set.lang);
                self.turn_around();
            }
            ENGINE => {
                self.set.engine = ENGINE_ORDER[i.min(ENGINES.len() - 1)];
                self.set.search_own.clear();
            }
            OWN_USE => {
                if let Some(u) = self.set.searches.get(i) {
                    self.set.search_own = u.clone();
                }
            }
            OWN_EDIT => self.handle(Ev::SearchEdit(i)),
            OWN_DROP if i < self.set.searches.len() => {
                if self.set.searches.remove(i) == self.set.search_own {
                    self.set.search_own.clear();
                }
            }
            OWN_DROP => {}
            KEY => self.open_keys(i.min(keys::ACTS.len() - 1)),
            TOGGLE => match i {
                0 => {
                    self.set.adblock = !self.set.adblock;
                    self.switch_blocker();
                }
                1 => self.set.bookmark_bar = !self.set.bookmark_bar,
                2 => self.set.restore = !self.set.restore,
                3 => self.set.live_wall = !self.set.live_wall,
                5 => self.side_turn(),
                8 => self.set.bar_home = !self.set.bar_home,
                9 => self.set.side_slim = !self.set.side_slim,
                10 => self.set.compact = !self.set.compact,
                11 => self.set.mark_icons = !self.set.mark_icons,
                12 => {
                    self.set.no_autoplay = !self.set.no_autoplay;
                    self.sync_still();
                }
                7 => {
                    self.set.https_first = !self.set.https_first;
                    crate::climb::ON.set(self.set.https_first);
                }
                6 => {
                    self.set.ram_cache = !self.set.ram_cache;
                    self.ask_engine();
                }
                13 => {
                    self.set.ask_dl = !self.set.ask_dl;
                    engine::ASK.set(self.set.ask_dl);
                }
                14 => {
                    self.set.no_gpu = !self.set.no_gpu;
                    self.ask_engine();
                }
                15 => {
                    self.set.web_dark = !self.set.web_dark;
                    self.apply_mode();
                }
                16 => self.set.plain_icons = !self.set.plain_icons,
                17 => self.set.no_notes = !self.set.no_notes,
                18 => self.set.no_complete = !self.set.no_complete,
                19 => {
                    self.set.warn_sites = !self.set.warn_sites;
                    self.sync_warn();
                }
                20 => self.set.dl_sidebar_default = !self.set.dl_sidebar_default,
                21 => {
                    self.set.torrent_links = !self.set.torrent_links;
                    engine::TORRENT_LINKS.set(self.set.torrent_links);
                }
                22 => self.set.open_new_downloads = !self.set.open_new_downloads,
                4 => self.set.updates = !self.set.updates,
                _ => {}
            },
            _ => match i {
                0 => self.modals.push(Modal::ConfirmClearHistory),
                1 => self.modals.push(Modal::ConfirmClearData),
                2 => self.open_page(Page::Memory),
                3 => {
                    #[cfg(windows)]
                    let _ = std::process::Command::new("explorer.exe").arg(&self.dir).spawn();
                    #[cfg(not(windows))]
                    crate::shell::open(&self.dir.to_string_lossy());
                }
                4 => self.command(Cmd::Burn),
                6 => self.intro_start(),
                7 => self.restart_engine(),
                8 => {
                    if let Err(e) = crate::shell::ask_default() {
                        self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Pengaturan Windows tidak bisa dibuka."))));
                    }
                }
                9 => self.modals.push(Modal::ImportMenu),
                15 => self.modals.push(Modal::ImportPass),
                11 => self.modals.push(Modal::ToolMenu),
                12 => self.modals.push(Modal::HomeMenu),
                13 => self.open_name(AWAKE_NEW, ""),
                16 => {
                    self.search_for = None;
                    self.open_name(SEARCH_NEW, "");
                }
                14 => self.modals.push(Modal::DownloadDir),
                10 => self.modals.push(Modal::ExportMarks),
                5 => self.handle(Ev::Douse),
                23 => self.modals.push(Modal::ExportData),
                21 => self.modals.push(Modal::ImportData),
                22 => self.modals.push(Modal::ProfileMenu),
                20 => self.open_new(carbon::METHOD),
                18 => self.walls_all = !self.walls_all,
                19 => self.modals.push(Modal::PickImage),
                17 => {
                    self.set.keys.clear();
                    keys::set(&[]);
                    self.save_settings();
                }
                _ => {}
            },
        }
        if key != BUTTON {
            self.save_settings();
        }
    }

    /// Offer to restart the engine when it still runs with the old settings.
    fn ask_engine(&mut self) {
        if self.env.is_some() && self.engine_differs() {
            self.modals.push(Modal::AskEngineRestart);
        }
    }

    // ---- history, bookmarks, memory ----

    fn paint_list(&mut self, buf: &Surface) {
        let c = Canvas::new(&buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        c.fill(&area, k.page);
        let page = self.tabs[self.active].page;
        let w = s(860).min(area.right - s(40));
        let x = (area.right - w) / 2;
        let rh = s(LINE_ROW);
        let marks = if page == Page::Bookmarks { self.mark_rows() } else { Vec::new() };
        let n = if page == Page::Bookmarks { marks.len() } else { self.row_count() };
        self.last_row.set((i32::MIN, 0));
        let finding = page == Page::Bookmarks && !self.seek.trim().is_empty();
        let pin = if self.seek_shown() { s(42) } else { 0 };
        let from = self.hits.len();
        self.scroll_max = (pin + s(14 + BELOW + 20) + n as i32 * rh - (area.bottom - area.top)).max(0);
        let y0 = area.top + pin + s(14) - self.scroll;
        let hero = rect(x, y0, w, s(HERO));
        let (orb, sub) = match page {
            Page::Bookmarks if finding => (Orb::Beacon, trf("{} bookmark cocok", &[&n])),
            Page::History => (Orb::Trails, trf("{} kunjungan tersimpan di komputer ini", &[&n])),
            Page::Bookmarks if self.open_dir().is_empty() => (Orb::Beacon, trf("{} situs tersimpan", &[&self.marks.len()])),
            Page::Bookmarks => (Orb::Beacon, trf("{} situs tersimpan", &[&(n - 1)])),
            _ => (Orb::Phases, trf("Total {} MB  ·  diperbarui otomatis", &[&self.mem_total()])),
        };
        let head = match page {
            Page::Bookmarks if !finding && !self.open_dir().is_empty() => self.open_dir().to_string(),
            _ => tr(page.info().map_or("", |p| p.2)).to_string(),
        };
        let button = match page {
            Page::History if n > 0 => tr("Hapus semua"),
            Page::Bookmarks => tr("Tambah"),
            _ => "",
        };
        let bw = if button.is_empty() { 0 } else { c.text_width(button, &self.fonts.semi) + s(62) };
        let none = match page {
            _ if n > 0 => "",
            Page::History => tr("Belum ada riwayat"),
            _ if finding => tr("Tidak ada bookmark dengan judul atau alamat itu"),
            _ => tr("Belum ada bookmark. Klik bintang di kotak alamat untuk menambah."),
        };
        self.hero(&c, buf, hero, &head, &sub, bw, orb, none);
        if page == Page::History && n > 0 {
            self.pill(&c, rect(hero.right - s(16) - bw, y0 + s((HERO - KNOB) / 2), bw, s(KNOB)), "\u{E74D}", "Hapus semua", Hit::ClearHistory, false);
        } else if page == Page::Bookmarks {
            self.pill(&c, rect(hero.right - s(16) - bw, y0 + s((HERO - KNOB) / 2), bw, s(KNOB)), "\u{E710}", "Tambah", Hit::AddMark, false);
        }
        let y1 = y0 + s(BELOW);
        if page == Page::Memory {
            return self.paint_sites(&c, y1, x, w);
        }
        let first = ((area.top - y1) / rh).max(0) as usize;
        for i in first..n {
            let y = y1 + i as i32 * rh;
            if y > area.bottom {
                break;
            }
            let (title, sub, right, del) = self.row(i, &marks);
            let r = rect(x, y, w, rh);
            let g = self.glow(Hit::Row(i)).max(self.glow(Hit::RowDel(i)));
            self.flat_row(&c, &r, g);
            self.hits.push((r, Hit::Row(i)));
            let cy = (r.top + r.bottom) / 2;
            let mut end = r.right - s(18);
            let mut l = x + s(18);
            match marks.get(i) {
                Some(e) => self.mark_badge(&c, *e, l, cy - s(9), s(18)),
                None => self.badge(&c, &sub, &title, l, cy - s(9), s(18), self.logo(host_of(&sub)).as_ref()),
            }
            l += s(30);
            if del {
                let d = rect(end - s(26), cy - s(13), s(26), s(26));
                let v = self.glow(Hit::RowDel(i));
                if v > 0.0 {
                    c.round(&d, s(8), ((v * 255.0) as u32) << 24 | 0xe0263c);
                }
                if g > 0.0 {
                    c.text("\u{E74D}", &d, &self.fonts.icon, lerp(k.dim, 0xffffff, v), CENTER);
                }
                self.hits.push((d, Hit::RowDel(i)));
                end -= s(34);
            }
            if !right.is_empty() {
                let tw = c.text_width(&right, &self.fonts.small) + s(4);
                c.text(&right, &RECT { left: end - tw, right: end, ..r }, &self.fonts.small, k.dim, RIGHT);
                end -= tw + s(12);
            }
            // The address has its own column.
            let (name, address) = if title.is_empty() { (&sub, "") } else { (&title, sub.as_str()) };
            let mid = if address.is_empty() { end } else { l + (x + w - l) * 9 / 20 };
            c.text(name, &RECT { left: l, right: mid.min(end), ..r }, &self.fonts.ui, k.text, LEFT);
            if !address.is_empty() && mid + s(16) < end {
                c.text(short(address), &RECT { left: mid + s(16), right: end, ..r }, &self.fonts.small, k.dim, LEFT);
            }
        }
        if pin > 0 {
            self.paint_seek(&c, from, "Cari bookmark");
        }
    }

    /// The memory page: every site with its share, and whether its tabs are asleep.
    fn paint_sites(&mut self, c: &Canvas, y1: i32, x: i32, w: i32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (area, (ga, gb), rh) = (self.content, self.grad(), s(LINE_ROW));
        let sites = self.mem_sites();
        let max = sites.iter().map(|m| m.bytes).max().unwrap_or(1).max(1);
        for (i, m) in sites.iter().enumerate() {
            let r = rect(x, y1 + i as i32 * rh, w, rh);
            if r.top > area.bottom {
                break;
            }
            if r.bottom < area.top {
                continue;
            }
            let (cy, end, shared) = ((r.top + r.bottom) / 2, r.right - s(18), m.url.is_empty());
            let asleep = !shared && m.asleep == m.tabs;
            self.flat_row(c, &r, if shared { 0.0 } else { self.glow(Hit::Row(i)) });
            let host = host_of(&m.url);
            let (title, sub) = if shared {
                c.text("\u{E950}", &rect(x + s(18), r.top, s(18), rh), &self.fonts.icon, self.ac(), CENTER);
                let own = self.mem.first().map_or(0.0, |m| m.bytes as f64 / 1048576.0);
                (tr("Dipakai bersama semua tab"), trf("Aplikasi Gennium {} MB, sisanya mesin web", &[&format!("{own:.1}")]))
            } else {
                self.hits.push((r, Hit::Row(i)));
                self.badge(c, &m.url, host, x + s(18), cy - s(9), s(18), self.logo(host).as_ref());
                let state = match () {
                    _ if m.tabs > 1 => trf("{} tab, {} tidur", &[&m.tabs, &m.asleep]),
                    _ if asleep => tr("Tidur").to_string(),
                    _ if m.always => tr("Selalu terjaga").to_string(),
                    _ => tr("Terjaga").to_string(),
                };
                (host, state)
            };
            let full = s(180).min(w / 4);
            let bar = rect(end - s(78) - full, cy - s(3), full, s(6));
            // WebKitGTK does not say which process belongs to which tab.
            if shared || !cfg!(target_os = "linux") {
                c.round(&bar, s(3), op(k.hover));
                if m.bytes > 0 {
                    c.round2(&RECT { right: bar.left + ((full as u64 * m.bytes / max) as i32).max(s(6)), ..bar }, s(3), ga, gb);
                }
                c.text(&format!("{:.0} MB", m.bytes as f64 / 1048576.0), &rect(end - s(78), r.top, s(78), r.bottom - r.top), &self.fonts.semi, if asleep { k.dim } else { k.text }, RIGHT);
            }
            // What the tabs are doing has its own column.
            let (l, right) = (x + s(48), bar.left - s(12));
            let mid = l + (right - l) * 2 / 5;
            c.text(title, &RECT { left: l, right: mid, ..r }, &self.fonts.ui, if asleep { k.dim } else { k.text }, LEFT);
            // The same moon as on a tab that is asleep.
            let mut from = mid + s(12);
            if m.asleep > 0 && !shared {
                c.outline(&[mark::crescent(((from + s(6)) as f32, cy as f32), dpi as f32 / 96.0 * 4.6)], op(self.ac()));
                from += s(16);
            }
            c.text(&sub, &RECT { left: from, right, ..r }, &self.fonts.small, k.dim, LEFT);
        }
    }

    pub fn paint_suggest(&self, dc: HDC) {
        if self.newtab_dialog {
            self.paint_newtab_dialog(dc);
            return;
        }
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.popup, &mut r) };
        let buf = Surface::new(dc, r.right, r.bottom);
        let k = self.col();
        let c = Canvas::new(&buf);
        c.fill(&r, k.field);
        let h = self.s(SUGG_ROW);
        for (i, b) in self.sugg.iter().enumerate() {
            let y = i as i32 * h;
            if i as i32 == self.sugg_sel {
                c.round(&rect(self.s(4), y + self.s(1), r.right - self.s(8), h - self.s(2)), self.s(8), op(k.hover));
            }
            self.badge(&c, &b.url, &b.title, self.s(12), y + (h - self.s(16)) / 2, self.s(16), self.logo(host_of(&b.url)).as_ref());
            let x = self.s(38);
            let w = r.right - x - self.s(10);
            let tw = (c.text_width(&b.title, &self.fonts.ui) + self.s(4)).min(w * 3 / 5);
            c.text(&b.title, &rect(x, y, tw, h), &self.fonts.ui, k.text, LEFT);
            c.text(short(&b.url), &rect(x + tw + self.s(10), y, w - tw - self.s(10), h), &self.fonts.small, k.dim, LEFT);
        }
        buf.copy_to(dc, 0, 0);
    }

    fn paint_newtab_dialog(&self, dc: HDC) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.popup, &mut r) };
        if r.right <= 0 || r.bottom <= 0 { return; }
        let buf = Surface::new(dc, r.right, r.bottom);
        let c = Canvas::new(&buf);
        let k = self.col();
        let s = |v: i32| v * self.dpi / 96;
        // Use the active theme's card surface so this popup reads as a floating palette, not a black page.
        c.fill(&r, k.field);
        let outline = rect(s(1), s(1), r.right - s(2), r.bottom - s(2));
        c.round(&outline, s(super::NEWTAB_RADIUS), op(k.field));
        c.ring(&outline, s(super::NEWTAB_RADIUS), s(1), op(k.hover), op(k.hover));

        let inset = s(super::NEWTAB_SIDE_INSET);
        let field = rect(inset, s(super::NEWTAB_INPUT_TOP), (r.right - inset * 2).max(0), s(super::NEWTAB_INPUT_HEIGHT));
        c.round(&field, s(18), op(k.field));
        c.ring(&field, s(18), s(1), op(k.hover), op(k.hover));
        c.text("\u{E721}", &rect(field.left + s(14), field.top, s(30), field.bottom - field.top), &self.fonts.icon, k.dim, CENTER);
        let provider = self.newtab_provider();
        let pw = self.newtab_provider_width();
        let badge = rect(field.right - pw - s(8), field.top + s(8), pw, s(36));
        c.round(&badge, s(18), op(k.bar));
        let engine_url = self.set.search_base();
        let engine_icon = self.logo(host_of(engine_url));
        self.badge(&c, engine_url, &provider, badge.left + s(8), badge.top + s(10), s(16), engine_icon.as_ref());
        c.text(&provider, &rect(badge.left + s(30), badge.top, badge.right - badge.left - s(56), badge.bottom - badge.top), &self.fonts.small, k.dim, LEFT);
        c.text("\u{E70D}", &rect(badge.right - s(24), badge.top, s(18), badge.bottom - badge.top), &self.fonts.icon, k.dim, CENTER);

        let row_h = s(super::NEWTAB_ROW_HEIGHT);
        let left = s(super::NEWTAB_SIDE_INSET);
        let row_w = r.right - s(super::NEWTAB_SIDE_INSET * 2);
        let slots = self.newtab_visible_rows(r.bottom).max(1);
        let mut shown = 1usize;
        let mut y = s(super::NEWTAB_LIST_TOP);
        let action = rect(left, y, row_w, row_h);
        if self.sugg_sel <= 0 { c.round(&action, s(12), op(k.hover)); }
        c.text("\u{E721}", &rect(action.left + s(14), action.top, s(28), action.bottom - action.top), &self.fonts.icon, k.text, CENTER);
        let query = self.edit_text();
        let label = if query.trim().is_empty() { "Search the web".to_string() } else { query.clone() };
        let rhs_width = s(160).min(row_w / 2);
        let action_end = action.right - rhs_width;
        c.text(&label, &rect(action.left + s(48), action.top, (action_end - action.left - s(48)).max(0), row_h), &self.fonts.ui, k.text, LEFT);
        c.text(&format!("Search {}  \u{2192}", provider), &rect(action_end, action.top, rhs_width - s(12), row_h), &self.fonts.small, k.dim, RIGHT);
        y += row_h;

        if shown < slots {
          if let Some(url) = &self.newtab_clip {
            let row = rect(left, y, row_w, row_h);
            if self.sugg_sel == 1 { c.round(&row, s(10), op(k.hover)); }
            c.text("\u{E72A}", &rect(row.left + s(12), row.top, s(28), row.bottom - row.top), &self.fonts.icon, self.ac(), CENTER);
            c.text("Open copied link", &rect(row.left + s(48), row.top, s(180), row_h), &self.fonts.ui, k.text, LEFT);
            c.text(&short(url), &rect(row.left + s(230), row.top, row.right - row.left - s(246), row_h), &self.fonts.small, k.dim, LEFT);
            y += row_h;
            shown += 1;
          }
        }
        for (i, item) in self.newtab_visits.iter().take(3).take(slots.saturating_sub(shown)).enumerate() {
            let row = rect(left, y, row_w, row_h);
            let index = 1 + i32::from(self.newtab_clip.is_some()) + i as i32;
            if self.sugg_sel == index { c.round(&row, s(10), op(k.hover)); }
            self.badge(&c, &item.url, &item.title, row.left + s(14), row.top + (row_h - s(20)) / 2, s(20), self.logo(host_of(&item.url)).as_ref());
            let title_w = (c.text_width(&item.title, &self.fonts.ui) + s(8)).min(row_w * 2 / 3);
            c.text(&item.title, &rect(row.left + s(48), row.top, title_w, row_h), &self.fonts.ui, k.text, LEFT);
            c.text(short(&item.url), &rect(row.left + s(48) + title_w + s(8), row.top, row_w - title_w - s(68), row_h), &self.fonts.small, k.dim, LEFT);
            y += row_h;
            shown += 1;
        }
        for (i, item) in self.sugg.iter().take(5).take(slots.saturating_sub(shown)).enumerate() {
            let row = rect(left, y, row_w, row_h);
            let index = 1 + i32::from(self.newtab_clip.is_some()) + self.newtab_visits.len() as i32 + i as i32;
            if self.sugg_sel == index { c.round(&row, s(10), op(k.hover)); }
            c.text("\u{E721}", &rect(row.left + s(12), row.top, s(28), row_h), &self.fonts.icon, k.dim, CENTER);
            c.text(&item.title, &rect(row.left + s(48), row.top, row_w - s(60), row_h), &self.fonts.ui, k.text, LEFT);
            y += row_h;
        }

        let footer_y = y + s(8);
        let open = rect(left, footer_y, s(190), s(40));
        c.ring(&open, s(20), s(1), op(k.hover), op(k.hover));
        c.text("\u{E8A7}  Open a tab or file", &open, &self.fonts.small, k.dim, CENTER);
        let go = rect(r.right - s(super::NEWTAB_SIDE_INSET) - s(108), footer_y, s(108), s(40));
        c.round(&go, s(20), op(k.text));
        c.text("Go  \u{21B5}", &go, &self.fonts.small, k.page, CENTER);

        buf.copy_to(dc, 0, 0);
    }

    pub fn paint_engine_picker(&self, dc: HDC) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.engine_picker_window(), &mut r) };
        if r.right <= 0 || r.bottom <= 0 { return; }
        let buf = Surface::new(dc, r.right, r.bottom);
        let c = Canvas::new(&buf);
        let k = self.col();
        let s = |v: i32| v * self.dpi / 96;
        c.fill(&r, k.bar);
        let card = rect(0, 0, r.right, r.bottom);
        c.round(&card, s(12), op(k.bar));
        c.ring(&card, s(12), s(1), op(k.hover), op(k.hover));

        let current = self.active_newtab_engine();
        let first = self.engine_picker_scroll.min(self.newtab_engine_count().saturating_sub(super::NEWTAB_ENGINE_VISIBLE));
        let row_h = s(super::NEWTAB_ENGINE_ROW_HEIGHT);
        for line in 0..super::NEWTAB_ENGINE_VISIBLE {
            let index = first + line;
            if index >= self.newtab_engine_count() { break; }
            let row = rect(s(5), s(super::NEWTAB_ENGINE_POPUP_PAD as i32 + line as i32 * super::NEWTAB_ENGINE_ROW_HEIGHT), r.right - s(10), row_h);
            if index == current || self.engine_picker_sel == Some(index) || self.engine_picker_hover == Some(index) {
                c.round(&row, s(7), op(if self.engine_picker_hover == Some(index) && index != current { k.field } else { k.hover }));
            }
            let (name, url) = if index < store::ENGINE_ORDER.len() {
                let (_, template) = store::ENGINES[store::ENGINE_ORDER[index]];
                (store::ENGINES[store::ENGINE_ORDER[index]].0.to_string(), template.to_string())
            } else {
                let url = self.set.searches[index - store::ENGINE_ORDER.len()].clone();
                (host_of(&url).trim_start_matches("www.").to_string(), url)
            };
            let host = host_of(&url);
            let icon = self.logo(host);
            self.badge(&c, &url, &name, row.left + s(10), row.top + (row_h - s(16)) / 2, s(16), icon.as_ref());
            c.text(&name, &rect(row.left + s(36), row.top, row.right - row.left - s(56), row.bottom - row.top), &self.fonts.ui, k.text, LEFT);
            if index == current {
                let dot = rect(row.right - s(16), (row.top + row.bottom - s(6)) / 2, s(6), s(6));
                c.round(&dot, s(3), op(self.ac()));
            }
        }
        let total = self.newtab_engine_count();
        if total > super::NEWTAB_ENGINE_VISIBLE {
            let track = rect(r.right - s(5), s(8), s(2), r.bottom - s(16));
            c.round(&track, s(1), op(k.hover));
            let thumb_h = ((track.bottom - track.top) * super::NEWTAB_ENGINE_VISIBLE as i32 / total as i32).max(s(18));
            let max_scroll = total - super::NEWTAB_ENGINE_VISIBLE;
            let thumb_y = track.top + (track.bottom - track.top - thumb_h) * first as i32 / max_scroll as i32;
            c.round(&rect(track.left, thumb_y, track.right - track.left, thumb_h), s(1), op(k.text));
        }
        buf.copy_to(dc, 0, 0);
    }

    // ---- menus and dialogs ----

    /// Turn menu and dialog requests into our own windows; the rest goes back to the queue.
    pub(super) fn flush_modals(&mut self) {
        for m in std::mem::take(&mut self.modals) {
            let item = |glyph, text: &str, key: &str, ev| Item { look: Look::Row, glyph, text: tr(text).into(), key: key.into(), on: false, ev };
            // The shortcut shown is the one in use; `key` is for commands without a changeable one.
            let cmd = |glyph, text: &str, key: &str, c| {
                let own = keys::text(c);
                item(glyph, text, if own.is_empty() { key } else { &own }, Some(Ev::Cmd(c)))
            };
            let sep = || Item { look: Look::Row, glyph: "", text: String::new(), key: String::new(), on: false, ev: None };
            match m {
                Modal::MainMenu => {
                    let t = &self.tabs[self.active];
                    let zoom = t.view.as_ref().filter(|_| t.page == Page::Web).map(|v| v.zoom_now());
                    let slim = |glyph, text: &str, c| Item { look: Look::Slim, ..cmd(glyph, text, "", c) };
                    let half = |glyph, text: &str, c| Item { look: Look::Half, ..cmd(glyph, text, "", c) };
                    let step = |glyph, text: &str, c| Item { look: Look::Zoom, ev: zoom.map(|_| Ev::Cmd(c)), ..item(glyph, text, "", None) };
                    let foot = |glyph, text: &str, ev| Item { look: Look::Foot, ..item(glyph, text, "", Some(ev)) };
                    let mut v = vec![
                        slim("\u{E710}", "Tab baru", Cmd::NewTab),
                        slim("\u{E727}", "Jendela privat", Cmd::Private),
                        slim("\u{ECAD}", "Tab Meteor", Cmd::Burn),
                        slim("\u{E7A7}", "Buka lagi tab tertutup", Cmd::Reopen),
                        sep(),
                        step("\u{E738}", "", Cmd::ZoomOut),
                        step("", &format!("{:.0}%", zoom.unwrap_or(1.0) * 100.0), Cmd::ZoomReset),
                        step("\u{E710}", "", Cmd::ZoomIn),
                        Item { look: Look::Zoom, ..item("\u{E740}", "", "", Some(Ev::Cmd(Cmd::Fullscreen))) },
                        half("\u{F2B7}", if t.translated { "Tampilkan halaman asli" } else { "Terjemahkan" }, Cmd::Translate),
                        half("\u{E736}", "Mode Baca", Cmd::Reader),
                        #[cfg(not(target_os = "linux"))]
                        half("\u{E8A7}", "Jendela kecil", Cmd::Pip),
                        #[cfg(target_os = "linux")]
                        half("\u{E721}", "Cari di halaman", Cmd::Find),
                        half("\u{E714}", "Unduh media", Cmd::Media),
                        half("\u{E74E}", "Simpan", Cmd::SavePage),
                        Item { key: "Ctrl+P".into(), ..half("\u{E749}", "Cetak", Cmd::Print) },
                        sep(),
                        half("\u{E81C}", "Riwayat", Cmd::History),
                        half("\u{E734}", "Bookmark", Cmd::Bookmarks),
                        half("\u{E896}", "Unduhan", Cmd::Downloads),
                        half("\u{EA86}", "Ekstensi", Cmd::Extensions),
                        foot("\u{ECAD}", &format!("{} MB", self.mem_total()), Ev::Cmd(Cmd::Memory)),
                        foot("\u{E771}", "Tema", Ev::Section(LOOK)),
                        foot("\u{E77B}", "Profil", Ev::ProfileMenu),
                        foot("\u{E713}", "Pengaturan", Ev::Cmd(Cmd::Settings)),
                        foot("\u{E7E8}", "Keluar", Ev::Cmd(Cmd::Quit)),
                    ];
                    self.widen(&mut v, 318);
                    self.open_menu(v, 318, 1, Some(Hit::Menu));
                }
                Modal::ProfileMenu => {
                    let cur = self.current_profile();
                    let row = |name: String, on: bool, ev| Item { look: Look::Row, glyph: "\u{E77B}", text: name, key: String::new(), on, ev: Some(ev) };
                    let mut v = vec![
                        Item { look: Look::Banner, ..item("", "Profil", "", None) },
                        row(tr("Utama").to_string(), cur == "default", Ev::SwitchProfile("default".into())),
                    ];
                    for p in crate::store::profiles() {
                        let on = cur == p;
                        v.push(row(p.clone(), on, Ev::SwitchProfile(p)));
                    }
                    v.push(sep());
                    v.push(item("\u{E710}", "Profil baru…", "", Some(Ev::NewProfile)));
                    // Below its button in the settings; from the main menu, where that menu was.
                    let anchor = if self.set.arc.enabled && self.hover == Some(Hit::Arc(arc::Action::Spaces)) {
                        Hit::Arc(arc::Action::Spaces)
                    } else { Hit::Set(BUTTON, 22) };
                    self.open_menu(v, 260, 9, Some(anchor));
                }
                Modal::Meter => {
                    let n = self.sleepable();
                    let limit = if self.set.mem_limit == 0 { tr("tanpa batas").to_string() } else { trf("batas {} MB", &[&self.set.mem_limit]) };
                    let v = vec![
                        Item { look: Look::Gauge, ..item("", &trf("{} MB terpakai, {}", &[&self.mem_total(), &limit]), "", None) },
                        sep(),
                        item("\u{E708}", &if n > 0 { trf("Padamkan {} tab lain", &[&n]) } else { "Padamkan tab lain".into() }, "", Some(Ev::Douse)),
                        cmd("\u{E950}", "Rincian memori", "", Cmd::Memory),
                        item("\u{E713}", "Atur batas memori", "", Some(Ev::Section(SPEED))),
                    ];
                    self.open_menu(v, 280, 2, Some(Hit::Meter));
                }
                Modal::Carbon => {
                    let (g, bytes, joules) = self.carbon.today();
                    let mut v = vec![
                        item("", &trf("{} CO₂e hari ini, dari {} data", &[&carbon::weight(g), &super::dl::size(bytes as f64)]), "", None),
                        item("", &trf("{} CO₂e dalam 30 hari terakhir", &[&carbon::weight(self.carbon.month())]), "", None),
                    ];
                    if joules > 0.0 {
                        v.push(item("", &trf("Listrik prosesor hari ini {}", &[&carbon::power(joules)]), "", None));
                    }
                    v.extend([sep(), item("\u{E946}", "Cara menghitung", "", Some(Ev::Section(SPEED)))]);
                    self.open_menu(v, 320, 21, Some(Hit::Carbon));
                }
                Modal::Site(id, may) if self.set.arc.enabled => self.arc_panel(id, &may),
                Modal::Site(id, may) => {
                    let Some(t) = self.index(id).map(|i| &self.tabs[i]) else { continue };
                    let (safe, url) = (t.url.starts_with("https://"), t.url.clone());
                    let line = if safe { "Koneksi terenkripsi" } else { "Koneksi tidak terenkripsi" };
                    let n = t.view.as_ref().map_or(0, |v| v.stopped());
                    let bare = t.view.as_ref().filter(|_| safe).and_then(|v| v.without());
                    let mut v = vec![Item { look: Look::Site, on: safe, key: tr(line).into(), ..item(if safe { "\u{E72E}" } else { "\u{E7BA}" }, host_of(&url), "", None) }];
                    if !safe {
                        v.push(Item { look: Look::Info, ..item("\u{E8D7}", "Jangan mengisi kata sandi di sini", "", None) });
                    }
                    v.push(sep());
                    let ads = if self.set.adblock { blocked(n) } else { tr("Pemblokir iklan mati").into() };
                    v.push(item("\u{EA18}", &ads, "", Some(Ev::Section(PRIVACY))));
                    v.push(sep());
                    let mut line = |glyph, name, how: May, ev| {
                        let word = tr(match how { May::Ask => "Bertanya dulu", May::Yes => "Diizinkan", May::No => "Ditolak", May::Live => "Sedang dipakai" });
                        let one = item(glyph, name, word, (how != May::Ask).then_some(ev));
                        v.push(if how == May::Ask { Item { look: Look::Info, ..one } } else { one });
                    };
                    for (i, (how, (glyph, name))) in may.into_iter().zip([("\u{E722}", "Kamera"), ("\u{E720}", "Mikrofon"), ("\u{E707}", "Lokasi")]).enumerate() {
                        line(glyph, name, how, Ev::Revoke(id, i));
                    }
                    if let Some(o) = crate::note::origin(&url).map(String::from) {
                        let how = if self.set.notes.contains(&o) { May::Yes } else { May::Ask };
                        line("\u{EA8F}", "Notifikasi", how, Ev::NoteForget(o));
                    }
                    // For a site that answers with encryption, but not with what it shows without.
                    if let Some(u) = bare {
                        v.extend([sep(), item("\u{E7BA}", "Buka tanpa enkripsi", "", Some(Ev::Bare(id, u)))]);
                    }
                    self.open_menu(v, 330, SITE_TAG, Some(Hit::Lock));
                }
                Modal::PageMenu(id, m) => {
                    let v = self.page_menu(id, m.ask, m.items, m.at, &m.link, &m.text);
                    self.pop_closed = None;
                    self.menu_at = Some(m.at);
                    self.open_menu(v, 310, 9, None);
                }
                Modal::TabMenu(id, muted) => {
                    let mut v = vec![
                        item("\u{E8C8}", "Duplikat tab", "", Some(Ev::Duplicate(id))),
                        item(if muted { "\u{E767}" } else { "\u{E74F}" }, if muted { "Bunyikan tab" } else { "Bisukan tab" }, "", Some(Ev::Mute(id))),
                    ];
                    if self.index(id).is_some_and(|i| self.tabs[i].burn.is_some()) {
                        v.push(item("\u{ECAD}", "Isi ulang waktu terbakar", "", Some(Ev::Refuel(id))));
                    }
                    if self.set.arc.enabled { self.arc_tab_menu(&mut v, id); }
                    let side = if self.set.side_tabs { "Tab mendatar" } else { "Tab vertikal" };
                    v.push(cmd("\u{E8FD}", side, "", Cmd::SideTabs));
                    if !self.set.arc.enabled {
                        v.push(item("\u{E8FD}", "Arc Style", "", Some(Ev::UseArcStyle)));
                    }
                    let pinned = self.index(id).is_some_and(|i| self.tabs[i].pinned);
                    v.push(item(if pinned { "\u{E77A}" } else { "\u{E718}" }, if pinned { "Lepas sematan" } else { "Sematkan tab" }, "", Some(Ev::Pin(id))));
                    // Meteor tabs and private windows must not leave site names in the settings.
                    let site = self.index(id).map(|i| &self.tabs[i]).filter(|t| t.page == Page::Web && t.burn.is_none() && !self.private);
                    if let Some(u) = site.map(|t| t.url.clone()).filter(|u| store::site_of(u).is_some()) {
                        v.push(Item { on: store::on_site(&self.set.awake, &u), ..item("\u{E706}", "Jangan tidurkan situs ini", "", Some(Ev::Awake(u))) });
                    }
                    let site = self.index(id).and_then(|i| crate::note::origin(&self.tabs[i].url)).map(String::from);
                    if let Some(o) = site.filter(|o| self.set.notes.contains(o)) {
                        v.push(Item { on: true, ..item("\u{EA8F}", "Notifikasi situs ini", "", Some(Ev::NoteForget(o))) });
                    }
                    v.push(item("\u{E790}", "Grup warna", "", Some(Ev::GroupMenu(id))));
                    v.push(sep());
                    v.push(item("\u{E711}", "Tutup tab", &keys::text(Cmd::CloseTab), Some(Ev::CloseTab(id))));
                    v.push(item("\u{E8BB}", "Tutup tab lainnya", "", Some(Ev::CloseOthers(id))));
                    for after in [false, true] {
                        if !self.set.arc.enabled && !self.beside(id, after).is_empty() {
                            // In a right-to-left window the next tab is on the left.
                            let text = match (self.set.side_tabs, after != lang::rtl()) {
                                (true, _) if after => "Tutup tab di bawahnya",
                                (true, _) => "Tutup tab di atasnya",
                                (_, true) => "Tutup tab di sebelah kanan",
                                (_, false) => "Tutup tab di sebelah kiri",
                            };
                            v.push(item("\u{E8BB}", text, "", Some(Ev::CloseSide(id, after))));
                        }
                    }
                    if !self.closed.is_empty() {
                        v.push(sep());
                        v.push(cmd("\u{E7A7}", "Buka lagi tab tertutup", "Ctrl+Shift+T", Cmd::Reopen));
                    }
                    self.open_menu(v, 300, 3, None);
                }
                Modal::GroupMenu(id) => {
                    let cur = self.index(id).map_or(0, |i| self.tabs[i].group);
                    let mut v = vec![item("\u{E710}", "Grup baru", "", Some(Ev::NewGroup(id)))];
                    for (gi, grp) in self.groups.iter().enumerate() {
                        let gid = gi as u8 + 1;
                        v.push(Item { look: Look::Row, glyph: "\u{EA3B}", text: grp.name.clone(), key: String::new(), on: cur == gid, ev: Some(Ev::Group(id, gid)) });
                    }
                    if cur != 0 {
                        let collapsed = self.groups.get(cur as usize - 1).is_some_and(|g| g.collapsed);
                        let color = self.groups.get(cur as usize - 1).map_or(0, |g| g.color);
                        v.push(sep());
                        v.push(item("\u{E8AC}", "Ganti nama grup", "", Some(Ev::RenameGroup(cur))));
                        v.push(item(if collapsed { "\u{E710}" } else { "\u{E738}" }, if collapsed { "Buka grup" } else { "Lipat grup" }, "", Some(Ev::Collapse(cur))));
                        for (n, name) in ["Merah", "Oranye", "Kuning", "Hijau", "Biru", "Ungu"].iter().enumerate() {
                            let c = n as u8 + 1;
                            v.push(Item { look: Look::Row, glyph: "\u{EA3B}", text: tr(name).to_string(), key: String::new(), on: color == c, ev: Some(Ev::Recolor(cur, c)) });
                        }
                        v.push(sep());
                        v.push(item("\u{E711}", "Keluarkan dari grup", "", Some(Ev::Group(id, 0))));
                    }
                    self.open_menu(v, 240, 3, None);
                }
                Modal::MarkMenu(i) => {
                    let Some(b) = self.marks.get(i) else { continue };
                    let v = vec![
                        item("\u{E8A7}", "Buka di tab baru", "", Some(Ev::Go(b.url.clone()))),
                        item("\u{E8AC}", "Ganti nama", "", Some(Ev::MarkRename(i))),
                        item("\u{E8DE}", "Pindahkan ke folder", "", Some(Ev::MoveMenu(i))),
                        sep(),
                        item("\u{E74D}", "Hapus bookmark", "", Some(Ev::DelBookmark(i))),
                    ];
                    self.open_menu(v, 230, 4, None);
                }
                Modal::MoveMenu(i) => {
                    let Some(here) = self.marks.get(i).map(|m| m.folder.clone()) else { continue };
                    let mut names: Vec<&String> = self.marks.iter().map(|m| &m.folder).filter(|f| !f.is_empty()).collect();
                    names.sort();
                    names.dedup();
                    let row = |glyph, text: String, on, ev| Item { look: Look::Row, glyph, text, key: String::new(), on, ev: Some(ev) };
                    let mut v: Vec<Item> = names.into_iter().take(FOLDER_SHOW).map(|f| row("\u{E8B7}", f.clone(), *f == here, Ev::MoveMark(i, f.clone()))).collect();
                    if !v.is_empty() {
                        v.push(sep());
                    }
                    v.push(item("\u{E8F4}", "Folder baru…", "", Some(Ev::FolderNew(i))));
                    if !here.is_empty() {
                        v.push(item("\u{E711}", "Keluarkan dari folder", "", Some(Ev::MoveMark(i, String::new()))));
                    }
                    self.open_menu(v, 250, 9, None);
                }
                Modal::FolderList(i) => {
                    let Some(f) = self.marks.get(i).map(|m| m.folder.clone()) else { continue };
                    let all: Vec<&Bookmark> = self.marks.iter().filter(|m| m.folder == f).collect();
                    let row = |glyph, text: String, ev| Item { look: Look::Row, glyph, text, key: String::new(), on: false, ev: Some(ev) };
                    let mut v: Vec<Item> = all.iter().take(FOLDER_SHOW).map(|m| row("", m.title.clone(), Ev::OpenMark(m.url.clone()))).collect();
                    v.push(sep());
                    v.push(row("\u{E8B7}", trf("Lihat semua ({})", &[&all.len()]), Ev::MarkDir(f.clone())));
                    self.open_menu(v, 290, 10, Some(Hit::Folder(i)));
                }
                Modal::MoreMarks(n) => {
                    // As many as fit on the screen; the rest is on the Bookmarks page.
                    let room = (unsafe { GetSystemMetrics(SM_CYFULLSCREEN) } / self.s(ROW) - 4).clamp(5, 18) as usize;
                    let row = |glyph, text: String, ev| Item { look: Look::Row, glyph, text, key: String::new(), on: false, ev: Some(ev) };
                    let mut v: Vec<Item> = entries(&self.marks, "").into_iter().skip(n).take(room).filter_map(|e| match e {
                        Entry::Mark(i) => Some(row("", self.marks[i].title.clone(), Ev::OpenMark(self.marks[i].url.clone()))),
                        Entry::Folder(i, _) => Some(row("\u{E8B7}", self.marks[i].folder.clone(), Ev::MarkDir(self.marks[i].folder.clone()))),
                        Entry::Up => None,
                    }).collect();
                    v.push(sep());
                    v.push(cmd("\u{E734}", "Semua bookmark", "Ctrl+Shift+O", Cmd::Bookmarks));
                    self.open_menu(v, 260, 12, Some(Hit::MoreMarks(n)));
                }
                Modal::FolderMenu(i) => {
                    let Some(f) = self.marks.get(i).map(|m| m.folder.clone()) else { continue };
                    let v = vec![
                        item("\u{E8A7}", "Buka semua di tab baru", "", Some(Ev::FolderOpen(f.clone()))),
                        item("\u{E8AC}", "Ganti nama folder", "", Some(Ev::FolderRename(i))),
                        item("\u{E711}", "Keluarkan semua isinya", "", Some(Ev::FolderFree(f.clone()))),
                        sep(),
                        item("\u{E74D}", "Hapus folder dan isinya", "", Some(Ev::FolderAsk(f))),
                    ];
                    self.open_menu(v, 270, 11, None);
                }
                Modal::AskNotes(ask, o) => {
                    let host = o.split("://").nth(1).unwrap_or(&o).to_string();
                    self.open_ask(trf("Izinkan {} mengirim notifikasi Windows? Tabnya tidak akan ditidurkan supaya pesan tetap masuk.", &[&host]), "Izinkan", Some(Ev::NoteAllow(ask, o)), true)
                }
                Modal::NotesOff => self.open_ask("Notifikasi sedang dimatikan di Windows, jadi pesan dari situs belum akan muncul. Buka pengaturan Windows untuk menyalakannya?".into(), "Buka", Some(Ev::WinNotes), true),
                Modal::AskFolder(f) => {
                    let n = self.marks.iter().filter(|m| m.folder == f).count();
                    self.open_ask(trf("Hapus folder {} beserta {} bookmark di dalamnya? Tindakan ini tidak bisa dibatalkan.", &[&f, &n]), "Hapus", Some(Ev::FolderDel(f)), true)
                }
                Modal::WallMenu => {
                    let cur = self.set.wallpaper.clone();
                    let mut v: Vec<Item> = scene::NAMES
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            let w = format!("tema:{i}");
                            Item { look: Look::Row, glyph: "\u{E91B}", text: tr(n).to_string(), key: String::new(), on: cur == w, ev: Some(Ev::Wallpaper(w)) }
                        })
                        .collect();
                    v.push(Item { look: Look::Row, glyph: "\u{E91B}", text: tr("Polos").into(), key: String::new(), on: cur == PLAIN, ev: Some(Ev::Wallpaper(PLAIN.into())) });
                    v.push(sep());
                    v.push(Item { look: Look::Row, glyph: "\u{E8B9}", text: tr("Pilih gambar sendiri").into(), key: String::new(), on: cur.starts_with("file:"), ev: Some(Ev::PickImage) });
                    v.push(item("\u{E713}", "Pengaturan tampilan", "", Some(Ev::Section(LOOK))));
                    self.open_menu(v, 250, 5, Some(Hit::Wall));
                }
                Modal::ImportMenu => {
                    let mut v: Vec<Item> = crate::shell::sources().into_iter().map(|(n, f)| item("\u{E734}", &n, "", Some(Ev::Import(f)))).collect();
                    if !v.is_empty() {
                        v.push(sep());
                    }
                    v.push(item("\u{E8E5}", "Dari berkas HTML…", "", Some(Ev::ImportFile)));
                    self.open_menu(v, 260, 6, Some(Hit::Set(BUTTON, 9)));
                }
                Modal::RowMenu(i) => {
                    let page = self.tabs[self.active].page;
                    let url = match page {
                        Page::Bookmarks => self.marks.get(i).map(|b| b.url.clone()),
                        Page::History => {
                            let n = self.history.len();
                            n.checked_sub(1 + i).and_then(|k| self.history.get(k)).map(|v| v.url.clone())
                        }
                        _ => None,
                    };
                    let Some(url) = url else { continue };
                    let del = if page == Page::Bookmarks { Ev::DelBookmark(i) } else { Ev::DelHistory(i) };
                    let name = if page == Page::Bookmarks { "Hapus bookmark" } else { "Hapus dari riwayat" };
                    let v = vec![
                        item("\u{E8A7}", "Buka di tab baru", "", Some(Ev::Go(url))),
                        sep(),
                        item("\u{E74D}", name, "", Some(del)),
                    ];
                    self.open_menu(v, 240, 8, None);
                }
                Modal::DownloadsClearMenu => {
                    let v = vec![
                        item("\u{E74D}", "Remove history from list", "", Some(Ev::DlClear(0))),
                        item("\u{E8BB}", "Delete history files", "", Some(Ev::DlClear(1))),
                        sep(),
                        item("\u{E8B7}", "Open downloads folder", "", Some(Ev::DlClear(2))),
                    ];
                    self.open_menu(v, 250, 9, None);
                }
                Modal::TorrentAddMenu => {
                    let v = vec![
                        item("\u{E8E5}", "Open a .torrent file", "", Some(Ev::TorrentPick)),
                        item("\u{E77F}", "Add magnet link from clipboard", "", Some(Ev::TorrentClipboard)),
                    ];
                    self.open_menu(v, 270, 12, None);
                }
                Modal::ExtMenu => {
                    let mut v: Vec<Item> = self.ext_items().into_iter().map(|(id, name, on)| Item { look: Look::Row, glyph: "\u{EA86}", text: name, key: if on { "" } else { tr("Nonaktif") }.into(), on: false, ev: Some(Ev::Ext(ExtEv::Open(id))) }).collect();
                    v.push(sep());
                    v.push(item("\u{E8E5}", "Muat dari berkas .crx", "", Some(Ev::LoadCrx)));
                    v.push(item("\u{E8B7}", "Muat dari folder", "", Some(Ev::LoadFolder)));
                    v.push(cmd("\u{E713}", "Kelola ekstensi", "", Cmd::Extensions));
                    self.open_menu(v, 280, 7, Some(Hit::Ext(0, super::ext::PUZZLE)));
                }
                Modal::ToolMenu => {
                    let mut v = vec![item("", "Tombol di toolbar", "", None)];
                    v.extend(TOOLS.iter().enumerate().map(|(i, t)| Item { on: self.tool(i), ..item(t.0, t.1, "", Some(Ev::Tool(i as u8))) }));
                    v.push(sep());
                    v.push(item("\u{E7A7}", "Kembalikan bawaan", "", Some(Ev::Tool(TOOL_RESET))));
                    self.open_menu(v, 280, 14, None);
                }
                Modal::TabLayoutMenu => {
                    let mut v = vec![cmd("\u{E710}", "New Tab", "", Cmd::NewTab), sep()];
                    v.push(Item { on: !self.set.arc.enabled && !self.set.side_tabs, ..item("\u{E8FD}", "Horizontal Tabs", "", Some(Ev::TabLayout(false))) });
                    v.push(Item { on: !self.set.arc.enabled && self.set.side_tabs, ..item("\u{E8FD}", "Vertical Tabs", "", Some(Ev::TabLayout(true))) });
                    v.push(Item { on: self.set.arc.enabled, ..item("\u{E8FD}", "Arc Style", "", Some(Ev::UseArcStyle)) });
                    self.open_menu(v, 240, 73, None);
                }
                Modal::HomeMenu => {
                    let mut v = vec![item("", "Yang tampil di halaman awal", "", None)];
                    v.extend(HOMES.iter().enumerate().map(|(i, t)| Item { on: self.part(i), ..item(t.0, t.1, "", Some(Ev::HomePart(i as u8))) }));
                    v.push(sep());
                    v.push(item("\u{E7A7}", "Kembalikan bawaan", "", Some(Ev::HomePart(TOOL_RESET))));
                    self.open_menu(v, 290, 15, None);
                }
                Modal::LoadMenu => {
                    let v = vec![
                        item("\u{E8E5}", "Muat dari berkas .crx", "", Some(Ev::LoadCrx)),
                        item("\u{E8B7}", "Muat dari folder", "", Some(Ev::LoadFolder)),
                    ];
                    self.open_menu(v, 260, 10, Some(Hit::Ext(0, super::ext::LOAD)));
                }
                Modal::EditMenu => {
                    let (mut a, mut b) = (0u32, 0u32);
                    unsafe { SendMessageW(self.edit, 0x00B0 /* EM_GETSEL */, Some(WPARAM(&mut a as *mut _ as usize)), Some(LPARAM(&mut b as *mut _ as isize))) };
                    let clip = crate::clip_has_text();
                    let act = |glyph, text: &str, key: &str, m: u32, on: bool| item(glyph, text, key, on.then_some(Ev::EditDo(m)));
                    let v = vec![
                        act("\u{E8C6}", "Potong", "Ctrl+X", WM_CUT, a != b),
                        act("\u{E8C8}", "Salin", "Ctrl+C", WM_COPY, a != b),
                        act("\u{E77F}", "Tempel", "Ctrl+V", WM_PASTE, clip),
                        item("\u{E8A7}", "Tempel dan buka", "Ctrl+Shift+V", clip.then_some(Ev::PasteGo)),
                        sep(),
                        act("\u{E8B3}", "Pilih semua", "Ctrl+A", 0x00B1, !self.edit_text().is_empty()),
                    ];
                    self.open_menu(v, 280, 11, None);
                }
                Modal::TranslateMenu => {
                    let t = &self.tabs[self.active];
                    let mut v = vec![if t.translating {
                        item("\u{E711}", "Menerjemahkan… klik untuk batal", "", Some(Ev::TrRestore))
                    } else if t.translated {
                        item("\u{E72C}", "Tampilkan halaman asli", &keys::text(Cmd::Translate), Some(Ev::TrRestore))
                    } else {
                        item("\u{F2B7}", "Terjemahkan halaman", &keys::text(Cmd::Translate), Some(Ev::TrPage))
                    }];
                    let row = |glyph, text: &str, on, ev| Item { look: Look::Row, glyph, text: tr(text).into(), key: String::new(), on, ev };
                    v.push(row("\u{E8AC}", "Terjemahan cepat saat memilih teks", self.set.tr_quick, Some(Ev::TrQuick)));
                    v.push(sep());
                    v.push(row("", "Bahasa tujuan", false, None));
                    let now = crate::translate::valid_target(&self.set.tr_lang);
                    for (code, name) in crate::translate::TARGETS {
                        v.push(row("", name, now == code, Some(Ev::TrLang(code.into()))));
                    }
                    self.open_menu(v, 300, 13, Some(if self.set.arc.enabled {Hit::Lock} else {Hit::Translate}));
                }
                Modal::MediaMenu => {
                    let row = |glyph, text, key: &str, ev| Item { look: Look::Row, glyph, text, key: key.into(), on: false, ev };
                    let mut v = vec![row("\u{E714}", tr("Media di halaman ini").into(), "", None), sep()];
                    // As many as fit on a small screen; the best ones come first.
                    for m in self.tabs[self.active].media.iter().take(14) {
                        let glyph = match m.kind {
                            crate::media::Kind::Audio => "\u{E8D6}",
                            crate::media::Kind::Image => "\u{E8B9}",
                            crate::media::Kind::File => "\u{E8B7}",
                            _ => "\u{E768}",
                        };
                        v.push(row(glyph, m.display_label(), m.badge(), Some(Ev::MediaDl(m.clone()))));
                    }
                    v.push(sep());
                    v.push(cmd("\u{E896}", "Buka daftar unduhan", "Ctrl+J", Cmd::Downloads));
                    let at = if self.has_media() { Hit::Media } else { Hit::Menu };
                    self.open_menu(v, 380, 16, Some(at));
                }
                Modal::ExtOne(i) => {
                    if let Some((id, name, on, pinned)) = self.ext_at(i) {
                        let mut v = vec![Item { look: Look::Row, glyph: "\u{EA86}", text: name, key: String::new(), on: false, ev: None }];
                        v.push(sep());
                        if on {
                            v.push(item("\u{E8A7}", "Buka", "", Some(Ev::Ext(ExtEv::Open(id.clone())))));
                        }
                        v.push(item("\u{E7E8}", if on { "Nonaktifkan" } else { "Aktifkan" }, "", Some(Ev::Ext(ExtEv::Switch(id.clone())))));
                        v.push(item("\u{E718}", if pinned { "Lepas dari toolbar" } else { "Sematkan ke toolbar" }, "", Some(Ev::Ext(ExtEv::Pin(id.clone())))));
                        v.push(sep());
                        v.push(item("\u{E74D}", "Hapus", "", Some(Ev::Ext(ExtEv::Confirm(id)))));
                        self.open_menu(v, 240, 8, Some(Hit::Ext(i, super::ext::OPEN)));
                    }
                }
                Modal::Shop(id) => self.open_facts(&id),
                Modal::AskExt(id, i) => {
                    let mut t = format!("{}\n\n", trf("Pasang {}?", &[&i.name]));
                    if i.access.is_empty() {
                        t.push_str(tr("Ekstensi ini tidak meminta izin khusus."));
                    } else {
                        t.push_str(tr("Ekstensi ini bisa:"));
                        i.access.iter().for_each(|a| t.push_str(&format!("\n·  {a}")));
                    }
                    self.open_ask(t, "Pasang", Some(Ev::Ext(ExtEv::Install(id))), true)
                }
                Modal::AskExtMore(id, name, v, what) => {
                    let mut t = format!("{}\n", trf("{} versi {} meminta izin tambahan:", &[&name, &v]));
                    what.iter().for_each(|a| t.push_str(&format!("\n·  {a}")));
                    self.open_ask(t, "Setujui", Some(Ev::Ext(ExtEv::Accept(id))), true)
                }
                Modal::AskExtNow(id, name, v, end) => self.open_ask(
                    trf("{} versi {} baru terbit. Gennium memasangnya sendiri setelah {}, supaya versi yang disusupi sempat ketahuan lebih dulu. Pasang sekarang?", &[&name, &v, &end]),
                    "Pasang sekarang",
                    Some(Ev::Ext(ExtEv::Accept(id))),
                    true,
                ),
                Modal::AskEngineRestart => self.open_ask(
                    "Setelan ini berlaku setelah mesin web dinyalakan ulang. Semua tab akan dimuat ulang. Lanjutkan sekarang?".into(),
                    "Nyalakan ulang",
                    Some(Ev::Ext(ExtEv::Restart)),
                    true,
                ),
                Modal::AskPass(v, skipped) => {
                    let mut t = trf("Impor {} kata sandi? Mesin web dinyalakan ulang dan semua tab dimuat ulang.", &[&v.len()]);
                    if skipped > 0 {
                        t = format!("{t}\n\n{}", trf("{} baris dilewati karena bukan untuk situs web atau tanpa kata sandi.", &[&skipped]));
                    }
                    self.open_ask(t, "Impor", Some(Ev::PassGo(v)), true)
                }
                Modal::AskData(m) => self.open_ask(
                    "Bookmark dan riwayat dari berkas ini ditambahkan, dan pengaturanmu diganti dengan isinya. Lanjutkan?".into(),
                    "Impor",
                    Some(Ev::DataGo(m)),
                    true,
                ),
                Modal::AskExtRestart(name) => self.open_ask(
                    trf("{} perlu menyalakan ulang mesin web supaya bisa mengatur suara tab. Semua tab akan dimuat ulang. Lanjutkan sekarang?", &[&name]),
                    "Nyalakan ulang",
                    Some(Ev::Ext(ExtEv::Restart)),
                    true,
                ),
                Modal::AskExtGone(id) => {
                    let name = self.ext_items().into_iter().find(|e| e.0 == id).map(|e| e.1).unwrap_or_default();
                    self.open_ask(trf("Hapus {}? Pengaturan ekstensi ini ikut terhapus.", &[&name]), "Hapus", Some(Ev::Ext(ExtEv::Remove(id))), true)
                }
                Modal::Msg(t) => self.open_ask(t, "Oke", None, false),
                Modal::ConfirmClose(id) => {
                    self.open_ask("Tab ini masih mengunduh berkas. Tutup dan batalkan unduhannya?".into(), "Tutup tab", Some(Ev::ForceClose(id)), true)
                }
                Modal::ConfirmQuit => {
                    self.open_ask("Masih ada unduhan yang berjalan. Keluar dan batalkan unduhannya?".into(), "Keluar", Some(Ev::ForceQuit), true)
                }
                Modal::ConfirmClearHistory => {
                    self.open_ask("Hapus semua riwayat? Tindakan ini tidak bisa dibatalkan.".into(), "Hapus", Some(Ev::ClearHistory), true)
                }
                Modal::ConfirmClearData => self.open_ask(
                    "Hapus semua cookie, cache, data situs, dan password tersimpan? Kamu akan keluar dari semua akun di Gennium.".into(),
                    "Hapus",
                    Some(Ev::ClearData),
                    true,
                ),
                other => self.modals.push(other),
            }
        }
    }

    /// The page's right-click menu: the engine's entries with Gennium's icons, plus Gennium's own.
    fn page_menu(&self, id: u64, ask: Rc<engine::PageAsk>, items: Vec<engine::PageItem>, at: POINT, link: &str, text: &str) -> Vec<Item> {
        let row = |glyph, text: String, key: &str, ev| Item { look: Look::Row, glyph, text, key: key.into(), on: false, ev };
        let mut v = Vec::new();
        if id != 0 && !text.is_empty() {
            let mut short: String = text.chars().take(24).collect();
            if text.chars().count() > 24 {
                short.push('…');
            }
            v.push(row("\u{E721}", trf("Cari “{}” di web", &[&short]), "", Some(Ev::Search(id, text.chars().take(500).collect()))));
            // The translator only runs on websites.
            if self.tabs[self.active].url.starts_with("http") && text.chars().any(char::is_alphabetic) {
                // A longer text is cut off, and the dots show it.
                let max = crate::translate::QUICK_MAX_CHARS;
                let part = if text.chars().count() > max { text.chars().take(max - 1).chain(['…']).collect() } else { text.to_string() };
                let mut p = at;
                let _ = unsafe { ScreenToClient(self.hwnd, &mut p) };
                let p = POINT { x: p.x - self.content.left, y: p.y - self.content.top };
                v.push(row("\u{F2B7}", tr("Terjemahkan teks yang dipilih").into(), "", Some(Ev::TrText(id, part, p))));
            }
        }
        if id != 0 && link.starts_with("http") {
            v.push(row("\u{E8A7}", tr("Buka di tab baru").into(), "", Some(Ev::OpenTab(id, link.into()))));
            v.push(row("\u{E7C4}", tr("Buka tautan di tab latar belakang").into(), "", Some(Ev::OpenBack(id, link.into()))));
        }
        for i in items {
            // A new window is a tab in Gennium, and that entry is already there.
            if i.name == "openLinkInNewWindow" && link.starts_with("http") {
                continue;
            }
            if i.label.is_empty() {
                if v.last().is_some_and(|l| !l.text.is_empty()) {
                    v.push(row("", String::new(), "", None));
                }
                continue;
            }
            let (glyph, key, own) = page_look(&i.name);
            let key = match i.name.as_str() {
                "back" => keys::text(Cmd::Back),
                "forward" => keys::text(Cmd::Forward),
                "reload" => keys::text(Cmd::Reload),
                "saveAs" => keys::text(Cmd::SavePage),
                _ => key.into(),
            };
            let text = if own.is_empty() { i.label } else { tr(own).to_string() };
            let mut it = if i.more.is_empty() {
                Item { on: i.on, ..row(glyph, text, &key, Some(Ev::PagePick(ask.clone(), i.id))) }
            } else {
                let m = engine::PageMenu { ask: ask.clone(), items: i.more, at, link: String::new(), text: String::new() };
                row(glyph, text, if lang::rtl() { "‹" } else { "›" }, Some(Ev::PageMore(m)))
            };
            if !i.live {
                (it.look, it.ev) = (Look::Off, None);
            }
            v.push(it);
        }
        while v.last().is_some_and(|l| l.text.is_empty()) {
            v.pop();
        }
        v
    }

    /// Names too long for half a row, as in some languages, get a whole row, together with their neighbor.
    fn widen(&self, v: &mut [Item], width: i32) {
        let room = (self.s(width) - self.s(12)) / 2 - self.s(47);
        let dc = unsafe { GetDC(Some(self.hwnd)) };
        {
            let c = Canvas::measure(dc);
            let mut i = 0;
            while i < v.len() {
                if v[i].look != Look::Half {
                    i += 1;
                    continue;
                }
                let n = 1 + v.get(i + 1).is_some_and(|x| x.look == Look::Half) as usize;
                let pair = &mut v[i..i + n];
                if pair.iter().any(|x| c.text_width(&x.text, &self.fonts.ui) > room) {
                    pair.iter_mut().for_each(|x| x.look = Look::Slim);
                }
                i += n;
            }
        }
        unsafe { ReleaseDC(Some(self.hwnd), dc) };
    }

    fn open_menu(&mut self, v: Vec<Item>, width: i32, tag: u8, anchor: Option<Hit>) {
        // A second click on the same button closes the menu instead of opening it again.
        if self.pop_closed.is_some_and(|(t, at)| t == tag && at.elapsed() < Duration::from_millis(250)) {
            self.pop_closed = None;
            return;
        }
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = unsafe { GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut mi) };
        let m = mi.rcWork;
        let measure = |a: &Self| (a.s(width), a.menu_rects(&v, a.s(width)).last().map_or(0, |r| r.bottom) + a.s(EDGE));
        let (mut w, mut h) = measure(self);
        let mut small = None;
        let room = m.bottom - m.top;
        if room > 0 && h > room {
            // The rows are rounded one by one, so leave a little room for that.
            let dpi = (self.dpi * (room - v.len() as i32) / h).max(60);
            let normal = std::mem::replace(&mut self.dpi, dpi);
            (w, h) = measure(self);
            self.dpi = normal;
            small = Some((dpi, Fonts::new(dpi)));
        }
        let mut p = POINT::default();
        let a = anchor.and_then(|a| self.hits.iter().rev().find(|x| x.1 == a).map(|x| x.0));
        unsafe {
            match a {
                Some(r) => {
                    // Below the end of its button, except for the panel about a site, which starts where the address does.
                    let x = if tag == SITE_TAG { r.left - self.s(5) } else { r.right - w };
                    p = POINT { x: side_x(x, w, self.client_w()), y: r.bottom + self.s(6) };
                    if tag == arc::PANEL || (self.set.arc.enabled && matches!(tag, 13 | 16)) { p = self.arc_panel_point(w); }
                    if self.set.arc.enabled && tag == 1 { p.x = side_x(if self.arc_trailing() {r.right-w} else {r.left},w,self.client_w()); }
                    let _ = ClientToScreen(self.hwnd, &mut p);
                }
                None => {
                    match self.menu_at.take() {
                        Some(at) => p = at,
                        None => _ = GetCursorPos(&mut p),
                    }
                    // Right-click menus open in the reading direction.
                    if lang::rtl() {
                        p.x -= w;
                    }
                }
            }
            if tag != arc::PANEL && p.y + h > m.bottom {
                p.y = match a {
                    Some(r) => p.y - (r.bottom - r.top) - self.s(12) - h,
                    None => p.y - h,
                };
            }
            p.x = p.x.min(m.right - w).max(m.left);
            p.y = p.y.min(m.bottom - h).max(m.top);
        }
        self.show_pop(Pop { kind: Kind::Menu(v), sel: -1, tag, w, h, base_w: w, folder_palette: None, small }, p);
    }

    /// Position of every menu item.
    fn menu_rects(&self, v: &[Item], w: i32) -> Vec<RECT> {
        let s = |n: i32| self.s(n);
        let mut y = s(EDGE);
        let mut out: Vec<RECT> = Vec::with_capacity(v.len());
        for (i, it) in v.iter().enumerate() {
            let same = |j: usize| v[j].look == it.look;
            let first = (0..=i).rev().take_while(|j| same(*j)).last().unwrap_or(i);
            let n = (first..v.len()).take_while(|j| same(*j)).count() as i32;
            let at = (i - first) as i32;
            let (r, h) = match it.look {
                Look::ArcQuick => {
                    let left=s(6)+(w-s(12))*at/n;
                    let end=s(6)+(w-s(12))*(at+1)/n;
                    (rect(left+s(2),y+s(2),end-left-s(4),s(40)),s(46))
                }
                Look::ArcTile => {
                    let cols = n.min(3);
                    let cw = (w - s(16)) / cols;
                    (rect(s(8) + at % cols * cw, y + s(2), cw - s(4), s(40)), s(44))
                }
                Look::ArcControl => (rect(s(8), y, w - s(16), s(40)), s(40)),
                Look::ArcPermission => (rect(s(8), y, w - s(16), s(32)), s(34)),
                Look::ArcMetric => {
                    let cw = (w - s(20)) / 2;
                    (rect(s(8) + at % 2 * (cw + s(4)), y, cw, s(42)), s(48))
                }
                Look::Row if it.text.is_empty() => (rect(s(6), y, w - s(12), s(LINE)), s(LINE)),
                Look::Row | Look::Off | Look::Info | Look::Slim => (rect(s(6), y, w - s(12), s(ROW)), s(ROW)),
                Look::Gauge => (rect(s(6), y, w - s(12), s(38)), s(38)),
                Look::Banner => (rect(s(6), y, w - s(12), s(66)), s(74)),
                Look::Site => (rect(s(6), y, w - s(12), s(56)), s(60)),
                Look::Half => {
                    let cw = (w - s(12)) / 2;
                    (rect(s(6) + at % 2 * cw, y, cw, s(ROW)), s(ROW))
                }
                // the word "Zoom" on the left, the buttons on the right
                Look::Zoom => {
                    let wide = |j: usize| if v[j].text.is_empty() { s(36) } else { s(52) };
                    let after: i32 = (i..first + n as usize).map(wide).sum();
                    (rect(w - s(8) - after, y + s(2), wide(i), s(30)), s(36))
                }
                Look::Foot if at == 0 => (rect(s(6), y + s(11), w - s(12) - (n - 1) * s(36), s(32)), s(43)),
                Look::Foot => (rect(w - s(6) - (n - at) * s(36), y + s(11), s(36), s(32)), s(43)),
            };
            out.push(r);
            if at == n - 1 || it.look == Look::ArcTile && at % 3 == 2 || matches!(it.look, Look::ArcControl | Look::ArcPermission | Look::Row | Look::Gauge | Look::Off | Look::Info | Look::Slim) || matches!(it.look, Look::Half | Look::ArcMetric) && at % 2 == 1 {
                y += h;
            }
        }
        out
    }

    /// Dialog for adding a bookmark by hand: two native EDIT boxes on top of the menu window.
    pub(super) fn open_add_mark(&mut self) {
        let (w, h) = (self.s(430), self.s(226));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        let inst = HINSTANCE(unsafe { GetWindowLongPtrW(self.menu, GWLP_HINSTANCE) } as *mut _);
        let mk = |y: i32| -> HWND {
            unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0), w!("EDIT"), None,
                    WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                    self.s(30), y + self.s(4), w - self.s(60), self.s(22),
                    Some(self.menu), None, Some(inst), None,
                ).unwrap_or_default()
            }
        };
        let (title, url) = (mk(self.s(50)), mk(self.s(120)));
        for e in [title, url] {
            unsafe { SendMessageW(e, WM_SETFONT, Some(WPARAM(self.fonts.ui.0 .0 as usize)), Some(LPARAM(1))); }
        }
        [title, url].into_iter().for_each(crate::edit_side);
        self.show_pop(Pop { kind: Kind::AddMark { title, url }, sel: 1, tag: 0, w, h, base_w: w, folder_palette: None, small: None }, p);
        let _ = unsafe { SetFocus(Some(title)) };
    }

    /// Name of the running profile ("default" = the main one).
    pub(super) fn current_profile(&self) -> String {
        if self.dir.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("profiles") {
            self.dir.file_name().and_then(|n| n.to_str()).unwrap_or("default").to_string()
        } else {
            "default".to_string()
        }
    }

    /// Start Gennium for another profile (a separate window). The new instance creates its own folder.
    pub(super) fn switch_profile(&self, name: &str) {
        if name == self.current_profile() {
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).arg(format!("--profile={name}")).spawn();
        }
    }

    /// What a text box in a dialog lies on.
    fn paint_box(&self, c: &Canvas, w: i32, y: i32) {
        let r = rect(self.s(20), y, w - self.s(40), self.s(30));
        c.round(&r, self.s(8), op(self.col().hover));
        c.round(&inset(&r, self.s(1)), self.s(7), op(self.col().field));
    }

    pub(super) fn open_new_profile(&mut self) {
        self.open_name(PROFILE_NEW, "");
    }

    /// Dialog for renaming a tab group.
    pub(super) fn open_rename(&mut self, group: u8) {
        let Some(name) = self.groups.get(group as usize - 1).map(|g| g.name.clone()) else { return };
        self.open_name(group, &name);
    }

    /// Dialog with one input box: a group, profile, or bookmark folder name, depending on the marker.
    pub(super) fn open_name(&mut self, group: u8, text: &str) {
        let (w, h) = (self.s(430), self.s(156));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        let inst = HINSTANCE(unsafe { GetWindowLongPtrW(self.menu, GWLP_HINSTANCE) } as *mut _);
        let edit = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0), w!("EDIT"), None,
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                self.s(30), self.s(54), w - self.s(60), self.s(22),
                Some(self.menu), None, Some(inst), None,
            ).unwrap_or_default()
        };
        let hs = HSTRING::from(text);
        unsafe {
            let _ = SendMessageW(edit, WM_SETFONT, Some(WPARAM(self.fonts.ui.0 .0 as usize)), Some(LPARAM(1)));
            let _ = SendMessageW(edit, WM_SETTEXT, None, Some(LPARAM(hs.as_ptr() as isize)));
            let _ = SendMessageW(edit, 0x00B1, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        crate::edit_side(edit);
        self.show_pop(Pop { kind: Kind::Rename { edit, group }, sel: 1, tag: 0, w, h, base_w: w, folder_palette: None, small: None }, p);
        let _ = unsafe { SetFocus(Some(edit)) };
    }

    fn open_ask(&mut self, text: String, ok: &'static str, ev: Option<Ev>, cancel: bool) {
        let text = tr(&text).to_string();
        let w = self.s(430);
        let body = unsafe {
            let dc = GetDC(Some(self.hwnd));
            let h = Canvas::measure(dc).para_height(&text, w - self.s(108), &self.fonts.bold);
            ReleaseDC(Some(self.hwnd), dc);
            h
        };
        let h = self.s(112) + body.max(self.s(44));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        // Actions that delete something: Cancel has the initial focus.
        let sel = if cancel { 0 } else { 1 };
        self.show_pop(Pop { kind: Kind::Ask(text, ok, ev, cancel), sel, tag: 0, w, h, base_w: w, folder_palette: None, small: None }, p);
    }

    fn show_pop(&mut self, pop: Pop, p: POINT) {
        let (w, h) = (pop.w, pop.h);
        // Dialogs with an EDIT box must not capture the mouse, so that the box can be clicked.
        let grab = !matches!(pop.kind, Kind::AddMark { .. } | Kind::Rename { .. });
        let _ = unsafe { ShowWindow(self.menu_sub, SW_HIDE) };
        self.hide_suggest();
        KEYS_WAIT.set(matches!(pop.kind, Kind::Keys { .. }));
        self.pop = Some(pop);
        POP_OPEN.set(true);
        unsafe {
            let _ = SetWindowPos(self.menu, Some(HWND_TOP), p.x, p.y, w, h, SWP_SHOWWINDOW);
            let _ = SetForegroundWindow(self.menu);
            let _ = SetFocus(Some(self.menu));
            if grab {
                SetCapture(self.menu);
            }
            let _ = InvalidateRect(Some(self.menu), None, false);
        }
    }

    /// What is open is a question dialog, not a menu.
    pub(super) fn asking(&self) -> bool {
        matches!(self.pop, Some(Pop { kind: Kind::Ask(..), .. }))
    }

    pub(super) fn close_pop(&mut self) {
        if self.pop.is_some() {
            let _ = unsafe { ReleaseCapture() };
        }
        if let Some(p) = self.pop.take() {
            match &p.kind {
                Kind::AddMark { title, url } => unsafe {
                    let _ = DestroyWindow(*title);
                    let _ = DestroyWindow(*url);
                },
                Kind::Rename { edit, .. } => unsafe {
                    let _ = DestroyWindow(*edit);
                },
                _ => {}
            }
            POP_OPEN.set(false);
            KEYS_WAIT.set(false);
            self.pop_closed = Some((p.tag, Instant::now()));
            let _ = unsafe { ShowWindow(self.menu, SW_HIDE) };
            let _ = unsafe { ShowWindow(self.menu_sub, SW_HIDE) };
            // The page's own menu gives the keyboard back to the page, unless the user went to another program.
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)) };
            if p.tag == 9 && (pid == 0 || pid == std::process::id()) {
                post(Ev::Focus);
            }
        }
    }

    fn ask_buttons(&self, p: &Pop) -> [RECT; 2] {
        let s = |v: i32| self.s(v);
        let y = p.h - s(56);
        [rect(p.w - s(20) - s(120) - s(10) - s(110), y, s(110), s(38)), rect(p.w - s(20) - s(120), y, s(120), s(38))]
    }

    /// How high a card is, and where every fact starts.
    fn card_lines(&self, card: &Card, w: i32) -> (i32, Vec<i32>) {
        let s = |v: i32| self.s(v);
        let dc = unsafe { GetDC(Some(self.hwnd)) };
        let c = Canvas::measure(dc);
        let mut y = s(80);
        let at = card.facts.iter().map(|(_, t)| {
            let from = y;
            y += c.para_height(t, w - s(FACT + 24), &self.fonts.ui) + s(9);
            from
        }).collect();
        unsafe { ReleaseDC(Some(self.hwnd), dc) };
        (y + s(68), at)
    }

    pub(super) fn show_card(&mut self, card: Card) {
        let w = self.s(480);
        let h = self.card_lines(&card, w).0;
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        self.show_pop(Pop { kind: Kind::Card(card), sel: 1, tag: 0, w, h, base_w: w, folder_palette: None, small: None }, p);
    }

    /// Cancel, Install, and the address of the source, which is the last fact.
    fn card_buttons(&self, p: &Pop) -> [RECT; 3] {
        let [a, b] = self.ask_buttons(p);
        [a, b, rect(self.s(FACT - 6), a.top - self.s(39), p.w - self.s(FACT + 14), self.s(26))]
    }

    /// Cancel, Save, and "Restore defaults" on the left.
    fn key_buttons(&self, p: &Pop) -> [RECT; 3] {
        let [a, b] = self.ask_buttons(p);
        [a, b, RECT { left: self.s(20), right: a.left - self.s(10), ..a }]
    }

    fn open_keys(&mut self, act: usize) {
        let (w, h) = (self.s(470), self.s(206));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        self.show_pop(Pop { kind: Kind::Keys { act, chord: keys::now(act), note: String::new() }, sel: 1, tag: 0, w, h, base_w: w, folder_palette: None, small: None }, p);
    }

    /// A key pressed in the shortcut dialog, with the modifiers already held. False when the dialog should treat it
    /// as an ordinary key (Tab, Enter, Esc).
    fn key_caught(&mut self, vk: u16) -> bool {
        let Some(Pop { kind: Kind::Keys { act, chord, note }, sel, .. }) = &mut self.pop else { return false };
        let k = VIRTUAL_KEY(vk);
        let new = keys::held(vk);
        if k == VK_ESCAPE || new & (keys::CTRL | keys::ALT) == 0 && matches!(k, VK_RETURN | VK_SPACE | VK_TAB | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) {
            return false;
        }
        if matches!(k, VK_CONTROL | VK_SHIFT | VK_MENU | VK_LWIN | VK_RWIN | VK_CAPITAL | VK_NUMLOCK | VK_PROCESSKEY) {
            return true;
        }
        if !keys::allowed(new) {
            *note = tr("Tidak bisa dipakai. Coba Ctrl atau Alt dengan satu huruf.").into();
        } else if let Some(other) = keys::taken(*act, new) {
            *note = trf("{} sudah dipakai untuk {}", &[&keys::label(new), &tr(other.label)]);
        } else {
            (*chord, *sel) = (new, 1);
            note.clear();
        }
        let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
        true
    }

    /// Swap in the size of a shrunken menu; calling it again puts the normal size back.
    fn swap_size(&mut self) {
        if let Some((dpi, fonts)) = self.pop.as_mut().and_then(|p| p.small.as_mut()) {
            std::mem::swap(&mut self.dpi, dpi);
            std::mem::swap(&mut self.fonts, fonts);
        }
    }

    fn pop_at(&mut self, x: i32, y: i32) -> i32 {
        self.swap_size();
        let at = self.pop_find(x, y);
        self.swap_size();
        at
    }

    fn pop_find(&self, x: i32, y: i32) -> i32 {
        let Some(p) = &self.pop else { return -1 };
        match &p.kind {
            Kind::Menu(v) => {
                let rs = self.menu_rects(v, p.base_w);
                (0..v.len()).find(|i| v[*i].ev.is_some() && hit(&rs[*i], x, y)).map_or(-1, |i| i as i32)
            }
            Kind::Ask(.., cancel) => {
                let b = self.ask_buttons(p);
                (0..2).find(|i| (*i == 1 || *cancel) && hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
            Kind::AddMark { .. } | Kind::Rename { .. } => {
                let b = self.ask_buttons(p);
                (0..2).find(|i| hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
            Kind::Card(_) => {
                let b = self.card_buttons(p);
                (0..3).find(|i| hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
            Kind::Keys { act, chord, .. } => {
                let b = self.key_buttons(p);
                let n = if *chord == keys::ACTS[*act].main { 2 } else { 3 };
                (0..n).find(|i| hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
        }
    }

    pub(super) fn pop_move(&mut self, x: i32, y: i32) {
        let Some(p) = self.pop.as_ref() else { return };
        let Kind::Menu(items) = &p.kind else {
            let at = self.pop_at(x, y);
            if let Some(p) = &mut self.pop { if p.sel != at { p.sel = at; let _ = unsafe { InvalidateRect(Some(self.menu), None, false) }; } }
            return;
        };
        let rows = self.menu_rects(items, p.base_w);
        let at = (0..items.len()).find(|i| items[*i].ev.is_some() && hit(&rows[*i], x, y)).map_or(-1, |i| i as i32);
        let old = p.folder_palette;
        let mut main = RECT::default();
        let _ = unsafe { GetWindowRect(self.menu, &mut main) };
        let cursor = POINT { x: main.left + x, y: main.top + y };
        let sub = old.map(|state| self.folder_palette_screen_rect(state));
        let swatch = if let Some(r) = sub.filter(|r| hit(r, cursor.x, cursor.y)) {
            self.folder_swatch_at(cursor.x - r.left, cursor.y - r.top)
        } else { None };
        let row_hover = (at >= 0).then_some(at as usize).filter(|i| matches!(items[*i].ev, Some(Ev::Arc(arc::Action::FolderColors(_)))));
        let next = if let Some(i) = row_hover {
            match items[i].ev { Some(Ev::Arc(arc::Action::FolderColors(id))) => Some(FolderPalette { id, row: i, hover: -1 }), _ => old }
        } else { old };
        let mut changed = false;
        if let Some(p) = &mut self.pop {
            if p.folder_palette != next { p.folder_palette = next; changed = true; }
            if let (Some(state), Some(index)) = (p.folder_palette, swatch) {
                if state.hover != index { p.folder_palette = Some(FolderPalette { hover: index, ..state }); changed = true; }
            } else if let Some(state) = p.folder_palette {
                if state.hover != -1 { p.folder_palette = Some(FolderPalette { hover: -1, ..state }); changed = true; }
            }
            let selected = if next.is_some() && at < 0 { next.map_or(-1, |s| s.row as i32) } else { at };
            if p.sel != selected { p.sel = selected; changed = true; }
        }
        if changed { self.sync_folder_palette_window(next); let _ = unsafe { InvalidateRect(Some(self.menu), None, false) }; }
    }

    pub(super) fn pop_click(&mut self, x: i32, y: i32) {
        let mut main = RECT::default();
        let _ = unsafe { GetWindowRect(self.menu, &mut main) };
        let screen = POINT { x: main.left + x, y: main.top + y };
        let chosen = self.pop.as_ref().and_then(|p| p.folder_palette).and_then(|state| {
            let r = self.folder_palette_screen_rect(state);
            if !hit(&r, screen.x, screen.y) { return None; }
            self.folder_swatch_at(screen.x - r.left, screen.y - r.top).map(|color| (state.id, color as u8))
        });
        if let Some((id, color)) = chosen {
            self.arc_folder_color(id, color);
            if let Some(p) = &mut self.pop {
                p.folder_palette = None;
            }
            self.sync_folder_palette_window(None);
            let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
            return;
        }
        let at = self.pop_at(x, y);
        if at >= 0 {
            let folder = self.pop.as_ref().and_then(|p| match &p.kind {
                Kind::Menu(v) => v.get(at as usize).and_then(|item| match item.ev {
                    Some(Ev::Arc(arc::Action::FolderColors(id))) => Some((id, at as usize)),
                    _ => None,
                }),
                _ => None,
            });
            if let Some((id, row)) = folder {
                if let Some(p) = &mut self.pop {
                    p.folder_palette = Some(FolderPalette { id, row, hover: -1 });
                }
                let state = self.pop.as_ref().and_then(|p| p.folder_palette);
                self.sync_folder_palette_window(state);
                let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
                return;
            }
            self.pop_choose(at);
        }
    }

    fn folder_palette_screen_rect(&self, state: FolderPalette) -> RECT {
        let Some(Pop { kind: Kind::Menu(items), base_w, h: menu_h, .. }) = self.pop.as_ref() else { return RECT::default() };
        let rows = self.menu_rects(items, *base_w);
        let row = rows.get(state.row).copied().unwrap_or_default();
        let size = self.s(148);
        let top = ((row.top + row.bottom - size) / 2).clamp(0, (*menu_h - size).max(0));
        let mut main = RECT::default();
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe {
            let _ = GetWindowRect(self.menu, &mut main);
            let _ = GetMonitorInfoW(MonitorFromWindow(self.menu, MONITOR_DEFAULTTONEAREST), &mut mi);
        }
        let work = mi.rcWork;
        let right = main.right + self.s(8);
        let left = main.left - self.s(8) - size;
        let x = if right + size <= work.right { right } else { left }.clamp(work.left, (work.right - size).max(work.left));
        let y = (main.top + top).clamp(work.top, (work.bottom - size).max(work.top));
        rect(x, y, size, size)
    }

    fn folder_swatch_rects(&self, card: RECT) -> [RECT; 25] {
        let s = |n: i32| self.s(n);
        std::array::from_fn(|i| {
            let col = i as i32 % 5;
            let row = i as i32 / 5;
            rect(card.left + s(9) + col * s(26), card.top + s(9) + row * s(26), s(18), s(18))
        })
    }

    fn folder_swatch_at(&self, x: i32, y: i32) -> Option<i32> {
        self.folder_swatch_rects(rect(0, 0, self.s(148), self.s(148))).iter().position(|r| hit(r, x, y)).map(|i| i as i32)
    }

    fn sync_folder_palette_window(&self, state: Option<FolderPalette>) {
        let Some(state) = state else { let _ = unsafe { ShowWindow(self.menu_sub, SW_HIDE) }; return };
        let r = self.folder_palette_screen_rect(state);
        unsafe {
            let _ = SetWindowPos(self.menu_sub, Some(HWND_TOP), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_SHOWWINDOW | SWP_NOACTIVATE);
            let _ = InvalidateRect(Some(self.menu_sub), None, false);
        }
    }

    fn paint_folder_palette(&self, dc: HDC) {
        let Some(state) = self.pop.as_ref().and_then(|p| p.folder_palette) else { return };
        let size = self.s(148);
        let buf = Surface::new(dc, size, size);
        let c = Canvas::new(&buf);
        let k = self.col();
        let s = |v: i32| self.s(v);
        let bg = lerp(k.field, k.bar, 0.35);
        c.fill(&rect(0, 0, size, size), bg);
        let panel = rect(s(1), s(1), size - s(2), size - s(2));
        c.round(&panel, s(10), op(bg));
        c.ring(&panel, s(10), s(1), op(lerp(k.hover, k.text, 0.12)), op(lerp(k.hover, k.text, 0.12)));
        for (i, r) in self.folder_swatch_rects(rect(0, 0, size, size)).iter().enumerate() {
            if state.hover == i as i32 { c.round(&inset(r, -s(2)), s(9), op(k.hover)); }
            if i == 0 { c.round(r, s(9), op(k.bar)); c.text("×", r, &self.fonts.small, k.dim, CENTER); }
            else { c.round(r, s(9), arc::FOLDER_COLORS[i - 1]); }
        }
        buf.copy_to(dc, 0, 0);
    }

    /// Save the search address from the dialog, and use it when it is new.
    fn keep_search(&mut self, text: &str) {
        let Some(u) = store::search_template(text) else {
            if !text.trim().is_empty() {
                self.modals.push(Modal::Msg("Alamat pencariannya belum lengkap. Tulis %s di tempat kata kunci, contohnya https://kagi.com/search?q=%s".into()));
            }
            return;
        };
        let old = self.search_for.take().filter(|i| *i < self.set.searches.len());
        if let Some(i) = self.set.searches.iter().position(|x| *x == u) {
            // Already on the list.
            if old.is_none() {
                self.set.search_own = self.set.searches[i].clone();
            }
        } else if let Some(i) = old {
            let was = std::mem::replace(&mut self.set.searches[i], u.clone());
            if was == self.set.search_own {
                self.set.search_own = u;
            }
        } else if self.set.searches.len() < SEARCH_MAX {
            self.set.searches.push(u.clone());
            self.set.search_own = u;
        }
        self.save_settings();
    }

    fn pop_choose(&mut self, at: i32) {
        if let Some(Pop { kind: Kind::Keys { act, chord, note }, .. }) = &mut self.pop {
            let (i, new) = (*act, *chord);
            if at == 2 {
                let main = keys::ACTS[i].main;
                if let Some(other) = keys::taken(i, main) {
                    *note = trf("{} sudah dipakai untuk {}", &[&keys::label(main), &tr(other.label)]);
                } else {
                    *chord = main;
                    note.clear();
                }
                self.pop.as_mut().unwrap().sel = 1;
                let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
                return;
            }
            if at == 1 {
                self.set.keys = keys::choose(i, new);
                self.save_settings();
            }
            self.close_pop();
            let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
            return;
        }
        // Zoom buttons can be clicked repeatedly: the menu stays open. Full screen sits beside them but closes it.
        if let Some(Kind::Menu(v)) = self.pop.as_ref().map(|p| &p.kind) {
            if let Some(Item { look: Look::Zoom, ev: Some(Ev::Cmd(c)), .. }) = v.get(at as usize) {
                let c = *c;
                if c == Cmd::Fullscreen {
                    self.close_pop();
                    self.pop_closed = None;
                    post(Ev::Cmd(c));
                    return;
                }
                self.command(c);
                let t = &self.tabs[self.active];
                let z = t.view.as_ref().map_or(1.0, |v| v.zoom_now());
                if let Some(Kind::Menu(v)) = self.pop.as_mut().map(|p| &mut p.kind) {
                    if let Some(i) = v.iter_mut().find(|i| i.look == Look::Zoom && !i.text.is_empty()) {
                        i.text = format!("{:.0}%", z * 100.0);
                    }
                }
                let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
                return;
            }
        }
        // So can the toolbar and start page choices: several can be set in one go.
        let tool = match self.pop.as_ref().map(|p| &p.kind) {
            Some(Kind::Menu(v)) => v.get(at as usize).and_then(|i| match i.ev {
                Some(Ev::Tool(t)) => Some(Ev::Tool(t)),
                Some(Ev::HomePart(t)) => Some(Ev::HomePart(t)),
                _ => None,
            }),
            _ => None,
        };
        if let Some(ev) = tool {
            self.handle(ev);
            let (on, home): (Vec<bool>, _) = ((0..TOOLS.len()).map(|i| self.tool(i)).collect(), self.set.home);
            if let Some(Kind::Menu(v)) = self.pop.as_mut().map(|p| &mut p.kind) {
                for i in v {
                    match i.ev {
                        Some(Ev::Tool(t @ 0..TOOL_RESET)) => i.on = on[t as usize],
                        Some(Ev::HomePart(t @ 0..TOOL_RESET)) => i.on = home & 1 << t != 0,
                        _ => {}
                    }
                }
            }
            let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
            return;
        }
        if let Some(Kind::AddMark { title, url }) = self.pop.as_ref().map(|p| &p.kind) {
            let (te, ue) = (*title, *url);
            if at == 1 {
                let (name, addr) = (win_text(te), win_text(ue));
                if !addr.trim().is_empty() {
                    let u = store::resolve(addr.trim(), self.set.search_base());
                    let title = if name.trim().is_empty() { host_of(&u).to_string() } else { name.trim().to_string() };
                    if !self.marks.iter().any(|m| m.url == u) {
                        if let Some(bytes) = self.fav_bytes.get(host_of(&u)) {
                            let _ = std::fs::write(store::icon_file(&self.dir, host_of(&u)), bytes);
                        }
                        let folder = if self.tabs[self.active].page == Page::Bookmarks { self.open_dir().to_string() } else { String::new() };
                        self.marks.push(Bookmark { url: u, title, folder });
                        self.save_marks();
                        self.load_icons();
                    }
                }
            }
            self.close_pop();
            self.pop_closed = None;
            return;
        }
        if let Some(Kind::Rename { edit, group }) = self.pop.as_ref().map(|p| &p.kind) {
            let (ed, g) = (*edit, *group);
            if at == 1 {
                let name = win_text(ed);
                if g == arc::NAME { self.arc_name(&name); } else if g == PROFILE_NEW {
                    let clean = crate::store::clean_profile(&name);
                    if !clean.is_empty() && clean != "default" {
                        self.switch_profile(&clean);
                    }
                } else if g == AWAKE_NEW {
                    if !name.trim().is_empty() && store::site_of(&name).is_none() {
                        self.modals.push(Modal::Msg("Alamat situsnya belum lengkap. Contoh: spotify.com".into()));
                    }
                    self.keep_awake(&name);
                    self.save_settings();
                } else if g == SEARCH_NEW {
                    self.keep_search(&name);
                } else if g == MARK_NAME {
                    let name: String = name.trim().chars().take(200).collect();
                    if let (Some(m), false) = (self.marks.get_mut(self.mark_for), name.is_empty()) {
                        m.title = name;
                        self.save_marks();
                    }
                } else if g == FOLDER_NEW || g == FOLDER_NAME {
                    let name: String = name.trim().chars().take(60).collect();
                    let old = self.marks.get(self.mark_for).map(|m| m.folder.clone());
                    if let (Some(old), false) = (old, name.is_empty()) {
                        if g == FOLDER_NEW {
                            self.marks[self.mark_for].folder = name;
                        } else {
                            self.marks.iter_mut().filter(|m| m.folder == old).for_each(|m| m.folder = name.clone());
                            if self.mark_dir == old {
                                self.mark_dir = name;
                            }
                        }
                        self.save_marks();
                    }
                } else if !name.trim().is_empty() {
                    if let Some(info) = self.groups.get_mut(g as usize - 1) {
                        info.name = name.trim().to_string();
                        self.save_all();
                    }
                }
            }
            self.close_pop();
            self.pop_closed = None;
            return;
        }
        let ev = match self.pop.as_mut().map(|p| &mut p.kind) {
            Some(Kind::Menu(v)) => v.get_mut(at as usize).and_then(|i| i.ev.take()),
            Some(Kind::Ask(_, _, ev, _)) if at == 1 => ev.take(),
            Some(Kind::Card(card)) if at == 1 && !card.done => Some(Ev::InstallCrx(std::mem::take(&mut card.id))),
            Some(Kind::Card(card)) if at == 2 => Some(Ev::Go(std::mem::take(&mut card.source))),
            _ => None,
        };
        if let (Some(p), Some(Ev::PageMore(_))) = (&mut self.pop, &ev) {
            p.tag = 0; // another menu follows: the page must not take the keyboard back in between
        }
        self.close_pop();
        self.pop_closed = None;
        if let Some(ev) = ev {
            post(ev);
        }
    }

    /// The entry of the main menu one line below or above the selected one, as close to its column as possible.
    /// Past the last line it goes on at the other end.
    fn pop_beside(&self, down: bool) -> i32 {
        let Some(Pop { kind: Kind::Menu(v), sel, base_w, .. }) = &self.pop else { return -1 };
        let rs = self.menu_rects(v, *base_w);
        let Some(from) = rs.get(*sel as usize) else { return -1 };
        let live = || (0..v.len()).filter(|i| v[*i].ev.is_some());
        let line = |i: usize| (rs[i].top + rs[i].bottom) / 2;
        let here = (from.top + from.bottom) / 2;
        let next = if down {
            live().map(line).filter(|y| *y > here + 4).min().or_else(|| live().map(line).min())
        } else {
            live().map(line).filter(|y| *y < here - 4).max().or_else(|| live().map(line).max())
        };
        let Some(y) = next else { return *sel };
        live().filter(|i| (line(*i) - y).abs() <= 4).min_by_key(|i| (rs[*i].left - from.left).abs()).map_or(*sel, |i| i as i32)
    }

    pub(super) fn pop_key(&mut self, vk: u16) {
        if self.key_caught(vk) {
            return;
        }
        let Some(p) = &mut self.pop else { return };
        match VIRTUAL_KEY(vk) {
            VK_ESCAPE => return self.close_pop(),
            VK_RETURN | VK_SPACE => {
                let sel = p.sel;
                if sel >= 0 {
                    self.pop_choose(sel);
                }
                return;
            }
            VK_DOWN | VK_UP if p.tag == 1 && p.sel >= 0 => {
                let at = self.pop_beside(VIRTUAL_KEY(vk) == VK_DOWN);
                self.pop.as_mut().unwrap().sel = at;
            }
            VK_DOWN | VK_UP | VK_LEFT | VK_RIGHT | VK_TAB => match &p.kind {
                Kind::Menu(v) => {
                    let n = v.len() as i32;
                    let back = match VIRTUAL_KEY(vk) {
                        VK_LEFT => !lang::rtl(),
                        VK_RIGHT => lang::rtl(),
                        VK_TAB => unsafe { GetKeyState(VK_SHIFT.0 as i32) < 0 },
                        k => k == VK_UP,
                    };
                    let d = if back { -1 } else { 1 };
                    let mut i = if p.sel < 0 && d < 0 { n } else { p.sel };
                    for _ in 0..n {
                        i = (i + d).rem_euclid(n);
                        if v[i as usize].ev.is_some() {
                            break;
                        }
                    }
                    p.sel = i;
                }
                Kind::Ask(.., cancel) => p.sel = if *cancel { 1 - p.sel.clamp(0, 1) } else { 1 },
                Kind::AddMark { .. } | Kind::Rename { .. } => p.sel = 1 - p.sel.clamp(0, 1),
                Kind::Card(_) => p.sel = (p.sel + 1).rem_euclid(3),
                Kind::Keys { act, chord, .. } => {
                    let n = if *chord == keys::ACTS[*act].main { 2 } else { 3 };
                    p.sel = (p.sel + 1).rem_euclid(n);
                }
            },
            _ => return,
        }
        let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
    }

    pub fn paint_pop(&mut self, dc: HDC) {
        self.swap_size();
        self.paint_menu(dc);
        self.swap_size();
    }

    pub fn paint_menu_window(&mut self, hwnd: HWND, dc: HDC) {
        if hwnd == self.menu_sub { self.paint_folder_palette(dc); } else { self.paint_pop(dc); }
    }

    pub fn menu_capture_contains(&self, x: i32, y: i32) -> bool {
        let mut parent = RECT::default();
        if unsafe { GetWindowRect(self.menu, &mut parent).is_err() } { return false; }
        if x >= parent.left && x < parent.right && y >= parent.top && y < parent.bottom { return true; }
        self.pop.as_ref().and_then(|p| p.folder_palette).is_some_and(|state| {
            let r = self.folder_palette_screen_rect(state);
            x >= r.left && x < r.right && y >= r.top && y < r.bottom
        })
    }

    pub fn menu_parent_xy(&self, x: i32, y: i32) -> (i32, i32) {
        let mut point = POINT { x, y };
        let _ = unsafe { ScreenToClient(self.menu, &mut point) };
        (point.x, point.y)
    }

    /// Where the lock is, and what the open menu looks like, for the pictures the tests make.
    #[cfg(all(test, windows))]
    pub fn lock_at(&self) -> Option<(i32, i32)> {
        self.hits.iter().find(|h| h.1 == Hit::Lock).map(|(r, _)| ((r.left + r.right) / 2, (r.top + r.bottom) / 2))
    }
    #[cfg(all(test, windows))]
    pub fn menu_picture(&self) -> Option<Surface> {
        let p = self.pop.as_ref()?;
        let s = Surface::new(unsafe { GetDC(None) }, p.w, p.h);
        self.paint_menu(s.dc);
        Some(s)
    }

    fn paint_menu(&self, dc: HDC) {
        let Some(p) = &self.pop else { return };
        let buf = Surface::new(dc, p.w, p.h);
        let c = Canvas::new(&buf);
        let k = self.col();
        let s = |v: i32| self.s(v);
        let (ga, gb) = self.grad();
        c.fill(&rect(0, 0, p.w, p.h), lerp(k.field, k.bar, 0.35));
        match &p.kind {
            Kind::Menu(v) => {
                let rs = self.menu_rects(v, p.base_w);
                for (i, it) in v.iter().enumerate() {
                    let r = rs[i];
                    let on = p.sel == i as i32;
                    match it.look {
                        Look::ArcQuick | Look::ArcTile | Look::ArcControl | Look::ArcPermission | Look::ArcMetric => {
                            self.arc_paint_item(&c, it, r, on);
                            continue;
                        }
                        Look::Banner => {
                            c.round2(&r, s(14), ga, gb);
                            c.round(&rect(r.right - s(64), r.top, s(66), s(66)), s(33), 0x1cffffff);
                            c.round(&rect(r.right - s(38), r.top + s(20), s(38), s(38)), s(19), 0x22ffffff);
                            c.round(&rect(r.left + s(12), r.top + s(11), s(44), s(44)), s(14), look::PLATE);
                            c.logo(r.left + s(19), r.top + s(18), s(30));
                            c.text(look::NAME, &rect(r.left + s(68), r.top + s(10), s(200), s(26)), &self.fonts.title, self.on_grad(), LEFT);
                            c.text(&it.text, &RECT { left: r.left + s(68), top: r.top + s(35), right: r.right - s(8), bottom: r.top + s(55) }, &self.fonts.small, self.on_grad(), LEFT);
                            continue;
                        }
                        Look::Slim | Look::Half => {
                            if on {
                                c.round(&r, s(9), op(k.hover));
                            }
                            c.text(it.glyph, &rect(r.left + s(8), r.top, s(24), s(ROW)), &self.fonts.icon, if on { self.ac() } else { k.dim }, CENTER);
                            let key = &*keys::shown(if it.look == Look::Slim { it.key.as_str() } else { "" });
                            let kw = if key.is_empty() { s(4) } else { c.text_width(key, &self.fonts.small) + s(18) };
                            c.text(&it.text, &RECT { left: r.left + s(41), right: r.right - kw, ..r }, &self.fonts.ui, k.text, LEFT);
                            c.text(key, &RECT { right: r.right - s(10), ..r }, &self.fonts.small, k.dim, RIGHT);
                            continue;
                        }
                        Look::Zoom => {
                            if v[i - 1].look != Look::Zoom {
                                let end = (i..v.len()).take_while(|j| v[*j].look == Look::Zoom).last().unwrap_or(i);
                                c.round(&RECT { right: rs[end].right, ..r }, s(9), op(lerp(k.field, k.hover, 0.45)));
                                c.fill(&rect(rs[end].left, r.top, 1, r.bottom - r.top), k.hover);
                                c.text("\u{E8A3}", &rect(s(14), r.top, s(24), s(30)), &self.fonts.icon, k.dim, CENTER);
                                c.text(tr("Zoom"), &rect(s(47), r.top, r.left - s(53), s(30)), &self.fonts.ui, k.text, LEFT);
                            }
                            let live = it.ev.is_some();
                            if on {
                                c.round(&r, s(9), op(k.hover));
                            }
                            let fg = if !live { lerp(k.bar, k.dim, 0.5) } else if on { self.ac() } else { k.text };
                            if it.text.is_empty() {
                                c.text(it.glyph, &r, &self.fonts.icon, fg, CENTER);
                            } else {
                                c.text(&it.text, &r, &self.fonts.ui, fg, CENTER);
                            }
                            continue;
                        }
                        Look::Foot => {
                            if on {
                                c.round(&r, s(9), op(k.hover));
                            }
                            if v[i - 1].look == Look::Foot {
                                c.text(it.glyph, &r, &self.fonts.icon, if on { self.ac() } else { k.text }, CENTER);
                                continue;
                            }
                            c.fill(&rect(0, r.top - s(6), p.w, 1), k.hover);
                            // The selected icon's name, or the selected entry's shortcut, stands here for the moment.
                            let sel = v.get(p.sel.max(0) as usize).filter(|_| p.sel >= 0);
                            let (glyph, text, fg) = match sel {
                                Some(x) if x.look == Look::Foot => (x.glyph, x.text.as_str(), self.ac()),
                                Some(x) if x.look == Look::Half && !x.key.is_empty() => (x.glyph, &*keys::shown(&x.key), k.dim),
                                _ => (it.glyph, it.text.as_str(), self.comet()),
                            };
                            c.text(glyph, &rect(r.left + s(8), r.top, s(24), s(32)), &self.fonts.icon, fg, CENTER);
                            c.text(text, &RECT { left: r.left + s(41), ..r }, &self.fonts.ui, k.text, LEFT);
                            continue;
                        }
                        Look::Site => {
                            let color = if it.on { self.ac() } else { 0xffb03a };
                            c.round(&rect(r.left + s(8), r.top + s(9), s(38), s(38)), s(12), 0x30 << 24 | color & 0xffffff);
                            c.text(it.glyph, &rect(r.left + s(8), r.top + s(9), s(38), s(38)), &self.fonts.icon, color, CENTER);
                            c.text(&it.text, &RECT { left: r.left + s(58), top: r.top + s(6), right: r.right - s(8), bottom: r.top + s(30) }, &self.fonts.title, k.text, LEFT);
                            c.text(&it.key, &RECT { left: r.left + s(58), top: r.top + s(29), right: r.right - s(8), bottom: r.top + s(49) }, &self.fonts.small, k.dim, LEFT);
                            continue;
                        }
                        Look::Info => {
                            c.text(it.glyph, &rect(r.left + s(7), r.top, s(28), s(ROW)), &self.fonts.icon, k.dim, CENTER);
                            let kw = c.text_width(&it.key, &self.fonts.small) + s(18);
                            c.text(&it.text, &RECT { left: r.left + s(44), right: r.right - kw, ..r }, &self.fonts.ui, k.text, LEFT);
                            c.text(&it.key, &RECT { right: r.right - s(12), ..r }, &self.fonts.small, k.dim, RIGHT);
                            continue;
                        }
                        Look::Off => {
                            let fg = lerp(k.bar, k.dim, 0.5);
                            c.text(it.glyph, &rect(r.left + s(7), r.top, s(28), s(ROW)), &self.fonts.icon, fg, CENTER);
                            c.text(&it.text, &RECT { left: r.left + s(44), ..r }, &self.fonts.ui, fg, LEFT);
                            c.text(&keys::shown(&it.key), &RECT { right: r.right - s(12), ..r }, &self.fonts.small, fg, RIGHT);
                            continue;
                        }
                        Look::Gauge => {
                            c.text(&it.text, &rect(r.left + s(12), r.top, r.right - s(24), s(24)), &self.fonts.semi, k.text, LEFT);
                            let b = rect(r.left + s(12), r.top + s(27), r.right - r.left - s(24), s(5));
                            c.round(&b, s(2), op(k.hover));
                            let w = ((b.right - b.left) as f32 * self.heat()) as i32;
                            c.round2(&RECT { right: b.left + w.max(s(5)), ..b }, s(2), ga, gb);
                            continue;
                        }
                        Look::Row => {}
                    }
                    if it.text.is_empty() {
                        c.fill(&rect(s(14), r.top + s(LINE / 2), p.base_w - s(28), 1), k.hover);
                        continue;
                    }
                    if it.ev.is_none() {
                        c.text(&it.text, &RECT { left: r.left + s(12), ..r }, &self.fonts.semi, k.dim, LEFT);
                        continue;
                    }
                    if on {
                        c.round2(&r, s(8), 0x4c << 24 | ga & 0xffffff, 0x24 << 24 | gb & 0xffffff);
                    }
                    let g = rect(r.left + s(7), r.top, s(28), s(ROW));
                    let fg = if on || it.on { self.ac() } else { k.dim };
                    match &it.ev {
                        Some(Ev::OpenMark(u)) => self.badge(&c, u, &it.text, g.left + s(5), g.top + s(5), s(18), self.logo(host_of(u)).as_ref()),
                        _ => c.text(it.glyph, &g, &self.fonts.icon, fg, CENTER),
                    }
                    // A permission says what pressing it does.
                    let key = if on && p.tag == SITE_TAG && matches!(it.ev, Some(Ev::Revoke(..) | Ev::NoteForget(_))) { tr("Cabut").into() } else { keys::shown(&it.key) };
                    let kw = if key.is_empty() { s(12) } else { c.text_width(&key, &self.fonts.small) + s(18) };
                    c.text(&it.text, &RECT { left: r.left + s(44), top: r.top, right: r.right - kw, bottom: r.bottom }, &self.fonts.ui, k.text, LEFT);
                    c.text(&key, &RECT { right: r.right - s(12), ..r }, &self.fonts.small, k.dim, RIGHT);
                    if it.on {
                        c.text("\u{E73E}", &rect(r.right - s(34), r.top, s(22), s(ROW)), &self.fonts.icon, self.ac(), CENTER);
                    }
                }
            }
            Kind::Rename { group, .. } => {
                let (head, label, ok) = match *group {
                    arc::NAME => ("Arc Style", "Folder name", tr("Simpan")),
                    PROFILE_NEW => (tr("Profil baru"), tr("Nama profil"), tr("Buat")),
                    AWAKE_NEW => (tr("Situs yang tidak ditidurkan"), tr("Alamat situs, misalnya spotify.com"), tr("Tambah")),
                    SEARCH_NEW => (tr("Mesin pencari sendiri"), tr("Alamat pencarian, dengan %s di tempat kata kunci"), tr("Simpan")),
                    MARK_NAME => (tr("Ganti nama bookmark"), tr("Nama"), tr("Simpan")),
                    FOLDER_NEW => (tr("Folder baru"), tr("Nama folder"), tr("Buat")),
                    FOLDER_NAME => (tr("Ganti nama folder"), tr("Nama folder"), tr("Simpan")),
                    _ => (tr("Ganti nama grup"), tr("Nama grup"), tr("Simpan")),
                };
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                c.text(head, &rect(s(20), s(9), p.w - s(40), s(24)), &self.fonts.title, k.text, LEFT);
                c.text(label, &rect(s(22), s(33), p.w - s(40), s(16)), &self.fonts.small, k.dim, LEFT);
                self.paint_box(&c, p.w, s(50));
                let b = self.ask_buttons(p);
                for i in 0..2 {
                    let on = p.sel == i as i32;
                    if on {
                        c.round2(&inset(&b[i], -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 {
                        c.round2(&b[i], s(19), ga, gb);
                    } else {
                        c.round(&b[i], s(19), op(k.hover));
                    }
                    c.text(if i == 1 { ok } else { tr("Batal") }, &b[i], &self.fonts.semi, if i == 1 { self.on_grad() } else { k.text }, CENTER);
                }
            }
            Kind::AddMark { .. } => {
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                c.text(tr("Tambah bookmark"), &rect(s(20), s(9), p.w - s(40), s(24)), &self.fonts.title, k.text, LEFT);
                c.text(tr("Nama"), &rect(s(22), s(33), p.w - s(40), s(16)), &self.fonts.small, k.dim, LEFT);
                c.text(tr("Alamat"), &rect(s(22), s(103), p.w - s(40), s(16)), &self.fonts.small, k.dim, LEFT);
                self.paint_box(&c, p.w, s(50));
                self.paint_box(&c, p.w, s(120));
                let b = self.ask_buttons(p);
                for i in 0..2 {
                    let on = p.sel == i as i32;
                    if on {
                        c.round2(&inset(&b[i], -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 {
                        c.round2(&b[i], s(19), ga, gb);
                    } else {
                        c.round(&b[i], s(19), op(k.hover));
                    }
                    c.text(tr(if i == 1 { "Simpan" } else { "Batal" }), &b[i], &self.fonts.semi, if i == 1 { self.on_grad() } else { k.text }, CENTER);
                }
            }
            Kind::Keys { act, chord, note } => {
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                c.text(tr(keys::ACTS[*act].label), &rect(s(20), s(14), p.w - s(40), s(26)), &self.fonts.title, k.text, LEFT);
                let line = rect(s(22), s(42), p.w - s(44), s(20));
                if note.is_empty() {
                    c.text(tr("Tekan kombinasi tombol yang baru"), &line, &self.fonts.small, k.dim, LEFT);
                } else {
                    c.text("\u{E7BA}", &RECT { right: line.left + s(16), ..line }, &self.fonts.icon, 0xe0263c, CENTER);
                    c.text(note, &RECT { left: line.left + s(24), ..line }, &self.fonts.small, k.text, LEFT);
                }
                let names = keys::names(*chord);
                let wide: Vec<i32> = names.iter().map(|n| (c.text_width(n, &self.fonts.title) + s(28)).max(s(46))).collect();
                let mut x = (p.w - wide.iter().sum::<i32>() - (wide.len() as i32 - 1) * s(8)) / 2;
                for (name, w) in names.iter().zip(wide) {
                    self.key_cap(&c, rect(x, s(82), w, s(42)), name, &self.fonts.title);
                    x += w + s(8);
                }
                let b = self.key_buttons(p);
                let n = if *chord == keys::ACTS[*act].main { 2 } else { 3 };
                for (i, r) in b.iter().enumerate().take(n) {
                    if p.sel == i as i32 {
                        c.round2(&inset(r, -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 {
                        c.round2(r, s(19), ga, gb);
                    } else {
                        c.round(r, s(19), op(k.hover));
                    }
                    c.text(tr(["Batal", "Simpan", "Kembalikan bawaan"][i]), r, &self.fonts.semi, if i == 1 { self.on_grad() } else { k.text }, CENTER);
                }
            }
            Kind::Card(card) => {
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                self.badge(&c, &card.source, &card.name, s(22), s(20), s(42), None);
                c.text(&card.name, &rect(s(78), s(16), p.w - s(100), s(28)), &self.fonts.title, k.text, LEFT);
                c.text(&card.by, &rect(s(78), s(42), p.w - s(100), s(20)), &self.fonts.small, k.dim, LEFT);
                let b = self.card_buttons(p);
                if p.sel == 2 {
                    c.round(&b[2], s(8), op(k.hover));
                }
                let (_, at) = self.card_lines(card, p.w);
                for (n, ((word, text), y)) in card.facts.iter().zip(at).enumerate() {
                    let ink = if n + 1 == card.facts.len() { self.ac() } else { k.text };
                    c.text(word, &rect(s(22), y - s(1), s(FACT - 30), s(18)), &self.fonts.small, k.dim, LEFT);
                    c.para(text, &RECT { left: s(FACT), top: y, right: p.w - s(24), bottom: p.h }, &self.fonts.ui, ink);
                }
                for i in 0..2 {
                    if p.sel == i as i32 {
                        c.round2(&inset(&b[i], -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 && !card.done {
                        c.round2(&b[i], s(19), ga, gb);
                    } else {
                        c.round(&b[i], s(19), op(k.hover));
                    }
                    let (text, ink) = match i {
                        0 => ("Batal", k.text),
                        _ if card.done => ("Terpasang", k.text),
                        _ => ("Pasang", self.on_grad()),
                    };
                    c.text(tr(text), &b[i], &self.fonts.semi, ink, CENTER);
                }
            }
            Kind::Ask(text, ok, ev, cancel) => {
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                self.chip(&c, s(22), s(24) + s(22), s(44), if ev.is_some() { "\u{E7BA}" } else { "\u{E946}" });
                c.para(text, &RECT { left: s(84), top: s(30), right: p.w - s(24), bottom: p.h - s(66) }, &self.fonts.bold, k.text);
                let b = self.ask_buttons(p);
                for i in 0..2 {
                    if i == 0 && !cancel {
                        continue;
                    }
                    let on = p.sel == i as i32;
                    if on {
                        c.round2(&inset(&b[i], -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 {
                        c.round2(&b[i], s(19), ga, gb);
                    } else {
                        c.round(&b[i], s(19), op(k.hover));
                    }
                    c.text(tr(if i == 1 { ok } else { "Batal" }), &b[i], &self.fonts.semi, if i == 1 { self.on_grad() } else { k.text }, CENTER);
                }
            }
        }
        buf.copy_to(dc, 0, 0);
    }
}
