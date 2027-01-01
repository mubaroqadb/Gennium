//! Extensions in the application: the list, toolbar buttons, small windows, and the Extensions page.
use super::agent::{CURSOR, KNOWN};
use super::ui::*;
use super::*;
use crate::crx::{self, Held, Info, Wait};
use crate::mister;
use crate::engine::POP_ID;
use crate::shop;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};

fn yes() -> bool {
    true
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Saved {
    id: String,
    on: bool,
    /// Removed by the user, but the web engine has not had the chance to unload it.
    #[serde(default)]
    gone: bool,
    /// Its icon shows on the toolbar. Old extensions (without this field) are shown as well.
    #[serde(default = "yes")]
    pin: bool,
    /// See `Ext::stale`. Saved so that it is not lost when Gennium closes before any site is opened.
    #[serde(default)]
    stale: bool,
    /// The version the user was last told about because it stays out; see `Ext::held`.
    #[serde(default)]
    told: String,
    /// The new version that is out but still waits.
    #[serde(default)]
    wait: Option<Wait>,
}

pub struct Ext {
    pub(super) id: String,
    pub(super) on: bool,
    pub(super) gone: bool,
    pub(super) pin: bool,
    pub(super) info: Info,
    icon: Option<Image>,
    /// Loaded from a developer folder, so it can be reloaded.
    dev: bool,
    /// Its folder content was replaced, but the web engine has not loaded it again yet.
    stale: bool,
    told: String,
    wait: Option<Wait>,
    /// A new version is out but not installed, and why.
    held: Option<Held>,
    /// The catalog says that it is harmful, and why. It stays off.
    bad: Option<String>,
}

impl Ext {
    /// Why it stays off, when the catalog calls it harmful.
    fn why_off(&self) -> Option<String> {
        let why = self.bad.as_ref()?;
        Some(format!("{}\n\n{why}", trf("{} dimatikan karena ada di daftar ekstensi berbahaya.", &[&self.info.name])))
    }
}

/// The question before installing an extension from a file or folder, or why it is not installed.
fn vetted(dir: &std::path::Path, got: Result<(String, Info), String>) -> crx::Msg {
    match got.map(|(id, info)| (banned(dir, &id), id, info)) {
        Ok((None, id, info)) => crx::Msg::Ready(id, info),
        Ok((Some(why), id, _)) => {
            crx::discard(dir, &id);
            crx::forget(dir, &id);
            crx::Msg::Failed(why)
        }
        Err(e) => crx::Msg::Failed(e),
    }
}

/// Why this extension is not installed, when the catalog calls it harmful.
fn banned(dir: &std::path::Path, id: &str) -> Option<String> {
    Some(format!("{}\n\n{}", tr("Ekstensi ini ada di daftar ekstensi berbahaya."), shop::open(dir).bad(id)?.why()))
}

/// The small window that belongs to an extension button.
pub struct ExtPop {
    hwnd: HWND,
    url: String,
    view: Option<View>,
    edge: i32,
    top: i32,
}

impl Drop for ExtPop {
    fn drop(&mut self) {
        self.view = None;
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

pub(super) const SWITCH: u8 = 1;
pub(super) const REMOVE: u8 = 2;
pub(super) const INSTALL: u8 = 3;
pub(super) const SHOP: u8 = 4;
pub(super) const PUZZLE: u8 = 5;
pub(super) const OPTIONS: u8 = 6;
/// Click on an extension icon on the toolbar: open its small window.
pub(super) const OPEN: u8 = 7;
/// Pin an extension icon to the toolbar, or unpin it.
pub(super) const PIN: u8 = 8;
/// Install from a `.crx` file on the computer.
pub(super) const LOAD: u8 = 9;
/// Copy an extension from its developer folder again.
pub(super) const RELOAD: u8 = 10;
/// Say why a new version is not installed.
pub(super) const REVIEW: u8 = 11;
/// The installed ones, from the store.
pub(super) const LIST: u8 = 12;
/// Switch an AI agent on or off, and copy what connects it.
pub(super) const AGENT: u8 = 13;
pub(super) const CONNECT: u8 = 14;
/// Mister Download Manager: hand downloads to it or not, its window, its website, and its source code.
pub(super) const MISTER: u8 = 15;
pub(super) const MISTER_SHOW: u8 = 16;
pub(super) const MISTER_SITE: u8 = 17;
pub(super) const MISTER_CODE: u8 = 18;

impl App {
    /// Bring the ad blocker in line with the settings, in the open tabs as well.
    pub(super) fn switch_blocker(&self) {
        engine::ADBLOCK.set(self.set.adblock);
        for v in self.tabs.iter().filter_map(|t| t.view.as_ref()) {
            v.use_blocker(false);
        }
        #[cfg(not(windows))]
        if let Some(e) = self.live_exts().map(|(_, e)| e).find(|e| e.id == crx::UBLOCK) {
            let dir = crx::folder(&self.dir, &e.id);
            let view = self.tabs.iter().filter(|t| t.own()).find_map(|t| t.view.as_ref());
            if let (true, Some(v)) = (crx::tune(&dir), view) {
                v.reload_ext(e.id.clone(), &dir, e.on, true);
            }
        }
    }

    pub(super) fn load_exts(&mut self) {
        if self.private {
            return;
        }
        #[cfg(windows)]
        let list: Vec<Saved> = load(&self.dir, "ekstensi.json").unwrap_or_default();
        #[cfg(not(windows))]
        let mut list: Vec<Saved> = load(&self.dir, "ekstensi.json").unwrap_or_default();
        // Extensions that come with the application, the first time this profile sees them.
        #[cfg(not(windows))]
        let gifts = crate::bundle::unpack(&self.dir);
        #[cfg(not(windows))]
        list.extend(gifts.iter().filter(|id| !list.iter().any(|s| s.id == **id)).map(|id| Saved { id: id.clone(), on: true, gone: false, pin: true, stale: false, told: String::new(), wait: None }).collect::<Vec<_>>());
        crx::sweep(&self.dir, &list.iter().filter(|s| !s.gone).map(|s| s.id.as_str()).collect::<Vec<_>>());
        for s in list {
            // Downloaded updates are installed here, while the web engine is not running yet.
            let mut fresh = false;
            if !s.gone {
                fresh = crx::renew(&self.dir, &s.id);
                let _ = crx::adapt(&crx::folder(&self.dir, &s.id), true);
            }
            let info = crx::read(&crx::folder(&self.dir, &s.id));
            let gone = s.gone || info.is_err();
            self.push_ext(s.id, s.on, gone, s.pin, info.unwrap_or_default());
            if let Some(e) = self.exts.last_mut() {
                e.stale = s.stale;
                e.told = s.told;
                e.wait = s.wait.filter(|_| !fresh);
            }
        }
        #[cfg(not(windows))]
        if !gifts.is_empty() {
            self.save_exts();
        }
    }

    /// Tell the extension of Internet Download Manager which window it is in and where the page, `web`, lies there.
    #[cfg(windows)]
    pub(super) fn tell_idm(&mut self, web: RECT) {
        let ids: Vec<&str> = crx::IDM.into_iter().filter(|id| self.has_ext(id)).collect();
        if ids.is_empty() || self.private || self.minimized {
            return;
        }
        let (mut all, mut at) = (RECT::default(), POINT::default());
        let dpi = unsafe {
            let _ = GetWindowRect(self.hwnd, &mut all);
            let _ = ClientToScreen(self.hwnd, &mut at);
            windows::Win32::UI::HiDpi::GetDpiForWindow(self.hwnd).max(96)
        };
        let edge = [at.x + web.left - all.left, at.y + web.top - all.top, all.right - at.x - web.right, all.bottom - at.y - web.bottom];
        let state = match (self.page_full || self.user_full, unsafe { IsZoomed(self.hwnd) }.as_bool()) {
            (true, _) => "fullscreen",
            (_, true) => "maximized",
            _ => "normal",
        };
        let place = serde_json::json!({ "window": self.hwnd.0 as usize, "edge": edge.map(|v| v as f64 * 96.0 / dpi as f64), "state": state }).to_string();
        if self.told_idm != place {
            ids.iter().for_each(|id| crx::tell(&crx::folder(&self.dir, id), &place));
            self.told_idm = place;
        }
    }

    fn push_ext(&mut self, id: String, on: bool, gone: bool, pin: bool, info: Info) {
        let icon = info.icon.as_deref().and_then(Image::from_file);
        #[cfg(windows)]
        self.told_idm.clear();
        self.exts.retain(|e| e.id != id);
        let dev = crx::source(&self.dir, &id).is_some();
        self.exts.push(Ext { id, on, gone, pin, info, icon, dev, stale: false, told: String::new(), wait: None, held: None, bad: None });
    }

    fn save_exts(&mut self) {
        let v: Vec<Saved> = self.exts.iter().map(|e| Saved { id: e.id.clone(), on: e.on, gone: e.gone, pin: e.pin, stale: e.stale, told: e.told.clone(), wait: e.wait.clone() }).collect();
        Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "ekstensi.json", &v);
    }

    /// This extension is installed.
    pub(super) fn has_ext(&self, id: &str) -> bool {
        self.live_exts().any(|(_, e)| e.id == id)
    }

    /// Its own icon, once it is installed.
    pub(super) fn ext_image(&self, id: &str) -> Option<&Image> {
        self.live_exts().find(|(_, e)| e.id == id)?.1.icon.as_ref()
    }

    /// The installed ones, and whether they are on.
    pub(super) fn exts_on(&self) -> Vec<(String, bool)> {
        self.live_exts().map(|(_, e)| (e.id.clone(), e.on)).collect()
    }

    /// What a container is given: the block lists, and every extension with its version.
    pub(super) fn jar_stamp(&self) -> String {
        self.live_exts().fold(crate::blocker::SUM.to_string(), |s, (_, e)| format!("{s} {}@{}", e.id, e.info.version))
    }

    /// The installed ones, with their index in the list.
    fn live_exts(&self) -> impl Iterator<Item = (usize, &Ext)> {
        self.exts.iter().enumerate().filter(|(_, e)| !e.gone)
    }

    /// Match the extensions in the web engine with our list. Needs one running site tab.
    pub(super) fn sync_exts(&mut self) {
        if self.private {
            return;
        }
        self.dress_jars();
        if self.exts.is_empty() {
            return;
        }
        let Some(v) = self.tabs.iter().filter(|t| t.own()).find_map(|t| t.view.as_ref()) else { return };
        self.arm_scripts();
        v.sync_exts(self.exts.iter().map(|e| (e.id.clone(), crx::folder(&self.dir, &e.id), e.on, e.gone)).collect());
        let old = self.has_stale();
        for e in self.exts.iter_mut().filter(|e| e.stale) {
            e.stale = false;
            if !e.gone {
                v.reload_ext(e.id.clone(), &crx::folder(&self.dir, &e.id), e.on, true);
            }
        }
        if old {
            self.save_exts();
        }
    }

    /// Some extensions are still waiting to be loaded again by the web engine.
    pub(super) fn has_stale(&self) -> bool {
        self.exts.iter().any(|e| e.stale)
    }

    /// Prepare the running tabs so that user script managers can run their scripts.
    pub(super) fn arm_scripts(&self) {
        let names: Vec<String> = self.live_exts().filter(|(_, e)| e.on).flat_map(|(_, e)| e.info.worlds.clone()).collect();
        if self.private || names.is_empty() {
            return;
        }
        for v in self.tabs.iter().filter(|t| t.burn.is_none()).filter_map(|t| t.view.as_ref()) {
            v.arm_scripts(&names);
        }
    }

    pub(super) fn ext_job(&mut self, f: impl FnOnce() -> Option<crx::Msg> + Send + 'static) {
        let (tx, hwnd) = (self.ext_tx.clone(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            if let Some(m) = f() {
                let _ = tx.send(m);
                let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_EXT, WPARAM(0), LPARAM(0)) };
            }
        });
    }

    /// Once a day: a newer catalog of the store, harmful ones among the installed extensions, and new versions of the
    /// others. When the user does not want updates, only the catalog that is there is looked at.
    pub(super) fn look_exts(&mut self) {
        let net = self.set.updates;
        let due = self.ext_asked.is_none_or(|(t, all)| net && !all || t.elapsed() > Duration::from_secs(24 * 3600));
        // Where the web engine cannot run extensions, there are none, and no store.
        if cfg!(target_os = "linux") || self.private || !due {
            return;
        }
        self.ext_asked = Some((Instant::now(), net));
        let list: Vec<_> = self.live_exts().map(|(_, e)| (e.id.clone(), e.info.clone(), e.wait.clone(), e.dev)).collect();
        let (dir, tx, hwnd) = (self.dir.clone(), self.ext_tx.clone(), self.hwnd.0 as isize);
        let tell = move |m| {
            let _ = tx.send(m);
            let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_EXT, WPARAM(0), LPARAM(0)) };
        };
        self.ext_job(move || {
            if net {
                shop::refresh(&dir);
            }
            let shop = shop::open(&dir);
            tell(crx::Msg::Shop(list.iter().filter_map(|e| Some((e.0.clone(), shop.bad(&e.0)?.why()))).collect()));
            // A new version of a harmful one would not make it better: its entry has to go first.
            for (id, info, wait, _) in list.into_iter().filter(|e| net && !e.3 && shop.bad(&e.0).is_none()) {
                if let Ok(h) = crx::refresh(&dir, &id, &info, wait.as_ref(), |sum| shop.tried(&id, sum)) {
                    tell(crx::Msg::Held(id, h));
                }
            }
            None
        });
    }

    pub(super) fn ext_msg(&mut self) {
        while let Ok(m) = self.ext_rx.try_recv() {
            if let crx::Msg::EngineOff = m {
                self.engine_off();
                continue;
            }
            if let crx::Msg::Icon(host) = m {
                self.icons.get_mut().remove(&host); // read again when drawn
                let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
                continue;
            }
            if let crx::Msg::Shop(bad) = m {
                self.shop.take();
                self.ban_exts(bad);
                continue;
            }
            if let crx::Msg::Imported(marks, visits) = m {
                self.imported(marks, visits);
                continue;
            }
            // While the window is minimized its dialog would appear off screen: wait until it is restored.
            if self.minimized {
                let _ = self.ext_tx.send(m);
                return;
            }
            if let crx::Msg::Held(id, h) = m {
                self.hold_ext(&id, h, false);
                continue;
            }
            if let crx::Msg::Say(t) = m {
                self.modals.push(Modal::Msg(t));
                continue;
            }
            self.ext_busy = None;
            match m {
                crx::Msg::EngineOff | crx::Msg::Icon(_) | crx::Msg::Shop(_) | crx::Msg::Imported(..) | crx::Msg::Held(..) | crx::Msg::Say(_) => {}
                // Already installed: do not overwrite the folder the web engine is using.
                crx::Msg::Ready(id, _) if self.live_exts().any(|(_, e)| e.id == id) => {
                    crx::discard(&self.dir, &id);
                    self.open_page(Page::Extensions);
                }
                crx::Msg::Ready(id, info) => self.modals.push(Modal::AskExt(id, info)),
                crx::Msg::Fresh(id) => self.fresh_ext(&id),
                crx::Msg::Asks(id, h) => self.hold_ext(&id, Some(h), true),
                crx::Msg::Failed(e) => self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Ekstensi tidak bisa dipasang.")))),
            }
        }
    }

    /// Switch off what the catalog calls harmful. This happens at once; the message waits for the window.
    fn ban_exts(&mut self, bad: Vec<(String, String)>) {
        let mut say = Vec::new();
        for e in self.exts.iter_mut().filter(|e| !e.gone) {
            e.bad = bad.iter().find(|b| b.0 == e.id).map(|b| b.1.clone());
            if e.bad.is_some() && std::mem::take(&mut e.on) {
                say.extend(e.why_off());
            }
        }
        if !say.is_empty() {
            self.ext_pop = None;
            self.save_exts();
            self.sync_exts();
            let _ = self.ext_tx.send(crx::Msg::Say(say.join("\n\n")));
        }
    }

    /// What the search for a new version came to. One that asks for more or is not genuine is news to the user, once for
    /// every version; the Extensions page keeps saying it. `asked`: the user is waiting for the answer.
    fn hold_ext(&mut self, id: &str, h: Option<Held>, asked: bool) {
        let Some(i) = self.exts.iter().position(|e| e.id == id && !e.gone) else { return };
        let e = &mut self.exts[i];
        // The user was faster than the daily search.
        let h = h.filter(|h| h.version() != e.info.version);
        let before = (e.wait.clone(), e.told.clone());
        match &h {
            Some(Held::New(w)) => e.wait = Some(w.clone()),
            Some(h) => e.told = h.version().into(),
            None => e.wait = None,
        }
        let news = asked || e.told != before.1;
        let changed = (&e.wait, &e.told) != (&before.0, &before.1);
        e.held = h;
        if changed {
            self.save_exts();
        }
        if news {
            self.review_ext(i);
        }
    }

    fn review_ext(&mut self, i: usize) {
        let Some(e) = self.exts.get(i) else { return };
        let modal = match (e.why_off(), &e.held) {
            (Some(t), _) => Modal::Msg(t),
            (_, Some(Held::New(w))) => Modal::AskExtNow(e.id.clone(), e.info.name.clone(), w.version().into(), when(w.end())),
            (_, Some(Held::Bad(v))) => Modal::Msg(trf("{} versi {} ditolak karena paketnya rusak atau bukan yang asli. Versi yang terpasang tetap dipakai.", &[&e.info.name, v])),
            (_, Some(Held::More(v, _, what))) => Modal::AskExtMore(e.id.clone(), e.info.name.clone(), v.clone(), what.clone()),
            _ => return,
        };
        self.modals.push(modal);
    }

    /// The user wants the new version now, or agrees to its additional permissions.
    fn accept_ext(&mut self, id: String) {
        let Some(e) = self.exts.iter().find(|e| e.id == id && !e.gone) else { return };
        let (Some(h), None) = (e.held.clone(), &self.ext_busy) else { return };
        let more = if let Held::More(_, more, _) = &h { more.clone() } else { Vec::new() };
        let (dir, now) = (self.dir.clone(), e.info.clone());
        self.ext_busy = Some(id.clone());
        self.ext_job(move || {
            Some(match crx::accept(&dir, &id, &now, h.version(), &more) {
                Ok(None) => crx::Msg::Fresh(id),
                Ok(Some(h)) => crx::Msg::Asks(id, h),
                Err(e) => crx::Msg::Failed(e),
            })
        });
    }

    pub(super) fn ext_event(&mut self, ev: ExtEv) {
        match ev {
            ExtEv::Accept(id) => self.accept_ext(id),
            ExtEv::Install(id) => {
                let (dir, key) = (self.dir.clone(), id.clone());
                if let Err(e) = crx::swap(&dir, &key) {
                    self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Ekstensi tidak bisa dipasang."))));
                    return;
                }
                match crx::read(&crx::folder(&dir, &key)) {
                    Ok(info) => {
                        // Chosen in the welcome: no message about pages that are already open, because there are none.
                        #[cfg(not(windows))]
                        if self.intro.is_some() {
                            let _ = std::fs::write(crx::folder(&dir, &id).with_extension("ada"), "");
                        }
                        self.push_ext(id, true, false, true, info)
                    }
                    Err(e) => return self.modals.push(Modal::Msg(e)),
                }
                self.save_exts();
                self.sync_exts();
            }
            ExtEv::Added(id, r) => {
                let (name, on) = self.exts.iter().find(|e| e.id == id).map(|e| (e.info.name.clone(), e.on)).unwrap_or_default();
                match r {
                    // Switched off while the web engine was still loading it.
                    Ok(true) if !on => self.sync_exts(),
                    Ok(true) if self.needs_restart(&id) => self.modals.push(Modal::AskExtRestart(name)),
                    Ok(true) => self.modals.push(Modal::Msg(trf("{} sudah terpasang. Muat ulang halaman yang sudah terbuka supaya ikut berjalan di sana.", &[&name]))),
                    Ok(false) => {}
                    Err(e) => {
                        self.exts.retain(|e| e.id != id);
                        self.save_exts();
                        let _ = std::fs::remove_dir_all(crx::folder(&self.dir, &id));
                        crx::forget(&self.dir, &id);
                        self.modals.push(Modal::Msg(format!("{} {name}\n\n{e}", tr("Ekstensi tidak bisa dipasang."))));
                    }
                }
            }
            ExtEv::Reloaded(id, r) => {
                let name = self.exts.iter().find(|e| e.id == id).map(|e| e.info.name.clone()).unwrap_or_default();
                self.modals.push(Modal::Msg(match r {
                    Ok(()) => trf("{} sudah dimuat ulang. Muat ulang juga halaman yang sedang terbuka.", &[&name]),
                    Err(e) => format!("{} {name}\n\n{e}", tr("Ekstensi tidak bisa dimuat ulang.")),
                }));
            }
            ExtEv::Gone(id) => {
                self.exts.retain(|e| e.id != id);
                self.save_exts();
                let _ = std::fs::remove_dir_all(crx::folder(&self.dir, &id));
                crx::discard(&self.dir, &id);
                crx::forget(&self.dir, &id);
                let _ = std::fs::remove_file(crx::folder(&self.dir, &id).with_extension("tanda"));
            }
            ExtEv::Remove(id) => {
                if let Some(e) = self.exts.iter_mut().find(|e| e.id == id) {
                    e.gone = true;
                    e.icon = None;
                }
                self.save_exts();
                self.sync_exts();
            }
            ExtEv::Open(id) => self.open_ext(&id),
            ExtEv::Pin(id) => {
                if let Some(e) = self.exts.iter_mut().find(|e| e.id == id) {
                    e.pin = !e.pin;
                }
                self.save_exts();
            }
            ExtEv::Switch(id) => {
                if let Some(i) = self.exts.iter().position(|e| e.id == id && !e.gone) {
                    self.switch_ext(i);
                }
            }
            ExtEv::Restart => self.restart_engine(),
            ExtEv::Confirm(id) => self.modals.push(Modal::AskExtGone(id)),
            ExtEv::Blur(h) => {
                if self.ext_pop.as_ref().is_some_and(|p| p.hwnd.0 as isize == h) {
                    self.ext_pop = None;
                }
            }
            ExtEv::Size(w, h) => self.size_ext(w, h),
        }
    }

    pub(super) fn ext_act(&mut self, i: usize, what: u8) {
        match what {
            INSTALL => {
                if let Some(id) = crx::store_id(&self.cur().url).map(String::from) {
                    self.fetch_ext(id);
                }
            }
            SHOP => self.open_page(Page::Store),
            LIST => self.open_page(Page::Extensions),
            AGENT => self.switch_agent(i),
            CONNECT => self.copy_agent(i),
            MISTER => {
                self.set.mister = !self.set.mister;
                engine::ASK.set(self.set.ask_dl || self.set.mister);
                self.save_settings();
            }
            MISTER_SHOW => self.show_mister(),
            MISTER_SITE => self.open_new(mister::SITE),
            MISTER_CODE => self.open_new(mister::SOURCE),
            PUZZLE => self.modals.push(Modal::ExtMenu),
            LOAD if !self.private => self.modals.push(Modal::LoadMenu),
            LOAD => {}
            OPEN => {
                if let Some(id) = self.exts.get(i).filter(|e| !e.gone).map(|e| e.id.clone()) {
                    self.open_ext(&id);
                }
            }
            _ => {
                let Some(e) = self.exts.get_mut(i).filter(|e| !e.gone) else { return };
                let id = e.id.clone();
                match what {
                    SWITCH => self.switch_ext(i),
                    PIN => {
                        e.pin = !e.pin;
                        self.save_exts();
                    }
                    RELOAD => self.reload_ext(id),
                    REVIEW => self.review_ext(i),
                    REMOVE => self.modals.push(Modal::AskExtGone(id)),
                    OPTIONS => {
                        let u = format!("chrome-extension://{id}/{}", e.info.options);
                        self.open_new(&u);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Download and prepare an extension internally (not as a file download). Used by the "Install in Gennium"
    /// button and when a `.crx` package is caught among the downloads.
    pub(super) fn fetch_ext(&mut self, id: String) {
        if self.private || self.live_exts().any(|(_, e)| e.id == id) {
            return self.open_page(Page::Extensions);
        }
        if self.ext_busy.is_some() {
            return;
        }
        self.ext_busy = Some(id.clone());
        let dir = self.dir.clone();
        self.ext_job(move || {
            Some(match banned(&dir, &id).map_or_else(|| crx::fetch(&dir, &id), Err) {
                Ok(i) => crx::Msg::Ready(id, i),
                Err(e) => crx::Msg::Failed(e),
            })
        });
    }

    /// Install from a `.crx` file chosen by the user, one installation at a time.
    pub(super) fn open_crx(&mut self, path: PathBuf) {
        if self.private || self.ext_busy.is_some() {
            return;
        }
        self.ext_busy = Some(String::new()); // its id is only known after the file has been read
        let dir = self.dir.clone();
        self.ext_job(move || {
            let got = crx::open_file(&dir, &path);
            Some(vetted(&dir, got))
        });
    }

    /// Load an extension under development from its folder.
    pub(super) fn open_ext_folder(&mut self, path: PathBuf) {
        if self.private || self.ext_busy.is_some() {
            return;
        }
        self.ext_busy = Some(String::new());
        let (dir, have) = (self.dir.clone(), self.exts.iter().map(|e| e.id.clone()).collect::<Vec<_>>());
        self.ext_job(move || {
            let got = crx::open_folder(&dir, &path, &have);
            Some(vetted(&dir, got))
        });
    }

    fn reload_ext(&mut self, id: String) {
        if self.private || self.ext_busy.is_some() {
            return;
        }
        self.ext_busy = Some(id.clone());
        let dir = self.dir.clone();
        self.ext_job(move || {
            Some(match crx::reload(&dir, &id) {
                Ok(()) => crx::Msg::Fresh(id),
                Err(e) => crx::Msg::Failed(e),
            })
        });
    }

    /// A fresh copy of the developer folder is ready: swap the folders, then ask the web engine to load it again.
    fn fresh_ext(&mut self, id: &str) {
        let Some(i) = self.exts.iter().position(|e| e.id == id && !e.gone) else { return crx::discard(&self.dir, id) };
        self.ext_pop = None;
        let folder = crx::folder(&self.dir, id);
        match crx::swap(&self.dir, id).map_err(|e| e.to_string()).and_then(|_| crx::read(&folder)) {
            Ok(info) => {
                let e = &mut self.exts[i];
                e.icon = info.icon.as_deref().and_then(Image::from_file);
                e.info = info;
                (e.held, e.wait) = (None, None);
                self.save_exts();
            }
            Err(e) => return self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Ekstensi tidak bisa dimuat ulang.")))),
        }
        // Without a site tab, the web engine loads it again when the first site is opened (see `sync_exts`), or
        // reads the new folder the next time it starts.
        let view = self.tabs.iter().filter(|t| t.own()).find_map(|t| t.view.as_ref());
        match view {
            Some(v) => v.reload_ext(id.into(), &folder, self.exts[i].on, false),
            None => {
                crx::nudge(&folder);
                self.exts[i].stale = true;
                self.save_exts();
                self.ext_event(ExtEv::Reloaded(id.into(), Ok(())));
            }
        }
    }

    fn switch_ext(&mut self, i: usize) {
        if self.exts[i].bad.is_some() {
            return self.review_ext(i);
        }
        self.exts[i].on ^= true;
        let (id, on, name) = (self.exts[i].id.clone(), self.exts[i].on, self.exts[i].info.name.clone());
        self.save_exts();
        self.sync_exts();
        if on && self.needs_restart(&id) {
            self.modals.push(Modal::AskExtRestart(name));
        }
    }

    /// New tab page of the most recently installed extension that provides one.
    pub(super) fn ext_newtab(&self) -> Option<String> {
        if self.private {
            return None;
        }
        self.live_exts().filter(|(_, e)| e.on && !e.info.newtab.is_empty()).last().map(|(_, e)| format!("chrome-extension://{}/{}", e.id, e.info.newtab))
    }

    /// The extension allowed to capture tab audio: the most recently installed one that asks for it.
    pub(super) fn want_grab(&self) -> String {
        self.live_exts().filter(|(_, e)| e.on && e.info.captures()).last().map(|(_, e)| e.id.clone()).unwrap_or_default()
    }

    fn needs_restart(&self, id: &str) -> bool {
        cfg!(windows) && self.grab != id && self.want_grab() == id
    }

    fn open_ext(&mut self, id: &str) {
        let Some(e) = self.exts.iter().find(|e| e.id == id && !e.gone) else { return };
        // No popup: this hidden page only passes the click on to the extension.
        let click = e.info.click;
        let page = if click { "gennium-klik.html" } else if e.info.popup.is_empty() { &e.info.options } else { &e.info.popup };
        if page.is_empty() || !e.on {
            return self.open_page(Page::Extensions);
        }
        let url = format!("chrome-extension://{id}/{page}");
        #[cfg(target_os = "macos")]
        if click || !e.info.popup.is_empty() {
            let at = self.hits.iter().rev().find(|h| matches!(h.1, Hit::Ext(i, OPEN) if self.exts.get(i).is_some_and(|e| e.id == id)));
            let at = at.or_else(|| self.hits.iter().rev().find(|h| h.1 == Hit::Ext(0, PUZZLE))).or_else(|| self.hits.iter().rev().find(|h| h.1 == Hit::Menu)).map_or(RECT::default(), |h| h.0);
            let at = RECT { left: side_x(at.left, at.right - at.left, self.client_w()), right: side_x(at.left, at.right - at.left, self.client_w()) + at.right - at.left, ..at };
            match &self.env {
                Some(env) => env.exts.press(id, self.hwnd, at),
                None => self.modals.push(Modal::Msg(tr("Buka satu situs dulu, lalu coba lagi. Mesin web sedang tidak menyala.").into())),
            }
            return;
        }
        let env = self.env.clone().filter(|_| click || !e.info.popup.is_empty());
        let Some(env) = env else { return self.open_new(&url) };
        let at = self.hits.iter().rev().find(|h| h.1 == Hit::Ext(0, PUZZLE)).or_else(|| self.hits.iter().rev().find(|h| h.1 == Hit::Menu)).map_or(RECT::default(), |h| h.0);
        let (w, h) = (self.s(360), self.s(420));
        // `x` is the edge attached to its button: the right one, or the left one when the layout is mirrored.
        let mut p = POINT { x: side_x(at.right, 0, self.client_w()), y: at.bottom + self.s(6) };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut p);
            let Ok(hwnd) = CreateWindowExW(WS_EX_TOOLWINDOW, crate::EXTWIN, None, WS_POPUP, if lang::rtl() { p.x } else { p.x - w }, p.y, w, h, Some(self.hwnd), None, None, None) else { return };
            let round = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
            self.ext_pop = Some(ExtPop { hwnd, url, view: None, edge: p.x, top: p.y });
            if !click {
                let _ = ShowWindow(hwnd, SW_SHOW);
            }
            if let Err(e) = engine::create_view(&env, hwnd, POP_ID, crate::jar::Keep::Own) {
                self.ext_pop = None;
                self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Halaman tidak bisa dibuka."))));
            }
        }
    }

    pub(super) fn ext_view(&mut self, ctl: engine::Ctl) {
        let (Some(p), Some(env)) = (&mut self.ext_pop, &self.env) else {
            let _ = unsafe { ctl.Close() };
            return;
        };
        if let Ok(mut v) = View::new(ctl, env, POP_ID) {
            let mut r = RECT::default();
            let _ = unsafe { GetClientRect(p.hwnd, &mut r) };
            v.bounds(r);
            v.paper(0xffffff); // as in Chrome; many popups do not set their own background
            v.show(true);
            v.go(&p.url);
            if unsafe { IsWindowVisible(p.hwnd) }.as_bool() {
                v.focus();
            }
            p.view = Some(v);
        }
    }

    pub(super) fn ext_loaded(&mut self) {
        if let Some(v) = self.ext_pop.as_ref().and_then(|p| p.view.as_ref()) {
            v.measure(120);
            v.measure(900);
        }
    }

    /// Fit the window to its page content, with the same limits as Chrome.
    fn size_ext(&mut self, w: i32, h: i32) {
        let (w, h) = (self.s(w.clamp(240, 800)), self.s(h.clamp(80, 600)));
        let Some(p) = &self.ext_pop else { return };
        let left = unsafe {
            let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
            if lang::rtl() { p.edge.min(mi.rcWork.right - w) } else { (p.edge - w).max(mi.rcWork.left) }
        };
        let _ = unsafe { SetWindowPos(p.hwnd, None, left, p.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
        if let Some(v) = &p.view {
            v.bounds(rect(0, 0, w, h));
        }
    }

    // ---- appearance ----

    /// Width of the extension cluster on the toolbar: the puzzle button plus one icon per pinned extension.
    pub(super) fn ext_w(&self) -> i32 {
        if self.tool(super::ui::EXTS) && (self.live_exts().next().is_some() || !self.private && (self.set.mister || !self.set.agents.is_empty())) {
            self.s(38) + self.ext_bar().len() as i32 * self.s(34)
        } else {
            0
        }
    }

    /// Extensions whose icon shows on the toolbar (pinned), with their index and whether they are on. Narrow windows show as
    /// many as fit beside a usable address box; the puzzle button has all of them.
    pub(super) fn ext_bar(&self) -> Vec<(usize, bool)> {
        let w = self.client_w();
        let free = self.bar_w(w - self.side_w(w)) - self.omni_x() - self.s(44 + 10 + 38 + 200);
        self.live_exts().filter(|(_, e)| e.pin).map(|(i, e)| (i, e.on)).take((free.max(0) / self.s(34)) as usize).collect()
    }

    /// The real icon of the i-th extension, when it could be loaded from the manifest.
    pub(super) fn ext_icon(&self, i: usize) -> Option<&Image> {
        self.exts.get(i).and_then(|e| e.icon.as_ref())
    }

    /// Data of one extension for the right-click menu: (id, name, on, pinned).
    pub(super) fn ext_at(&self, i: usize) -> Option<(String, String, bool, bool)> {
        self.exts.get(i).filter(|e| !e.gone).map(|e| (e.id.clone(), e.info.name.clone(), e.on, e.pin))
    }

    /// The install button in the address box, while an extension page on the Chrome Web Store is open.
    pub(super) fn ext_offer(&self) -> Option<&'static str> {
        let t = &self.tabs[self.active];
        if self.private || t.page != Page::Web {
            return None;
        }
        let id = crx::store_id(&t.url)?;
        Some(if self.live_exts().any(|(_, e)| e.id == id) {
            "Terpasang"
        } else if self.ext_busy.is_some() {
            "Mengunduh…"
        } else {
            "Pasang di Gennium"
        })
    }

    pub(super) fn ext_items(&self) -> Vec<(String, String, bool)> {
        self.live_exts().map(|(_, e)| (e.id.clone(), e.info.name.clone(), e.on)).collect()
    }

    pub(super) fn paint_exts(&mut self, buf: &Surface) {
        let c = Canvas::new(buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        c.fill(&area, k.page);
        let w = s(860).min(area.right - s(40));
        let x = (area.right - w) / 2;
        let rh = s(TWO_ROW);
        let list: Vec<usize> = self.live_exts().map(|(i, _)| i).collect();
        self.last_row.set((i32::MIN, 0));
        // The download manager and the agents are no extensions of the web engine, but for the user they are: something that
        // works with Gennium, and that can be switched on and off.
        let agents = if self.private { 0 } else { KNOWN.len() as i32 };
        let own = !self.private as i32;
        self.scroll_max = (s(14 + BELOW + 20 + if agents > 0 { 74 } else { 0 }) + (list.len() as i32 + own + agents) * rh - (area.bottom - area.top)).max(0);
        let y0 = area.top + s(14) - self.scroll;
        let hero = rect(x, y0, w, s(HERO));
        let bw = c.text_width(tr("Toko"), &self.fonts.semi) + s(62);
        // Loading a folder: a button with text when there is room for it, else only its icon.
        let lw = c.text_width(tr("Muat ekstensi"), &self.fonts.semi) + s(62);
        let roomy = w - s(32) - bw - lw > s(290);
        // Nothing to load where the web engine cannot run extensions.
        let able = !cfg!(target_os = "linux");
        let load = if self.private { 0 } else { s(12) + if roomy { lw } else { s(34) } };
        let none = match () {
            _ if !list.is_empty() => "",
            _ if self.private => tr("Ekstensi tidak berjalan di jendela privat."),
            _ => tr("Belum ada ekstensi. Buka Toko untuk memilih satu."),
        };
        let count = list.len() + (own > 0 && self.set.mister && mister::here()) as usize + (0..agents).filter(|n| self.agent_on(*n as usize)).count();
        let sub = if count > 0 || agents == 0 { trf("{} terpasang", &[&count]) } else { none.into() };
        self.hero(&c, hero, tr("Ekstensi"), &sub, if able { bw + load } else { 0 }, if agents > 0 { "" } else { none });
        if able {
            self.pill(&c, rect(hero.right - bw, y0 + s((HERO - KNOB) / 2), bw, s(KNOB)), "\u{E719}", "Toko", Hit::Ext(0, SHOP), false);
        }
        // It has to be here: the puzzle icon only appears on the toolbar once an extension is installed.
        if able && !self.private {
            let right = hero.right - s(26) - bw;
            if roomy {
                self.pill(&c, rect(right - lw, y0 + s((HERO - KNOB) / 2), lw, s(KNOB)), "\u{E8E5}", "Muat ekstensi", Hit::Ext(0, LOAD), false);
            } else {
                self.button(&c, rect(right - s(KNOB), y0 + s((HERO - KNOB) / 2), s(KNOB), s(KNOB)), "\u{E8E5}", Hit::Ext(0, LOAD), true, Some(0xffffff));
            }
        }
        let y1 = y0 + s(BELOW);
        if own > 0 {
            self.paint_mister(&c, rect(x, y1 + list.len() as i32 * rh, w, rh));
        }
        let mut below = y1 + (list.len() as i32 + own) * rh;
        if agents > 0 {
            c.text(tr("Agen AI"), &rect(x, below + s(14), w, s(28)), &self.fonts.title, k.text, LEFT);
            c.text(tr("Tiap agen bekerja di tab sendiri, dengan izinmu untuk tiap situs"), &rect(x, below + s(42), w, s(20)), &self.fonts.ui, k.dim, LEFT);
            below += s(74);
        }
        for n in 0..agents {
            self.paint_agent(&c, rect(x, below + n * rh, w, rh), n as usize);
        }
        for (at, i) in list.into_iter().enumerate() {
            let r = rect(x, y1 + at as i32 * rh, w, rh);
            if r.top > area.bottom {
                break;
            }
            if r.bottom < area.top {
                continue;
            }
            self.flat_row(&c, &r, 0.0);
            let (on, name, about, more) = {
                let e = &self.exts[i];
                (e.on, format!("{}  {}", e.info.name, e.info.version), e.info.about.clone(), !e.info.options.is_empty())
            };
            let cy = (r.top + r.bottom) / 2;
            match &self.exts[i].icon {
                Some(m) => c.image(m, &rect(x + s(18), cy - s(14), s(28), s(28))),
                None => self.chip(&c, x + s(18), cy, s(28), "\u{EA86}"),
            }
            let mut end = r.right - s(18);
            let t = rect(end - s(40), cy - s(11), s(40), s(22));
            self.toggle(&c, end, cy, on as u8 as f32);
            self.hits.push((inset(&t, -s(6)), Hit::Ext(i, SWITCH)));
            end = t.left - s(12);
            self.button(&c, rect(end - s(30), cy - s(15), s(30), s(30)), "\u{E74D}", Hit::Ext(i, REMOVE), true, Some(k.dim));
            end -= s(34);
            if more && on {
                self.button(&c, rect(end - s(30), cy - s(15), s(30), s(30)), "\u{E713}", Hit::Ext(i, OPTIONS), true, Some(k.dim));
                end -= s(34);
            }
            if self.exts[i].dev {
                self.button(&c, rect(end - s(30), cy - s(15), s(30), s(30)), "\u{E72C}", Hit::Ext(i, RELOAD), true, Some(k.dim));
                end -= s(34);
            }
            let bad = self.exts[i].bad.as_ref().map(|b| trf("Berbahaya: {}", &[&b.lines().next().unwrap_or("")]));
            let held = bad.or(self.exts[i].held.as_ref().map(|h| match h {
                Held::New(w) => trf("Versi {} menunggu sampai {}", &[&w.version(), &when(w.end())]),
                Held::Bad(v) => trf("Versi {} ditolak: paketnya rusak atau bukan yang asli", &[v]),
                Held::More(v, ..) => trf("Versi {} meminta izin tambahan", &[v]),
            }));
            if held.is_some() {
                // A version that waits is no reason to worry.
                let calm = self.exts[i].bad.is_none() && matches!(self.exts[i].held, Some(Held::New(_)));
                let (glyph, ink) = if calm { ("\u{E896}", k.dim) } else { ("\u{E7BA}", 0xe0912f) };
                self.button(&c, rect(end - s(30), cy - s(15), s(30), s(30)), glyph, Hit::Ext(i, REVIEW), true, Some(ink));
                end -= s(34);
            }
            let pinned = self.exts[i].pin;
            let pc = if pinned { self.ac() } else { k.dim };
            self.button(&c, rect(end - s(30), cy - s(15), s(30), s(30)), "\u{E718}", Hit::Ext(i, PIN), true, Some(pc));
            end -= s(34);
            let l = x + s(58);
            self.two_lines(&c, l, end - s(8), cy, &name, held.as_ref().unwrap_or(&about), if on { k.text } else { k.dim });
        }
    }

    pub(super) fn show_mister(&mut self) {
        if let Err(e) = mister::show() {
            self.modals.push(Modal::Msg(format!("{}\n\n{e}", trf("{} tidak ditemukan di komputer ini.", &[&mister::NAME]))));
        }
    }

    fn paint_mister(&mut self, c: &Canvas, r: RECT) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        if r.top > self.content.bottom || r.bottom < self.content.top {
            return;
        }
        self.flat_row(c, &r, 0.0);
        let (here, cy) = (mister::here(), (r.top + r.bottom) / 2);
        let on = here && self.set.mister;
        self.badge(c, mister::SITE, mister::NAME, r.left + s(18), cy - s(14), s(28), None);
        let mut end = r.right - s(18);
        if here {
            let t = rect(end - s(40), cy - s(11), s(40), s(22));
            self.toggle(c, end, cy, on as u8 as f32);
            self.hits.push((inset(&t, -s(6)), Hit::Ext(0, MISTER)));
            end = t.left - s(14);
        }
        if on || !here {
            let (label, what) = if here { ("Buka", MISTER_SHOW) } else { ("Dapatkan", MISTER_SITE) };
            let bw = c.text_width(tr(label), &self.fonts.semi) + s(36);
            self.pill(c, rect(end - bw, cy - s(KNOB / 2), bw, s(KNOB)), "", label, Hit::Ext(0, what), !here);
            end -= bw + s(10);
        }
        self.button(c, rect(end - s(30), cy - s(15), s(30), s(30)), "\u{E943}", Hit::Ext(0, MISTER_CODE), true, Some(k.dim));
        end -= s(38);
        let about = trf(if on { "Menerima unduhan dari Gennium. Buatan {}" } else { "Pengunduh sumber terbuka buatan {}" }, &[&mister::BY]);
        self.two_lines(c, r.left + s(58), end, cy, mister::NAME, &about, if on { k.text } else { k.dim });
    }

    fn paint_agent(&mut self, c: &Canvas, r: RECT, n: usize) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        if r.top > self.content.bottom || r.bottom < self.content.top {
            return;
        }
        self.flat_row(c, &r, 0.0);
        let ((name, site), on, cy) = (KNOWN[n], self.agent_on(n), (r.top + r.bottom) / 2);
        let other = site.is_empty();
        if other {
            self.chip(c, r.left + s(18), cy, s(28), "\u{E950}");
        } else {
            self.badge(c, site, name, r.left + s(18), cy - s(14), s(28), None);
        }
        let mut end = r.right - s(18);
        let t = rect(end - s(40), cy - s(11), s(40), s(22));
        self.toggle(c, end, cy, on as u8 as f32);
        self.hits.push((inset(&t, -s(6)), Hit::Ext(n, AGENT)));
        end = t.left - s(14);
        if on {
            let copy = if site == CURSOR { trf("Tambahkan ke {}", &[&name]) } else { tr(if other { "Salin pengaturan" } else { "Salin perintah" }).into() };
            let done = tr("Tersalin");
            let bw = c.text_width(&copy, &self.fonts.semi).max(c.text_width(done, &self.fonts.semi)) + s(36);
            self.pill(c, rect(end - bw, cy - s(KNOB / 2), bw, s(KNOB)), "", if self.agent_copied == Some(n) { done } else { &copy }, Hit::Ext(n, CONNECT), !self.agent_met(n));
            end -= bw + s(10);
        }
        let here = if on { Self::agent_here(n) } else { Vec::new() };
        let about = match (on, other) {
            _ if !here.is_empty() => format!("{}{}", tr("Tersambung"), if other { format!(": {}", here.join(", ")) } else { String::new() }),
            (true, false) if self.agent_met(n) => trf("Siap dipakai dari {}", &[&name]),
            (true, true) => tr("Tempel pengaturannya ke berkas MCP agen itu").into(),
            (true, false) if site == CURSOR => trf("Tekan tombolnya, lalu setujui di {}", &[&name]),
            (true, false) => trf("Tempel perintahnya di Terminal, lalu mulai {} lagi", &[&name]),
            (false, true) => tr("Agen apa pun yang mengenal MCP").into(),
            (false, false) => String::new(),
        };
        let l = r.left + s(58);
        if about.is_empty() {
            c.text(name, &RECT { left: l, right: end, ..r }, &self.fonts.bold, k.dim, LEFT);
        } else {
            self.two_lines(c, l, end, cy, tr(name), &about, if on { k.text } else { k.dim });
        }
    }
}
