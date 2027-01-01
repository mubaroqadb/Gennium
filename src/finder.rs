//! One box for everything: an address or words for the web, the open tabs, bookmarks and history, and the commands and
//! settings of Gennium. It is the address box of the toolbar, and the whole of a new tab.
use super::ui::*;
use super::*;

#[derive(Clone)]
pub(super) enum What {
    /// What the Enter key does anyway: open this address.
    Go(String),
    Tab(u64),
    /// Its place among the bookmarks, when it is one.
    Page(String, Option<usize>),
    Folder(usize),
    Do(Cmd),
    Douse,
    Section(usize),
}

#[derive(Clone)]
pub(super) struct Found {
    pub what: What,
    /// The heading it stands under; the first one of each shows it.
    group: &'static str,
    title: String,
    sub: String,
    /// The shortcut, or what happens.
    end: String,
}

/// At most this many of each kind.
const TABS: usize = 3;
const PAGES: usize = 4;
const ACTS: usize = 3;
const MARKED: usize = 6;
const RECENT: usize = 4;

/// Every word is somewhere in it.
fn has(text: &str, words: &[&str]) -> bool {
    let t = text.to_lowercase();
    words.iter().all(|w| t.contains(w))
}

impl App {
    /// What fits the words in the box. `go` is the address that the Enter key opens for them.
    pub(super) fn look_for(&self, text: &str, go: Option<String>) -> Vec<Found> {
        let low = text.trim().to_lowercase();
        let words: Vec<&str> = low.split_whitespace().collect();
        if words.is_empty() {
            return self.at_rest();
        }
        let mut out = Vec::new();
        let go = go.unwrap_or_else(|| store::undecided(text, store::resolve(text, self.set.search_base())));
        let search = go.starts_with(self.set.search_base().split("{}").next().unwrap_or("\0"));
        out.push(Found { title: if search { trf("Cari “{}” di web", &[&text.trim()]) } else { short(&go).into() }, what: What::Go(go), group: "", sub: String::new(), end: "↵".into() });
        let tabs = self.tabs.iter().enumerate().filter(|(i, t)| *i != self.active && has(&format!("{} {}", t.label(), t.address()), &words));
        out.extend(tabs.take(TABS).map(|(_, t)| Found { what: What::Tab(t.id), group: "Tab", title: t.label().into(), sub: short(t.address()).into(), end: tr("Pindah ke tab").into() }));
        for b in store::suggest(text, &self.marks, &self.history, PAGES + TABS).into_iter().filter(|b| !self.tabs.iter().any(|t| t.url == b.url)).take(PAGES) {
            let mark = self.marks.iter().position(|m| m.url == b.url);
            out.push(Found { sub: short(&b.url).into(), what: What::Page(b.url, mark), group: if mark.is_some() { "Bookmark" } else { "Riwayat" }, title: b.title, end: String::new() });
        }
        // One letter fits nearly every command.
        if low.chars().count() > 1 {
            let mut acts: Vec<Found> = keys::ACTS.iter().filter(|a| has(tr(a.label), &words)).map(|a| Found { what: What::Do(a.command()), group: "Perintah", title: tr(a.label).into(), sub: String::new(), end: keys::text(a.command()) }).collect();
            if self.sleepable() > 0 && has(tr("Padamkan tab lain"), &words) {
                acts.insert(0, Found { what: What::Douse, group: "Perintah", title: tr("Padamkan tab lain").into(), sub: String::new(), end: String::new() });
            }
            out.extend(acts.into_iter().take(ACTS));
            let sections = SECTIONS.iter().enumerate().filter(|(_, s)| has(&format!("{} {}", tr(s.0), tr(s.1)), &words));
            out.extend(sections.take(ACTS).map(|(i, s)| Found { what: What::Section(i), group: "Pengaturan", title: tr(s.0).into(), sub: tr(s.1).into(), end: String::new() }));
        }
        out
    }

    /// A new tab before anything is typed: the bookmarks, and where the user was last.
    fn at_rest(&self) -> Vec<Found> {
        let mut out = Vec::new();
        if self.tabs[self.active].page != Page::Home {
            return out;
        }
        if self.part(TILES) {
            for e in entries(&self.marks, "").into_iter().take(MARKED) {
                out.push(match e {
                    Entry::Folder(i, n) => Found { what: What::Folder(i), group: "Bookmark", title: self.marks[i].folder.clone(), sub: n.to_string(), end: String::new() },
                    Entry::Mark(i) => Found { what: What::Page(self.marks[i].url.clone(), Some(i)), group: "Bookmark", title: self.marks[i].title.clone(), sub: short(&self.marks[i].url).into(), end: String::new() },
                    Entry::Up => continue,
                });
            }
        }
        if self.part(LATELY) && !self.private && self.tabs[self.active].burn.is_none() {
            let mut seen: Vec<&str> = Vec::new();
            for v in self.history.iter().rev().take(200) {
                let host = host_of(&v.url);
                if host.is_empty() || v.title.is_empty() || seen.contains(&host) || self.marks.iter().any(|m| host_of(&m.url) == host) {
                    continue;
                }
                seen.push(host);
                out.push(Found { what: What::Page(v.url.clone(), None), group: "Terakhir dibuka", title: v.title.clone(), sub: short(&v.url).into(), end: String::new() });
                if seen.len() == RECENT {
                    break;
                }
            }
        }
        out
    }

    /// Keep the list of a new tab in step with what it shows.
    pub(super) fn sync_rest(&mut self) {
        if self.tabs[self.active].page != Page::Home {
            return;
        }
        let empty = self.edit_text().trim().is_empty();
        let now = (self.tabs[self.active].id, empty, self.marks.len(), self.history.len(), self.set.home);
        if empty && now != self.sugg_for {
            self.sugg = self.at_rest();
            self.sugg_sel = -1;
        }
        self.sugg_for = now;
    }

    pub(super) fn take(&mut self, i: usize) {
        let Some(f) = self.sugg.get(i).cloned() else { return };
        let (id, blank) = (self.cur().id, self.cur().page == Page::Home && self.cur().burn.is_none() && !self.cur().pinned);
        self.typed = false;
        self.fill = None;
        self.shown_url.1 = "\0".into();
        self.hide_suggest();
        match f.what {
            What::Go(u) | What::Page(u, _) => self.navigate(&u),
            What::Tab(to) => {
                self.handle(Ev::Front(to));
                // The empty tab was only there to look for the other one.
                if let Some(i) = self.index(id).filter(|_| blank && self.tabs.len() > 1) {
                    self.close(i, true);
                }
            }
            What::Folder(i) => self.modals.push(Modal::FolderList(i)),
            What::Do(c) => self.command(c),
            What::Douse => self.handle(Ev::Douse),
            What::Section(i) => self.handle(Ev::Section(i)),
        }
    }

    /// Top and height of every row, and whether a heading stands above it. `large`: on a new tab.
    pub(super) fn found_rows(&self, large: bool) -> Vec<(bool, i32, i32)> {
        let (head, row) = if large { (self.s(30), self.s(42)) } else { (self.s(25), self.s(32)) };
        let (mut y, mut group) = (self.s(if large { 8 } else { 5 }), "");
        self.sugg
            .iter()
            .map(|f| {
                let titled = f.group != std::mem::replace(&mut group, f.group);
                y += if titled { head } else { 0 };
                y += row;
                (titled, y - row, row)
            })
            .collect()
    }
    pub(super) fn found_height(&self, large: bool) -> i32 {
        self.found_rows(large).last().map_or(0, |r| r.1 + r.2 + self.s(if large { 10 } else { 5 }))
    }

    /// The list in `r`. On a new tab its rows can be clicked, and whatever does not fit is left out.
    pub(super) fn paint_found(&self, c: &Canvas, r: RECT, large: bool) -> Vec<(RECT, Hit)> {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let k = self.col();
        let edge = s(if large { 20 } else { 12 });
        let mut hits = Vec::new();
        for (i, (f, (titled, y, h))) in self.sugg.iter().zip(self.found_rows(large)).enumerate() {
            let row = rect(r.left, r.top + y, r.right - r.left, h);
            if row.bottom > r.bottom {
                break;
            }
            if titled {
                c.text(tr(f.group), &rect(r.left + edge, row.top - s(if large { 28 } else { 24 }), r.right - r.left - 2 * edge, s(26)), &self.fonts.small, k.dim, LEFT);
            }
            let hit = match f.what {
                What::Page(_, Some(m)) => Hit::Mark(m),
                What::Folder(m) => Hit::Folder(m),
                _ => Hit::Found(i),
            };
            let g = if large { self.glow(hit) } else { 0.0 };
            let on = i as i32 == self.sugg_sel;
            if on || g > 0.0 {
                c.round(&rect(row.left + s(6), row.top, row.right - row.left - s(12), h), s(8), op(if on { k.hover } else { lerp(k.field, k.hover, g) }));
            }
            let d = s(18);
            let ir = rect(r.left + edge, (row.top + row.bottom - d) / 2, d, d);
            let glyph = match &f.what {
                What::Go(_) if f.title.starts_with(short_of(&f.what)) => "\u{E774}",
                What::Go(_) => "\u{E721}",
                What::Folder(_) => "\u{E8B7}",
                What::Do(a) => glyph(*a),
                What::Douse => "\u{E708}",
                What::Section(i) => SECTIONS[*i].2,
                _ => "",
            };
            let url = match &f.what {
                What::Page(u, _) => u.clone(),
                What::Tab(id) => self.index(*id).map_or(String::new(), |i| self.tabs[i].url.clone()),
                _ => String::new(),
            };
            if !glyph.is_empty() {
                c.text(glyph, &ir, &self.fonts.icon, if on { self.ac() } else { k.dim }, CENTER);
            } else if url.is_empty() {
                c.logo(ir.left, ir.top, d);
            } else {
                self.badge(c, &url, &f.title, ir.left, ir.top, d, self.logo(host_of(&url)).as_ref());
            }
            let mut right = r.right - edge;
            if !f.end.is_empty() {
                let tw = c.text_width(&f.end, &self.fonts.small);
                c.text(&f.end, &rect(right - tw - s(2), row.top, tw + s(2), h), &self.fonts.small, if on { k.text } else { k.dim }, RIGHT);
                right -= tw + s(16);
            }
            let x = ir.right + s(14);
            let room = right - x;
            let tw = (c.text_width(&f.title, &self.fonts.bold) + s(2)).min(if f.sub.is_empty() { room } else { room * 3 / 5 });
            c.text(&f.title, &rect(x, row.top, tw, h), &self.fonts.bold, k.text, LEFT);
            if !f.sub.is_empty() {
                c.text(&f.sub, &rect(x + tw + s(10), row.top, room - tw - s(10), h), &self.fonts.small, k.dim, LEFT);
            }
            hits.push((row, hit));
        }
        hits
    }

    /// The box of a new tab, on the page: without its list.
    pub(super) fn home_box(&self) -> RECT {
        let (w, h) = (self.content.right - self.content.left, self.content.bottom - self.content.top);
        let wide = self.s(680).min(w - self.s(48));
        // Beside the planet, or in the middle when there is no room for both.
        let x = if w >= self.s(1000) { self.s(80) } else { (w - wide) / 2 };
        rect(x, self.content.top + (h / 9).clamp(self.s(16), self.s(84)), wide, self.s(60))
    }

    pub(super) fn paint_home(&mut self, buf: &Surface) {
        let (w, h) = (self.content.right.max(1), (self.content.bottom - self.content.top).max(1));
        let top = self.content.top;
        let k = self.col();
        let c = Canvas::new(buf);
        if self.land() {
            self.wall = None;
            self.paint_land(&c, &self.content, self.dark);
        } else if self.plain_wall() {
            self.wall = None;
            c.fill(&self.content, k.page);
        } else {
            self.prepare_wall(buf.dc, w, h);
            match &self.wall {
                Some((_, sf)) if sf.w == w && sf.h == h => sf.copy_to(buf.dc, 0, top),
                Some((_, sf)) => sf.stretch_to(buf.dc, 0, top, w, h),
                None => c.fill(&self.content, look::DEEP),
            }
        }
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let b = self.home_box();
        let foot = s(52);
        let list = self.found_height(true).min((self.content.bottom - foot - b.bottom).max(0));
        let card = RECT { bottom: b.bottom + if list > s(40) { list } else { 0 }, ..b };
        c.round(&inset(&card, -s(1).max(1)), s(13), op(k.hover));
        c.round(&card, s(12), op(k.field));
        self.hits.push((b, Hit::Omni));
        c.text("\u{E721}", &rect(b.left + s(16), b.top, s(28), b.bottom - b.top), &self.fonts.icon, self.ac(), CENTER);
        if self.edit_text().is_empty() {
            c.text(tr("Cari, alamat, atau perintah"), &RECT { left: b.left + s(62), right: b.right - s(20), ..b }, &self.fonts.find, k.dim, LEFT);
        }
        if list > s(40) {
            c.fill(&rect(b.left, b.bottom, b.right - b.left, 1), k.hover);
            let hits = self.paint_found(&c, RECT { top: b.bottom, ..card }, true);
            self.hits.extend(hits);
        }

        // At the bottom, what is worth knowing: how long a Meteor tab lasts, or what was kept out.
        let ink = if self.land() || self.plain_wall() { k.dim } else { look::SOFT };
        let line = rect(b.left, self.content.bottom - s(44), b.right - b.left, s(32));
        if let Some(end) = self.tabs[self.active].burn {
            let left = end.saturating_duration_since(Instant::now()).as_secs();
            c.text("\u{ECAD}", &RECT { right: line.left + s(20), ..line }, &self.fonts.icon, ink, CENTER);
            c.text(&trf("Tab Meteor  ·  habis terbakar dalam {} menit  ·  tanpa riwayat", &[&left.div_ceil(60)]), &RECT { left: line.left + s(28), ..line }, &self.fonts.ui, ink, LEFT);
        } else if engine::BLOCK_COUNT.get() > 0 {
            let text = blocked(engine::BLOCK_COUNT.get());
            let g = self.glow(Hit::Shield);
            let fg = lerp(ink, self.ac(), g);
            c.text("\u{EA18}", &RECT { right: line.left + s(20), ..line }, &self.fonts.icon, fg, CENTER);
            let tw = c.text_width(&text, &self.fonts.ui) + s(4);
            c.text(&text, &rect(line.left + s(28), line.top, tw, s(32)), &self.fonts.ui, fg, LEFT);
            self.hits.push((rect(line.left, line.top, tw + s(32), s(32)), Hit::Shield));
        }
    }

    /// The first wallpaper is not a picture: it is drawn with the page, in the size and the colors of the moment.
    pub(super) fn land(&self) -> bool {
        self.set.wallpaper == "tema:0"
    }

    /// A planet that rises behind three ridges, by night or by day.
    pub(super) fn paint_land(&self, c: &Canvas, r: &RECT, night: bool) {
        let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        let (sky, ridges, planet, bands, ring) = if night {
            (if self.black() { 0 } else { look::DEEP }, [0x06_2029, 0x09_303b, 0x0d_414c], 0x4b_7273, 0x62_8c8a, 0xdc_b14a)
        } else {
            (self.col().page, [0xd9_e4e1, 0xc4_d5d1, 0xad_c4bf], 0x86_b9b1, 0xa0_cac3, 0xc7_9a2e)
        };
        c.fill(r, sky);
        // The drawing keeps its proportions and stands on the lower edge.
        let u = (h / 860.0).min(w / 900.0).max(0.12);
        let (x0, foot) = (r.left as f32, r.bottom as f32);
        if night {
            for i in 0..34u32 {
                let spread = |n: u32| (i.wrapping_mul(n).wrapping_add(n >> 7) % 997) as f32 / 997.0;
                let at = (x0 + w * spread(6173), r.top as f32 + (h * 0.62) * spread(3271));
                c.outline(&[mark::disc(at, (0.8 + spread(811)) * u.max(0.5))], 0x70cf_d6d6);
            }
        }
        let mid = (x0 + w * 0.80, foot - 236.0 * u);
        let big = 124.0 * u;
        c.outline(&[mark::orbit(mid, 232.0 * u, 7.0 * u, false), mark::orbit(mid, 206.0 * u, 2.0 * u, false)], op(ring));
        c.outline(&[mark::disc(mid, big)], op(planet));
        for (y, t) in [(-0.34f32, 0.085f32), (0.02, 0.13), (0.36, 0.07)] {
            c.outline(&[mark::belt(mid, big, y, t)], op(bands));
        }
        c.outline(&[mark::orbit(mid, 232.0 * u, 7.0 * u, true), mark::orbit(mid, 206.0 * u, 2.0 * u, true)], op(ring));
        for (i, col) in ridges.into_iter().enumerate() {
            let (base, tall, wave, at) = [(150.0, 30.0, 520.0, 0.6), (92.0, 22.0, 640.0, 2.4), (40.0, 14.0, 760.0, 4.4)][i];
            let line = |x: f32| {
                let p = x / u / wave * std::f32::consts::TAU + at;
                foot - (base + tall * (0.65 * p.sin() + 0.35 * (p * 1.7 + at).sin())) * u
            };
            let step = (w / 160.0).max(3.0);
            let mut p: Vec<(f32, f32)> = (0..=(w / step).ceil() as usize).map(|n| (x0 + (n as f32 * step).min(w), line((n as f32 * step).min(w)))).collect();
            p.extend([(x0 + w, foot), (x0, foot)]);
            c.outline(&[p], op(col));
        }
    }
}

/// The address behind a row for the Enter key, as it is written when that is what the row says.
fn short_of(w: &What) -> &str {
    match w {
        What::Go(u) => short(u),
        _ => "\0",
    }
}

/// The icon of a command that has a shortcut.
fn glyph(c: Cmd) -> &'static str {
    match c {
        Cmd::NewTab => "\u{E710}",
        Cmd::Burn => "\u{ECAD}",
        Cmd::Jar => "\u{E7B8}",
        Cmd::CloseTab => "\u{E8BB}",
        Cmd::Reopen => "\u{E7A7}",
        Cmd::NextTab | Cmd::Forward => "\u{E72A}",
        Cmd::PrevTab | Cmd::Back => "\u{E72B}",
        Cmd::FocusUrl => "\u{E721}",
        Cmd::Reload => "\u{E72C}",
        Cmd::Home => "\u{E80F}",
        Cmd::Star | Cmd::Bookmarks | Cmd::ToggleBar => "\u{E734}",
        Cmd::History => "\u{E81C}",
        Cmd::Downloads => "\u{E896}",
        Cmd::SavePage => "\u{E74E}",
        Cmd::Private => "\u{E727}",
        Cmd::Fullscreen => "\u{E740}",
        Cmd::Translate => "\u{F2B7}",
        Cmd::SideTabs => "\u{E90C}",
        _ => "\u{E8A7}",
    }
}
