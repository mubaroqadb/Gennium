//! The rail: the tabs at the side of the window, as tall as the window itself, with the pinned ones on top and the memory
//! they take at the bottom. A tab that sleeps takes hardly any memory, and hardly any room here.
use super::ui::*;
use super::*;

/// Width of the rail, of its icons alone, and of what is left of it when it is closed.
pub(super) const WIDE: i32 = 256;
const SLIM: i32 = 60;
const SHUT: i32 = 8;
/// The row beside the window buttons, the row of icons at the bottom, and the memory above it.
const TOP: i32 = 46;
const FOOT: i32 = 44;
const LOAD: i32 = 54;
/// Heights of a tab that is awake, of one that sleeps, and of the name of a group.
const AWAKE: i32 = 38;
const ASLEEP: i32 = 27;
const HEAD: i32 = 34;
/// Pinned tabs beside each other.
const PINS: i32 = 5;

#[derive(Clone, Copy)]
enum Slot { Head(u8), Tab(usize), New }

impl App {
    /// Width of the rail. In narrow windows only its icons, and in the narrowest only the strip that opens it, so that the
    /// address keeps its place on the toolbar beside it.
    pub(super) fn side_w(&self, w: i32) -> i32 {
        match self.set.side_tabs && !self.bar_hidden() {
            false => 0,
            true if self.set.side_shut || self.side_tight(w) => self.s(SHUT),
            true if self.set.side_slim || w < self.s(880) + self.tail() => self.s(SLIM),
            true => self.s(WIDE),
        }
    }

    /// There is no room for the rail at all in a window `w` wide.
    pub(super) fn side_tight(&self, w: i32) -> bool {
        w < self.s(520) + self.tail()
    }

    /// The rail is open and shows the memory and the buttons that otherwise have their place on the toolbar.
    pub(super) fn rail_tells(&self) -> bool {
        let w = self.client_w();
        self.set.side_tabs && self.side_w(w) == self.s(WIDE)
    }

    /// Megabytes that one tab takes, or 0 when nobody can tell.
    pub(super) fn weight(&self, i: usize) -> u64 {
        let t = &self.tabs[i];
        let place = if t.sleeps() || t.page != Page::Web { 0 } else { t.view.as_ref().map_or(0, |v| v.place()) };
        // One process can show several pages; they share it evenly.
        self.mem.iter().filter(|m| place != 0 && m.pages.contains(&place)).map(|m| m.bytes / m.pages.len() as u64).sum::<u64>() / 1_048_576
    }

    /// What the list shows, from top to bottom, each with its height.
    fn slots(&self) -> Vec<(Slot, i32)> {
        let (mut out, mut prev) = (Vec::new(), 0u8);
        for (i, t) in self.tabs.iter().enumerate().filter(|(_, t)| !t.pinned) {
            if t.group != 0 && t.group != prev {
                out.push((Slot::Head(t.group), self.s(HEAD)));
            }
            prev = t.group;
            if t.group == 0 || !self.groups.get(t.group as usize - 1).is_some_and(|g| g.collapsed) {
                out.push((Slot::Tab(i), self.s(if t.sleeps() && i != self.active { ASLEEP } else { AWAKE })));
            }
        }
        out.push((Slot::New, self.s(AWAKE)));
        out
    }

    /// On a surface as tall as the window. What can be clicked is noted from its upper left corner.
    pub(super) fn paint_rail(&mut self, buf: &Surface) {
        let c = Canvas::new(buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let base = self.bar_color();
        let (w, h) = (buf.w, buf.h);
        c.fill(&rect(0, 0, w, h), base);
        if w < s(40) {
            // Closed until the cursor touches it: only a strip with a small grip.
            c.round(&rect((w - s(3)) / 2, h / 2 - s(22), s(3), s(44)), s(1), op(lerp(k.hover, k.dim, 0.5)));
            return;
        }
        let slim = w < s(120);
        let edge = s(if slim { 8 } else { 10 });
        let iw = w - 2 * edge;

        let pins: Vec<usize> = (0..self.tabs.len()).filter(|i| self.tabs[*i].pinned).collect();
        let cols = if slim { 1 } else { PINS };
        let rows = (pins.len() as i32 + cols - 1) / cols;
        let top = s(TOP) + if rows > 0 { rows * s(AWAKE + 6) + s(8) } else { 0 };
        let foot = s(if slim { FOOT + 20 } else { FOOT + LOAD });
        let bottom = (h - foot).max(top);

        let slots = self.slots();
        let tall: i32 = slots.iter().map(|s| s.1).sum();
        let view = bottom - top;
        let id = self.tabs[self.active].id;
        if id != self.side_seen {
            // Bring the tab in front into view, once.
            self.side_seen = id;
            let mut y = 0;
            for (sl, hh) in &slots {
                if matches!(sl, Slot::Tab(i) if *i == self.active) {
                    self.side_scroll = self.side_scroll.min(y).max(y + hh - view);
                }
                y += hh;
            }
        }
        self.side_scroll = self.side_scroll.clamp(0, (tall - view).max(0));
        let from = self.hits.len();
        let mut y = top - self.side_scroll;
        for (sl, hh) in slots {
            if y + hh > top && y < bottom {
                let r = rect(edge, y, iw, hh);
                match sl {
                    Slot::Head(g) => self.rail_group(&c, g, r, slim),
                    Slot::Tab(i) => self.rail_tab(&c, i, r, slim),
                    Slot::New => self.rail_new(&c, r, slim),
                }
            }
            y += hh;
        }
        // Rows that are scrolled under the pinned tabs or the memory must not show, nor catch clicks there.
        c.fill(&rect(0, 0, w, top), base);
        c.fill(&rect(0, bottom, w, h - bottom), base);
        for (r, _) in &mut self.hits[from..] {
            (r.top, r.bottom) = (r.top.clamp(top, bottom), r.bottom.clamp(top, bottom));
        }

        self.rail_top(&c, w, slim);
        let (gap, pw) = (s(6), (iw - (cols - 1) * s(6)) / cols);
        for (n, i) in pins.into_iter().enumerate() {
            let n = n as i32;
            self.rail_pin(&c, i, rect(edge + n % cols * (pw + gap), s(TOP) + n / cols * s(AWAKE + 6), pw, s(AWAKE)));
        }
        if tall > view {
            c.fill(&rect(edge, bottom, iw, 1), k.hover);
        }
        self.rail_load(&c, rect(edge, h - foot, iw, foot - s(FOOT)), slim);
        self.rail_foot(&c, rect(edge, h - s(FOOT), iw, s(FOOT)), slim);
    }

    /// Beside the window buttons of macOS; elsewhere the corner is free for the logo.
    fn rail_top(&mut self, c: &Canvas, w: i32, slim: bool) {
        let s = |v: i32| self.s(v);
        let k = self.col();
        let profile = self.current_profile();
        let name = if self.private { tr("Jendela privat") } else if profile == "default" { "" } else { &profile };
        let mut x = s(18);
        #[cfg(target_os = "macos")]
        if !lang::rtl() {
            x = crate::lights_w(self.screen_dpi) + s(4);
        }
        if x == s(18) && !(slim && cfg!(target_os = "macos")) {
            let d = s(22);
            c.logo(if slim { (w - d) / 2 } else { x }, s(12), d);
            x += s(32);
        }
        if !slim {
            let name = if name.is_empty() && x < s(60) { look::NAME } else { name };
            c.text(name, &RECT { left: x, top: s(6), right: w - s(50), bottom: s(40) }, &self.fonts.semi, k.text, LEFT);
            let r = rect(w - s(44), s(6), s(34), s(34));
            self.button(c, r, "\u{E721}", Hit::Command, true, None);
        }
    }

    fn rail_pin(&mut self, c: &Canvas, i: usize, r: RECT) {
        let (id, on, k) = (self.tabs[i].id, i == self.active, self.col());
        let v = self.glow(Hit::Tab(id));
        c.round(&r, self.s(8), op(if on { k.field } else { lerp(self.bar_color(), k.hover, 0.55 + v * 0.45) }));
        let d = self.s(18);
        self.tab_icon(c, i, rect((r.left + r.right - d) / 2, (r.top + r.bottom - d) / 2, d, d), op(if on { k.field } else { k.hover }));
        self.hits.push((r, Hit::Tab(id)));
    }

    /// The name of a group, after a star in its color.
    fn rail_group(&mut self, c: &Canvas, g: u8, r: RECT, slim: bool) {
        let s = |v: i32| self.s(v);
        let Some(col) = self.group_color(g) else { return };
        let (k, v) = (self.col(), self.glow(Hit::Group(g)));
        if v > 0.0 {
            c.round(&r, s(8), ((v * 160.0) as u32) << 24 | k.hover);
        }
        let x = if slim { (r.left + r.right) / 2 } else { r.left + s(19) };
        c.outline(&[mark::star((x as f32, (r.top + r.bottom) as f32 / 2.0 + s(2) as f32), s(8) as f32)], op(col));
        if !slim {
            c.text(&self.group_label(g), &RECT { left: r.left + s(38), top: r.top + s(4), right: r.right - s(8), bottom: r.bottom }, &self.fonts.semi, k.text, LEFT);
        }
        self.hits.push((r, Hit::Group(g)));
    }

    fn rail_new(&mut self, c: &Canvas, r: RECT, slim: bool) {
        let s = |v: i32| self.s(v);
        let (k, g) = (self.col(), self.glow(Hit::NewTab));
        if g > 0.0 {
            c.round(&r, s(8), ((g * 255.0) as u32) << 24 | k.hover);
        }
        let fg = lerp(k.dim, k.text, g);
        c.text("\u{E710}", &rect(if slim { r.left } else { r.left + s(8) }, r.top, if slim { r.right - r.left } else { s(22) }, r.bottom - r.top), &self.fonts.icon, fg, CENTER);
        if !slim {
            c.text(tr("Tab baru"), &RECT { left: r.left + s(38), right: r.right - s(8), ..r }, &self.fonts.ui, fg, LEFT);
        }
        self.hits.push((r, Hit::NewTab));
    }

    fn rail_tab(&mut self, c: &Canvas, i: usize, r: RECT, slim: bool) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let k = self.col();
        let t = &self.tabs[i];
        let (id, on, asleep, group) = (t.id, i == self.active, t.sleeps() && i != self.active, t.group);
        let audio = (t.audio || t.muted).then_some(t.muted);
        let v = self.glow(Hit::Tab(id)).max(self.glow(Hit::TabClose(id))).max(self.glow(Hit::TabAudio(id)));
        let back = if on { k.field } else { lerp(self.bar_color(), k.hover, v) };
        let mut x = r.left;
        if let Some(col) = self.group_color(group).filter(|_| group != 0 && !slim) {
            // The line of the constellation, with a small star at every tab.
            let at = r.left + s(19);
            c.fill(&rect(at, r.top, s(1).max(1), r.bottom - r.top), lerp(self.bar_color(), col, 0.6));
            c.outline(&[mark::star((at as f32 + 0.5, (r.top + r.bottom) as f32 / 2.0), s(3) as f32)], op(col));
            x += s(26);
        }
        if on || v > 0.0 {
            c.round(&RECT { left: x, ..r }, s(8), op(back));
        }
        self.hits.push((r, Hit::Tab(id)));
        let d = s(if asleep { 14 } else { 18 });
        let ix = if slim { (r.left + r.right - d) / 2 } else { x + s(19) - d / 2 };
        self.tab_icon(c, i, rect(ix, (r.top + r.bottom - d) / 2, d, d), op(back));
        if slim {
            return;
        }
        let mut right = r.right - s(8);
        let mid = (r.top + r.bottom) / 2;
        if v > 0.0 {
            let d = s(if asleep { 20 } else { 22 });
            let cr = rect(right - d, mid - d / 2, d, d);
            let g = self.glow(Hit::TabClose(id));
            if g > 0.0 {
                c.round(&cr, s(6), ((g * 255.0) as u32) << 24 | 0xc9_2a3f);
            }
            c.text("\u{E8BB}", &cr, &self.fonts.tiny, lerp(k.dim, 0xffffff, g), CENTER);
            self.hits.push((cr, Hit::TabClose(id)));
            right -= d + s(4);
        } else if asleep {
            c.outline(&[mark::crescent(((right - s(6)) as f32, mid as f32), dpi as f32 / 96.0 * 4.8)], op(k.dim));
            right -= s(20);
        } else {
            let mb = self.weight(i);
            if mb > 0 {
                let text = mb.to_string();
                let tw = c.text_width(&text, &self.fonts.small);
                c.text(&text, &rect(right - tw - s(2), r.top, tw + s(2), r.bottom - r.top), &self.fonts.small, k.dim, RIGHT);
                right -= tw + s(10);
            }
        }
        if let Some(m) = audio {
            let ar = rect(right - s(22), mid - s(11), s(22), s(22));
            c.text(if m { "\u{E74F}" } else { "\u{E767}" }, &ar, &self.fonts.icon, self.ac(), CENTER);
            self.hits.push((ar, Hit::TabAudio(id)));
            right -= s(26);
        }
        let t = &self.tabs[i];
        let (font, fg) = if on { (&self.fonts.semi, k.text) } else if asleep { (&self.fonts.small, lerp(k.dim, k.text, v)) } else { (&self.fonts.ui, k.text) };
        c.text(t.label(), &RECT { left: x + s(38), right, ..r }, font, fg, LEFT);
    }

    /// The memory in use against its limit: a stretch for every tab that is awake, the one in front in gold, and Gennium
    /// itself last.
    fn rail_load(&mut self, c: &Canvas, r: RECT, slim: bool) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let k = self.col();
        let base = self.bar_color();
        let total = self.mem_total();
        let limit = self.mem_limit();
        let g = self.glow(Hit::Meter);
        if g > 0.0 {
            c.round(&r, s(8), ((g * 255.0) as u32) << 24 | k.hover);
        }
        self.hits.push((r, Hit::Meter));
        let l = r.left + if slim { 0 } else { s(8) };
        let wide = r.right - l - if slim { 0 } else { s(8) };
        if !slim {
            let line = |x: i32| RECT { left: x, top: r.top + s(5), right: r.right - s(8), bottom: r.top + s(31) };
            let label = self.memory_label();
            c.text(&label, &line(l), &self.fonts.title, k.text, LEFT);
            let mut end = r.right - s(8);
            if self.tool(CARBON) {
                let text = self.carbon_label();
                let tw = c.text_width(&text, &self.fonts.small);
                let cr = rect(end - tw - s(24), r.top + s(6), tw + s(24), s(24));
                let v = self.glow(Hit::Carbon);
                c.text(look::LEAF, &rect(cr.left, cr.top, s(20), s(24)), &self.fonts.icon, lerp(k.dim, k.text, v), CENTER);
                c.text(&text, &RECT { left: cr.left + s(22), ..cr }, &self.fonts.small, lerp(k.dim, k.text, v), LEFT);
                self.hits.push((cr, Hit::Carbon));
                end = cr.left - s(3);
            }
            if self.doused.is_none() && self.set.mem_limit > 0 {
                // Measured with zeros, so that it does not come and go with the digits.
                let wide = |t: &str| c.text_width(&t.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect::<String>(), &self.fonts.title);
                let x = l + wide(&label) + s(5);
                let rest = trf("dari {} MB", &[&limit]);
                // Half a sentence helps nobody: in long languages the footprint leaves no room for it.
                if x + c.text_width(&rest, &self.fonts.small) <= end {
                    c.text(&rest, &RECT { top: r.top + s(8), ..line(x) }, &self.fonts.small, k.dim, LEFT);
                }
            }
        }
        let bar = rect(l, r.bottom - s(if slim { 12 } else { 17 }), wide, s(if slim { 6 } else { 9 }));
        c.fill(&bar, lerp(base, k.dim, 0.22));
        let whole = total.max(limit).max(1);
        let long = |mb: u64| (wide as i64 * mb as i64 / whole as i64) as i32;
        let gold = look::gold(self.dark);
        let mut parts: Vec<(u64, u32)> = vec![(self.weight(self.active), gold)];
        parts.extend((0..self.tabs.len()).filter(|i| *i != self.active).map(|i| (self.weight(i), self.ac())));
        let known: u64 = parts.iter().map(|p| p.0).sum();
        parts.push((total.saturating_sub(known), lerp(base, self.ac(), 0.55)));
        let mut x = l;
        for (mb, col) in parts.into_iter().filter(|p| p.0 > 0) {
            let part = long(mb).max(s(2)).min(l + wide - x);
            c.fill(&rect(x, bar.top, (part - s(1).max(1)).max(1), bar.bottom - bar.top), col);
            x += part;
        }
        c.corners(&bar, s(3), op(lerp(base, k.hover, g)));
    }

    fn rail_foot(&mut self, c: &Canvas, r: RECT, slim: bool) {
        let s = |v: i32| self.s(v);
        c.fill(&rect(r.left, r.top, r.right - r.left, 1), self.col().hover);
        let all = [("\u{E896}", Hit::Tool(LOADS as u8)), ("\u{E81C}", Hit::Tool(HISTORY as u8)), ("\u{E734}", Hit::Tool(MARKS as u8)), ("\u{ECAD}", Hit::Burn), ("\u{E713}", Hit::Prefs)];
        let shown = if slim { &all[4..] } else { &all[..] };
        let (d, y) = (s(34), r.top + s(6));
        let room = (r.right - r.left - d) / (shown.len() as i32 - 1).max(1);
        let dim = self.col().dim;
        for (n, (glyph, hit)) in shown.iter().enumerate() {
            let x = if slim { (r.left + r.right - d) / 2 } else { r.left + n as i32 * room };
            self.button(c, rect(x, y, d, d), glyph, *hit, true, Some(dim));
        }
    }

    /// The rail alone, the toolbar alone, or nothing for the whole window.
    fn area(&self, rail: bool, bar: bool) -> Option<RECT> {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        let (side, top) = (self.content.left, self.chrome_h());
        let (x, w, h) = match (rail && side > 0, bar && top > 0) {
            (true, false) => (0, side, r.bottom),
            (false, true) => (side, r.right - side, top),
            _ => return None,
        };
        let x = side_x(x, w, r.right);
        Some(RECT { left: x, top: 0, right: x + w, bottom: h })
    }

    /// The part of the window that hovering changes now, or nothing when that is all of it.
    pub(super) fn soft_area(&self) -> Option<RECT> {
        let (side, top) = (self.content.left, self.chrome_h());
        if self.intro.is_some() || self.tabs.iter().any(|t| t.loading) || self.toggling() {
            return None;
        }
        let (mut rail, mut bar) = (false, false);
        for h in self.anim.keys().chain(&self.hover) {
            for (a, _) in self.hits.iter().filter(|a| a.1 == *h) {
                match (a.right <= side, a.bottom <= top) {
                    (true, _) => rail = true,
                    (_, true) => bar = true,
                    _ => return None,
                }
            }
        }
        self.area(rail, bar)
    }

    /// The same for what changes by itself: the memory, the footprint, and which tabs sleep. Painting takes memory too, so
    /// painting everything for a new number would be the reason for the next one.
    pub(super) fn tick_area(&self) -> Option<RECT> {
        let t = &self.tabs[self.active];
        let page = t.page == Page::Memory || t.page == Page::Home && t.burn.is_some();
        if page || self.intro.is_some() || self.set.side_tabs && !self.rail_tells() {
            return None;
        }
        self.area(self.set.side_tabs, !self.set.side_tabs)
    }
}
