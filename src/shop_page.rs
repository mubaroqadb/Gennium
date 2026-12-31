//! The page of the store: extensions that were tried in Gennium, and the way to all others in the Chrome Web Store. The
//! entries come from `shop.rs`; installing them is what `ext.rs` does with every extension.
use super::ext::LIST;
use super::ui::*;
use super::*;
use crate::crx;
use crate::shop::{self, Catalog, Entry, Works};

/// Search on the website of the Chrome Web Store.
const SEARCH: &str = "https://chromewebstore.google.com/search/%s";
const WARN: u32 = 0xe0912f;
const BAD: u32 = 0xe0263c;

fn state(e: &Entry) -> &'static str {
    tr(match e.works() {
        Works::Yes => "Berjalan di sini",
        Works::Part => "Berjalan sebagian",
        Works::No => "Tidak berjalan di sini",
        Works::Untried => "Belum dicoba di sini",
    })
}

impl App {
    /// The catalog. It is read when the page or the welcome needs it, and let go of in `tick`.
    pub(super) fn shop(&self) -> Rc<Catalog> {
        self.shop.get_or_init(|| Rc::new(shop::open(&self.dir))).clone()
    }

    /// Forget the catalog when nothing shows it.
    pub(super) fn close_shop(&mut self) {
        if self.intro.is_none() && self.tabs.iter().all(|t| !t.shown || t.page != Page::Store) && self.cur().page != Page::Store {
            self.shop.take();
        }
    }

    /// The last row of the page, and Enter in its search box: an extension by its address or id, or the Chrome Web Store
    /// with the same words.
    pub(super) fn beyond_shop(&mut self) {
        let words = self.seek.trim().to_string();
        match crx::meant(&words) {
            Some(id) => self.fetch_ext(id),
            None if words.is_empty() => self.open_new(crx::STORE),
            None => self.open_new(&store::search(&words, SEARCH)),
        }
    }

    pub(super) fn shop_click(&mut self, row: usize) {
        let shop = self.shop();
        match shop.find(&self.seek).get(row) {
            Some(i) => self.modals.push(Modal::Shop(shop.list[*i].id.clone())),
            None => self.beyond_shop(),
        }
    }

    /// The button at the end of an entry.
    pub(super) fn shop_take(&mut self, row: usize) {
        let shop = self.shop();
        let Some(e) = shop.find(&self.seek).get(row).map(|i| &shop.list[*i]) else { return };
        if self.has_ext(&e.id) { self.open_page(Page::Extensions) } else { self.fetch_ext(e.id.clone()) }
    }

    pub(super) fn paint_shop(&mut self, buf: &Surface) {
        let c = Canvas::new(buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        c.fill(&area, k.page);
        let w = s(860).min(area.right - s(40));
        let x = (area.right - w) / 2;
        let shop = self.shop();
        let rows = shop.find(&self.seek);
        let (rh, last, pin) = (s(TWO_ROW), s(LINE_ROW + 6), s(42));
        self.last_row.set((i32::MIN, 0));
        self.scroll_max = (pin + s(14 + BELOW + 20) + rows.len() as i32 * rh + last - (area.bottom - area.top)).max(0);
        let from = self.hits.len();
        let y0 = area.top + pin + s(14) - self.scroll;
        let hero = rect(x, y0, w, s(HERO));
        let sub = if shop.old(&shop::today()) { trf("Daftar ini dari {}. Yang lebih baru belum bisa diambil.", &[&shop.made]) } else { tr("Ekstensi yang sudah dicoba di Gennium").into() };
        let bw = c.text_width(tr("Terpasang"), &self.fonts.semi) + s(62);
        self.hero(&c, hero, tr("Toko"), &sub, bw, "");
        self.pill(&c, rect(hero.right - bw, y0 + s((HERO - KNOB) / 2), bw, s(KNOB)), "\u{EA86}", "Terpasang", Hit::Ext(0, LIST), false);
        let y1 = y0 + s(BELOW);
        // All buttons are as wide as the widest word on them.
        let kw = ["Pasang", "Terpasang", "Mengunduh…"].iter().map(|t| c.text_width(tr(t), &self.fonts.semi)).max().unwrap_or(0) + s(28);
        for (n, i) in rows.iter().enumerate() {
            let r = rect(x, y1 + n as i32 * rh, w, rh);
            if r.top > area.bottom || r.bottom < area.top {
                continue;
            }
            let e = &shop.list[*i];
            self.flat_row(&c, &r, self.glow(Hit::Row(n)).max(self.glow(Hit::Shop(n))));
            self.hits.push((r, Hit::Row(n)));
            let cy = (r.top + r.bottom) / 2;
            let b = rect(r.right - s(18) - kw, cy - s(KNOB / 2), kw, s(KNOB));
            match () {
                _ if self.has_ext(&e.id) => self.pill(&c, b, "", "Terpasang", Hit::Shop(n), false),
                _ if self.ext_busy.as_deref() == Some(&e.id) => c.text(tr("Mengunduh…"), &b, &self.fonts.semi, k.dim, CENTER),
                _ => self.pill(&c, b, "", "Pasang", Hit::Shop(n), true),
            }
            let at = rect(x + s(18), cy - s(14), s(28), s(28));
            match self.ext_image(&e.id) {
                Some(m) => c.image(m, &at),
                None => self.badge(&c, &e.source, &e.name, at.left, at.top, s(28), None),
            }
            // Where it comes from and how it does here have columns of their own while there is room.
            let l = at.right + s(14);
            let free = b.left - s(14) - l;
            let (name, place) = if free >= s(520) { (free * 50 / 100, free * 24 / 100) } else if free >= s(330) { (free * 62 / 100, 0) } else { (free, 0) };
            self.two_lines(&c, l, l + name - s(10), cy, &e.name, e.about(), k.text);
            if place > 0 {
                c.text("Chrome Web Store", &RECT { left: l + name, right: l + name + place - s(10), ..r }, &self.fonts.small, k.dim, LEFT);
            }
            if name < free {
                self.paint_state(&c, e, &RECT { left: l + name + place, right: l + free, ..r });
            }
        }
        let n = rows.len();
        let r = rect(x, y1 + n as i32 * rh, w, last);
        if r.top <= area.bottom && r.bottom >= area.top {
            self.flat_row(&c, &r, self.glow(Hit::Row(n)));
            self.hits.push((r, Hit::Row(n)));
            c.text("\u{E774}", &rect(x + s(18), r.top, s(28), last), &self.fonts.icon, self.ac(), CENTER);
            let words = self.seek.trim().to_string();
            let id = crx::meant(&words);
            let text = match &id {
                Some(_) => tr("Pasang dari Chrome Web Store").to_string(),
                None if words.is_empty() => tr("Ekstensi lain: buka Chrome Web Store").into(),
                None => trf("Cari “{}” di Chrome Web Store", &[&words]),
            };
            let more = id.unwrap_or_else(|| tr("Tombol Pasang di Gennium juga ada di sana").into());
            let (l, end) = (x + s(60), r.right - s(18));
            let (tw, mw) = (c.text_width(&text, &self.fonts.bold) + s(4), c.text_width(&more, &self.fonts.small) + s(4));
            c.text(&text, &RECT { left: l, right: end, ..r }, &self.fonts.bold, k.text, LEFT);
            if l + tw + s(24) + mw < end {
                c.text(&more, &RECT { left: end - mw, right: end, ..r }, &self.fonts.small, k.dim, RIGHT);
            }
        }
        self.paint_seek(&c, from, "Cari, atau tempel alamat dari Chrome Web Store");
    }

    /// Whether it runs on this system: a full dot for yes, a ring for everything else.
    fn paint_state(&self, c: &Canvas, e: &Entry, r: &RECT) {
        let (k, s) = (self.col(), |v: i32| self.s(v));
        let dot = rect(r.left, (r.top + r.bottom) / 2 - s(4), s(8), s(8));
        let ink = match e.works() {
            Works::Yes => self.ac(),
            Works::Part => WARN,
            Works::No => BAD,
            Works::Untried => k.dim,
        };
        c.round(&dot, s(4), op(ink));
        if e.works() != Works::Yes {
            c.round(&inset(&dot, s(2)), s(2), op(k.page));
        }
        c.text(state(e), &RECT { left: dot.right + s(8), ..*r }, &self.fonts.small, k.dim, LEFT);
    }

    /// What counts before installing an entry.
    pub(super) fn open_facts(&mut self, id: &str) {
        let shop = self.shop();
        let Some(e) = shop.list.iter().find(|e| e.id == id) else { return };
        let may = crx::access(&e.may);
        let mut here = state(e).to_string();
        if !e.note().is_empty() {
            here = format!("{here}: {}", e.note());
        }
        let facts = vec![
            (tr("Asal"), "Chrome Web Store".to_string()),
            (tr("Bisa"), if may.is_empty() { tr("Ekstensi ini tidak meminta izin khusus.").into() } else { may.join("\n") }),
            (tr("Di sini"), format!("{here}\n{}", trf("Dicoba dengan versi {} pada {}", &[&e.tried.version, &e.tried.date]))),
            (tr("Sumber"), short(&e.source).to_string()),
        ];
        let done = self.has_ext(id);
        let card = Card { name: e.name.clone(), by: trf("oleh {}", &[&e.by]), facts, source: e.source.clone(), id: id.into(), done };
        self.show_card(card);
    }
}
