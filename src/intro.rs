//! The first-run welcome: animation, appearance, preferences, and moving from another browser or computer.
use super::ui::*;
use super::*;

pub struct Intro {
    step: u8,
    since: Instant,
    /// Profiles of other browsers, looked up when their step opens, and whether each was brought over.
    from: Vec<(String, PathBuf, bool)>,
}

/// What a step asks.
#[derive(Clone, Copy, PartialEq)]
enum Ask {
    Mood,
    Habits,
    Move,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Passwords,
}

/// The steps after the greeting.
#[cfg(not(target_os = "macos"))]
const STEPS: [Ask; 3] = [Ask::Mood, Ask::Habits, Ask::Move];
#[cfg(target_os = "macos")]
const STEPS: [Ask; 4] = [Ask::Mood, Ask::Habits, Ask::Move, Ask::Passwords];

/// Numbers of the buttons on these steps, next to those of `intro_go`.
const BRING: u8 = 10;
const VAULT: u8 = 30;
/// More profiles than this do not fit; the others are in the settings.
const PROFILES: usize = 4;

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Overshoots the target slightly and comes back, for the logo's entrance.
fn bounce(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * t * t * t + 1.7 * t * t
}

impl App {
    // ---- welcome ----

    /// The password managers in the store that run here: id, name, and what they are.
    fn vaults(&self) -> Vec<(String, String, String)> {
        let shop = self.shop();
        let good = shop.list.iter().filter(|e| e.kind == "passwords" && e.works() == crate::shop::Works::Yes);
        good.take(4).map(|e| (e.id.clone(), e.name.clone(), e.about().to_string())).collect()
    }

    pub(super) fn intro_start(&mut self) {
        self.intro = Some(Intro { step: 0, since: Instant::now(), from: Vec::new() });
        self.is_default = crate::shell::is_default();
        self.scroll = 0;
        let _ = unsafe { SetFocus(Some(self.hwnd)) };
    }

    /// True while something moves quickly; 30 frames per second are enough for the stars on the first screen.
    pub(super) fn intro_moving(&self) -> bool {
        self.intro.as_ref().is_some_and(|i| i.since.elapsed() < Duration::from_millis(if i.step == 0 { 2600 } else { 500 }))
    }

    /// 0 = next, 1 = back, 2 = skip everything, and the buttons of single steps.
    pub(super) fn intro_go(&mut self, how: u8) {
        let Some(i) = &mut self.intro else { return };
        match (how, i.step as usize) {
            (VAULT.., _) => {
                if let Some(id) = self.vaults().get((how - VAULT) as usize).map(|v| v.0.clone()) {
                    self.fetch_ext(id);
                }
                return;
            }
            (BRING.., _) => {
                if let Some((name, from, done)) = i.from.get_mut((how - BRING) as usize).filter(|f| !f.2) {
                    *done = true;
                    let (name, from) = (name.clone(), from.clone());
                    self.import(&name, &from);
                }
                return;
            }
            (0, n) if n < STEPS.len() => i.step += 1,
            (1, 1..) => i.step -= 1,
            _ => {
                self.intro = None;
                self.set.welcomed = true;
                self.save_settings();
                self.focus_content();
                return;
            }
        }
        i.since = Instant::now();
        if i.step > 0 && STEPS[i.step as usize - 1] == Ask::Move && i.from.is_empty() {
            i.from = crate::shell::sources().into_iter().take(PROFILES).map(|(n, f)| (n, f, false)).collect();
        }
    }

    pub(super) fn paint_intro(&mut self, buf: &Surface) {
        let Some(i) = &self.intro else { return };
        let (step, t) = (i.step, i.since.elapsed().as_secs_f32());
        let (w, h) = (buf.w, buf.h);
        let c = Canvas::new(buf);
        let all = rect(0, 0, w, h);
        c.fill(&all, look::DEEP);
        if self.land() {
            self.paint_land(&c, &all, true);
        } else {
            self.prepare_wall(buf.dc, w, h);
        }
        if let Some((_, sf)) = self.wall.as_ref().filter(|_| !self.land()) {
            if sf.w == w && sf.h == h { sf.copy_to(buf.dc, 0, 0) } else { sf.stretch_to(buf.dc, 0, 0, w, h) }
        }
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let ga = op(look::accent(true));
        let dark = if step == 0 { 235.0 - 105.0 * ease(t / 1.6) } else { 110.0 };
        c.shade(&all, (dark as u32) << 24 | look::VEIL);
        if step == 0 {
            self.paint_hello(&c, w, h, t);
        } else {
            self.paint_choices(&c, buf, w, h, step, ease(t / 0.45));
            // step dots
            let count = STEPS.len() as i32;
            for n in 0..count {
                let on = n + 1 == step as i32;
                let dw = if on { s(26) } else { s(8) };
                let x = w / 2 - s(4 + 9 * count) + n * s(18) + if n + 1 > step as i32 { s(18) } else { 0 };
                let r = rect(x, h - s(34), dw, s(8));
                if on { c.round(&r, s(4), ga) } else { c.round(&r, s(4), 0x66ffffff) }
            }
        }
        // the window buttons stay
        for (n, (g, hit)) in [("\u{E8BB}", Hit::Close), ("\u{E922}", Hit::Max), ("\u{E921}", Hit::Min)].into_iter().enumerate().take(super::ui::WINDOW_BUTTONS) {
            let r = rect(w - s(46) * (n as i32 + 1), 0, s(46), s(36));
            let v = self.glow(hit);
            if v > 0.0 {
                c.shade(&r, ((v * 160.0) as u32) << 24 | if hit == Hit::Close { 0xe0263c } else { 0x8a7a9a });
            }
            c.text(g, &r, &self.fonts.tiny, 0xffffff, CENTER);
            self.hits.push((r, hit));
        }
    }

    fn paint_hello(&mut self, c: &Canvas, w: i32, h: i32, t: f32) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let ga = op(look::accent(true));
        // stars rising
        for n in 0..54u32 {
            let r = |k: u32| ((n * 7919 + k * 104_729) % 1000) as f32 / 1000.0;
            let life = (t * (0.07 + r(1) * 0.12) + r(2)).fract();
            let y = h as f32 * (1.05 - life * 1.1);
            let x = w as f32 * r(3) + (t * (0.6 + r(4)) + r(5) * 6.3).sin() * s(26) as f32;
            let d = s(2) + (r(6) * s(5) as f32) as i32;
            let a = ((life * std::f32::consts::PI).sin() * 210.0 * ease(t / 1.2)) as u32;
            c.round(&rect(x as i32, y as i32, d, d), d / 2, a << 24 | ga & 0xffffff);
        }
        // The languages take as many lines as they need, and everything above moves up for them.
        let n = crate::lang::ORDER.map(|i| crate::lang::LANGS[i].0);
        let wide = |part: &[&str]| part.iter().map(|l| c.text_width(l, &self.fonts.semi) + s(26)).sum::<i32>() + s(8);
        let mut lines: Vec<_> = std::iter::once(0..0).collect();
        for i in 0..n.len() {
            let from = lines.last().unwrap().start;
            if i > from && wide(&n[from..=i]) > (w - s(60)).min(s(700)) {
                lines.push(i..i + 1);
            } else {
                *lines.last_mut().unwrap() = from..i + 1;
            }
        }
        let lines: Vec<_> = lines.into_iter().map(|l| (l.clone(), wide(&n[l]))).collect();
        let more = s(40) * (lines.len() as i32 - 1);
        let (cx, cy) = (w / 2, h / 2 - s(96) - more / 2);
        // a wave of light when the logo lands
        for (delay, reach) in [(0.55, 210.0), (0.8, 300.0)] {
            let p = ((t - delay) / 1.3).clamp(0.0, 1.0);
            if p > 0.0 && p < 1.0 {
                let r = (s(70) as f32 + s(1) as f32 * reach * ease(p)) as i32;
                let a = ((1.0 - p) * 170.0) as u32;
                c.arc(&rect(cx - r, cy - r, r * 2, r * 2), s(3), a << 24 | ga & 0xffffff, 0.0, 360.0);
            }
        }
        let grow = bounce((t - 0.15) / 0.75);
        if t > 0.15 {
            for q in 1..=5 {
                let r = (s(34 + q * 22) as f32 * grow) as i32;
                c.round(&rect(cx - r, cy - r, r * 2, r * 2), r, 0x12 << 24 | ga & 0xffffff);
            }
            let d = (s(132) as f32 * grow).max(2.0) as i32;
            c.logo(cx - d / 2, cy - d / 2, d);
        }
        let line = |text: &str, at: f32, y: i32, height: i32, f: &Font| {
            let p = ease((t - at) / 0.6);
            if p > 0.0 {
                let y = y + (s(26) as f32 * (1.0 - p)) as i32;
                c.text(text, &rect(0, y, w, height), f, lerp(look::RISE, 0xffffff, p), CENTER);
            }
        };
        line(tr("Selamat datang di Gennium"), 0.85, cy + s(96), s(60), &self.fonts.hello);
        line(tr("Ringan, lapang, dan sepenuhnya milikmu"), 1.15, cy + s(158), s(30), &self.fonts.title);
        let p = ease((t - 1.5) / 0.6);
        if p > 0.0 {
            let y = cy + s(222) + (s(40) as f32 * (1.0 - p)) as i32;
            // the language is chosen first of all
            for (at, (part, width)) in lines.into_iter().enumerate() {
                self.segments_from(c, cx + width / 2, y + s(18) + at as i32 * s(40), &n[part.clone()], crate::lang::shown(self.set.lang), LANG, part.start);
            }
            let y = y + more;
            self.pill(c, rect(cx - s(90), y + s(58), s(180), s(48)), "", "Mulai", Hit::Intro(0), true);
            let r = rect(cx - s(60), y + s(116), s(120), s(30));
            c.text(tr("Lewati"), &r, &self.fonts.ui, lerp(look::SOFT, 0xffffff, self.glow(Hit::Intro(2))), CENTER);
            self.hits.push((r, Hit::Intro(2)));
        }
    }

    fn paint_choices(&mut self, c: &Canvas, buf: &Surface, w: i32, h: i32, step: u8, e: f32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        // A row, all that is above and below the rows, the name under a wallpaper, and two lines of search engines.
        const ROW: i32 = 50;
        const AROUND: i32 = 136;
        const UNDER: i32 = 24;
        const ENGINES_H: i32 = 2 * (KNOB + 4) + 2;
        let cw = s(760).min(w - s(24));
        let ask = STEPS[(step as usize).clamp(1, STEPS.len()) - 1];
        let from = self.intro.as_ref().map(|i| i.from.clone()).unwrap_or_default();
        let ch = s(match ask {
            Ask::Mood => AROUND + 2 * (106 + UNDER) + 6 + 2 * ROW,
            // The search engines take two lines.
            Ask::Habits => AROUND + 5 * ROW + ENGINES_H,
            Ask::Move => AROUND + ROW * (from.len().max(1) as i32 + 2),
            Ask::Passwords => AROUND + ROW * self.vaults().len() as i32,
        })
        .min(h - s(84));
        let x = (w - cw) / 2 + (s(70) as f32 * (1.0 - e)) as i32;
        let y = ((h - ch) / 2 - s(8)).max(s(38));
        let card = rect(x, y, cw, ch);
        c.round(&inset(&card, -s(5)), s(29), 0x40000000);
        c.round(&card, s(24), op(k.page));
        let (title, sub) = match ask {
            Ask::Mood => (tr("Pilih suasanamu"), tr("Wallpaper di belakang langsung ikut berubah")),
            Ask::Habits => (tr("Atur sesukamu"), tr("Semua ini bisa diubah lagi di Pengaturan")),
            Ask::Move => (tr("Pindah dari browser lama"), tr("Boleh dilewati, dan bisa dilakukan nanti di Pengaturan")),
            Ask::Passwords => (tr("Simpan kata sandimu"), tr("Diunduh dari toko Chrome hanya kalau kamu pilih. Boleh dilewati.")),
        };
        c.logo(x + s(22), y + s(18), s(38));
        c.text(title, &rect(x + s(74), y + s(12), cw - s(94), s(32)), &self.fonts.head, k.text, LEFT);
        c.text(sub, &rect(x + s(74), y + s(43), cw - s(94), s(20)), &self.fonts.ui, k.dim, LEFT);
        let (l, iw) = (x + s(20), cw - s(40));
        let mut yy = y + s(76);
        let rh = s(ROW);
        let last = card.bottom - s(60);
        self.last_row.set((i32::MIN, 0));
        let right = l + iw - s(18);
        match ask {
            Ask::Mood => {
                let tw = (iw - s(24)) / 3;
                let th = (tw * 9 / 16).min((ch - s(AROUND + 2 * UNDER + 6 + ROW)) / 2).max(s(20));
                self.make_thumbs(buf.dc, tw, th);
                for i in 0..scene::NAMES.len() as i32 {
                    let r = rect(l + (i % 3) * (tw + s(12)), yy + (i / 3) * (th + s(UNDER)), tw, th);
                    self.wall_tile(c, buf, r, i as usize, k.page);
                }
                yy += 2 * (th + s(UNDER)) + s(6);
                self.mode_row(c, rect(l, yy, iw, rh));
            }
            Ask::Habits => {
                self.row_card(c, rect(l, yy, iw, rh + s(ENGINES_H)), "", "", right, 0.0);
                self.two_lines(c, l + s(18), right, yy + rh / 2, tr("Mesin pencari"), tr("Dipakai saat ketikan bukan alamat"), k.text);
                let names = ENGINE_ORDER.map(|e| ENGINES[e].0);
                for (n, part) in names.chunks(names.len() / 2).enumerate() {
                    let end = l + s(16) + right - self.probe(c, right, part);
                    self.segments_from(c, end, yy + rh + s(KNOB / 2 - 2) + n as i32 * s(KNOB + 4), part, self.engine_shown(), ENGINE, n * part.len());
                }
                yy += rh + s(ENGINES_H);
                self.limit_row(c, rect(l, yy, iw, rh));
                for (t, u, i) in [
                    ("Blokir iklan dan pelacak", "Iklan, pelacak, dan jejak", 0),
                    ("Pulihkan tab saat Gennium dibuka", "Halaman baru dimuat ketika tabnya diklik", 2),
                    ("Bar bookmark", "Deretan bookmark di bawah kotak alamat", 1),
                ] {
                    yy += rh;
                    // A low window has no room for all of them.
                    if yy + rh > last {
                        break;
                    }
                    self.toggle_row(c, rect(l, yy, iw, rh), t, tr(u), i);
                }
            }
            Ask::Move => {
                if from.is_empty() {
                    self.row_card(c, rect(l, yy, iw, rh), "Bookmark dan riwayat", "Tidak ada browser lain yang ditemukan di sini", right, 0.0);
                    yy += rh;
                }
                // A low window has no room for all of them; the others are in the settings.
                let room = ((last - yy) / rh - 2).max(0) as usize;
                for (n, (name, _, done)) in from.iter().enumerate().take(room) {
                    let label = if *done { "Diimpor" } else { "Impor" };
                    self.choice_row(c, rect(l, yy, iw, rh), name, "Bookmark dan riwayat", label, (!done).then_some(Hit::Intro(BRING + n as u8)));
                    yy += rh;
                }
                self.choice_row(c, rect(l, yy, iw, rh), "Impor data Gennium", "Berkas hasil ekspor dari Gennium lain", "Impor", Some(Hit::Set(BUTTON, 21)));
                yy += rh;
                let (sub, label) = if self.is_default { ("Tautan dari aplikasi lain dibuka di Gennium", "Terpilih") } else { ("Buka pengaturan Windows, lalu pilih Gennium", "Jadikan default") };
                self.choice_row(c, rect(l, yy, iw, rh), "Browser default", sub, label, (!self.is_default).then_some(Hit::Set(BUTTON, 8)));
            }
            Ask::Passwords => {
                for (n, (id, name, about)) in self.vaults().iter().enumerate() {
                    let busy = self.ext_busy.as_deref();
                    let (label, hit) = match () {
                        _ if self.has_ext(id) => ("Terpasang", None),
                        _ if busy == Some(id.as_str()) => ("Mengunduh…", None),
                        _ => ("Pasang", busy.is_none().then_some(Hit::Intro(VAULT + n as u8))),
                    };
                    self.choice_row(c, rect(l, yy, iw, rh), name, about, label, hit);
                    yy += rh;
                }
            }
        }
        let by = card.bottom - s(50);
        self.pill(c, rect(l, by, s(110), s(34)), "", "Kembali", Hit::Intro(1), false);
        let label = if step as usize == STEPS.len() { "Mulai jelajah" } else { "Lanjutkan" };
        let bw = (c.text_width(tr(label), &self.fonts.semi) + s(44)).max(s(130));
        self.pill(c, rect(l + iw - bw, by, bw, s(34)), "", label, Hit::Intro(0), true);
    }
    /// A row with a button at its end, or with a word when there is nothing left to do.
    fn choice_row(&mut self, c: &Canvas, r: RECT, title: &str, sub: &str, label: &str, hit: Option<Hit>) {
        let bw = c.text_width(tr(label), &self.fonts.semi) + self.s(32);
        let right = r.right - self.s(18);
        self.row_card(c, r, title, sub, right - bw, 0.0);
        let b = rect(right - bw, (r.top + r.bottom) / 2 - self.s(KNOB / 2), bw, self.s(KNOB));
        match hit {
            Some(h) => self.pill(c, b, "", label, h, false),
            None => c.text(tr(label), &b, &self.fonts.semi, self.col().dim, CENTER),
        }
    }
}
