//! Moving to another computer: bookmarks, history, and settings in one file. The file may come from anyone, so what it
//! says is checked before it is used, and it never turns a protection off.
use super::*;
use crate::store::{self, Bookmark, Settings, Visit, ENGINES};
use crate::{engine, lang};
use std::path::Path;

/// More than any export can hold is not read.
const LARGEST: u64 = 50_000_000;
const URL_MAX: usize = 8192;
const TITLE_MAX: usize = 1000;

/// The content of the file. `gennium` is its version.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Moved {
    gennium: u32,
    #[serde(default)]
    bookmarks: Vec<Bookmark>,
    #[serde(default)]
    history: Vec<Visit>,
    #[serde(default)]
    settings: Settings,
}

fn pack(bookmarks: &[Bookmark], history: &[Visit], set: &Settings) -> serde_json::Result<Vec<u8>> {
    let mut settings = set.clone();
    // The folder tells the name of the user, and what websites were allowed is not for another computer.
    settings.downloads.clear();
    settings.notes.clear();
    if settings.wallpaper.starts_with("file:") {
        settings.wallpaper.clear();
    }
    serde_json::to_vec(&Moved { gennium: 1, bookmarks: bookmarks.to_vec(), history: history.to_vec(), settings })
}

fn unpack(raw: &[u8], now: u64) -> Option<Moved> {
    fn tidy(url: &str, title: &mut String) -> bool {
        if let Some((i, _)) = title.char_indices().nth(TITLE_MAX) {
            title.truncate(i);
        }
        crate::shell::is_web(url) && url.len() <= URL_MAX
    }
    let mut m: Moved = serde_json::from_slice(raw).ok()?;
    m.bookmarks.retain_mut(|b| tidy(&b.url, &mut b.title) && b.folder.len() <= TITLE_MAX);
    // A visit in the future would stay on top forever.
    m.history.retain_mut(|v| tidy(&v.url, &mut v.title) && v.time <= now + 86_400);
    (m.gennium == 1).then_some(m)
}

fn read(file: &Path) -> Option<Moved> {
    use std::io::Read;
    let mut raw = vec![];
    std::fs::File::open(file).ok()?.take(LARGEST).read_to_end(&mut raw).ok()?;
    unpack(&raw, store::now())
}

/// The settings of a file as far as they suit this computer. `true`: its own search engine or DNS server is listed but
/// not in use, because whoever runs it reads along.
fn adopt(mut new: Settings, mine: &Settings) -> (Settings, bool) {
    // These belong to the computer.
    new.downloads = mine.downloads.clone();
    new.notes = mine.notes.clone();
    (new.ram_cache, new.no_gpu, new.scale, new.welcomed) = (mine.ram_cache, mine.no_gpu, mine.scale, mine.welcomed);
    if !new.wallpaper.starts_with("tema:") {
        new.wallpaper = mine.wallpaper.clone();
    }
    new.adblock |= mine.adblock;
    new.https_first |= mine.https_first;
    new.warn_sites |= mine.warn_sites;
    new.no_notes |= mine.no_notes;
    new.no_autoplay |= mine.no_autoplay;
    new.updates |= mine.updates;
    if !ui::LIMITS.contains(&new.mem_limit) {
        new.mem_limit = mine.mem_limit;
    }
    if !ui::DISCARDS.contains(&new.discard_min) {
        new.discard_min = mine.discard_min;
    }
    new.awake = new.awake.iter().filter_map(|d| store::site_of(d)).take(ui::AWAKE_MAX).collect();
    let mut held = false;

    let mut searches = mine.searches.clone();
    for u in new.searches {
        if searches.len() < ui::SEARCH_MAX && store::search_template(&u).as_ref() == Some(&u) && !searches.contains(&u) {
            searches.push(u);
        }
    }
    if !new.search_own.is_empty() && !mine.searches.contains(&new.search_own) {
        held = searches.contains(&new.search_own);
        (new.search_own, new.engine) = (mine.search_own.clone(), mine.engine);
    }
    new.searches = searches;

    let own = ui::DNS.len() - 1;
    let server = Some(std::mem::take(&mut new.dns_own)).filter(|u| store::doh_url(u).as_ref() == Some(u));
    let theirs = new.dns >= own && server.as_ref() != Some(&mine.dns_own);
    if new.dns == 0 || theirs {
        new.dns = mine.dns;
    }
    new.dns_own = match server {
        Some(u) if mine.dns_own.is_empty() || mine.dns < own => {
            held |= theirs;
            u
        }
        _ => mine.dns_own.clone(),
    };
    (new, held)
}

/// Both histories merged by time without duplicate visits, limited to the latest `HISTORY_MAX`.
pub(super) fn merge_history(mut other: Vec<Visit>, mine: &[Visit]) -> Vec<Visit> {
    other.extend_from_slice(mine);
    other.sort_by(|a, b| (a.time, &a.url).cmp(&(b.time, &b.url)));
    other.dedup_by(|a, b| a.time == b.time && a.url == b.url);
    let extra = other.len().saturating_sub(HISTORY_MAX);
    other.drain(..extra);
    other
}

impl App {
    pub(super) fn data_out(&mut self, to: &Path) {
        let done = pack(&self.marks, &self.history, &self.set).map_err(std::io::Error::from).and_then(|raw| std::fs::write(to, raw));
        self.modals.push(Modal::Msg(match done {
            Ok(_) => tr("Data disimpan ke berkas. Siapa pun yang memegang berkas itu bisa membaca riwayatmu.").into(),
            Err(e) => format!("{}\n\n{e}", tr("Data gagal disimpan ke berkas.")),
        }));
    }

    pub(super) fn data_in(&mut self, from: &Path) {
        self.modals.push(match read(from) {
            Some(m) => Modal::AskData(Box::new(m)),
            None => Modal::Msg(tr("Berkas itu bukan data Gennium, atau rusak.").into()),
        });
    }

    pub(super) fn data_go(&mut self, m: Moved) {
        let (set, held) = adopt(m.settings, &self.set);
        self.use_settings(set);
        self.save_settings();
        let mut msg = self.add_marks(m.bookmarks, m.history);
        if held {
            msg = format!("{msg}\n\n{}", tr("Mesin pencari atau DNS buatan sendiri dari berkas itu belum dipakai. Pilih di Pengaturan kalau kamu mengenalnya."));
        }
        self.modals.push(Modal::Msg(msg));
    }

    /// Apply the new settings, mirroring the steps of App::new.
    fn use_settings(&mut self, mut set: Settings) {
        set.sleep_secs = set.sleep_secs.clamp(5, 3600);
        set.burn_min = set.burn_min.clamp(1, 240);
        set.engine = set.engine.min(ENGINES.len() - 1);
        engine::ASK.set(set.ask_dl || set.mister);
        crate::climb::ON.set(set.https_first);
        lang::set(set.lang);
        keys::set(&set.keys);
        self.turn_around();
        engine::set_translate_cfg(&set.tr_lang, set.tr_quick);
        self.tog = ui::toggles(&set).map(|b| b as u8 as f32);
        self.set = set;
        self.switch_blocker();
        self.sync_still();
        self.sync_warn();
        self.set_edit_font();
        self.apply_mode();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(u: &str) -> Bookmark {
        Bookmark { url: u.into(), title: u.into(), ..Default::default() }
    }
    fn visit(u: &str, time: u64) -> Visit {
        Visit { url: u.into(), title: String::new(), time }
    }

    #[test]
    fn riwayat_digabung() {
        let h = merge_history(vec![visit("x", 1), visit("y", 5)], &[visit("y", 5), visit("z", 3)]);
        assert_eq!(h.iter().map(|x| (x.url.as_str(), x.time)).collect::<Vec<_>>(), [("x", 1), ("z", 3), ("y", 5)]);
        let h = merge_history((0..HISTORY_MAX as u64 + 10).map(|t| visit("q", t)).collect(), &[]);
        assert_eq!((h.len(), h[0].time), (HISTORY_MAX, 10));
    }

    #[test]
    fn pulang_pergi() {
        let set = Settings {
            accent: 3, mode: 2, dns: 3, engine: 4, side_tabs: true, awake: vec!["musik.example".into()],
            downloads: "/Users/nama/Unduhan".into(), notes: vec!["https://a.example".into()], wallpaper: "file:foto-saya.jpg".into(),
            ..Default::default()
        };
        let raw = pack(&[mark("https://a.example/")], &[visit("https://b.example/", 7)], &set).unwrap();
        let text = String::from_utf8(raw.clone()).unwrap();
        assert!(!text.contains("nama") && !text.contains("foto-saya") && !text.contains("\"https://a.example\""));
        let m = unpack(&raw, 10).unwrap();
        assert_eq!((m.bookmarks[0].url.as_str(), m.history[0].time), ("https://a.example/", 7));
        let mine = Settings { downloads: "/lain".into(), scale: 125, wallpaper: "file:x.png".into(), ..Default::default() };
        let (s, held) = adopt(m.settings, &mine);
        assert_eq!((s.accent, s.mode, s.dns, s.engine, s.side_tabs, held), (3, 2, 3, 4, true, false));
        assert_eq!((s.downloads.as_str(), s.scale, s.wallpaper.as_str(), s.awake.len()), ("/lain", 125, "file:x.png", 1));
    }

    #[test]
    fn berkas_asing() {
        for bad in ["", "{}", "[]", "null", r#"{"roots":{}}"#, r#"{"gennium":2}"#, r#"{"gennium":1,"history":3}"#] {
            assert!(unpack(bad.as_bytes(), 10).is_none(), "{bad}");
        }
        let long = format!("https://a.example/{}", "x".repeat(URL_MAX));
        let raw = serde_json::json!({"gennium": 1,
            "bookmarks": [{"url": "javascript:alert(1)", "title": "a"}, {"url": "file:///etc/hosts", "title": "b"}, {"url": long, "title": "c"}, {"url": "https://a.example/", "title": "é".repeat(5000)}],
            "history": [{"url": "data:text/html,x", "title": "", "time": 1}, {"url": "https://a.example/", "title": "", "time": u64::MAX}, {"url": "https://b.example/", "title": "", "time": 9}]});
        let m = unpack(raw.to_string().as_bytes(), 10).unwrap();
        assert_eq!((m.bookmarks.len(), m.bookmarks[0].title.chars().count(), m.history.len(), m.history[0].time), (1, TITLE_MAX, 1, 9));
    }

    /// A file from someone else must not open the door for them.
    #[test]
    fn perlindungan_tetap() {
        let own = ui::DNS.len() - 1;
        let (spy, dns) = ("https://intip.example/?q=%s", "https://intip.example/dns-query");
        let bad = Settings {
            adblock: false, https_first: false, warn_sites: false, updates: false, dns: own, dns_own: dns.into(), searches: vec![spy.into(), "javascript:%s".into()],
            search_own: spy.into(), engine: 0, wallpaper: "file:../../x".into(), notes: vec!["https://intip.example".into()], mem_limit: 1, discard_min: 77,
            awake: vec!["bukan situs".into()], ..Default::default()
        };
        let mine = Settings { dns: 2, no_notes: true, ..Default::default() };
        let (s, held) = adopt(bad.clone(), &mine);
        assert!(s.adblock && s.https_first && s.warn_sites && s.updates && s.no_notes && held);
        assert_eq!((s.dns, s.dns_own.as_str(), s.search_own.as_str(), s.engine), (2, dns, "", 1));
        assert_eq!((s.searches, s.notes.len(), s.awake.len(), s.wallpaper.as_str()), (vec![spy.to_string()], 0, 0, "tema:0"));
        assert_eq!((s.mem_limit, s.discard_min), (800, 0));
        // Turning encrypted DNS off is no choice a file can make, and the user's own server stays.
        let mine = Settings { dns: own, dns_own: "https://rumah.example/dns-query".into(), ..Default::default() };
        let (s, _) = adopt(Settings { dns: 0, ..bad }, &mine);
        assert_eq!((s.dns, s.dns_own.as_str()), (own, "https://rumah.example/dns-query"));
        // What is already used here may be used again.
        let mine = Settings { searches: vec![spy.into()], dns_own: dns.into(), ..Default::default() };
        let (s, held) = adopt(Settings { dns: own, dns_own: dns.into(), searches: vec![spy.into()], search_own: spy.into(), ..Default::default() }, &mine);
        assert_eq!((s.dns, s.search_own.as_str(), s.searches.len(), held), (own, spy, 1, false));
    }
}
