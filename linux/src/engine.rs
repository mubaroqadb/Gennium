//! The web engine: WebKitGTK, which comes with the system. The same functions as `src/engine.rs`, which does this with
//! WebView2. Callbacks here never touch the application state directly; everything goes through `post`.
use crate::app::{post, Ev, ExtEv, May, Share};
use crate::climb::Way;
use crate::gfx::Image;
use crate::jar::Keep;
use crate::lang::tr;
use crate::store::host_of;
use crate::webkit::*;
use gtk4::prelude::*;
use gtk4::{gdk, gio, glib};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::Instant;
use webkit6::prelude::*;
use webkit6::{self as wk, javascriptcore as jsc, NetworkSession, UserContentManager, WebView};
use windows::host;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Networking::WinHttp::{through, PROXY};

#[allow(dead_code)] // the buttons on the page of the Chrome Web Store
mod pages {
    include!(concat!(env!("OUT_DIR"), "/pages.rs"));
}
use pages::*;

thread_local! {
    pub static ADBLOCK: Cell<bool> = const { Cell::new(true) };
    /// Dark theme, and the background color before the first page appears.
    pub static LOOK: Cell<(bool, u32)> = const { Cell::new((true, 0)) };
    /// Media waits for the user to touch the page (see `STILL_JS`).
    pub static STILL: Cell<bool> = const { Cell::new(false) };
    /// Every download waits until the user has chosen where to save it.
    pub static ASK: Cell<bool> = const { Cell::new(false) };
    /// Not in use: WebKitGTK does not check for dangerous sites.
    pub static WARN: Cell<bool> = const { Cell::new(true) };
    /// For Windows; WebKit does not save passwords.
    pub static KEEP: Cell<bool> = const { Cell::new(true) };
    /// Sites without a dark mode are darkened.
    pub static NIGHT: Cell<bool> = const { Cell::new(false) };
    pub static BLOCK_COUNT: Cell<u64> = const { Cell::new(0) };
    /// Target language for translation, and whether quick translation of selected text is on.
    static TR_CFG: RefCell<(String, bool)> = const { RefCell::new((String::new(), false)) };
    static DNS_ON: RefCell<String> = const { RefCell::new(String::new()) };
    /// The chosen download folder; empty for the usual one.
    static FOLDER: RefCell<String> = const { RefCell::new(String::new()) };
    /// Sites that may show notifications.
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Every page that is open, the windows of websites included.
    static ALL: RefCell<Vec<Weak<Inner>>> = const { RefCell::new(Vec::new()) };
    /// What the processes of all pages have in common.
    static CONTEXT: RefCell<Option<wk::WebContext>> = const { RefCell::new(None) };
    static LOADS: RefCell<Vec<Rc<Load>>> = const { RefCell::new(Vec::new()) };
    /// Windows that websites opened themselves, such as a sign-in.
    static OWN: RefCell<Vec<(gtk4::Window, Rc<Inner>)>> = const { RefCell::new(Vec::new()) };
}

pub fn set_translate_cfg(lang: &str, quick: bool) {
    TR_CFG.set((lang.into(), quick));
}

/// Tab number of an extension's small window, which is not a tab. There are none here.
pub const POP_ID: u64 = u64::MAX;
/// Tab number of the windows in `OWN`.
const OWN_ID: u64 = u64::MAX - 1;
/// Name of the world Gennium's own scripts run in, apart from those of the page, which cannot see or change them.
const WORLD: &str = "Gennium";

/// The window for looking at how a page is made.
pub fn inspect(w: &WebView) {
    if let Some(i) = w.inspector() {
        i.show();
    }
}

type Res<T> = windows::core::Result<T>;
pub type Env = Rc<World>;
pub type Ctl = Blank;
pub type DlOp = Rc<Load>;
/// A page as other parts hold it, and its place in the window.
pub type Shown = (WebView, RECT);

/// One running engine: where it keeps its data, and what all pages share.
pub struct World {
    dir: PathBuf,
    net: NetworkSession,
    /// Those of the containers that were opened since the engine started. There must never be two for one folder.
    jars: RefCell<HashMap<u32, NetworkSession>>,
    /// Shared by the private tabs that are open at the same time, and gone with the last of them.
    hidden: glib::WeakRef<NetworkSession>,
    proxy: Option<String>,
    /// The block lists of `rules::LISTS` that are ready, what stands in for the first one until then, and how often this has
    /// changed.
    rules: RefCell<Vec<wk::UserContentFilter>>,
    stand_in: RefCell<Option<wk::UserContentFilter>>,
    rules_now: Cell<usize>,
    rules_asked: Cell<bool>,
    gate: crate::webkit::Gate,
    rule_store: wk::UserContentFilterStore,
}

/// A page that is about to be made.
pub struct Blank {
    host: HWND,
    keep: Keep,
}

impl Blank {
    #[allow(non_snake_case, clippy::missing_safety_doc)]
    pub unsafe fn Close(&self) -> Res<()> {
        Ok(())
    }
}

/// The addresses before and after a page, and how far it was scrolled. The session is held as well: that of private tabs
/// ends with the last one who holds it, and the logins in it too.
pub struct Kept(wk::WebViewSessionState, #[allow(dead_code)] Option<NetworkSession>);

/// The DoH address used by the running engine.
pub fn dns_active() -> String {
    DNS_ON.with_borrow(|d| d.clone())
}

/// Why a page could not be opened, as a number for `why_failed`. 0: it was merely canceled.
const NO_HOST: i32 = 1;
const LATE: i32 = 2;
const UNSAFE: i32 = 3;
const OFFLINE: i32 = 4;
const OTHER: i32 = 5;

/// Title and explanation for a page that could not be opened. None when the navigation was merely canceled (for
/// example because it became a download).
pub fn why_failed(code: i32) -> Option<(&'static str, &'static str)> {
    match code {
        0 => None,
        NO_HOST => Some(("Alamat ini tidak ditemukan", "Periksa ejaannya, koneksi internet, atau pilihan DNS")),
        LATE => Some(("Situs ini terlalu lama menjawab", "Coba lagi sebentar lagi")),
        UNSAFE => Some(("Koneksi ke situs ini tidak aman", "Sertifikatnya bermasalah, jadi Gennium tidak membukanya")),
        _ => Some(("Situs ini tidak bisa dihubungi", "Periksa koneksi internet, lalu coba lagi")),
    }
}

fn reason(e: &glib::Error) -> i32 {
    if e.matches(wk::NetworkError::Cancelled) || e.kind::<wk::PolicyError>().is_some() || e.matches(gio::IOErrorEnum::Cancelled) {
        return 0;
    }
    if let Some(r) = e.kind::<gio::ResolverError>() {
        return if r == gio::ResolverError::TemporaryFailure { OFFLINE } else { NO_HOST };
    }
    if e.kind::<gio::TlsError>().is_some() {
        return UNSAFE;
    }
    match e.kind::<gio::IOErrorEnum>() {
        // The proxy for encrypted DNS answers this way when it does not find a name.
        Some(gio::IOErrorEnum::HostNotFound | gio::IOErrorEnum::HostUnreachable | gio::IOErrorEnum::ProxyFailed) => NO_HOST,
        Some(gio::IOErrorEnum::TimedOut) => LATE,
        Some(gio::IOErrorEnum::NetworkUnreachable) => OFFLINE,
        _ => OTHER,
    }
}

/// The setting that sends a session's traffic through the proxy of `dns.rs`.
fn route(net: &NetworkSession, p: Option<&str>) {
    if let Some(p) = p {
        net.set_proxy_settings(wk::NetworkProxyMode::Custom, Some(&wk::NetworkProxySettings::new(Some(p), &[])));
    }
}

/// The other arguments are settings of Chromium: which extension may record tabs, where the cache lives, and whether the
/// graphics card is used. WebKit decides these by itself.
pub fn create_env(dir: &Path, dns: &str, _grab: &str, _lean: bool, _soft: bool) -> Res<()> {
    let e = |t: &str| windows::core::Error::new(t);
    PROXY.store(0, std::sync::atomic::Ordering::Relaxed);
    let proxy = match dns {
        "" => None,
        d => {
            let port = crate::dns::start(d).ok_or_else(|| e("DNS"))?;
            // Gennium's own requests as well.
            PROXY.store(port, std::sync::atomic::Ordering::Relaxed);
            Some(through(port))
        }
    };
    DNS_ON.set(dns.into());
    let allowed: Value = std::fs::read(dir.join("pengaturan.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    NOTES.set(allowed["notes"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect());
    let (data, rules) = (dir.join("situs"), dir.join("pemblokir-webkit"));
    for d in [&data, &rules] {
        std::fs::create_dir_all(d).map_err(|x| windows::core::Error::new(x.to_string()))?;
    }
    let text = |p: PathBuf| p.to_string_lossy().into_owned();
    let net = open_net(&data, proxy.as_deref());
    let new = CONTEXT.with_borrow(|c| c.is_none());
    if new {
        // WebKit keeps the processes of sites the user has left, up to four for every gigabyte of memory. It decides this
        // when a context is made, by the cache model that holds at that moment. Afterwards the model only stands for how
        // much is kept on disk, and that saves traffic.
        wk::WebContext::new().set_cache_model(wk::CacheModel::DocumentBrowser);
        let c = wk::WebContext::new();
        c.set_cache_model(wk::CacheModel::WebBrowser);
        // Without a language set up, pages would be told "C", which is none.
        if glib::language_names().first().is_none_or(|l| l == "C") {
            c.set_preferred_languages(&["en-US"]);
        }
        c.connect_initialize_notification_permissions(|c| {
            let ok: Vec<wk::SecurityOrigin> = NOTES.with_borrow(|n| n.iter().map(|o| wk::SecurityOrigin::for_uri(o)).collect());
            c.initialize_notification_permissions(&ok.iter().collect::<Vec<_>>(), &[]);
        });
        CONTEXT.set(Some(c));
    }
    let env = World { dir: dir.into(), jars: Default::default(), net, hidden: Default::default(), proxy, rules: Default::default(), stand_in: Default::default(), rules_now: Cell::new(0), rules_asked: Cell::new(false), gate: Default::default(), rule_store: wk::UserContentFilterStore::new(&text(rules)) };
    post(Ev::EnvReady(Ok(Rc::new(env))));
    Ok(())
}

/// A session that keeps its data in the folder `data`.
fn open_net(data: &Path, proxy: Option<&str>) -> NetworkSession {
    let text = |p: PathBuf| p.to_string_lossy().into_owned();
    let net = NetworkSession::new(Some(&text(data.into())), Some(&text(data.join("cache"))));
    if let Some(c) = net.cookie_manager() {
        c.set_persistent_storage(&text(data.join("cookies.sqlite")), wk::CookiePersistentStorage::Sqlite);
    }
    dress_net(&net);
    route(&net, proxy);
    net
}

fn jar_folder(dir: &Path, n: u32) -> PathBuf {
    dir.join("situs").join(crate::jar::store(n))
}

fn dress_net(net: &NetworkSession) {
    net.set_tls_errors_policy(wk::TLSErrorsPolicy::Fail);
    net.set_itp_enabled(true);
    net.set_persistent_credential_storage_enabled(false);
    net.connect_download_started(|_, d| begun(d));
}

impl World {
    fn net_for(&self, keep: Keep) -> NetworkSession {
        match keep {
            Keep::Own => return self.net.clone(),
            Keep::Nowhere => {}
            Keep::Jar(n) => {
                let open = || {
                    let data = jar_folder(&self.dir, n);
                    let _ = std::fs::create_dir_all(&data);
                    open_net(&data, self.proxy.as_deref())
                };
                return self.jars.borrow_mut().entry(n).or_insert_with(open).clone();
            }
        }
        self.hidden.upgrade().unwrap_or_else(|| {
            let n = NetworkSession::new_ephemeral();
            dress_net(&n);
            route(&n, self.proxy.as_deref());
            self.hidden.set(Some(&n));
            n
        })
    }
}

pub fn create_view(_env: &Env, host: HWND, id: u64, keep: Keep) -> Res<()> {
    post(Ev::ViewReady(id, Ok(Blank { host, keep })));
    Ok(())
}

fn empty(net: &NetworkSession) {
    if let Some(m) = net.website_data_manager() {
        m.clear(wk::WebsiteDataTypes::all(), glib::TimeSpan(0), gio::Cancellable::NONE, |_| ());
    }
}

/// Delete what container `n` has stored.
pub fn empty_jar(env: Option<&Env>, dir: &Path, n: u32) -> bool {
    match env.and_then(|e| e.jars.borrow().get(&n).cloned()) {
        Some(net) => empty(&net),
        None => drop(std::fs::remove_dir_all(jar_folder(dir, n))),
    }
    true
}

// ---- downloads ----

pub const DL_HELD: &str = "Ditahan pemeriksaan keamanan";

#[derive(Clone, Copy)]
pub enum DlEnd {
    Done,
    #[allow(dead_code)] // WebKitGTK cannot go on with a download
    Paused,
    Stopped(&'static str),
}

pub struct DlRead {
    pub path: PathBuf,
    pub got: i64,
    pub total: i64,
    pub end: Option<DlEnd>,
}

/// One download. It lives as long as somebody looks at it, also after its page has moved on.
pub struct Load {
    tab: u64,
    url: String,
    run: wk::Download,
    path: RefCell<PathBuf>,
    size: Cell<(i64, i64)>,
    end: Cell<Option<DlEnd>>,
}

impl Load {
    fn look(&self) {
        let total = self.run.response().map_or(0, |r| r.content_length() as i64);
        self.size.set((self.run.received_data_length() as i64, total.max(self.size.get().1)));
    }
    fn finish(&self, end: DlEnd) {
        if self.end.get().is_none() {
            self.end.set(Some(end));
            post(Ev::Download(self.tab, -1));
        }
    }
}

#[allow(non_snake_case, clippy::missing_safety_doc)]
impl Load {
    /// There is no pause here, so the button is not shown; see `DL_PAUSE`.
    pub unsafe fn Pause(&self) -> Res<()> {
        Ok(())
    }
    pub unsafe fn Resume(&self) -> Res<()> {
        Ok(())
    }
    pub unsafe fn Cancel(&self) -> Res<()> {
        let was = self.end.get();
        self.finish(DlEnd::Stopped("Dibatalkan"));
        if was.is_none() {
            self.run.cancel();
        }
        if !matches!(was, Some(DlEnd::Done)) {
            let _ = std::fs::remove_file(&*self.path.borrow());
        }
        Ok(())
    }
}

pub fn dl_read(op: &DlOp) -> DlRead {
    if op.end.get().is_none() {
        op.look();
    }
    let (got, total) = op.size.get();
    DlRead { path: op.path.borrow().clone(), got, total, end: op.end.get() }
}

pub fn dl_url(op: &DlOp) -> String {
    op.url.clone()
}

pub fn dl_can_resume(_op: &DlOp) -> bool {
    false
}

/// A download held back until the user has chosen where to save it.
pub struct DlAsk {
    load: Rc<Load>,
    open: bool,
    /// For a download manager.
    pub file: crate::mister::File,
    /// The suggested name and folder.
    pub path: PathBuf,
}

impl DlAsk {
    /// Start the download at `to`, or cancel it.
    pub fn answer(mut self, to: Option<&Path>) {
        if let Some(to) = to {
            self.open = false;
            begin(&self.load, to);
        }
    }
}

impl Drop for DlAsk {
    fn drop(&mut self) {
        if self.open {
            self.load.end.set(Some(DlEnd::Stopped("Dibatalkan")));
            self.load.run.cancel();
        }
    }
}

fn begin(l: &Rc<Load>, to: &Path) {
    l.path.replace(to.into());
    LOADS.with_borrow_mut(|a| a.push(l.clone()));
    post(Ev::Download(l.tab, 1));
    post(Ev::DlNew(l.tab, l.clone()));
    // Only a file the user agreed to replace can be there already; see `free_place`.
    l.run.set_allow_overwrite(true);
    l.run.set_destination(&to.to_string_lossy());
}

/// WebKit has made a download out of something.
fn begun(d: &wk::Download) {
    d.connect_decide_destination(|d, name| {
        let url = d.response().and_then(|r| r.uri()).or_else(|| d.request()?.uri()).map_or(String::new(), |u| u.to_string());
        // Extension packages (.crx) are not downloaded as files.
        if let Some(id) = crate::crx::download_id(&url, name) {
            d.cancel();
            post(Ev::InstallCrx(id));
            return true;
        }
        let page = d.web_view().and_then(|w| inner_of(&w));
        let dir = FOLDER.with_borrow(|f| crate::media::target_dir(f));
        let to = free_place(&dir, name);
        let total = d.response().map_or(0, |r| r.content_length() as i64);
        let ask = d.request();
        let file = crate::mister::File {
            tab: page.as_ref().map_or(OWN_ID, |p| p.id),
            url: ask.as_ref().and_then(|a| a.uri()).map_or_else(|| url.clone(), |u| u.to_string()),
            last: url.clone(),
            name: name.to_string(),
            mime: d.response().and_then(|r| r.mime_type()).map_or(String::new(), |m| m.to_string()),
            size: total.max(0) as u64,
            agent: settings().user_agent().map_or(String::new(), |a| a.to_string()),
            form: ask.and_then(|a| a.http_method()).is_some_and(|m| m != "GET"),
            page: page.as_ref().and_then(|p| p.web.back_forward_list()?.current_item()?.uri()).map_or(String::new(), |u| u.to_string()),
            ..Default::default()
        };
        let l = Rc::new(Load { tab: page.map_or(OWN_ID, |p| p.id), url, run: d.clone(), path: RefCell::new(to.clone()), size: Cell::new((0, total)), end: Cell::new(None) });
        let w = Rc::downgrade(&l);
        d.connect_failed(move |_, e| {
            let why = match e.kind::<wk::DownloadError>() {
                Some(wk::DownloadError::CancelledByUser) => "Dibatalkan",
                Some(wk::DownloadError::Destination) if e.message().contains("space") => "Ruang disk tidak cukup",
                Some(wk::DownloadError::Destination) => "Berkas gagal ditulis",
                _ => "Koneksi terputus",
            };
            _ = w.upgrade().map(|l| l.finish(DlEnd::Stopped(why)));
        });
        let w = Rc::downgrade(&l);
        d.connect_finished(move |_| {
            // Also called after a failure, which has been dealt with by then.
            let Some(l) = w.upgrade().filter(|l| l.end.get().is_none()) else { return };
            let n = std::fs::metadata(&*l.path.borrow()).map_or(l.size.get().1, |m| m.len() as i64);
            l.size.set((n, n));
            l.finish(DlEnd::Done);
            LOADS.with_borrow_mut(|a| a.retain(|x| !Rc::ptr_eq(x, &l)));
        });
        if ASK.get() {
            post(Ev::DlAsk(DlAsk { load: l, open: true, file, path: to }));
        } else {
            begin(&l, &to);
        }
        true
    });
}

// ---- notifications and menus ----

/// The notification of a page, for telling it what became of that.
#[derive(Clone)]
pub struct Page(wk::Notification);

impl Page {
    /// `what` is one of show, click, and close.
    pub fn note(&self, _key: &str, what: &str) {
        match what {
            "click" => self.0.clicked(),
            "close" => self.0.close(),
            _ => {}
        }
    }
}

/// A website waiting for permission to show notifications. Dropped without an answer, it is refused this once.
pub struct NoteAsk {
    ask: wk::PermissionRequest,
    origin: String,
    yes: Cell<bool>,
}

impl NoteAsk {
    pub fn allow(&self) {
        self.yes.set(true);
        NOTES.with_borrow_mut(|n| {
            if !n.contains(&self.origin) {
                n.push(self.origin.clone());
            }
        });
    }
}

impl Drop for NoteAsk {
    fn drop(&mut self) {
        if self.yes.get() { self.ask.allow() } else { self.ask.deny() }
    }
}

/// One entry of the right-click menu, which Gennium draws itself.
pub struct PageItem {
    pub name: String,
    pub label: String,
    pub id: i32,
    pub live: bool,
    pub on: bool,
    pub more: Vec<PageItem>,
}

type Pick = Box<dyn Fn()>;

/// What the entries do, by their number.
pub struct PageAsk(Vec<Pick>);

impl PageAsk {
    pub fn pick(&self, id: i32) {
        if let Some(f) = self.0.get(id as usize) {
            f();
        }
    }
}

pub struct PageMenu {
    pub ask: Rc<PageAsk>,
    pub items: Vec<PageItem>,
    pub at: POINT,
    pub link: String,
    pub text: String,
}

/// What was under the mouse at the last right click, as the page reports it.
#[derive(Default, Clone)]
struct Under {
    text: String,
    at: POINT,
}

// ---- pages ----

pub struct Inner {
    pub id: u64,
    host: HWND,
    keep: Keep,
    env: Env,
    web: WebView,
    frame: Cell<RECT>,
    shown: Cell<bool>,
    /// The next navigation was asked for by Gennium itself: the address box, a bookmark, a new tab.
    ours: Cell<bool>,
    /// Ads and trackers stopped on this page.
    stopped: Cell<u64>,
    /// The address that could not be opened.
    missing: RefCell<String>,
    form: crate::webkit::Form,
    /// The attempt to open a site with encryption.
    climb: crate::climb::Climb,
    /// The first page has appeared.
    met: Cell<bool>,
    /// This load has already been reported as failed; WebKit reports its end as well.
    broken: Cell<bool>,
    zoom: Cell<f64>,
    /// Site whose pages are dark on their own, so they are not darkened. Empty: none.
    unlit: RefCell<String>,
    under: RefCell<Under>,
    /// When the process of this page last died.
    died: Cell<Option<Instant>>,
    /// Host whose logo is being fetched or was just delivered.
    logo: RefCell<String>,
    /// When the user last clicked or pressed a key on the page, until that has been the reason for a question.
    touched: Cell<Option<Instant>>,
    /// Something was typed into the page, or nobody knows yet. Asked when the page falls asleep.
    typed: Cell<bool>,
    /// The user typed in a frame of the page, where nobody looks afterwards.
    typed_below: Cell<bool>,
    /// How many of the block lists this page has.
    rules_on: Cell<usize>,
    /// The site whose dialogs are being counted, how many it has shown, and whether the user wants no more of them.
    talk: RefCell<(String, u32, bool)>,
    /// Dialogs of this page that wait until its tab is opened.
    held: RefCell<Vec<Talk>>,
}

/// A dialog a page wants to show. It is called once: with `Some` to show it, where `true` offers to stop further ones,
/// and with `None` to answer in the page's place. The page waits for the answer, so dropping it counts as `None`.
struct Talk(Option<Box<dyn FnOnce(Option<bool>)>>);

impl Talk {
    fn tell(mut self, how: Option<bool>) {
        if let Some(f) = self.0.take() {
            f(how);
        }
    }
}

impl Drop for Talk {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f(None);
        }
    }
}

pub struct View {
    inner: Rc<Inner>,
    pub suspended: bool,
}

fn all() -> Vec<Rc<Inner>> {
    ALL.with_borrow(|a| a.iter().filter_map(Weak::upgrade).collect())
}

/// The page shown by a web view.
fn inner_of(w: &WebView) -> Option<Rc<Inner>> {
    all().into_iter().find(|i| i.web == *w)
}

/// Everything that runs on a page from the start: text, whether it runs among the page's own scripts, and whether only
/// in the topmost frame.
fn scripts() -> Vec<(String, bool, bool)> {
    let mut v = vec![(BRIDGE_JS.to_string(), false, false)];
    if ADBLOCK.get() {
        v.push((ADCLEAN.into(), true, false));
        v.push((HIDE_JS.into(), false, false));
        v.push((WALL_JS.into(), false, true));
    }
    if STILL.get() {
        v.push((STILL_JS.into(), true, false));
    }
    if TR_CFG.with_borrow(|c| c.1) {
        v.push((translate_js(), false, true));
    }
    v
}

fn translate_js() -> String {
    TR_CFG.with_borrow(|c| crate::translate::init_js(&c.0, c.1, LOOK.get().0))
}

fn install(to: &UserContentManager) {
    to.remove_all_scripts();
    for (js, page, top) in scripts() {
        let (frames, when) = (if top { wk::UserContentInjectedFrames::TopFrame } else { wk::UserContentInjectedFrames::AllFrames }, wk::UserScriptInjectionTime::Start);
        to.add_script(&if page { wk::UserScript::new(&js, frames, when, &[], &[]) } else { wk::UserScript::for_world(&js, frames, when, WORLD, &[], &[]) });
    }
}

/// The set of scripts changed: the next pages get the new one.
fn rescript() {
    all().iter().filter_map(|i| i.web.user_content_manager()).for_each(|u| install(&u));
}

/// The same for all pages: what they may do.
fn settings() -> wk::Settings {
    thread_local!(static ALL: wk::Settings = {
        let s = wk::Settings::new();
        s.set_enable_developer_extras(true);
        s.set_enable_fullscreen(true);
        // Pages the user has left would stay in memory, whole, in case of a click on Back.
        s.set_enable_page_cache(false);
        s.set_enable_media_stream(true);
        s.set_enable_webrtc(true);
        s.set_enable_encrypted_media(true);
        s.set_enable_back_forward_navigation_gestures(true);
        s.set_enable_smooth_scrolling(true);
        // Only a click opens windows.
        s.set_javascript_can_open_windows_automatically(false);
        s.set_media_playback_requires_user_gesture(false);
        s.set_hardware_acceleration_policy(wk::HardwareAccelerationPolicy::Always);
        s
    });
    ALL.with(|s| s.clone())
}

/// Run a script and hand its result over as JSON. `apart`: away from the scripts of the page.
fn ask(w: &WebView, js: &str, apart: bool, then: impl FnOnce(Value) + 'static) {
    let js = format!("JSON.stringify(({js})??null)");
    w.evaluate_javascript(&js, apart.then_some(WORLD), None, gio::Cancellable::NONE, move |r| {
        let text = r.ok().filter(|v| v.is_string()).map(|v| v.to_str().to_string());
        then(text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default());
    });
}

impl Inner {
    fn new(env: &Env, host: HWND, id: u64, keep: Keep, from: Option<&WebView>) -> Rc<Self> {
        let u = UserContentManager::new();
        install(&u);
        u.register_script_message_handler("gennium", Some(WORLD));
        u.register_script_message_handler_with_reply("genniumHide", Some(WORLD));
        let b = WebView::builder().user_content_manager(&u).settings(&settings()).hexpand(true).vexpand(true);
        // A window a page opened shares its process, and with that its session.
        let web = match from {
            Some(w) => b.related_view(w).build(),
            None => b.web_context(&CONTEXT.with_borrow(|c| c.clone()).unwrap_or_default()).network_session(&env.net_for(keep)).build(),
        };
        let i = Rc::new(Inner {
            id, host, keep, env: env.clone(), web, frame: Default::default(), shown: Cell::new(false), ours: Cell::new(false), stopped: Cell::new(0), missing: Default::default(), form: Default::default(),
            climb: Default::default(), met: Cell::new(false), broken: Cell::new(false), zoom: Cell::new(1.0), unlit: Default::default(), under: Default::default(), died: Cell::new(None),
            logo: Default::default(), rules_on: Cell::new(0), talk: Default::default(), held: Default::default(), touched: Cell::new(None), typed: Cell::new(true), typed_below: Cell::new(false),
        });
        ALL.with_borrow_mut(|a| {
            a.retain(|w| w.strong_count() > 0);
            a.push(Rc::downgrade(&i));
        });
        i.listen(&u);
        i.web.set_visible(false);
        i.block();
        i
    }

    /// Run a script and ignore its result.
    fn run(&self, js: &str, apart: bool) {
        ask(&self.web, &format!("(()=>{{{js}}})()"), apart, |_| ());
    }

    fn url(&self) -> String {
        self.web.uri().map_or(String::new(), |u| u.to_string())
    }

    /// Show a dialog of this page if it may: not when the user has had enough of them, and only in front. A page that
    /// reloads itself does not start anew, but another site does.
    fn talk(&self, t: Talk) {
        let site = match host_of(&self.url()) {
            "" => self.url(),
            h => h.to_string(),
        };
        let how = {
            let mut now = self.talk.borrow_mut();
            if now.0 != site {
                *now = (site, 0, false);
            }
            if now.2 {
                None
            } else if !self.shown.get() && self.id != OWN_ID {
                drop(now);
                return self.held.borrow_mut().push(t);
            } else {
                now.1 += 1;
                Some(now.1 > 1)
            }
        };
        t.tell(how);
    }
    fn hush(&self) {
        self.talk.borrow_mut().2 = true;
    }

    fn go(&self, url: &str) -> bool {
        if !url.contains(':') {
            return false;
        }
        self.ours.set(true);
        self.missing.take();
        self.web.load_uri(url);
        true
    }

    /// Put the block lists on this page, or take them off.
    fn block(&self) {
        let want = if ADBLOCK.get() { self.env.rules_now.get() } else { 0 };
        if self.rules_on.replace(want) == want {
            return;
        }
        let Some(u) = self.web.user_content_manager() else { return };
        u.remove_all_filters();
        if want > 0 {
            self.env.stand_in.borrow().iter().chain(self.env.rules.borrow().iter()).for_each(|l| u.add_filter(l));
        }
    }

    /// Leave a page alone when it is dark on its own.
    fn judge(self: &Rc<Self>) {
        let host = host_of(&self.url()).to_string();
        if !NIGHT.get() || host.is_empty() || !self.url().starts_with("http") {
            return;
        }
        // The page as it is, without Gennium's own darkening.
        self.run(&format!("{NIGHT_JS}(false)"), true);
        let me = Rc::downgrade(self);
        ask(&self.web, DARK_JS, true, move |r| {
            let Some(me) = me.upgrade().filter(|m| host_of(&m.url()) == host) else { return };
            // No answer: darken, as for a page that has not been judged yet.
            let dark = r.as_bool().unwrap_or(false);
            me.unlit.replace(if dark { host } else { String::new() });
            me.run(&format!("{NIGHT_JS}({})", NIGHT.get() && !dark), true);
        });
    }

    fn darken(&self) {
        let on = NIGHT.get() && self.url().starts_with("http") && *self.unlit.borrow() != host_of(&self.url());
        self.run(&format!("{NIGHT_JS}({on})"), true);
    }

    /// Fetch the logo of the open site, once per host.
    fn fetch_logo(self: &Rc<Self>) {
        thread_local! {
            static KNOWN: RefCell<HashMap<String, Vec<u8>>> = RefCell::default();
        }
        let (id, host) = (self.id, host_of(&self.url()).to_string());
        if host.is_empty() || self.logo.replace(host.clone()) == host {
            return;
        }
        if let Some(b) = KNOWN.with_borrow(|k| k.get(&host).cloned()) {
            return post(Ev::Favicon(id, Image::from_bytes(&b), b));
        }
        ask(&self.web, LOGO_JS, true, move |r| {
            let urls: Vec<String> = r.as_array().into_iter().flatten().filter_map(|u| u.as_str().map(String::from)).collect();
            if urls.is_empty() {
                return;
            }
            std::thread::spawn(move || {
                let Some(png) = crate::icon::best(&urls) else { return };
                host::later(move || {
                    KNOWN.with_borrow_mut(|k| {
                        if k.len() > 200 {
                            k.clear();
                        }
                        k.insert(host.clone(), png.clone());
                    });
                    // The tab may have moved on in the meantime.
                    if all().iter().any(|i| i.id == id && host_of(&i.url()) == host) {
                        post(Ev::Favicon(id, Image::from_bytes(&png), png));
                    }
                });
            });
        });
    }

    // ---- what WebKit reports ----

    /// The new page has replaced the old one.
    fn arrived(self: &Rc<Self>) {
        let url = self.url();
        self.climb.arrived();
        post(Ev::Source(self.id, url.clone(), true));
        if !self.met.replace(true) {
            post(Ev::Dom(self.id));
        }
        self.logo.take();
        self.typed_below.set(false);
        self.touched.set(None);
        self.held.take(); // of the page before this one
        if ADBLOCK.get() {
            if let Some(js) = crate::blocker::hide_script(&url) {
                ask(&self.web, &js, true, |_| ());
            }
        }
        // Pages of the same site keep the verdict, so that they do not flash.
        if NIGHT.get() {
            self.darken();
        }
    }

    fn done(self: &Rc<Self>) {
        post(Ev::Loaded(self.id, true, 0));
        // A page may have changed its address while it was still loading.
        post(Ev::Source(self.id, self.url(), false));
        self.judge();
        self.fetch_logo();
    }

    fn failed(&self, to: &str, code: i32) {
        self.broken.set(true);
        // Without a network, or without such a site, encryption is not what is missing.
        let known = !matches!(code, NO_HOST | OFFLINE);
        if let Some(u) = self.climb.failed().filter(|_| known && code != 0) {
            self.missing.replace(u.clone());
            post(Ev::Plain(self.id, u));
        } else if code != 0 {
            self.missing.replace(to.into());
            post(Ev::Source(self.id, to.into(), true));
        } else if let Some(t) = self.web.title().filter(|t| !t.is_empty()) {
            post(Ev::Title(self.id, t.into())); // it became a download, and the page before it is still there
        }
        post(Ev::Loaded(self.id, false, code));
    }

    /// Whether to follow `to`. `asked`: the user clicked a link.
    fn may_go(&self, to: &str, asked: bool, plain: bool) -> bool {
        // A page that sends the tab to an ad: the tab stays where it is.
        if self.ours.get() || !plain || !ADBLOCK.get() {
            return true;
        }
        let ad = crate::blocker::is_ad_page(to, &self.url(), asked);
        if ad {
            self.stop();
        }
        !ad
    }

    /// Count something that was stopped: for this page, and since Gennium was opened.
    fn stop(&self) {
        self.stopped.set(self.stopped.get() + 1);
        BLOCK_COUNT.set(BLOCK_COUNT.get() + 1);
    }

    /// Encryption first. True: this address is not opened, and something else happens instead.
    fn climbs(&self, url: &str, sent: bool) -> bool {
        if self.id == OWN_ID {
            return false;
        }
        match self.climb.way(url, sent) {
            Way::Stay => false,
            Way::Up(u) => {
                post(Ev::Climb(self.id, u));
                true
            }
            Way::Plain(u) => {
                self.missing.replace(u.clone());
                post(Ev::Plain(self.id, u));
                true
            }
        }
    }

    /// Messages of Gennium's own scripts.
    fn heard(self: &Rc<Self>, msg: &str) {
        let id = self.id;
        if msg.len() < 1_000_000 && msg.contains("\"__gennium_tr\"") {
            return post(Ev::TrReq(id, msg.into()));
        }
        let v: Value = serde_json::from_str(msg).unwrap_or_default();
        let text = |k: &str| v[k].as_str().unwrap_or("").to_string();
        if !v["__gennium_under"].is_null() {
            let k = host::scale() * self.zoom.get();
            let at = POINT { x: (v["x"].as_f64().unwrap_or(0.0) * k) as i32, y: (v["y"].as_f64().unwrap_or(0.0) * k) as i32 };
            self.under.replace(Under { text: text("text").split_whitespace().collect::<Vec<_>>().join(" "), at });
        } else if !v["__gennium_open"].is_null() {
            let u = text("__gennium_open");
            post(if v["front"] == true || id == OWN_ID { Ev::OpenTab(id, u) } else { Ev::OpenBack(id, u) });
        } else if !v["__gennium_touch"].is_null() {
            self.touched.set(Some(Instant::now()));
        } else if !v["__gennium_typed"].is_null() {
            self.typed_below.set(true);
        } else if !v["__gennium_media"].is_null() {
            let (from, url) = (self.url(), text("__gennium_media"));
            let origin = crate::note::origin(&from).unwrap_or("").to_string();
            if let Some(m) = crate::media::classify_request(&url, true, &from, &origin, &text("ua")) {
                post(Ev::MediaFound(id, m));
            }
        }
    }

    fn listen(self: &Rc<Self>, u: &UserContentManager) {
        // Every signal gets a weak reference, so that a closed page does not live on in its own listeners.
        macro_rules! hear {
            ($me:ident, $no:expr, |$($a:pat_param),*| $body:expr) => {{
                let w = Rc::downgrade(self);
                move |$($a),*| match w.upgrade() {
                    Some($me) => $body,
                    None => $no,
                }
            }};
        }
        let w = &self.web;
        u.connect_script_message_received(Some("gennium"), hear!(me, (), |_, v| me.heard(&v.to_str())));
        u.connect_script_message_with_reply_received(Some("genniumHide"), hear!(me, false, |_, v, reply| {
            let r = if ADBLOCK.get() { crate::rules::hide(&v.to_str(), &[host_of(&me.url())]) } else { None };
            if let Some(c) = v.context() {
                reply.return_value(&match r {
                    Some(r) => jsc::Value::new_string(&c, Some(&r)),
                    None => jsc::Value::new_null(&c),
                });
            }
            true
        }));
        w.connect_title_notify(hear!(me, (), |w| {
            let t = w.title().map_or(String::new(), |t| t.to_string());
            if me.id == OWN_ID {
                // Say which site this is: these windows have no address box.
                let host = host_of(&me.url()).to_string();
                OWN.with_borrow(|o| o.iter().filter(|o| Rc::ptr_eq(&o.1, &me)).for_each(|o| o.0.set_title(Some(&format!("{host}  ·  {t}")))));
            } else if !t.is_empty() {
                post(Ev::Title(me.id, t));
            }
        }));
        // Sites such as YouTube change pages without loading; everything else is reported by `arrived`.
        w.connect_uri_notify(hear!(me, (), |w| {
            if !w.is_loading() && !me.url().is_empty() && me.missing.borrow().is_empty() {
                post(Ev::Source(me.id, me.url(), false));
            }
        }));
        if let Some(l) = w.back_forward_list() {
            l.connect_local("changed", false, hear!(me, None, |_| {
                post(Ev::Nav(me.id, me.web.can_go_back(), me.web.can_go_forward()));
                None
            }));
        }
        w.connect_is_playing_audio_notify(hear!(me, (), |w| post(Ev::Audio(me.id, w.is_playing_audio()))));
        w.connect_load_changed(hear!(me, (), |w, e| match e {
            wk::LoadEvent::Started => {
                let ours = me.ours.replace(false);
                me.stopped.set(0);
                me.broken.set(false);
                me.missing.take();
                post(Ev::Loading(me.id));
                // What `decide` could not tell apart from a frame is caught here, before anything has arrived.
                if !ours && me.climbs(&me.url(), false) {
                    me.broken.set(true);
                    w.stop_loading();
                }
            }
            wk::LoadEvent::Redirected => {
                if me.climbs(&me.url(), true) {
                    me.broken.set(true);
                    w.stop_loading();
                }
            }
            wk::LoadEvent::Committed => me.arrived(),
            _ if me.broken.get() => {}
            _ => me.done(),
        }));
        w.connect_load_failed(hear!(me, true, |_, _, to, e| {
            if !me.broken.get() {
                me.failed(to, reason(e));
            }
            true
        }));
        w.connect_load_failed_with_tls_errors(hear!(me, true, |_, to, _, _| {
            me.failed(to, UNSAFE);
            true
        }));
        w.connect_web_process_terminated(hear!(me, (), |w, why| {
            me.touched.set(None); // what was filled in is gone
            // Once is an accident; twice in a row and the page itself is the reason.
            if why != wk::WebProcessTerminationReason::TerminatedByApi && me.died.replace(Some(Instant::now())).is_some_and(|t| t.elapsed().as_secs() < 20) {
                post(Ev::Loaded(me.id, false, OTHER));
            } else if why != wk::WebProcessTerminationReason::TerminatedByApi {
                w.reload();
            }
        }));
        w.connect_decide_policy(hear!(me, false, |_, d, kind| me.decide(d, kind)));
        w.connect_create(hear!(me, None, |_, a| me.window(a)));
        w.connect_close(hear!(me, (), |_| {
            if me.id == OWN_ID {
                let win = OWN.with_borrow(|o| o.iter().find(|o| Rc::ptr_eq(&o.1, &me)).map(|o| o.0.clone()));
                win.iter().for_each(|w| w.close());
            } else {
                post(Ev::CloseTab(me.id));
            }
        }));
        w.connect_enter_fullscreen(hear!(me, false, |_| {
            post(Ev::PageFullscreen(me.id, true));
            true
        }));
        w.connect_leave_fullscreen(hear!(me, false, |_| {
            post(Ev::PageFullscreen(me.id, false));
            true
        }));
        w.connect_script_dialog(hear!(me, false, |_, d| {
            let (host, text) = (host_of(&me.url()).to_string(), d.message().map_or(String::new(), |m| m.to_string()));
            let input = (d.dialog_type() == wk::ScriptDialogType::Prompt).then(|| d.prompt_get_default_text().map_or(String::new(), |t| t.to_string()));
            let (d, cancel, own) = (d.clone(), d.dialog_type() != wk::ScriptDialogType::Alert, Rc::downgrade(&me));
            let text = if d.dialog_type() == wk::ScriptDialogType::BeforeUnloadConfirm { tr("Tinggalkan halaman ini? Yang sudah kamu isi bisa hilang.").to_string() } else { text };
            let done = move |r: Option<String>| {
                match (d.dialog_type(), r) {
                    (wk::ScriptDialogType::Prompt, Some(t)) => d.prompt_set_text(&t),
                    (wk::ScriptDialogType::Confirm | wk::ScriptDialogType::BeforeUnloadConfirm, r) => d.confirm_set_confirmed(r.is_some()),
                    _ => {}
                }
                d.close();
            };
            me.talk(Talk(Some(Box::new(move |how| match how {
                None => done(None),
                Some(again) => crate::dialogs::page(&host, &text, cancel, input.as_deref(), again, move |r, enough| {
                    if enough {
                        _ = own.upgrade().map(|p| p.hush());
                    }
                    done(r);
                }),
            }))));
            true
        }));
        w.connect_authenticate(hear!(me, false, |_, a| {
            if !matches!(a.scheme(), wk::AuthenticationScheme::HttpBasic | wk::AuthenticationScheme::HttpDigest | wk::AuthenticationScheme::Ntlm) {
                return false;
            }
            let (a, host, own) = (a.clone(), a.host().map_or(String::new(), |h| h.to_string()), Rc::downgrade(&me));
            let done = move |who: Option<(String, String)>| match who {
                Some((u, p)) => a.authenticate(Some(&wk::Credential::new(&u, &p, wk::CredentialPersistence::ForSession))),
                None => a.cancel(),
            };
            me.talk(Talk(Some(Box::new(move |how| match how {
                None => done(None),
                Some(again) => crate::dialogs::sign_in(&host, again, move |who, enough| {
                    if enough {
                        _ = own.upgrade().map(|p| p.hush());
                    }
                    done(who);
                }),
            }))));
            true
        }));
        w.connect_permission_request(hear!(me, false, |_, r| me.permission(r)));
        w.connect_show_notification(hear!(me, true, |_, n| {
            let text = |t: Option<glib::GString>| t.map_or(String::new(), |t| t.to_string());
            let origin = crate::note::origin(&me.url()).unwrap_or("").to_string();
            let key = n.id().to_string();
            let (id, k) = (me.id, key.clone());
            n.connect_closed(move |_| crate::note::withdraw(id, &k));
            let from = crate::note::From::Page(me.id, Page(n.clone()), key);
            post(Ev::Note(crate::note::Message { from, origin, title: text(n.title()), body: text(n.body()), tag: text(n.tag()), silent: false }));
            true
        }));
        w.connect_context_menu(hear!(me, true, |_, _, hit| {
            me.menu(hit);
            true
        }));
    }

    /// Notifications go through Gennium's own list; everything else is asked every time, and nothing is remembered.
    fn permission(&self, r: &wk::PermissionRequest) -> bool {
        let origin = crate::note::origin(&self.url()).unwrap_or("").to_string();
        if r.is::<wk::NotificationPermissionRequest>() {
            if NOTES.with_borrow(|n| n.contains(&origin)) {
                r.allow();
                return true;
            }
            let clicked = self.touched.take().is_some_and(|t| t.elapsed().as_secs() < 5);
            post(Ev::NoteAsk(self.id, NoteAsk { ask: r.clone(), origin: origin.clone(), yes: Cell::new(false) }, origin, clicked));
            return true;
        }
        let what: Vec<&str> = if let Some(m) = r.downcast_ref::<wk::UserMediaPermissionRequest>() {
            [(m.is_for_video_device(), "Kamera"), (m.is_for_audio_device(), "Mikrofon")].iter().filter(|w| w.0).map(|w| tr(w.1)).collect()
        } else if r.is::<wk::GeolocationPermissionRequest>() {
            vec![tr("Lokasi")]
        } else if r.is::<wk::PointerLockPermissionRequest>() || r.is::<wk::MediaKeySystemPermissionRequest>() || r.is::<wk::WebsiteDataAccessPermissionRequest>() {
            // Games, films, and a sign-in through another site, all after a click.
            r.allow();
            return true;
        } else {
            vec![]
        };
        // Not in the background, and only for pages with encryption.
        if what.is_empty() || !self.shown.get() || !origin.starts_with("https:") && !["127.0.0.1", "localhost"].contains(&host_of(&origin).split(':').next().unwrap_or("")) {
            r.deny();
            return true;
        }
        let r = r.clone();
        crate::dialogs::permit(host_of(&origin), &what.join(", "), move |yes| if yes { r.allow() } else { r.deny() });
        true
    }

    // ---- where pages lead ----

    fn decide(self: &Rc<Self>, d: &wk::PolicyDecision, kind: wk::PolicyDecisionType) -> bool {
        if let Some(r) = d.downcast_ref::<wk::ResponsePolicyDecision>() {
            let (shows, main) = (r.is_mime_type_supported(), r.is_main_frame_main_resource());
            let Some(a) = r.response() else { return false };
            // "Misdirected": this server knows nothing of a site with this name and encryption.
            if a.status_code() == 421 && main {
                if let Some(u) = self.climb.failed() {
                    self.missing.replace(u.clone());
                    self.broken.set(true);
                    post(Ev::Plain(self.id, u));
                    d.ignore();
                    return true;
                }
            }
            let file = a.http_headers().and_then(|h| h.one("Content-Disposition")).is_some_and(|d| d.trim_start().to_ascii_lowercase().starts_with("attachment"));
            if shows && !file { d.use_() } else { d.download() }
            return true;
        }
        let Some(a) = d.downcast_ref::<wk::NavigationPolicyDecision>().and_then(|n| n.navigation_action()) else { return false };
        let Some(url) = a.request().and_then(|r| r.uri()).map(|u| u.to_string()) else { return false };
        let (type_, touched, sent) = (a.navigation_type(), a.is_user_gesture(), a.is_redirect());
        let asked = type_ == wk::NavigationType::LinkClicked;
        // Programs such as a mail program have their own kinds of addresses.
        if !for_us(&url) {
            self.outside(&url, touched);
            d.ignore();
            return true;
        }
        let keys = gdk::ModifierType::from_bits_truncate(a.modifiers());
        let ctrl = keys.contains(gdk::ModifierType::CONTROL_MASK) || a.mouse_button() == 2;
        if asked && ctrl && url.starts_with("http") && self.id != OWN_ID {
            post(if keys.contains(gdk::ModifierType::SHIFT_MASK) { Ev::OpenTab(self.id, url) } else { Ev::OpenBack(self.id, url) });
            d.ignore();
            return true;
        }
        if kind == wk::PolicyDecisionType::NewWindowAction {
            if ADBLOCK.get() && crate::blocker::is_ad_page(&url, &self.url(), true) {
                self.stop();
            } else if crate::store::may_open(&self.url(), &url) {
                post(Ev::OpenTab(self.id, url));
            }
            d.ignore();
            return true;
        }
        if !self.may_go(&url, asked, matches!(type_, wk::NavigationType::LinkClicked | wk::NavigationType::Other)) {
            d.ignore();
            return true;
        }
        let how = a.request().and_then(|r| r.http_method()).map_or("GET".into(), |m| m.to_string());
        self.form.asked(&url, &how);
        // Encryption first, unless a form is on its way: it cannot be sent twice. WebKitGTK does not tell whether this is the
        // page or a frame on it, so only what is certain is decided here: Gennium's own wish, or a link. The rest follows
        // when the page starts to load.
        if (self.ours.get() || asked) && how == "GET" && self.climbs(&url, sent) {
            d.ignore();
            return true;
        }
        d.use_();
        true
    }

    /// An address for another program, such as `mailto:` or a video call. Only after a real click or key, and only when the
    /// user agrees.
    fn outside(&self, url: &str, touched: bool) {
        thread_local!(static ASKING: Cell<bool> = const { Cell::new(false) });
        let ours = self.ours.replace(false);
        if !(ours || touched) || ASKING.get() || !self.shown.get() && self.id != OWN_ID {
            return;
        }
        let Some(program) = crate::shell::program_for(url) else { return };
        let site = if ours { String::new() } else { host_of(&self.url()).to_string() };
        ASKING.set(true);
        let to = url.to_string();
        crate::dialogs::leave(&site, &program, url, move |yes| {
            ASKING.set(false);
            if yes {
                crate::shell::open(&to);
            }
        });
    }

    /// A page opens a window by script. Whether it is meant to be a small window of its own, such as a sign-in, is only
    /// known when it is ready; anything else becomes a tab.
    fn window(self: &Rc<Self>, a: &wk::NavigationAction) -> Option<gtk4::Widget> {
        let url = a.request().and_then(|r| r.uri()).map_or(String::new(), |u| u.to_string());
        if ADBLOCK.get() && crate::blocker::is_ad_page(&url, &self.url(), true) {
            self.stop();
            return None;
        }
        if !for_us(&url) {
            self.outside(&url, a.is_user_gesture());
            return None;
        }
        if !url.is_empty() && !crate::store::may_open(&self.url(), &url) {
            return None;
        }
        let inner = Inner::new(&self.env, self.host, OWN_ID, self.keep, Some(&self.web));
        let (web, keep, tab) = (inner.web.clone(), RefCell::new(Some(inner)), self.id);
        web.connect_ready_to_show(move |w| {
            let Some(inner) = keep.take() else { return };
            let g = w.window_properties().map(|p| p.geometry());
            match g.filter(|g| g.width() > 0 && g.height() > 0) {
                Some(g) => small(inner, g.width().clamp(200, 2000), g.height().clamp(150, 1400)),
                None if url.is_empty() || url == "about:blank" => small(inner, 900, 700), // the page writes into it
                None => post(Ev::OpenTab(tab, url.clone())),
            }
        });
        Some(web.upcast())
    }

    // ---- right click ----

    fn menu(self: &Rc<Self>, hit: &wk::HitTestResult) {
        let u = self.under.take();
        let (mut items, mut picks): (Vec<PageItem>, Vec<Pick>) = (vec![], vec![]);
        let mut add = |name: &str, label: &str, live: bool, f: Pick| {
            items.push(PageItem { name: name.into(), label: tr(label).into(), id: picks.len() as i32, live, on: false, more: vec![] });
            picks.push(f);
        };
        let line = |add: &mut dyn FnMut(&str, &str, bool, Pick)| add("", "", true, Box::new(|| ()));
        let w = self.web.clone();
        let edit = |what: &'static str| -> Pick {
            let w = w.clone();
            Box::new(move || w.execute_editing_command(what))
        };
        let on = |f: fn(&WebView)| -> Pick {
            let w = w.clone();
            Box::new(move || f(&w))
        };
        let copy = |t: &glib::GString| -> Pick {
            let t = t.to_string();
            Box::new(move || _ = crate::set_clip(HWND::default(), &t))
        };
        let fetch = |t: &glib::GString| -> Pick {
            let (w, t) = (w.clone(), t.to_string());
            Box::new(move || _ = w.download_uri(&t))
        };
        let id = self.id;
        let show = |t: &glib::GString| -> Pick {
            let t = t.to_string();
            Box::new(move || post(Ev::OpenTab(id, t.clone())))
        };
        let link = hit.link_uri().filter(|_| hit.context_is_link());
        if let Some(l) = &link {
            add("copyLinkLocation", "Salin alamat", true, copy(l));
            add("saveLinkAs", "Simpan tautan", true, fetch(l));
            line(&mut add);
        }
        if let Some(i) = hit.image_uri().filter(|_| hit.context_is_image()) {
            add("", "Buka gambar di tab baru", true, show(&i));
            add("copyImageLocation", "Salin alamat gambar", true, copy(&i));
            add("saveImageAs", "Simpan gambar", true, fetch(&i));
            line(&mut add);
        }
        let selected = hit.context_is_selection() || !u.text.is_empty();
        if hit.context_is_editable() {
            add("undo", "Urungkan", true, edit("Undo"));
            add("redo", "Ulangi", true, edit("Redo"));
            line(&mut add);
            add("cut", "Potong", selected, edit("Cut"));
            add("copy", "Salin", selected, edit("Copy"));
            add("paste", "Tempel", crate::clip_has_text(), edit("Paste"));
            add("selectAll", "Pilih semua", true, edit("SelectAll"));
            line(&mut add);
        } else if selected {
            add("copy", "Salin", true, edit("Copy"));
            line(&mut add);
        }
        if link.is_none() && !selected && !hit.context_is_editable() && !hit.context_is_image() {
            add("back", "Kembali", w.can_go_back(), on(|w| w.go_back()));
            add("forward", "Maju", w.can_go_forward(), on(|w| w.go_forward()));
            add("reload", "Muat ulang", true, on(|w| w.reload()));
            line(&mut add);
            add("saveAs", "Simpan halaman", true, Box::new(|| post(Ev::Cmd(crate::app::Cmd::SavePage))));
            add("print", "Cetak", true, Box::new(|| post(Ev::Cmd(crate::app::Cmd::Print))));
            line(&mut add);
        }
        add("inspectElement", "Periksa", true, on(inspect));
        // Without the page's own report of the place, for example where scripts are off: where the mouse is.
        let mut at = u.at;
        if (at.x, at.y) == (0, 0) {
            let f = self.frame.get();
            let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut at) };
            (at.x, at.y) = (at.x - f.left, at.y - f.top);
        }
        post(Ev::PageMenu(self.id, PageMenu { ask: Rc::new(PageAsk(picks)), items, at, link: link.map_or(String::new(), |l| l.to_string()), text: u.text }));
    }
}

/// A window of its own for a page that asked for one.
fn small(inner: Rc<Inner>, w: i32, h: i32) {
    let win = gtk4::Window::builder().default_width(w).default_height(h).title(host_of(&inner.url())).icon_name(crate::shell::ID).child(&inner.web).build();
    inner.shown.set(true);
    inner.web.set_visible(true);
    win.connect_close_request(|win| {
        let win = win.clone();
        // Afterwards, because the window is still being closed.
        host::soon(move || drop(OWN.with_borrow_mut(|o| o.extract_if(.., |o| o.0 == win).collect::<Vec<_>>())));
        glib::Propagation::Proceed
    });
    win.present();
    OWN.with_borrow_mut(|o| o.push((win, inner)));
}

/// An address the web engine can show. Mail, for example, has its own kind.
fn for_us(url: &str) -> bool {
    let kind = url.split(':').next().unwrap_or("").to_ascii_lowercase();
    kind.is_empty() || matches!(kind.as_str(), "http" | "https" | "about" | "data" | "blob" | "file" | "javascript")
}

/// Version of Chrome named to its extension store.
pub const CHROME: &str = "150.0.0.0";

// ---- what the shared code calls ----

fn color(rgb: u32) -> gdk::RGBA {
    let f = |s: u32| (rgb >> s & 255) as f32 / 255.0;
    gdk::RGBA::new(f(16), f(8), f(0), 1.0)
}

impl View {
    pub fn new(b: Blank, env: &Env, id: u64) -> Res<Self> {
        let v = Self { inner: Inner::new(env, b.host, id, b.keep, None), suspended: false };
        v.paper(LOOK.get().1);
        Ok(v)
    }
    pub fn web(&self) -> Shown {
        (self.inner.web.clone(), self.inner.frame.get())
    }
    pub fn post_msg(&self, json: &str) {
        self.inner.run(&format!("window.__genniumHear&&__genniumHear({json})"), true);
    }
    /// Install the translator on this page if it is not there yet, then send it `msg`.
    fn translator(&self, msg: Value) {
        self.inner.run(&translate_js(), true);
        self.post_msg(&msg.to_string());
    }
    pub fn translate_page(&self, target: &str) {
        self.translator(json!({ "__gennium_tr": true, "cmd": "translate", "tl": crate::translate::valid_target(target) }));
    }
    /// Translate a piece of text and show the answer near `at`, a point on the page.
    pub fn translate_text(&self, text: &str, at: POINT) {
        self.translator(json!({ "__gennium_tr": true, "cmd": "quick", "text": text, "x": at.x, "y": at.y }));
    }
    pub fn translate_restore(&self) {
        self.post_msg(r#"{"__gennium_tr":true,"cmd":"restore"}"#);
    }
    pub fn warn(&self) {}
    pub fn passwords(&self) {}
    /// Hold back or release autoplay, starting with the next page.
    pub fn still_script(&self) {
        rescript();
    }
    pub fn first(&self, _id: u64, url: &str) {
        if !ADBLOCK.get() {
            self.go(url);
            return;
        }
        let (me, url) = (Rc::downgrade(&self.inner), url.to_string());
        // Unless the tab has been sent somewhere else in the meantime.
        self.inner.env.gate.pass(move || _ = me.upgrade().filter(|m| m.url().is_empty()).map(|m| m.go(&url)));
    }
    /// The target language, theme, or quick translation changed: apply it to the open page as well.
    pub fn translate_cfg(&self) {
        rescript();
        let (tl, quick) = TR_CFG.with_borrow(|c| c.clone());
        if quick {
            self.inner.run(&translate_js(), true);
        }
        self.post_msg(&json!({ "__gennium_tr": true, "cmd": "config", "tl": crate::translate::valid_target(&tl), "quick": quick, "dark": LOOK.get().0 }).to_string());
    }
    /// Sites that support dark mode follow the theme of GTK, and that follows Gennium's; see `host::frame_look`.
    pub fn scheme(&self) {}
    /// Darken sites that have no dark mode of their own, or stop doing so. The open page follows at once.
    pub fn night(&self) {
        self.inner.darken();
        self.inner.judge();
    }
    pub fn download_dir(&self, dir: &str) {
        FOLDER.set(dir.into());
    }
    /// Color behind a page that has not been painted yet.
    pub fn paper(&self, rgb: u32) {
        self.inner.web.set_background_color(&color(if self.inner.met.get() { 0xffffff } else { rgb }));
    }
    /// WebKit's processes come and go by themselves, so there is none to wait for.
    pub fn process(&self) -> u32 {
        0
    }
    pub fn source(&self) -> String {
        self.inner.url()
    }
    pub fn go(&self, url: &str) -> bool {
        self.inner.go(url)
    }
    /// Run a script and hand its result over. `apart`: away from the scripts of the page.
    pub fn run(&self, js: &str, apart: bool, then: impl FnOnce(Value) + 'static) {
        ask(&self.inner.web, js, apart, then);
    }
    /// What the page shows now, as the text of a picture file and its type.
    pub fn picture(&self, then: impl FnOnce(Option<(String, &'static str)>) + 'static) {
        self.inner.web.snapshot(wk::SnapshotRegion::Visible, wk::SnapshotOptions::empty(), gio::Cancellable::NONE, move |r| {
            then(r.ok().map(|t| (crate::crx::b64(&t.save_to_png_bytes()), "image/png")));
        });
    }
    pub fn back(&self) {
        self.inner.web.go_back();
    }
    pub fn forward(&self) {
        self.inner.web.go_forward();
    }
    pub fn reload(&self) {
        let missing = self.inner.missing.borrow().clone();
        if missing.is_empty() {
            self.inner.web.reload();
        } else {
            self.go(&missing);
        }
    }
    /// When a form did not arrive: back to the page that sent it, which is still there behind the message. What the user
    /// filled in is kept. A page nobody touched had sent it by script, and does so again from the start.
    pub fn to_form(&self) -> bool {
        let (p, url) = (&self.inner, self.inner.url());
        if url.is_empty() || !p.form.lost(&p.missing.borrow()) {
            return false;
        }
        p.missing.take();
        if p.touched.get().is_none() {
            p.web.reload();
            return true;
        }
        post(Ev::Loading(p.id));
        post(Ev::Source(p.id, url, true));
        if let Some(t) = p.web.title().filter(|t| !t.is_empty()) {
            post(Ev::Title(p.id, t.into()));
        }
        post(Ev::Loaded(p.id, true, 0));
        true
    }
    /// See `Climb::without`.
    pub fn without(&self) -> Option<String> {
        self.inner.climb.without()
    }
    /// The address to ask the user about, while the one with encryption does not answer.
    pub fn give_up(&self) -> Option<String> {
        let u = self.inner.climb.failed()?;
        self.inner.missing.replace(u.clone());
        self.inner.broken.set(true);
        Some(u)
    }
    pub fn stop(&self) {
        self.inner.web.stop_loading();
    }
    pub fn bounds(&self, r: RECT) {
        self.inner.frame.set(r);
        host::embed(self.inner.host, self.inner.web.upcast_ref(), r);
        crate::find::follow(&self.inner.web, r);
    }
    pub fn moved(&self) {}
    pub fn focus(&self) {
        if self.inner.web.get_visible() {
            self.inner.web.grab_focus();
        }
    }
    pub fn show(&mut self, on: bool) {
        self.inner.shown.set(on);
        self.inner.web.set_visible(on);
        if on {
            self.suspended = false;
            if !self.inner.held.borrow().is_empty() {
                // Afterwards, because a dialog may handle events of its own.
                let me = Rc::downgrade(&self.inner);
                host::soon(move || {
                    let Some(me) = me.upgrade() else { return };
                    me.held.take().into_iter().for_each(|t| me.talk(t));
                });
            }
        } else {
            crate::find::close(&self.inner.web);
        }
    }
    /// WebKitGTK slows down pages that nobody sees, but cannot stop them. So a sleeping page counts as one that may be let
    /// go of; see `App::lighten`. Not while it uses the camera or microphone: that is a call.
    pub fn suspend(&mut self) {
        let w = &self.inner.web;
        if w.camera_capture_state() != wk::MediaCaptureState::None || w.microphone_capture_state() != wk::MediaCaptureState::None {
            return;
        }
        self.inner.typed.set(true);
        let me = Rc::downgrade(&self.inner);
        ask(w, TYPED_JS, true, move |r| {
            if let (Some(me), Some(typed)) = (me.upgrade(), r.as_bool()) {
                me.typed.set(typed);
            }
        });
        self.suspended = true;
    }
    /// Whether the page is using the camera and the microphone. Gennium asks every time, and nothing is remembered. The
    /// answer is `Ev::Site`, as on Windows.
    pub fn permits(&self, id: u64, _origin: &str) {
        let of = |s| if s == wk::MediaCaptureState::None { May::Ask } else { May::Live };
        let w = &self.inner.web;
        post(Ev::Site(id, vec![of(w.camera_capture_state()), of(w.microphone_capture_state())]));
    }
    /// Take the camera (0) or the microphone (1) away from the page.
    pub fn revoke(&self, what: usize, _origin: &str) {
        match what {
            0 => self.inner.web.set_camera_capture_state(wk::MediaCaptureState::None),
            _ => self.inner.web.set_microphone_capture_state(wk::MediaCaptureState::None),
        }
    }
    /// Ads and trackers stopped on this page.
    pub fn stopped(&self) -> u64 {
        self.inner.stopped.get()
    }
    /// The number of this page in `Share::pages`. WebKitGTK does not tell which process shows it.
    pub fn place(&self) -> u64 {
        0
    }
    pub fn sync(&mut self) {}
    /// Something was typed here that would be lost with the page.
    pub fn typed(&self) -> bool {
        self.inner.typed.get() || self.inner.typed_below.get()
    }
    /// What brings this page back after its view is gone.
    pub fn keep(&self) -> Option<Kept> {
        Some(Kept(self.inner.web.session_state()?, self.inner.web.network_session()))
    }
    /// Open the page that was kept, where the user left it.
    pub fn revive(&self, k: Kept) {
        self.inner.ours.set(true);
        self.inner.web.restore_session_state(&k.0);
        match self.inner.web.back_forward_list().and_then(|l| l.current_item()) {
            Some(i) => self.inner.web.go_to_back_forward_list_item(&i),
            None => self.inner.web.reload(),
        }
    }
    /// WebKit frees leftover script memory by itself.
    pub fn tidy(&self) {}
    pub fn mute(&self, on: bool) {
        self.inner.web.set_is_muted(on);
    }
    pub fn downloads(&self) {}
    pub fn clear_data(&self) {
        self.inner.web.network_session().iter().for_each(empty);
    }
    /// Ask where to save the page, as one file with everything in it.
    pub fn save_page(&self) {
        let w = self.inner.web.clone();
        let title = w.title().map_or(String::new(), |t| t.to_string());
        let name = if title.trim().is_empty() { host_of(&self.source()).to_string() } else { title };
        let start = free_place(&FOLDER.with_borrow(|f| crate::media::target_dir(f)), &format!("{name}.mhtml"));
        // After this event: the dialog handles events of its own.
        host::soon(move || {
            let Ok(Some(to)) = crate::save_file_as(HWND::default(), &start, true) else { return };
            w.save_to_file(&gio::File::for_path(to), wk::SaveMode::Mhtml, gio::Cancellable::NONE, |r| {
                if r.is_err() {
                    crate::app::fail("Berkas gagal ditulis");
                }
            });
        });
    }
    pub fn print(&self) {
        let w = self.inner.web.clone();
        host::soon(move || _ = wk::PrintOperation::new(&w).run_dialog(host::main_widget().as_ref()));
    }
    /// There are no extensions to give to a container.
    pub fn fill_jar(&self, _want: Vec<(String, PathBuf, bool)>, _gone: Vec<String>, _fresh: bool) {}
    /// WebKitGTK reads extensions, but cannot run them yet.
    pub fn sync_exts(&self, want: Vec<(String, PathBuf, bool, bool)>) {
        for (id, _, on, gone) in want {
            if gone {
                post(Ev::Ext(ExtEv::Gone(id)));
            } else if on {
                post(Ev::Ext(ExtEv::Added(id, Err(windows::core::Error::new("WebKitGTK")))));
            }
        }
    }
    pub fn reload_ext(&self, id: String, _dir: &Path, _on: bool, quiet: bool) {
        if !quiet {
            post(Ev::Ext(ExtEv::Reloaded(id, Err(windows::core::Error::new("WebKitGTK")))));
        }
    }
    /// Put the block lists to work, or switch them off. They are made once for every version of the package.
    pub fn use_blocker(&self, _fresh: bool) {
        rescript();
        let env = self.inner.env.clone();
        if env.rules_asked.get() {
            return self.inner.block();
        }
        let Some(home) = crate::blocker::home() else { return };
        env.rules_asked.set(true);
        env.gate.close(crate::rules::LISTS.len());
        // The number at the end counts changes of `rules.rs`.
        let cap = std::fs::read_to_string(home.join("cap")).unwrap_or_default();
        let names = crate::rules::LISTS.map(|l| format!("gennium-{cap}-{l}-3"));
        // What older versions left behind.
        for f in env.rule_store.path().and_then(|p| std::fs::read_dir(p).ok()).into_iter().flatten().flatten() {
            if !names.iter().any(|n| f.file_name().to_string_lossy().ends_with(n)) {
                let _ = std::fs::remove_file(f.path());
            }
        }
        for (which, name) in crate::rules::LISTS.into_iter().zip(names) {
            fetch_rules(&env, home, which, name);
        }
    }
    /// WebKit does not tell how much a page loads; `traffic` reads it from the system instead.
    pub fn count_traffic(&self) {}
    pub fn arm_scripts(&self, _names: &[String]) {}
    pub fn hear_workers(&self, _id: u64) {}
    pub fn forget_notes(&self, origin: &str) {
        NOTES.with_borrow_mut(|n| n.retain(|o| o != origin));
    }
    pub fn dress_tools(&self) {}
    pub fn measure(&self, _wait: u32) {}
    /// There is no small window for videos in WebKitGTK.
    pub fn pip(&self, id: u64) {
        post(Ev::Pip(id, false, false));
    }
    /// Reader Mode: reduce the page to a clean article column, or restore it.
    pub fn reader(&self, dark: bool) {
        ask(&self.inner.web, &READER_JS.replace("__DARK__", if dark { "1" } else { "0" }), true, |_| ());
    }
    /// Ask whether this page is a long read that suits Reader Mode.
    pub fn ask_readable(&self, id: u64) {
        ask(&self.inner.web, READABLE_JS, true, move |r| post(Ev::Readable(id, r == true)));
    }
    /// Ask the page which videos and sounds it contains.
    pub fn ask_media(&self, id: u64) {
        ask(&self.inner.web, crate::media::PAGE_JS, true, move |r| post(Ev::MediaPage(id, r)));
    }
    /// Cookies this tab would send to `url`, as a `Cookie` header.
    pub fn cookies_for(&self, url: &str, done: impl FnOnce(String) + 'static) {
        let Some(c) = self.inner.web.network_session().and_then(|n| n.cookie_manager()) else { return done(String::new()) };
        c.cookies(url, gio::Cancellable::NONE, move |l| {
            let all = l.unwrap_or_default().into_iter().map(|mut c| format!("{}={}", c.name().unwrap_or_default(), c.value().unwrap_or_default()));
            done(all.collect::<Vec<_>>().join("; "));
        });
    }
    pub fn zoom_now(&self) -> f64 {
        self.inner.zoom.get()
    }
    pub fn zoom(&self, step: f64) {
        self.zoom_to(if step == 0.0 { 1.0 } else { (self.zoom_now() + step).clamp(0.3, 4.0) });
    }
    pub fn zoom_to(&self, z: f64) {
        self.inner.zoom.set(z);
        self.inner.web.set_zoom_level(z);
    }
}

/// Have WebKit load one of the block lists, or make it first. Every open page gets it when it is there.
fn fetch_rules(env: &Env, home: &'static Path, which: &'static str, name: String) {
    let env = env.clone();
    let make = move |env: Env, which: &'static str, name: String| async move {
        let text = gio::spawn_blocking(move || crate::rules::convert(home, which)).await.ok().flatten()?;
        let made = env.rule_store.save_future(&name, &glib::Bytes::from_owned(text)).await;
        made.inspect_err(|e| eprintln!("Gennium: {}", e.message())).ok()
    };
    let changed = |env: &Env| {
        env.rules_now.set(env.rules_now.get() + 1);
        all().iter().for_each(|i| i.block());
    };
    glib::spawn_future_local(async move {
        let mut waits = true;
        let list = match env.rule_store.load_future(&name).await {
            Ok(l) => Some(l),
            Err(_) => {
                // Not compiled yet.
                if which == crate::rules::LISTS[0] {
                    let short = make(env.clone(), crate::rules::FIRST, name.replace(which, crate::rules::FIRST)).await;
                    env.stand_in.replace(short);
                    changed(&env);
                    env.gate.ready();
                    waits = false;
                }
                let l = make(env.clone(), which, name.clone()).await;
                // The text of the rules takes 18 MB, and that much again while it is made. It is not needed any more.
                unsafe { libc::malloc_trim(0) };
                l
            }
        };
        if let Some(l) = list {
            env.rules.borrow_mut().push(l);
            if which == crate::rules::LISTS[0] && env.stand_in.take().is_some() {
                let _ = env.rule_store.remove_future(&name.replace(which, crate::rules::FIRST)).await;
            }
            changed(&env);
        }
        if waits {
            env.gate.ready();
        }
    });
}

impl Drop for View {
    fn drop(&mut self) {
        let id = self.inner.id;
        // Closing a tab ends its downloads, as the question before it says.
        let mine: Vec<_> = LOADS.with_borrow(|l| l.iter().filter(|l| l.tab == id && l.end.get().is_none()).cloned().collect());
        mine.iter().for_each(|l| _ = unsafe { l.Cancel() });
        LOADS.with_borrow_mut(|l| l.retain(|l| l.tab != id));
        crate::find::close(&self.inner.web);
        host::remove(self.inner.host, self.inner.web.upcast_ref());
    }
}

/// The version of WebKitGTK.
pub fn version() -> &'static str {
    static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    V.get_or_init(|| format!("{}.{}.{}", wk::functions::major_version(), wk::functions::minor_version(), wk::functions::micro_version()))
}

/// Normal and private windows do not share an engine here.
pub fn running(_dir: &Path) -> bool {
    false
}

pub fn wait_exit(_pid: u32, _ms: u32) {}

// ---- memory ----

/// The memory of a process, with what it shares with others counted in parts.
fn footprint(pid: u32) -> Option<u64> {
    let t = std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?;
    let kb = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.trim().strip_suffix(" kB")?.trim().parse::<u64>().ok()).unwrap_or(0);
    Some((kb("Pss:") + kb("SwapPss:")) * 1024)
}

/// The processes WebKit started for Gennium, also through the program that locks them in: number and name.
fn helpers() -> Vec<(u32, String)> {
    let me = std::process::id();
    let mut from: HashMap<u32, (u32, String)> = HashMap::new();
    for p in std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|f| f.file_name().to_str()?.parse::<u32>().ok()) {
        // "12 (name) S 1 ...": the name may contain anything, also brackets.
        let Ok(t) = std::fs::read_to_string(format!("/proc/{p}/stat")) else { continue };
        let Some((name, rest)) = t.split_once('(').and_then(|r| r.1.rsplit_once(')')) else { continue };
        if let Some(parent) = rest.split_whitespace().nth(1).and_then(|n| n.parse().ok()) {
            from.insert(p, (parent, name.into()));
        }
    }
    let ours = |mut p: u32| {
        for _ in 0..8 {
            match from.get(&p) {
                Some((up, _)) if *up == me => return true,
                Some((up, _)) => p = *up,
                None => return false,
            }
        }
        false
    };
    from.iter().filter(|(p, (_, n))| n.starts_with("WebKit") && ours(**p)).map(|(p, (_, n))| (*p, n.clone())).collect()
}

pub fn trace(_env: Option<&Env>) {}
pub fn changed() -> bool {
    false
}

/// Memory of Gennium itself, and then of each process WebKit started for it.
pub fn memory_report(env: Option<&Env>) -> Vec<Share> {
    let mut out = vec![Share { bytes: footprint(std::process::id()).unwrap_or(0), pages: vec![] }];
    if env.is_some() {
        out.extend(helpers().into_iter().filter_map(|(pid, _)| Some(Share { bytes: footprint(pid)?, pages: vec![] })));
    }
    out
}

// ---- traffic ----

/// The connections in the answer of `ss`, each with the bytes it has received and sent. Those inside this computer are
/// left out, such as the ones between WebKit and the proxy for encrypted DNS.
fn connections(table: &str, pids: &[u32]) -> HashMap<String, u64> {
    let mut out = HashMap::new();
    for l in table.lines() {
        let mut p = l.split_whitespace();
        let (Some(from), Some(to)) = (p.nth(3), p.next()) else { continue };
        if ["127.", "[::1]", "[::ffff:127."].iter().any(|h| to.starts_with(h)) || !pids.iter().any(|p| l.contains(&format!("pid={p},"))) {
            continue;
        }
        let n = |k: &str| l.split_whitespace().find_map(|w| w.strip_prefix(k)?.parse::<u64>().ok()).unwrap_or(0);
        out.insert(format!("{from} {to}"), n("bytes_received:") + n("bytes_sent:"));
    }
    out
}

/// Bytes that Gennium and WebKit moved over the network since Gennium started. WebKit does not tell, so the connections
/// of its network process are read with `ss` now and then, on another thread: often while pages load (`soon`), hardly ever
/// while nothing moves. The electricity of single programs is not something Linux lets users see.
pub fn traffic(env: Option<&Env>, soon: bool) -> (u64, f64) {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    static BYTES: AtomicU64 = AtomicU64::new(0);
    static BUSY: AtomicBool = AtomicBool::new(false);
    /// Seconds until the next look.
    static PAUSE: AtomicU64 = AtomicU64::new(0);
    static OPEN: std::sync::Mutex<Option<HashMap<String, u64>>> = std::sync::Mutex::new(None);
    thread_local!(static LOOKED: Cell<Option<Instant>> = const { Cell::new(None) });
    let due = soon || LOOKED.get().is_none_or(|t| t.elapsed().as_secs() >= PAUSE.load(Relaxed));
    if env.is_some() && due && !BUSY.swap(true, Relaxed) {
        LOOKED.set(Some(Instant::now()));
        std::thread::spawn(move || {
            let mut pids = vec![std::process::id()];
            pids.extend(helpers().into_iter().filter(|p| p.1.contains("Network")).map(|p| p.0));
            let r = std::process::Command::new("ss").args(["-tinpHO"]).stdin(std::process::Stdio::null()).output();
            if let (Ok(r), Ok(mut open)) = (r, OPEN.lock()) {
                let now = connections(&String::from_utf8_lossy(&r.stdout), &pids);
                let old = open.get_or_insert_default();
                let new: u64 = now.iter().map(|(k, b)| b.saturating_sub(old.get(k).copied().unwrap_or(0))).sum();
                BYTES.fetch_add(new, Relaxed);
                PAUSE.store(if new > 20_000 { 8 } else { (PAUSE.load(Relaxed) * 2).clamp(8, 60) }, Relaxed);
                *old = now;
            }
            BUSY.store(false, Relaxed);
        });
    }
    (BYTES.load(Relaxed), 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memori_sendiri() {
        let m = footprint(std::process::id()).unwrap();
        assert!(m > 1 << 20 && m < 4 << 30, "{m}");
    }

    #[test]
    fn lalu_lintas() {
        let c = connections(
            "ESTAB 0 0 192.0.2.7:50001 198.51.100.9:443 users:((\"WebKitNetworkPr\",pid=77,fd=20)) cubic bytes_sent:26261 bytes_acked:26262 bytes_received:1039026 segs_out:9\n\
             ESTAB 0 0 [2001:db8::7]:50002 [2001:db8::9]:443 users:((\"WebKitNetworkPr\",pid=77,fd=21)) cubic bytes_sent:12258 bytes_received:226759\n\
             ESTAB 0 0 127.0.0.1:60001 127.0.0.1:8953 users:((\"WebKitNetworkPr\",pid=77,fd=22)) cubic bytes_sent:900 bytes_received:900\n\
             ESTAB 0 0 192.0.2.7:50003 198.51.100.9:443 users:((\"curl\",pid=78,fd=5)) cubic bytes_sent:5 bytes_received:5\nrusak\n",
            &[77],
        );
        assert!(c.len() == 2 && c.values().sum::<u64>() == 1_039_026 + 26_261 + 226_759 + 12_258, "{c:?}");
    }

    #[test]
    fn galat_halaman() {
        let e = |k: gio::IOErrorEnum| reason(&glib::Error::new(k, "x"));
        assert!(why_failed(e(gio::IOErrorEnum::HostNotFound)).unwrap().0.contains("tidak ditemukan") && why_failed(e(gio::IOErrorEnum::TimedOut)).unwrap().0.contains("lama"));
        assert!(why_failed(e(gio::IOErrorEnum::Cancelled)).is_none() && why_failed(reason(&glib::Error::new(gio::TlsError::BadCertificate, "x"))).unwrap().0.contains("tidak aman"));
        assert!(why_failed(reason(&glib::Error::new(gio::ResolverError::NotFound, "x"))).unwrap().0.contains("tidak ditemukan"));
    }
}
