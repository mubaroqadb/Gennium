//! Picking many bookmarks on the Bookmarks page, to delete them or move them to a folder in one go. The picked ones are
//! remembered by their address, because their places in the list change.
use super::ui::*;
use super::*;

/// What the buttons and keys do.
pub(super) const START: u8 = 0;
pub(super) const ALL: u8 = 1;
pub(super) const MOVE: u8 = 2;
pub(super) const DEL: u8 = 3;
pub(super) const DONE: u8 = 4;

/// Height of the bar that stays below the search box, with its gap.
pub(super) const BAR: i32 = 40;
/// How far a picking box moves the rest of its row.
pub(super) const BOX: i32 = 30;

#[derive(Default)]
pub(super) struct Picks {
    urls: std::collections::HashSet<String>,
    /// The row that was clicked last: with Shift, everything between it and the next one follows.
    last: Option<Entry>,
}

/// A key on the Bookmarks page while bookmarks are being picked.
pub fn key(vk: u16, ctrl: bool) -> Option<Ev> {
    let what = match VIRTUAL_KEY(vk) {
        VK_A if ctrl => ALL,
        VK_DELETE if !ctrl => DEL,
        // The Delete key of a Mac.
        VK_BACK if cfg!(target_os = "macos") => DEL,
        VK_ESCAPE => DONE,
        _ => return None,
    };
    PICKING.get().then_some(Ev::Picks(what))
}

/// The rows that a click on row `i` covers: with `last`, also everything between the two. Another folder or other search
/// words may have come between the clicks; then `last` is not there.
fn reach(rows: &[Entry], last: Option<Entry>, i: usize) -> std::ops::RangeInclusive<usize> {
    let from = rows.iter().position(|e| Some(*e) == last).unwrap_or(i);
    from.min(i)..=from.max(i)
}

impl App {
    /// Picking ends when its page is left.
    pub(super) fn sync_picks(&mut self) {
        if self.tabs[self.active].page != Page::Bookmarks || self.marks.is_empty() {
            self.picks = None;
        }
        PICKING.set(self.picks.is_some());
    }

    /// The picked bookmarks that are still there.
    pub(super) fn picked(&self) -> Vec<usize> {
        let Some(p) = &self.picks else { return vec![] };
        (0..self.marks.len()).filter(|i| p.urls.contains(&self.marks[*i].url)).collect()
    }

    /// The picked bookmarks for moving. A folder in the list takes its name and its own folders along; what was found by
    /// searching, or picked in another folder, moves alone.
    fn load(&self) -> Load {
        let dir = self.open_dir();
        let shown = self.seek.trim().is_empty();
        self.picked().into_iter().map(|i| {
            let f = &self.marks[i].folder;
            (i, if shown && inside(f, dir) { below(f, dir).into() } else { String::new() })
        }).collect()
    }

    /// The bookmarks that a row of the page stands for: one, or everything in a folder.
    fn behind(&self, e: Entry) -> Vec<usize> {
        match e {
            Entry::Up => vec![],
            Entry::Mark(i) => vec![i],
            Entry::Folder(i, _) => {
                let f = step(&self.marks[i].folder, self.open_dir());
                (i..self.marks.len()).filter(|k| inside(&self.marks[*k].folder, f)).collect()
            }
        }
    }

    /// The bookmarks behind all rows together.
    fn listed(&self) -> Vec<usize> {
        if self.seek.trim().is_empty() {
            (0..self.marks.len()).filter(|i| inside(&self.marks[*i].folder, self.open_dir())).collect()
        } else {
            self.mark_rows().into_iter().flat_map(|e| self.behind(e)).collect()
        }
    }

    /// Whether all and whether any of these bookmarks are picked.
    fn share(&self, which: &[usize]) -> (bool, bool) {
        let Some(p) = &self.picks else { return (false, false) };
        let n = which.iter().filter(|i| p.urls.contains(&self.marks[**i].url)).count();
        (n > 0 && n == which.len(), n > 0)
    }

    fn pick(&mut self, which: &[usize], on: bool) {
        let Some(p) = &mut self.picks else { return };
        for i in which {
            let u = &self.marks[*i].url;
            if on { p.urls.insert(u.clone()); } else { p.urls.remove(u); }
        }
    }

    /// A click on the box of row `i`.
    pub(super) fn pick_mark(&mut self, i: usize) {
        let rows = self.mark_rows();
        let (Some(row), Some(p)) = (rows.get(i), &mut self.picks) else { return };
        let last = p.last.replace(*row);
        let on = !self.share(&self.behind(*row)).0;
        let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
        let which: Vec<usize> = rows[reach(&rows, last.filter(|_| shift), i)].iter().flat_map(|e| self.behind(*e)).collect();
        self.pick(&which, on);
    }

    pub(super) fn picks_go(&mut self, what: u8) {
        match what {
            START => self.picks = Some(Picks::default()),
            ALL => {
                let all = self.listed();
                self.pick(&all, !self.share(&all).0);
            }
            MOVE => self.modals.push(Modal::MoveMenu(self.load())),
            DEL if !self.picked().is_empty() => self.modals.push(Modal::AskPicks),
            DONE => self.picks = None,
            _ => {}
        }
    }

    pub(super) fn picks_delete(&mut self) {
        if let Some(p) = self.picks.take() {
            self.marks.retain(|m| !p.urls.contains(&m.url));
            self.save_marks();
        }
    }

    /// The box of a row.
    pub(super) fn row_box(&self, c: &Canvas, x: i32, cy: i32, e: Entry, glow: f32) {
        self.pick_box(c, x, cy, &self.behind(e), glow);
    }

    fn pick_box(&self, c: &Canvas, x: i32, cy: i32, which: &[usize], glow: f32) {
        let (k, s, a) = (self.col(), |v: i32| self.s(v), op(self.ac()));
        let r = rect(x, cy - s(9), s(18), s(18));
        let (all, some) = self.share(which);
        if !some {
            return c.ring(&r, s(5), s(2), op(lerp(k.dim, self.ac(), glow)));
        }
        c.round(&r, s(5), a);
        if all {
            c.text("\u{E73E}", &r, &self.fonts.tiny, self.on_grad(), CENTER);
        } else {
            c.round(&rect(x + s(4), cy - s(1), s(10), s(2)), 0, op(self.on_grad()));
        }
    }

    /// The bar with what can be done with the picked ones. It stays in place while the list scrolls below it. The rows
    /// drawn before it are `hits[from..]`.
    pub(super) fn paint_picks(&mut self, c: &Canvas, from: usize, x: i32, w: i32) {
        let (k, dpi) = (self.col(), self.dpi);
        let s = move |v: i32| v * dpi / 96;
        let top = self.seek_rect().bottom + s(8);
        let end = top + s(BAR);
        for (r, _) in &mut self.hits[from..] {
            r.top = r.top.max(end);
        }
        c.fill(&RECT { top, bottom: end, ..self.content }, k.page);
        let n = self.picked().len();
        let mut right = x + w;
        // Names while there is room for all of them, otherwise only the symbols.
        let buttons = [(DONE, "\u{E711}", "Selesai"), (DEL, "\u{E74D}", "Hapus"), (MOVE, "\u{E8DE}", "Pindahkan ke folder")];
        let buttons = &buttons[..if n > 0 { 3 } else { 1 }];
        let wide = |t: &str| c.text_width(tr(t), &self.fonts.semi) + s(56);
        let named = buttons.iter().map(|b| wide(b.2) + s(8)).sum::<i32>() < w - s(190);
        let sizes: Vec<i32> = buttons.iter().map(|b| if named { wide(b.2) } else { s(KNOB) }).collect();
        for ((what, glyph, name), bw) in buttons.iter().zip(sizes) {
            let r = rect(right - bw, top, bw, s(KNOB));
            if named {
                self.pill(c, r, glyph, name, Hit::Pick(*what), false);
            } else {
                self.button(c, r, glyph, Hit::Pick(*what), true, None);
            }
            right -= bw + s(8);
        }
        let r = RECT { left: x, top, right, bottom: top + s(KNOB) };
        let g = self.glow(Hit::Pick(ALL));
        let cy = (r.top + r.bottom) / 2;
        self.pick_box(c, x + s(18), cy, &self.listed(), g);
        let name = if n > 0 { trf("{} dipilih", &[&n]) } else { tr("Pilih semua").into() };
        c.text(&name, &RECT { left: x + s(18 + BOX), ..r }, &self.fonts.semi, lerp(k.dim, k.text, 0.6 + g * 0.4), LEFT);
        self.hits.push((r, Hit::Pick(ALL)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_picks_what_is_between() {
        let rows = [Entry::Up, Entry::Mark(4), Entry::Folder(5, 2), Entry::Mark(9)];
        assert_eq!(reach(&rows, Some(Entry::Mark(4)), 3), 1..=3);
        assert_eq!(reach(&rows, Some(Entry::Mark(9)), 1), 1..=3);
        assert_eq!(reach(&rows, Some(Entry::Mark(7)), 2), 2..=2);
        assert_eq!(reach(&rows, None, 2), 2..=2);
    }
}
