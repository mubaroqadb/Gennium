//! The web engine: WebKit, built into macOS. The same functions as `src/engine.rs`, which does this with WebView2.
//! Callbacks here never touch the application state directly; everything goes through `post`.
#![allow(non_upper_case_globals)] // error numbers keep their names from Foundation
use crate::app::{post, Cmd, Ev, ExtEv, JarFor, May, Share};
use crate::climb::Way;
use crate::gfx::Image;
use crate::jar::Keep;
use crate::store::host_of;
use block2::{DynBlock, RcBlock};
use objc2::rc::{Retained, Weak as ObjcWeak};
use objc2::runtime::{AnyObject, Bool, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadOnly, Message};
use objc2_app_kit::*;
use objc2_foundation::*;
use objc2_web_kit::*;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::Instant;
use windows::core::Error;
use windows::host::{self, mtm};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Networking::WinHttp::{through, PROXY};

mod pages {
    include!(concat!(env!("OUT_DIR"), "/pages.rs"));
}
use pages::*;
use crate::webkit::*;

thread_local! {
    pub static ADBLOCK: Cell<bool> = const { Cell::new(true) };
    /// Dark theme, and the background color before the first page appears.
    pub static LOOK: Cell<(bool, u32)> = const { Cell::new((true, 0)) };
    /// Media waits for the user to touch the page (see `STILL_JS`).
    pub static STILL: Cell<bool> = const { Cell::new(false) };
    /// Every download waits until the user has chosen where to save it.
    pub static ASK: Cell<bool> = const { Cell::new(false) };
    /// The web engine warns about dangerous sites. For that it asks Microsoft, or on macOS Google and Apple.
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
    static LOADS: RefCell<Vec<Rc<Load>>> = const { RefCell::new(Vec::new()) };
    /// Windows that websites opened themselves, such as a sign-in.
    static OWN: RefCell<Vec<(Retained<NSWindow>, Rc<Inner>)>> = const { RefCell::new(Vec::new()) };
}

pub fn set_translate_cfg(lang: &str, quick: bool) {
    TR_CFG.set((lang.into(), quick));
}

/// Tab number of an extension's small window, which is not a tab. macOS shows those itself.
pub const POP_ID: u64 = u64::MAX;
/// Tab number of the windows in `OWN`.
const OWN_ID: u64 = u64::MAX - 1;

type Res<T> = windows::core::Result<T>;
pub type Env = Rc<World>;
pub type Ctl = Blank;
pub type DlOp = Rc<Load>;

/// One running engine: where it keeps its data, and what all pages share.
pub struct World {
    dir: PathBuf,
    store: Retained<WKWebsiteDataStore>,
    /// Shared by the private tabs that are open at the same time, and gone with the last of them.
    hidden: RefCell<ObjcWeak<WKWebsiteDataStore>>,
    proxy: Option<Retained<AnyObject>>,
    /// The block lists of `rules::LISTS` that are ready, what stands in for the first one until then, and how often this has
    /// changed.
    rules: RefCell<Vec<Retained<WKContentRuleList>>>,
    stand_in: RefCell<Option<Retained<WKContentRuleList>>>,
    rules_now: Cell<usize>,
    rules_asked: Cell<bool>,
    gate: crate::webkit::Gate,
    rule_store: Option<Retained<WKContentRuleListStore>>,
    pub exts: crate::webext::Exts,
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

/// The addresses before and after a page, and how far it was scrolled. The store is held as well: that of private tabs
/// ends with the last one who holds it, and the logins in it too.
pub struct Kept(Retained<AnyObject>, #[allow(dead_code)] Retained<WKWebsiteDataStore>);

/// The DoH address used by the running engine.
pub fn dns_active() -> String {
    DNS_ON.with_borrow(|d| d.clone())
}

/// Title and explanation for a page that could not be opened. None when the navigation was merely canceled (for
/// example because it became a download). The numbers are those of NSURLErrorDomain.
pub fn why_failed(code: i32) -> Option<(&'static str, &'static str)> {
    match code as isize {
        NSURLErrorCannotFindHost | NSURLErrorDNSLookupFailed | NSURLErrorBadURL | NSURLErrorUnsupportedURL => {
            Some(("Alamat ini tidak ditemukan", "Periksa ejaannya, koneksi internet, atau pilihan DNS"))
        }
        NSURLErrorTimedOut => Some(("Situs ini terlalu lama menjawab", "Coba lagi sebentar lagi")),
        NSURLErrorClientCertificateRequired..=NSURLErrorSecureConnectionFailed | NSURLErrorAppTransportSecurityRequiresSecureConnection => {
            Some(("Koneksi ke situs ini tidak aman", "Sertifikatnya bermasalah, jadi Gennium tidak membukanya"))
        }
        NSURLErrorCancelled | 0.. => None,
        _ => Some(("Situs ini tidak bisa dihubungi", "Periksa koneksi internet, lalu coba lagi")),
    }
}

/// A number for a folder that stays the same, in the form WebKit names its stores with.
pub fn uuid_of(dir: &Path, what: &str) -> Retained<NSUUID> {
    let h = crate::web::sha256(format!("{what}:{}", dir.display()).as_bytes());
    let mut b: [u8; 16] = h[..16].try_into().unwrap();
    // Marks it as made from a name, by the rules of RFC 9562.
    b[6] = b[6] & 0x0f | 0x80;
    b[8] = b[8] & 0x3f | 0x80;
    // SAFETY: 16 bytes.
    unsafe { msg_send![<NSUUID as objc2::AnyThread>::alloc(), initWithUUIDBytes: b.as_ptr() as *const [u8; 16]] }
}

/// The setting that sends a store's traffic through the proxy of `dns.rs`.
fn proxy(dns: &str) -> Option<Retained<AnyObject>> {
    let port = crate::dns::start(dns)?;
    // Gennium's own requests as well.
    PROXY.store(port, std::sync::atomic::Ordering::Relaxed);
    through(port)
}

fn route(store: &WKWebsiteDataStore, p: Option<&AnyObject>) {
    let list = p.map_or_else(NSArray::new, |p| NSArray::from_slice(&[p]));
    // SAFETY: a property since macOS 14, the oldest version Gennium runs on.
    let _: () = unsafe { msg_send![store, setProxyConfigurations: &*list] };
}

/// The other arguments are settings of Chromium: which extension may record tabs, where the cache lives, and whether the
/// graphics card is used. WebKit decides these by itself.
pub fn create_env(dir: &Path, dns: &str, _grab: &str, _lean: bool, _soft: bool) -> Res<()> {
    PROXY.store(0, std::sync::atomic::Ordering::Relaxed);
    let proxy = if dns.is_empty() { None } else { Some(proxy(dns).ok_or_else(|| Error::new("DNS"))?) };
    DNS_ON.set(dns.into());
    let allowed: Value = std::fs::read(dir.join("pengaturan.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    NOTES.set(allowed["notes"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect());
    let rules = dir.join("pemblokir-webkit");
    let _ = std::fs::create_dir_all(&rules);
    // SAFETY: called on the main thread with live objects.
    let env = unsafe {
        let store = WKWebsiteDataStore::dataStoreForIdentifier(&uuid_of(dir, "situs"), mtm());
        route(&store, proxy.as_deref());
        World {
            dir: dir.into(),
            hidden: Default::default(),
            proxy,
            rules: Default::default(),
            stand_in: Default::default(),
            rules_now: Cell::new(0),
            rules_asked: Cell::new(false),
            gate: Default::default(),
            rule_store: WKContentRuleListStore::storeWithURL(Some(&file_url(&rules)), mtm()),
            exts: crate::webext::Exts::new(dir, &store),
            store,
        }
    };
    post(Ev::EnvReady(Ok(Rc::new(env))));
    Ok(())
}

impl World {
    fn store_for(&self, keep: Keep) -> Retained<WKWebsiteDataStore> {
        match keep {
            Keep::Own => return self.store.clone(),
            Keep::Nowhere => {}
            Keep::Jar(n) => {
                let s = jar_store(&self.dir, n);
                route(&s, self.proxy.as_deref());
                return s;
            }
        }
        if let Some(s) = self.hidden.borrow().load() {
            return s;
        }
        // SAFETY: on the main thread.
        let s = unsafe { WKWebsiteDataStore::nonPersistentDataStore(mtm()) };
        route(&s, self.proxy.as_deref());
        self.hidden.replace(ObjcWeak::from_retained(&s));
        s
    }
}

pub fn create_view(_env: &Env, host: HWND, id: u64, keep: Keep) -> Res<()> {
    post(Ev::ViewReady(id, Ok(Blank { host, keep })));
    Ok(())
}

/// Where container `n` keeps its website data.
fn jar_store(dir: &Path, n: u32) -> Retained<WKWebsiteDataStore> {
    // SAFETY: on the main thread.
    unsafe { WKWebsiteDataStore::dataStoreForIdentifier(&uuid_of(dir, &crate::jar::store(n)), mtm()) }
}

fn empty(s: &WKWebsiteDataStore) {
    // SAFETY: on the main thread with live objects.
    unsafe { s.removeDataOfTypes_modifiedSince_completionHandler(&WKWebsiteDataStore::allWebsiteDataTypes(mtm()), &NSDate::distantPast(), &RcBlock::new(|| ())) };
}

/// Delete what container `n` has stored.
pub fn empty_jar(_env: Option<&Env>, dir: &Path, n: u32) -> bool {
    empty(&jar_store(dir, n));
    true
}

pub fn file_url(p: &Path) -> Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy()))
}

// ---- downloads ----

pub const DL_HELD: &str = "Ditahan pemeriksaan keamanan";

#[derive(Clone, Copy)]
pub enum DlEnd {
    Done,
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
    page: Weak<Inner>,
    /// WebKit only holds its delegate weakly.
    _hand: Retained<Hand>,
    /// None: the whole file was there from the start.
    run: RefCell<Option<Retained<WKDownload>>>,
    path: RefCell<PathBuf>,
    size: Cell<(i64, i64)>,
    end: Cell<Option<DlEnd>>,
    /// What WebKit needs to go on after a pause.
    rest: RefCell<Option<Retained<NSData>>>,
}

impl Load {
    fn look(&self) {
        let Some(d) = self.run.borrow().clone() else { return };
        // SAFETY: WKDownload reports its progress.
        let p: Retained<NSProgress> = unsafe { msg_send![&*d, progress] };
        let (got, total) = (p.completedUnitCount(), p.totalUnitCount());
        if got > 0 {
            self.size.set((got, total.max(0)));
        }
    }
    fn finish(&self, end: DlEnd) {
        self.end.set(Some(end));
        post(Ev::Download(self.tab, -1));
    }
    /// The file is complete.
    fn whole(&self) {
        // The numbers at the very end may never have been reported.
        let n = std::fs::metadata(&*self.path.borrow()).map_or(self.size.get().1, |m| m.len() as i64);
        self.size.set((n, n));
        crate::shell::mark_web(&self.path.borrow(), host_of(&self.url));
        self.finish(DlEnd::Done);
        LOADS.with_borrow_mut(|a| a.retain(|x| !std::ptr::eq(&**x, self)));
    }
}

#[allow(non_snake_case, clippy::missing_safety_doc)]
impl Load {
    pub unsafe fn Pause(self: &Rc<Self>) -> Res<()> {
        let me = self.clone();
        self.look();
        self.finish(DlEnd::Paused);
        let done = RcBlock::new(move |d: *mut NSData| {
            // Without data the server cannot continue where it stopped.
            match unsafe { Retained::retain(d) } {
                Some(d) => _ = me.rest.replace(Some(d)),
                None => me.end.set(Some(DlEnd::Stopped("Server menolak unduhan ini"))),
            }
        });
        self.run.borrow().iter().for_each(|d| d.cancel(Some(&done)));
        Ok(())
    }
    pub unsafe fn Resume(self: &Rc<Self>) -> Res<()> {
        let (Some(d), Some(p)) = (self.rest.take(), self.page.upgrade()) else {
            self.end.set(Some(DlEnd::Stopped("Dibatalkan")));
            return Ok(());
        };
        let me = self.clone();
        self.end.set(None);
        post(Ev::Download(self.tab, 1));
        let done = RcBlock::new(move |d: std::ptr::NonNull<WKDownload>| {
            let d = Retained::retain(d.as_ptr()).expect("download");
            d.setDelegate(Some(ProtocolObject::from_ref(&*me._hand)));
            me.run.replace(Some(d));
        });
        p.thaw(); // a paused download does not keep its tab awake
        p.web().resumeDownloadFromResumeData_completionHandler(&d, &done);
        Ok(())
    }
    pub unsafe fn Cancel(&self) -> Res<()> {
        let was = self.end.replace(Some(DlEnd::Stopped("Dibatalkan")));
        if was.is_none() {
            post(Ev::Download(self.tab, -1));
            self.run.borrow().iter().for_each(|d| d.cancel(None));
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

pub fn dl_can_resume(op: &DlOp) -> bool {
    op.rest.borrow().is_some()
}

type Place = RcBlock<dyn Fn(*mut NSURL)>;

/// A download held back until the user has chosen where to save it.
pub struct DlAsk {
    load: Rc<Load>,
    go: Option<Place>,
    /// For a download manager.
    pub file: crate::mister::File,
    /// The suggested name and folder.
    pub path: PathBuf,
}

impl DlAsk {
    /// Start the download at `to`, or cancel it.
    pub fn answer(mut self, to: Option<&Path>) {
        let (Some(go), Some(to)) = (self.go.take_if(|_| to.is_some()), to) else { return };
        // The dialog has already asked whether to replace a file; WebKit refuses when one is there.
        let _ = std::fs::remove_file(to);
        begin(&self.load, to, &go);
    }
}

impl Drop for DlAsk {
    fn drop(&mut self) {
        if let Some(go) = self.go.take() {
            go.call((std::ptr::null_mut(),));
        }
    }
}

/// Find a place for a new file, or let the user choose one. `go` is told where it is.
fn settle(l: Rc<Load>, name: &str, go: &DynBlock<dyn Fn(*mut NSURL)>, file: crate::mister::File) {
    let to = free_place(&FOLDER.with_borrow(|f| crate::media::target_dir(f)), name);
    if ASK.get() {
        post(Ev::DlAsk(DlAsk { load: l, go: Some(go.copy()), file, path: to }));
    } else {
        begin(&l, &to, go);
    }
}

fn begin(l: &Rc<Load>, to: &Path, go: &DynBlock<dyn Fn(*mut NSURL)>) {
    l.path.replace(to.into());
    LOADS.with_borrow_mut(|a| a.push(l.clone()));
    post(Ev::Download(l.tab, 1));
    post(Ev::DlNew(l.tab, l.clone()));
    go.call((Retained::as_ptr(&file_url(to)) as *mut _,));
}

fn load_of(d: &WKDownload) -> Option<Rc<Load>> {
    LOADS.with_borrow(|l| l.iter().find(|l| l.run.borrow().as_deref().is_some_and(|r| std::ptr::eq(r, d))).cloned())
}

// ---- notifications and menus ----

/// The page that made a notification, for telling it what became of that.
#[derive(Clone)]
pub struct Page(Weak<Inner>);

impl Page {
    /// `what` is one of show, click, and close.
    pub fn note(&self, key: &str, what: &str) {
        if let Some(p) = self.0.upgrade() {
            p.run(&format!("window.__genniumNote&&__genniumNote({},{})", json!(key), json!(what)), false);
        }
    }
}

/// A website waiting for permission to show notifications. Dropped without an answer, it is refused this once.
pub struct NoteAsk {
    page: Weak<Inner>,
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
        rescript();
    }
}

impl Drop for NoteAsk {
    fn drop(&mut self) {
        if let Some(p) = self.page.upgrade() {
            p.run(&format!("window.__genniumNote&&__genniumNote('',{})", if self.yes.get() { "'granted'" } else { "'denied'" }), false);
        }
    }
}

/// The right-click menu of a page is the one of macOS, so these are never filled in. The shared code can draw such a
/// menu itself and expects the types.
pub struct PageItem {
    pub name: String,
    pub label: String,
    pub id: i32,
    pub live: bool,
    pub on: bool,
    pub more: Vec<PageItem>,
}
pub struct PageAsk;
impl PageAsk {
    pub fn pick(&self, _id: i32) {}
}
#[allow(dead_code)]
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
    link: String,
    text: String,
    at: POINT,
}

// ---- pages ----

pub struct Inner {
    pub id: u64,
    me: Weak<Inner>,
    host: HWND,
    keep: Keep,
    env: Env,
    /// Replaced when a tab moves between websites and the pages of an extension, which need another setup.
    web: RefCell<Retained<Web>>,
    hand: RefCell<Retained<Hand>>,
    /// The extension whose pages this view can show; empty for websites.
    kind: RefCell<String>,
    frame: Cell<NSRect>,
    shown: Cell<bool>,
    /// The next navigation was asked for by Gennium itself: the address box, a bookmark, a new tab.
    ours: Cell<bool>,
    /// Ads and trackers stopped on this page.
    stopped: Cell<u64>,
    /// The address that could not be opened. WebKit goes back to the one before it.
    missing: RefCell<String>,
    form: crate::webkit::Form,
    /// The attempt to open a site with encryption.
    climb: crate::climb::Climb,
    /// The first page has appeared.
    met: Cell<bool>,
    muted: Cell<bool>,
    zoom: Cell<f64>,
    /// Site whose pages are dark on their own, so they are not darkened. Empty: none.
    unlit: RefCell<String>,
    under: RefCell<Under>,
    /// When the process of this page last died.
    died: Cell<Option<Instant>>,
    /// Host whose logo is being fetched or was just delivered.
    logo: RefCell<String>,
    /// The page is frozen. WebKit ends the whole program when a frozen page is told to load, stop, or run a script, so
    /// everything that does so asks here first.
    frozen: Cell<bool>,
    /// A script could not run because of that, and the process behind the page is gone: made up for on waking.
    missed: Cell<bool>,
    lost: Cell<bool>,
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
/// and with `None` to answer in the page's place. WebKit ends the program when it never gets an answer, so dropping it
/// counts as `None`.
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

define_class!(
    // SAFETY: the overridden methods call the ones they replace, and there is no Drop.
    #[unsafe(super(WKWebView, NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumWeb"]
    #[ivars = ()]
    pub struct Web;

    unsafe impl NSObjectProtocol for Web {}

    impl Web {
        #[unsafe(method(willOpenMenu:withEvent:))]
        fn menu(&self, m: &NSMenu, e: &NSEvent) {
            let _: () = unsafe { msg_send![super(self), willOpenMenu: m, withEvent: e] };
            if let Some(p) = inner_of(self) {
                p.fill_menu(m);
            }
        }
        // The side buttons of a mouse.
        #[unsafe(method(otherMouseUp:))]
        fn side(&self, e: &NSEvent) {
            match e.buttonNumber() {
                3 => post(Ev::Cmd(Cmd::Back)),
                4 => post(Ev::Cmd(Cmd::Forward)),
                _ => unsafe { msg_send![super(self), otherMouseUp: e] },
            }
        }
    }
);

/// A page as other parts hold it.
pub type Shown = Retained<Web>;

/// The page shown by a web view.
pub fn inner_of(w: &WKWebView) -> Option<Rc<Inner>> {
    let all: Vec<Rc<Inner>> = ALL.with_borrow(|a| a.iter().filter_map(Weak::upgrade).collect());
    all.into_iter().find(|i| std::ptr::eq::<WKWebView>(&***i.web.borrow(), w))
}

/// Gennium's own scripts run apart from those of the page, which cannot see or change them.
fn world() -> Retained<WKContentWorld> {
    // SAFETY: on the main thread.
    unsafe { WKContentWorld::worldWithName(ns_string!("Gennium"), mtm()) }
}

/// Everything that runs on a page from the start: text, whether it runs among the page's own scripts, and whether only
/// in the topmost frame.
fn scripts() -> Vec<(String, bool, bool)> {
    let ok = NOTES.with_borrow(|n| json!(n).to_string());
    let mut v = vec![(BRIDGE_JS.to_string(), false, false), (STOREFIX.to_string(), false, true), (NOTE_JS.replace("__OK__", &ok), true, true)];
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

fn install(to: &WKUserContentController) {
    // SAFETY: on the main thread with live objects.
    unsafe {
        to.removeAllUserScripts();
        for (js, page, top) in scripts() {
            let w = if page { WKContentWorld::pageWorld(mtm()) } else { world() };
            let s = WKUserScript::initWithSource_injectionTime_forMainFrameOnly_inContentWorld(
                WKUserScript::alloc(mtm()), &NSString::from_str(&js), WKUserScriptInjectionTime::AtDocumentStart, top, &w,
            );
            to.addUserScript(&s);
        }
    }
}

/// The set of scripts changed: the next pages get the new one.
fn rescript() {
    for i in ALL.with_borrow(|a| a.iter().filter_map(Weak::upgrade).collect::<Vec<_>>()) {
        // SAFETY: as above.
        install(unsafe { &i.web().configuration().userContentController() });
    }
}

/// Safari's version. Sites decide by it what they send, and this is the engine Safari uses.
fn safari() -> String {
    let b = NSBundle::bundleWithPath(ns_string!("/Applications/Safari.app"));
    let v = b.and_then(|b| b.objectForInfoDictionaryKey(ns_string!("CFBundleShortVersionString")));
    v.and_then(|v| v.downcast::<NSString>().ok()).map_or("18.5".into(), |v| v.to_string())
}

fn yes(o: &AnyObject, key: &NSString) {
    // SAFETY: every caller names a setting that takes a truth value; see the uses.
    let _: () = unsafe { msg_send![o, setValue: &*NSNumber::new_bool(true), forKey: key] };
}

fn build(env: &Env, keep: Keep, kind: &str) -> Retained<WKWebViewConfiguration> {
    // SAFETY: on the main thread with live objects.
    unsafe {
        let own = if kind.is_empty() { None } else { env.exts.setup(kind) };
        let c = own.unwrap_or_else(|| {
            let c = WKWebViewConfiguration::new(mtm());
            c.setWebsiteDataStore(&env.store_for(keep));
            if keep != Keep::Nowhere {
                env.exts.attach(&c);
            }
            c
        });
        let p = c.preferences();
        p.setElementFullscreenEnabled(true);
        p.setFraudulentWebsiteWarningEnabled(WARN.get());
        // Only a click opens windows.
        p.setJavaScriptCanOpenWindowsAutomatically(false);
        yes(&p, ns_string!("developerExtrasEnabled"));
        yes(&p, ns_string!("allowsPictureInPictureMediaPlayback"));
        c.setMediaTypesRequiringUserActionForPlayback(WKAudiovisualMediaTypes::None);
        c.setApplicationNameForUserAgent(Some(&NSString::from_str(&format!("Version/{} Safari/605.1.15", safari()))));
        c
    }
}

const WATCHED: [&str; 5] = ["title", "URL", "canGoBack", "canGoForward", "_isPlayingAudio"];

fn make(c: &WKWebViewConfiguration, hand: &Retained<Hand>, fresh: bool) -> Retained<Web> {
    // SAFETY: the designated initializer of WKWebView; the observers are removed again in `unmake`.
    unsafe {
        if fresh {
            let u = c.userContentController();
            install(&u);
            let h = ProtocolObject::from_ref(&**hand);
            u.addScriptMessageHandler_contentWorld_name(h, &world(), ns_string!("gennium"));
            u.addScriptMessageHandlerWithReply_contentWorld_name(ProtocolObject::from_ref(&**hand), &world(), ns_string!("genniumHide"));
            u.addScriptMessageHandler_contentWorld_name(h, &WKContentWorld::pageWorld(mtm()), ns_string!("genniumNote"));
        }
        let this = Web::alloc(mtm()).set_ivars(());
        let w: Retained<Web> = msg_send![super(this), initWithFrame: NSRect::ZERO, configuration: c];
        w.setNavigationDelegate(Some(ProtocolObject::from_ref(&**hand)));
        w.setUIDelegate(Some(ProtocolObject::from_ref(&**hand)));
        w.setAllowsBackForwardNavigationGestures(true);
        w.setAllowsMagnification(true);
        w.setInspectable(true);
        #[cfg(feature = "uji")] // a script looks at the window while others cover it
        if w.respondsToSelector(sel!(_setWindowOcclusionDetectionEnabled:)) {
            let _: () = msg_send![&*w, _setWindowOcclusionDetectionEnabled: false];
        }
        for k in WATCHED {
            if k.starts_with('_') && !w.respondsToSelector(sel!(_isPlayingAudio)) {
                continue;
            }
            let _: () = msg_send![&*w, addObserver: &**hand, forKeyPath: &*NSString::from_str(k), options: 0usize, context: std::ptr::null_mut::<c_void>()];
        }
        w
    }
}

fn unmake(w: &Web, hand: &Hand, frozen: bool) {
    // SAFETY: undoes what `make` did.
    unsafe {
        for k in WATCHED {
            if k.starts_with('_') && !w.respondsToSelector(sel!(_isPlayingAudio)) {
                continue;
            }
            let _: () = msg_send![w, removeObserver: hand, forKeyPath: &*NSString::from_str(k)];
        }
        w.setNavigationDelegate(None);
        w.setUIDelegate(None);
        if !frozen {
            w.stopLoading();
        }
        w.removeFromSuperview();
    }
}

/// Run a script and hand its result over as JSON. `apart`: away from the scripts of the page. A frozen page answers with
/// nothing.
fn ask(w: &WKWebView, js: &str, apart: bool, then: impl FnOnce(Value) + 'static) {
    if let Some(p) = inner_of(w).filter(|p| p.frozen.get()) {
        p.missed.set(true);
        return then(Value::Null);
    }
    let then = Cell::new(Some(then));
    let done = RcBlock::new(move |r: *mut AnyObject, _e: *mut NSError| {
        // SAFETY: null or alive for the length of this call.
        let text = unsafe { r.as_ref() }.and_then(|r| r.downcast_ref::<NSString>()).map(|s| s.to_string());
        if let Some(f) = then.take() {
            f(text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default());
        }
    });
    let js = NSString::from_str(&format!("JSON.stringify(({js})??null)"));
    // SAFETY: on the main thread with live objects.
    unsafe {
        let at = if apart { world() } else { WKContentWorld::pageWorld(mtm()) };
        w.evaluateJavaScript_inFrame_inContentWorld_completionHandler(&js, None, &at, Some(&done));
    }
}

/// Chromium's extension addresses are used on macOS too, so an extension finds itself where it expects to be.
pub const EXT: &str = "chrome-extension://";

fn ext_of(url: &str) -> &str {
    url.strip_prefix(EXT).and_then(|r| r.split('/').next()).unwrap_or("")
}

impl Inner {
    fn new(env: &Env, host: HWND, id: u64, keep: Keep, own: Option<&WKWebViewConfiguration>) -> Rc<Self> {
        let i = Rc::new_cyclic(|me: &Weak<Inner>| {
            let hand = Hand::new(me.clone());
            let web = match own {
                Some(c) => make(c, &hand, false),
                None => make(&build(env, keep, ""), &hand, true),
            };
            Inner {
                id, me: me.clone(), host, keep, env: env.clone(), web: RefCell::new(web), hand: RefCell::new(hand), kind: Default::default(), frame: Cell::new(NSRect::ZERO),
                shown: Cell::new(false), ours: Cell::new(false), stopped: Cell::new(0), missing: Default::default(), form: Default::default(), climb: Default::default(), met: Cell::new(false), muted: Cell::new(false), zoom: Cell::new(1.0), unlit: Default::default(), under: Default::default(),
                died: Cell::new(None), logo: Default::default(), rules_on: Cell::new(0), talk: Default::default(), held: Default::default(), touched: Cell::new(None), typed: Cell::new(true), typed_below: Cell::new(false), frozen: Cell::new(false), missed: Cell::new(false), lost: Cell::new(false),
            }
        });
        ALL.with_borrow_mut(|a| {
            a.retain(|w| w.strong_count() > 0);
            a.push(Rc::downgrade(&i));
        });
        i.dress();
        i
    }

    pub fn web(&self) -> Retained<Web> {
        self.web.borrow().clone()
    }

    /// Run a script and ignore its result.
    fn run(&self, js: &str, apart: bool) {
        ask(&self.web(), &format!("(()=>{{{js}}})()"), apart, |_| ());
    }

    fn url(&self) -> String {
        // SAFETY: on the main thread.
        unsafe { self.web().URL() }.and_then(|u| u.absoluteString()).map_or(String::new(), |u| u.to_string())
    }

    /// Everything that has to be set again on a new web view.
    fn dress(&self) {
        let w = self.web();
        w.setFrame(self.frame.get());
        w.setHidden(!self.shown.get());
        if let Some((v, _)) = host::place(self.host).filter(|_| self.id != OWN_ID) {
            v.addSubview(&w);
        }
        let name = unsafe { if LOOK.get().0 { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua } };
        w.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
        self.quiet(self.muted.get());
        // SAFETY: on the main thread.
        unsafe { w.setPageZoom(self.zoom.get()) };
        self.rules_on.set(0);
        self.block();
    }

    /// Switch between websites and the pages of one extension.
    fn turn(&self, kind: &str) {
        if *self.kind.borrow() == kind {
            return;
        }
        let fresh = make(&build(&self.env, self.keep, kind), &self.hand.borrow(), true);
        self.kind.replace(kind.into());
        let old = self.web.replace(fresh);
        unmake(&old, &self.hand.borrow(), self.frozen.replace(false));
        self.dress();
    }

    #[cfg(feature = "uji")]
    pub fn report_exts(&self) {
        self.env.exts.report();
    }

    pub fn scale(&self, z: f64) {
        self.zoom.set(z);
        if self.frozen.get() {
            return self.missed.set(true);
        }
        // SAFETY: on the main thread.
        unsafe { self.web().setPageZoom(z) };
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

    /// Let a frozen page run again.
    pub fn thaw(&self) {
        if self.frozen.replace(false) {
            freeze(&self.web(), false);
        }
    }

    pub fn go(&self, url: &str) -> bool {
        self.thaw();
        let Some(u) = NSURL::URLWithString(&NSString::from_str(url)).filter(|u| u.scheme().is_some()) else { return false };
        self.ours.set(true);
        let ext = ext_of(url);
        if !ext.is_empty() && !self.env.exts.ready(ext, self.me.clone(), url) {
            return true;
        }
        self.turn(ext);
        let w = self.web();
        // SAFETY: on the main thread with live objects.
        unsafe {
            if u.isFileURL() {
                let near = u.URLByDeletingLastPathComponent().unwrap_or_else(|| u.clone());
                w.loadFileURL_allowingReadAccessToURL(&u, &near).is_some()
            } else {
                w.loadRequest(&NSURLRequest::requestWithURL(&u)).is_some()
            }
        }
    }

    fn quiet(&self, on: bool) {
        self.muted.set(on);
        if self.frozen.get() {
            return self.missed.set(true);
        }
        let w = self.web();
        // Not among the published methods; without it the tab simply cannot be muted.
        if w.respondsToSelector(sel!(_setPageMuted:)) {
            let _: () = unsafe { msg_send![&*w, _setPageMuted: on as usize] };
        }
    }

    /// Put the block lists on this page, or take them off.
    fn block(&self) {
        let want = if ADBLOCK.get() && self.kind.borrow().is_empty() { self.env.rules_now.get() } else { 0 };
        if self.rules_on.replace(want) == want {
            return;
        }
        // SAFETY: on the main thread with live objects.
        unsafe {
            let u = self.web().configuration().userContentController();
            u.removeAllContentRuleLists();
            if want > 0 {
                self.env.stand_in.borrow().iter().chain(self.env.rules.borrow().iter()).for_each(|l| u.addContentRuleList(l));
            }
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
        ask(&self.web(), DARK_JS, true, move |r| {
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
        let me = Rc::downgrade(self);
        ask(&self.web(), LOGO_JS, true, move |r| {
            let urls: Vec<String> = r.as_array().into_iter().flatten().filter_map(|u| u.as_str().map(String::from)).collect();
            if urls.is_empty() || me.upgrade().is_none() {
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
                    let still = ALL.with_borrow(|a| a.iter().filter_map(Weak::upgrade).find(|i| i.id == id)).is_some_and(|i| host_of(&i.url()) == host);
                    if still {
                        post(Ev::Favicon(id, Image::from_bytes(&png), png));
                    }
                });
            });
        });
    }

    // ---- what WebKit reports ----

    fn changed(self: &Rc<Self>, key: &str) {
        let (id, w) = (self.id, self.web());
        // SAFETY: on the main thread.
        unsafe {
            match key {
                "title" => {
                    let t = w.title().map_or(String::new(), |t| t.to_string());
                    if id == OWN_ID {
                        // Say which site this is: these windows have no address box.
                        let host = host_of(&self.url()).to_string();
                        OWN.with_borrow(|o| o.iter().filter(|o| Rc::ptr_eq(&o.1, self)).for_each(|o| o.0.setTitle(&NSString::from_str(&format!("{host}  ·  {t}")))));
                    } else if !t.is_empty() {
                        post(Ev::Title(id, t));
                    }
                    self.env.exts.touched(id);
                }
                // Sites such as YouTube change pages without loading; everything else is reported by `arrived`.
                // After a page that could not be opened WebKit has no address at all; the tab keeps the one it asked for.
                "URL" if !w.isLoading() && !self.url().is_empty() && self.missing.borrow().is_empty() => post(Ev::Source(id, self.url(), false)),
                "canGoBack" | "canGoForward" => post(Ev::Nav(id, w.canGoBack(), w.canGoForward())),
                "_isPlayingAudio" => post(Ev::Audio(id, msg_send![&*w, _isPlayingAudio])),
                _ => {}
            }
        }
    }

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
        if ADBLOCK.get() && self.kind.borrow().is_empty() {
            if let Some(js) = crate::blocker::hide_script(&url) {
                ask(&self.web(), &js, true, |_| ());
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
        self.env.exts.touched(self.id);
        self.judge();
        self.fetch_logo();
    }

    fn failed(&self, e: &NSError) {
        // SAFETY: on the main thread.
        if e.code() == NSURLErrorCancelled && unsafe { self.web().isLoading() } {
            return; // another page is on its way already
        }
        let net = &*e.domain() == unsafe { NSURLErrorDomain };
        let code = if net { e.code() as i32 } else { 0 };
        // Without a network, or without such a site, encryption is not what is missing.
        let known = !matches!(code as isize, NSURLErrorCannotFindHost | NSURLErrorDNSLookupFailed | NSURLErrorNotConnectedToInternet);
        if let Some(u) = self.climb.failed().filter(|_| known && why_failed(code).is_some()) {
            self.missing.replace(u.clone());
            post(Ev::Plain(self.id, u));
        } else if why_failed(code).is_some() {
            let to = e.userInfo().objectForKey(unsafe { NSURLErrorFailingURLErrorKey }).and_then(|u| u.downcast::<NSURL>().ok()?.absoluteString());
            if let Some(to) = to.map(|t| t.to_string()) {
                self.missing.replace(to.clone());
                post(Ev::Source(self.id, to, true));
            }
        } else if let Some(t) = unsafe { self.web().title() }.filter(|t| !t.is_empty()) {
            post(Ev::Title(self.id, t.to_string())); // it became a download, and the page before it is still there
        }
        post(Ev::Loaded(self.id, false, code));
    }

    /// Whether to follow `to`. `asked`: the user clicked a link.
    fn may_go(&self, to: &str, asked: bool, plain: bool) -> bool {
        // A page that sends the tab to an ad: the tab stays where it is.
        let ours = self.ours.replace(false);
        if ours || !plain || !ADBLOCK.get() {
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
            self.under.replace(Under { link: text("link"), text: text("text").split_whitespace().collect::<Vec<_>>().join(" "), at });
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
        } else if !v["__gennium_add"].is_null() {
            // The id comes from the tab's address, not from the message: only store pages are listened to.
            if let Some(ext) = crate::crx::store_id(&self.url()) {
                post(Ev::InstallCrx(ext.into()));
            }
        }
    }

    /// Messages of `NOTE_JS`. `origin` comes from WebKit, not from the page.
    fn noted(self: &Rc<Self>, msg: &str, origin: String) {
        let v: Value = serde_json::from_str(msg).unwrap_or_default();
        let text = |k: &str| v[k].as_str().unwrap_or("").to_string();
        if v["ask"] == 1 {
            let ask = NoteAsk { page: Rc::downgrade(self), origin: origin.clone(), yes: Cell::new(false) };
            // Not what the page says about a click, and one click is good for one question.
            let clicked = self.touched.take().is_some_and(|t| t.elapsed().as_secs() < 5);
            post(Ev::NoteAsk(self.id, ask, origin, clicked));
        } else if let Some(k) = v["shut"].as_str() {
            crate::note::withdraw(self.id, k);
        } else if v["key"].is_string() {
            let from = crate::note::From::Page(self.id, Page(Rc::downgrade(self)), text("key"));
            post(Ev::Note(crate::note::Message { from, origin, title: text("title"), body: text("body"), tag: text("tag"), silent: v["silent"] == true }));
        }
    }

    // ---- right click ----

    /// WebKit's own menu, with Gennium's entries in place of those that would leave Gennium.
    fn fill_menu(&self, m: &NSMenu) {
        let u = self.under.take();
        let hand = self.hand.borrow().clone();
        let name = |i: &NSMenuItem| i.identifier().map_or(String::new(), |n| n.to_string());
        let item = |title: &str, tag: isize| {
            // SAFETY: `Hand` has this method.
            let i = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm()), &NSString::from_str(title), Some(sel!(genniumMenu:)), ns_string!("")) };
            i.setTag(tag);
            unsafe { i.setTarget(Some(&hand)) };
            i
        };
        let all: Vec<_> = m.itemArray().iter().collect();
        let web = u.link.starts_with("http");
        for i in &all {
            match name(i).as_str() {
                "WKMenuItemIdentifierOpenLinkInNewWindow" => {
                    let at = m.indexOfItem(i);
                    if web {
                        m.insertItem_atIndex(&item(crate::lang::tr("Buka tautan di tab latar belakang"), BACK), at + 1);
                        if self.keep != Keep::Nowhere {
                            m.insertItem_atIndex(&item(crate::lang::tr("Buka tautan di kontainer"), JAR), at + 2);
                        }
                    }
                    i.setTitle(&NSString::from_str(crate::lang::tr("Buka di tab baru")));
                }
                "WKMenuItemIdentifierOpenImageInNewWindow" => i.setTitle(&NSString::from_str(crate::lang::tr("Buka gambar di tab baru"))),
                "WKMenuItemIdentifierSearchWeb" => m.removeItem(i),
                _ => {}
            }
        }
        if !u.text.is_empty() && self.id != OWN_ID {
            let mut short: String = u.text.chars().take(24).collect();
            if u.text.chars().count() > 24 {
                short.push('…');
            }
            let mut at = 0;
            m.insertItem_atIndex(&item(&crate::lang::trf("Cari “{}” di web", &[&short]), SEARCH), at);
            at += 1;
            if self.url().starts_with("http") && u.text.chars().any(char::is_alphabetic) {
                m.insertItem_atIndex(&item(crate::lang::tr("Terjemahkan teks yang dipilih"), TRANSLATE), at);
                at += 1;
            }
            m.insertItem_atIndex(&NSMenuItem::separatorItem(mtm()), at);
        }
        self.under.replace(u);
    }

    fn picked(&self, tag: isize) {
        let (u, id) = (self.under.borrow().clone(), self.id);
        match tag {
            BACK => post(Ev::OpenBack(id, u.link)),
            JAR => post(Ev::JarMenu(JarFor::Link(id, u.link))),
            SEARCH => post(Ev::Search(id, u.text.chars().take(500).collect())),
            TRANSLATE => {
                // A longer text is cut off, and the dots show it.
                let max = crate::translate::QUICK_MAX_CHARS;
                let t = if u.text.chars().count() > max { u.text.chars().take(max - 1).chain(['…']).collect() } else { u.text };
                post(Ev::TrText(id, t, u.at));
            }
            _ => {}
        }
    }
}

const BACK: isize = 1;
const JAR: isize = 4;
const SEARCH: isize = 2;
const TRANSLATE: isize = 3;

impl Drop for Inner {
    fn drop(&mut self) {
        unmake(&self.web.borrow(), &self.hand.borrow(), self.frozen.get());
    }
}

// ---- the object WebKit talks to ----

define_class!(
    // SAFETY: a plain object on the main thread; it only holds a weak reference to its page.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumHand"]
    #[ivars = Weak<Inner>]
    pub struct Hand;

    unsafe impl NSObjectProtocol for Hand {}

    impl Hand {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn observe(&self, key: Option<&NSString>, _o: Option<&AnyObject>, _c: Option<&AnyObject>, _x: *mut c_void) {
            if let (Some(p), Some(k)) = (self.page(), key) {
                p.changed(&k.to_string());
            }
        }
        #[unsafe(method(genniumMenu:))]
        fn menu(&self, i: &NSMenuItem) {
            if let Some(p) = self.page() {
                p.picked(i.tag());
            }
        }
        // Not among the published methods: the button on a PDF that saves it. WebKit hands over the file and leaves the rest
        // to Gennium.
        #[unsafe(method(_webView:saveDataToFile:suggestedFilename:mimeType:originatingURL:))]
        fn keep(&self, _w: &WKWebView, data: &NSData, name: &NSString, _kind: Option<&NSString>, from: Option<&NSURL>) {
            let Some(p) = self.page() else { return };
            let url = from.and_then(|u| u.absoluteString()).map_or(String::new(), |u| u.to_string());
            let l = self.load(p.id, url, None, data.len() as i64);
            let (me, data) = (l.clone(), data.retain());
            let go = RcBlock::new(move |to: *mut NSURL| {
                // Nowhere, when the user has changed their mind.
                if to.is_null() {
                    return;
                }
                let to = me.path.borrow().clone();
                // SAFETY: nobody changes the file while it is written.
                match std::fs::write(&to, unsafe { data.as_bytes_unchecked() }) {
                    Ok(()) => me.whole(),
                    Err(e) => {
                        let _ = std::fs::remove_file(&to);
                        me.finish(DlEnd::Stopped(if e.kind() == std::io::ErrorKind::StorageFull { "Ruang disk tidak cukup" } else { "Berkas gagal ditulis" }));
                    }
                }
            });
            settle(l, &name.to_string(), &go, Default::default());
        }
        // Not among the published methods: which requests the block list stopped. Never called when it is missing.
        #[unsafe(method(_webView:contentRuleListWithIdentifier:performedAction:forURL:))]
        fn blocked(&self, _w: &WKWebView, _id: &NSString, what: &AnyObject, _u: &NSURL) {
            if what.class().responds_to(sel!(blockedLoad)) && unsafe { msg_send![what, blockedLoad] } {
                match self.page() {
                    Some(p) => p.stop(),
                    None => BLOCK_COUNT.set(BLOCK_COUNT.get() + 1),
                }
            }
        }
    }

    unsafe impl WKScriptMessageHandlerWithReply for Hand {
        #[unsafe(method(userContentController:didReceiveScriptMessage:replyHandler:))]
        fn question(&self, _c: &WKUserContentController, m: &WKScriptMessage, reply: &DynBlock<dyn Fn(*mut AnyObject, *mut NSString)>) {
            // SAFETY: on the main thread.
            let (body, from, w) = unsafe { (m.body(), m.frameInfo(), m.webView()) };
            let names = body.downcast_ref::<NSString>().map(|s| s.to_string()).unwrap_or_default();
            let (frame, top) = (unsafe { from.securityOrigin().host() }.to_string(), w.and_then(|w| inner_of(&w)).map_or(String::new(), |p| p.url()));
            let r = if ADBLOCK.get() { crate::rules::hide(&names, &[&frame, host_of(&top)]) } else { None };
            match r.map(|r| NSString::from_str(&r)) {
                Some(r) => reply.call((Retained::as_ptr(&r) as *mut AnyObject, std::ptr::null_mut())),
                None => reply.call((Retained::as_ptr(&NSNull::null()) as *mut AnyObject, std::ptr::null_mut())),
            }
        }
    }

    unsafe impl WKScriptMessageHandler for Hand {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn message(&self, _c: &WKUserContentController, m: &WKScriptMessage) {
            // SAFETY: on the main thread.
            let (name, body, from, w) = unsafe { (m.name().to_string(), m.body(), m.frameInfo(), m.webView()) };
            let Some(text) = body.downcast_ref::<NSString>().map(|s| s.to_string()) else { return };
            // Windows opened by a page share its channel, so the sender is looked up.
            let Some(p) = w.and_then(|w| inner_of(&w)) else { return };
            if name == "genniumNote" {
                // `NOTE_JS` is only in the topmost frame, but the channel is in all of them.
                if !unsafe { from.isMainFrame() } {
                    return;
                }
                let o = unsafe { from.securityOrigin() };
                let (scheme, host, port) = unsafe { (o.protocol().to_string(), o.host().to_string(), o.port()) };
                let at = if port == 0 { String::new() } else { format!(":{port}") };
                p.noted(&text, format!("{scheme}://{host}{at}"));
            } else {
                p.heard(&text);
            }
        }
    }

    unsafe impl WKNavigationDelegate for Hand {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn policy(&self, w: &WKWebView, a: &WKNavigationAction, go: &DynBlock<dyn Fn(WKNavigationActionPolicy)>) {
            go.call((self.decide(w, a),));
        }
        #[unsafe(method(webView:decidePolicyForNavigationResponse:decisionHandler:))]
        fn answer(&self, _w: &WKWebView, r: &WKNavigationResponse, go: &DynBlock<dyn Fn(WKNavigationResponsePolicy)>) {
            // SAFETY: on the main thread.
            let (shows, a) = unsafe { (r.canShowMIMEType(), r.response()) };
            // "Misdirected": this server knows nothing of a site with this name and encryption.
            if a.downcast_ref::<NSHTTPURLResponse>().is_some_and(|a| a.statusCode() == 421) && unsafe { r.isForMainFrame() } {
                if let Some((p, u)) = self.page().and_then(|p| Some((p.climb.failed()?, p))).map(|(u, p)| (p, u)) {
                    p.missing.replace(u.clone());
                    post(Ev::Plain(p.id, u));
                    return go.call((WKNavigationResponsePolicy::Cancel,));
                }
            }
            let file = a.downcast_ref::<NSHTTPURLResponse>().and_then(|a| a.valueForHTTPHeaderField(ns_string!("Content-Disposition")));
            let file = file.is_some_and(|d| d.to_string().trim_start().to_ascii_lowercase().starts_with("attachment"));
            go.call((if shows && !file { WKNavigationResponsePolicy::Allow } else { WKNavigationResponsePolicy::Download },));
        }
        #[unsafe(method(webView:didStartProvisionalNavigation:))]
        fn starts(&self, _w: &WKWebView, _n: Option<&WKNavigation>) {
            if let Some(p) = self.page() {
                p.stopped.set(0);
                p.missing.take();
                post(Ev::Loading(p.id));
            }
        }
        #[unsafe(method(webView:didCommitNavigation:))]
        fn commits(&self, _w: &WKWebView, _n: Option<&WKNavigation>) {
            if let Some(p) = self.page() {
                p.arrived();
            }
        }
        #[unsafe(method(webView:didFinishNavigation:))]
        fn finishes(&self, _w: &WKWebView, _n: Option<&WKNavigation>) {
            if let Some(p) = self.page() {
                p.done();
            }
        }
        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn fails(&self, _w: &WKWebView, _n: Option<&WKNavigation>, e: &NSError) {
            if let Some(p) = self.page() {
                p.failed(e);
            }
        }
        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn fails_early(&self, _w: &WKWebView, _n: Option<&WKNavigation>, e: &NSError) {
            if let Some(p) = self.page() {
                p.failed(e);
            }
        }
        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn dies(&self, w: &WKWebView) {
            let Some(p) = self.page() else { return };
            p.touched.set(None); // what was filled in is gone
            // macOS took the memory of a sleeping tab.
            if p.frozen.get() {
                return p.lost.set(true);
            }
            // Once is an accident; twice in a row and the page itself is the reason.
            if p.died.replace(Some(Instant::now())).is_some_and(|t| t.elapsed().as_secs() < 20) {
                post(Ev::Loaded(p.id, false, NSURLErrorUnknown as i32));
            } else {
                unsafe { w.reload() };
            }
        }
        #[unsafe(method(webView:didReceiveAuthenticationChallenge:completionHandler:))]
        fn login(&self, w: &WKWebView, c: &NSURLAuthenticationChallenge, go: &DynBlock<dyn Fn(NSURLSessionAuthChallengeDisposition, *mut NSURLCredential)>) {
            let space = c.protectionSpace();
            let kind = space.authenticationMethod().to_string();
            let known = ["Basic", "Digest", "NTLM"].iter().any(|k| kind.ends_with(&format!("HTTP{k}")) || kind.ends_with(k));
            if !known || c.previousFailureCount() > 4 {
                return go.call((NSURLSessionAuthChallengeDisposition::PerformDefaultHandling, std::ptr::null_mut()));
            }
            let (go, host, w, me) = (go.copy(), space.host().to_string(), w.retain(), self.ivars().clone());
            let done = move |who: Option<(String, String)>| {
                let c = who.map(|(user, pass)| {
                    NSURLCredential::credentialWithUser_password_persistence(&NSString::from_str(&user), &NSString::from_str(&pass), NSURLCredentialPersistence::ForSession)
                });
                let how = if c.is_some() { NSURLSessionAuthChallengeDisposition::UseCredential } else { NSURLSessionAuthChallengeDisposition::CancelAuthenticationChallenge };
                go.call((how, c.as_ref().map_or(std::ptr::null_mut(), |c| Retained::as_ptr(c) as *mut _)));
            };
            self.talk(move |how| match how {
                None => done(None),
                Some(again) => crate::dialogs::sign_in(w.window().as_deref(), &host, again, move |who, enough| {
                    if enough {
                        _ = me.upgrade().map(|p| p.hush());
                    }
                    done(who);
                }),
            });
        }
        #[unsafe(method(webView:navigationAction:didBecomeDownload:))]
        fn action_file(&self, _w: &WKWebView, _a: &WKNavigationAction, d: &WKDownload) {
            unsafe { d.setDelegate(Some(ProtocolObject::from_ref(self))) };
        }
        #[unsafe(method(webView:navigationResponse:didBecomeDownload:))]
        fn response_file(&self, _w: &WKWebView, _r: &WKNavigationResponse, d: &WKDownload) {
            unsafe { d.setDelegate(Some(ProtocolObject::from_ref(self))) };
        }
    }

    unsafe impl WKDownloadDelegate for Hand {
        #[unsafe(method(download:decideDestinationUsingResponse:suggestedFilename:completionHandler:))]
        fn place(&self, d: &WKDownload, r: &NSURLResponse, name: &NSString, go: &DynBlock<dyn Fn(*mut NSURL)>) {
            let url = r.URL().and_then(|u| u.absoluteString()).map_or(String::new(), |u| u.to_string());
            let name = name.to_string();
            // Going on after a pause: the file stays where it is.
            if let Some(l) = load_of(d) {
                return go.call((Retained::as_ptr(&file_url(&l.path.borrow())) as *mut _,));
            }
            // Extension packages (.crx) are not downloaded as files: they are installed directly.
            if let Some(id) = crate::crx::download_id(&url, &name) {
                go.call((std::ptr::null_mut(),));
                return post(Ev::InstallCrx(id));
            }
            let Some(p) = self.page() else { return go.call((std::ptr::null_mut(),)) };
            // SAFETY: on the main thread.
            let (ask, page) = unsafe { (d.originalRequest(), p.web().backForwardList().currentItem().map(|i| i.URL())) };
            let head = |n: &NSString| ask.as_ref().and_then(|a| a.valueForHTTPHeaderField(n)).map_or(String::new(), |v| v.to_string());
            let size = r.expectedContentLength().max(0);
            let file = crate::mister::File {
                tab: p.id,
                url: ask.as_ref().and_then(|a| a.URL()?.absoluteString()).map_or_else(|| url.clone(), |u| u.to_string()),
                last: url.clone(),
                name: name.clone(),
                mime: r.MIMEType().map_or(String::new(), |m| m.to_string()),
                size: size as u64,
                agent: head(ns_string!("User-Agent")),
                form: ask.as_ref().and_then(|a| a.HTTPMethod()).is_some_and(|m| m.to_string() != "GET"),
                page: page.and_then(|u| u.absoluteString()).map_or(String::new(), |u| u.to_string()),
                ..Default::default()
            };
            settle(self.load(p.id, url, Some(d.retain()), size), &name, go, file);
        }
        #[unsafe(method(downloadDidFinish:))]
        fn whole(&self, d: &WKDownload) {
            if let Some(l) = load_of(d) {
                l.whole();
            }
        }
        #[unsafe(method(download:didFailWithError:resumeData:))]
        fn broken(&self, d: &WKDownload, e: &NSError, rest: Option<&NSData>) {
            // A pause or a cancel ends here too; both have been dealt with.
            let Some(l) = load_of(d).filter(|l| l.end.get().is_none()) else { return };
            l.rest.replace(rest.map(|r| r.retain()));
            l.finish(DlEnd::Stopped(match e.code() {
                NSURLErrorCancelled => "Dibatalkan",
                NSURLErrorDownloadDecodingFailedToComplete..=NSURLErrorCannotCreateFile => "Berkas gagal ditulis",
                NSURLErrorBadServerResponse | NSURLErrorUserAuthenticationRequired | NSURLErrorNoPermissionsToReadFile => "Server menolak unduhan ini",
                640 => "Ruang disk tidak cukup", // NSFileWriteOutOfSpaceError
                _ => "Koneksi terputus",
            }));
        }
    }

    unsafe impl WKUIDelegate for Hand {
        #[unsafe(method_id(webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:))]
        fn window(&self, w: &WKWebView, c: &WKWebViewConfiguration, a: &WKNavigationAction, f: &WKWindowFeatures) -> Option<Retained<WKWebView>> {
            self.new_window(w, c, a, f)
        }
        #[unsafe(method(webViewDidClose:))]
        fn closed(&self, _w: &WKWebView) {
            let Some(p) = self.page() else { return };
            if p.id == OWN_ID {
                let win = OWN.with_borrow(|o| o.iter().find(|o| Rc::ptr_eq(&o.1, &p)).map(|o| o.0.clone()));
                win.iter().for_each(|w| w.close());
            } else {
                post(Ev::CloseTab(p.id));
            }
        }
        #[unsafe(method(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn alert(&self, w: &WKWebView, m: &NSString, f: &WKFrameInfo, go: &DynBlock<dyn Fn()>) {
            let go = go.copy();
            self.dialog(w, f, m, false, None, move |_| go.call(()));
        }
        #[unsafe(method(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn confirm(&self, w: &WKWebView, m: &NSString, f: &WKFrameInfo, go: &DynBlock<dyn Fn(Bool)>) {
            let go = go.copy();
            self.dialog(w, f, m, true, None, move |r| go.call((Bool::new(r.is_some()),)));
        }
        #[unsafe(method(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:))]
        fn prompt(&self, w: &WKWebView, m: &NSString, d: Option<&NSString>, f: &WKFrameInfo, go: &DynBlock<dyn Fn(*mut NSString)>) {
            let go = go.copy();
            self.dialog(w, f, m, true, Some(d.map_or(String::new(), |d| d.to_string())), move |r| {
                let r = r.map(|r| NSString::from_str(&r));
                go.call((r.as_ref().map_or(std::ptr::null_mut(), |r| Retained::as_ptr(r) as *mut _),));
            });
        }
        #[unsafe(method(webView:runOpenPanelWithParameters:initiatedByFrame:completionHandler:))]
        fn files(&self, w: &WKWebView, how: &WKOpenPanelParameters, _f: &WKFrameInfo, go: &DynBlock<dyn Fn(*mut NSArray<NSURL>)>) {
            let p = NSOpenPanel::openPanel(mtm());
            // SAFETY: on the main thread.
            unsafe {
                p.setAllowsMultipleSelection(how.allowsMultipleSelection());
                p.setCanChooseDirectories(how.allowsDirectories());
            }
            let (go, q) = (go.copy(), p.clone());
            let done = RcBlock::new(move |r: NSModalResponse| {
                let l = (r == NSModalResponseOK).then(|| q.URLs());
                go.call((l.as_ref().map_or(std::ptr::null_mut(), |l| Retained::as_ptr(l) as *mut _),));
            });
            match w.window() {
                Some(win) => p.beginSheetModalForWindow_completionHandler(&win, &done),
                None => p.beginWithCompletionHandler(&done),
            }
        }
    }
);

/// An address the web engine can show. Mail and the App Store, for example, have their own kinds.
fn for_us(url: &str) -> bool {
    let kind = url.split(':').next().unwrap_or("").to_ascii_lowercase();
    kind.is_empty() || matches!(kind.as_str(), "http" | "https" | "about" | "data" | "blob" | "file" | "javascript" | "chrome-extension")
}

/// The site a dialog speaks for.
fn from(f: &WKFrameInfo) -> String {
    unsafe { f.securityOrigin().host() }.to_string()
}

impl Hand {
    fn new(page: Weak<Inner>) -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(page);
        // SAFETY: NSObject's initializer.
        unsafe { msg_send![super(this), init] }
    }

    fn page(&self) -> Option<Rc<Inner>> {
        self.ivars().upgrade()
    }

    fn talk(&self, f: impl FnOnce(Option<bool>) + 'static) {
        let t = Talk(Some(Box::new(f)));
        // Without a page it is dropped, which answers it.
        _ = self.page().map(|p| p.talk(t));
    }

    /// `alert`, `confirm`, and `prompt`. `then` hears None for "Cancel", also when nothing was shown.
    fn dialog(&self, w: &WKWebView, f: &WKFrameInfo, text: &NSString, cancel: bool, input: Option<String>, then: impl FnOnce(Option<String>) + 'static) {
        let (w, host, text, me) = (w.retain(), from(f), text.to_string(), self.ivars().clone());
        self.talk(move |how| match how {
            None => then(None),
            Some(again) => crate::dialogs::page(w.window().as_deref(), &host, &text, cancel, input.as_deref(), again, move |r, enough| {
                if enough {
                    _ = me.upgrade().map(|p| p.hush());
                }
                then(r);
            }),
        });
    }

    /// An address for another program, such as `mailto:` or a video call. Only after a real click or key, only from the
    /// page itself and not from a frame on it such as an ad, and only when the user agrees.
    fn outside(&self, w: &WKWebView, p: &Rc<Inner>, a: &WKNavigationAction, url: &str) {
        thread_local!(static ASKING: Cell<bool> = const { Cell::new(false) });
        let ours = p.ours.replace(false);
        // SAFETY: the first method is only called where it exists; the other may return null, unlike its declaration says.
        let (real, from) = unsafe {
            // A script can imitate a click, so the type of the navigation proves nothing.
            let real = a.respondsToSelector(sel!(_isUserInitiated)) && msg_send![a, _isUserInitiated];
            let from: Option<Retained<WKFrameInfo>> = msg_send![a, sourceFrame];
            (real, from)
        };
        let from = from.filter(|f| unsafe { f.isMainFrame() });
        if !(ours || real && from.is_some()) || ASKING.get() || !p.shown.get() && p.id != OWN_ID {
            return;
        }
        let Some(program) = crate::shell::program_for(url) else { return };
        let site = from.filter(|_| !ours).map_or(String::new(), |f| unsafe { f.securityOrigin().host() }.to_string());
        ASKING.set(true);
        let to = url.to_string();
        crate::dialogs::leave(w.window().as_deref(), &site, &program, url, move |yes| {
            ASKING.set(false);
            if yes {
                crate::shell::open(&to);
            }
        });
    }

    /// Whether the page `p` may open this address. The pages of extensions are only for those the extension offers them
    /// to, as in Chrome. WebKit sees to that only in frames.
    fn may_enter(p: &Inner, a: &WKNavigationAction, url: &str) -> bool {
        let ext = ext_of(url);
        // The blocking rules of an extension may lead to its own page, for example a warning.
        // SAFETY: only called where it exists.
        let led = || unsafe { a.respondsToSelector(sel!(isContentRuleListRedirect)) && msg_send![a, isContentRuleListRedirect] };
        ext.is_empty() || *p.kind.borrow() == ext || led() || p.env.exts.offers(url, &p.url())
    }

    fn load(&self, tab: u64, url: String, run: Option<Retained<WKDownload>>, size: i64) -> Rc<Load> {
        Rc::new(Load {
            tab, url, page: self.ivars().clone(), _hand: self.retain(), run: RefCell::new(run), path: Default::default(),
            size: Cell::new((0, size)), end: Cell::new(None), rest: RefCell::new(None),
        })
    }

    fn decide(&self, w: &WKWebView, a: &WKNavigationAction) -> WKNavigationActionPolicy {
        const YES: WKNavigationActionPolicy = WKNavigationActionPolicy::Allow;
        const NO: WKNavigationActionPolicy = WKNavigationActionPolicy::Cancel;
        let Some(p) = self.page() else { return NO };
        // SAFETY: on the main thread.
        let (url, kind, keys, target, file) = unsafe { (a.request().URL(), a.navigationType(), a.modifierFlags(), a.targetFrame(), a.shouldPerformDownload()) };
        let Some(url) = url.and_then(|u| u.absoluteString()).map(|u| u.to_string()) else { return NO };
        if file {
            return WKNavigationActionPolicy::Download;
        }
        let asked = kind == WKNavigationType::LinkActivated;
        let main = target.as_ref().is_none_or(|t| unsafe { t.isMainFrame() });
        // Programs such as Mail and the App Store have their own kinds of addresses.
        if !for_us(&url) {
            self.outside(w, &p, a, &url);
            return NO;
        }
        if asked && keys.contains(NSEventModifierFlags::Command) && url.starts_with("http") && p.id != OWN_ID {
            post(if keys.contains(NSEventModifierFlags::Shift) { Ev::OpenTab(p.id, url) } else { Ev::OpenBack(p.id, url) });
            return NO;
        }
        if !main || target.is_none() {
            return YES;
        }
        if !p.ours.get() && !Self::may_enter(&p, a, &url) {
            return NO;
        }
        if !p.may_go(&url, asked, matches!(kind, WKNavigationType::LinkActivated | WKNavigationType::Other)) {
            return NO;
        }
        let how = unsafe { a.request().HTTPMethod() }.map_or("GET".into(), |m| m.to_string());
        p.form.asked(&url, &how);
        // Encryption first, unless a form is on its way: it cannot be sent twice.
        if p.id != OWN_ID && how == "GET" {
            // Not among the published methods. Without it a site that sends back and forth is stopped a little later.
            let sent = unsafe { a.respondsToSelector(sel!(_isRedirect)) && msg_send![a, _isRedirect] };
            match p.climb.way(&url, sent) {
                Way::Stay => {}
                Way::Up(u) => {
                    post(Ev::Climb(p.id, u));
                    return NO;
                }
                Way::Plain(u) => {
                    p.missing.replace(u.clone());
                    post(Ev::Plain(p.id, u));
                    return NO;
                }
            }
        }
        // The store only offers its extensions to Chrome.
        let shop = host_of(&url) == "chromewebstore.google.com";
        let own = shop.then(|| NSString::from_str(&format!("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{CHROME} Safari/537.36")));
        unsafe {
            if w.customUserAgent().is_some_and(|u| !u.is_empty()) != shop {
                w.setCustomUserAgent(own.as_deref());
            }
        }
        // A link from a website to a page of an extension, or back, needs the other setup.
        if *p.kind.borrow() != ext_of(&url) {
            let (p, u) = (Rc::downgrade(&p), url.clone());
            host::later(on_main(move || _ = p.upgrade().map(|p| p.go(&u))));
            return NO;
        }
        YES
    }

    fn new_window(&self, w: &WKWebView, c: &WKWebViewConfiguration, a: &WKNavigationAction, f: &WKWindowFeatures) -> Option<Retained<WKWebView>> {
        let p = self.page()?;
        // SAFETY: on the main thread.
        let (url, keys, size) = unsafe { (a.request().URL(), a.modifierFlags(), (f.width(), f.height())) };
        let url = url.and_then(|u| u.absoluteString()).map_or(String::new(), |u| u.to_string());
        if ADBLOCK.get() && crate::blocker::is_ad_page(&url, &p.url(), true) {
            p.stop();
            return None;
        }
        if !for_us(&url) {
            self.outside(w, &p, a, &url);
            return None;
        }
        if !Self::may_enter(&p, a, &url) || !url.is_empty() && !crate::store::may_open(&p.url(), &url) {
            return None;
        }
        // Windows with a specific size (such as Google sign-in) need `window.opener`, so they are real windows.
        let (Some(wide), Some(tall)) = size else {
            if !url.is_empty() {
                post(if keys.contains(NSEventModifierFlags::Command) { Ev::OpenBack(p.id, url) } else { Ev::OpenTab(p.id, url) });
            }
            return None;
        };
        let s = NSSize::new(wide.doubleValue().clamp(200.0, 2000.0), tall.doubleValue().clamp(150.0, 1400.0));
        let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Resizable | NSWindowStyleMask::Miniaturizable;
        // SAFETY: the designated initializer; `OWN` keeps the window alive.
        let win = unsafe {
            let win = NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm()), NSRect::new(NSPoint::ZERO, s), style, NSBackingStoreType::Buffered, false);
            win.setReleasedWhenClosed(false);
            win
        };
        let inner = Inner::new(&p.env, p.host, OWN_ID, p.keep, Some(c));
        inner.shown.set(true);
        let web = inner.web();
        web.setHidden(false);
        win.setContentView(Some(&web));
        win.setAppearance(web.appearance().as_deref());
        win.setTitle(&NSString::from_str(host_of(&url)));
        match w.window() {
            Some(over) => {
                let (o, me) = (over.frame(), win.frame().size);
                win.setFrameOrigin(NSPoint::new(o.origin.x + (o.size.width - me.width) / 2.0, o.origin.y + (o.size.height - me.height) / 2.0));
            }
            None => win.center(),
        }
        let gone = win.clone();
        let closed = RcBlock::new(move |_: std::ptr::NonNull<NSNotification>| {
            let gone = gone.clone();
            // Afterwards, because the window is still being closed.
            host::later(on_main(move || {
                let old = OWN.with_borrow_mut(|o| o.extract_if(.., |o| o.0 == gone).collect::<Vec<_>>());
                drop(old);
            }));
        });
        // SAFETY: the block has the declared shape; the observer goes with the window.
        unsafe {
            let o = NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(Some(NSWindowWillCloseNotification), Some(&win), None, &closed);
            std::mem::forget(o);
        }
        win.makeKeyAndOrderFront(None);
        OWN.with_borrow_mut(|o| o.push((win, inner)));
        Some(Retained::into_super(web))
    }
}

/// Version of Chrome named to its extension store.
pub const CHROME: &str = "150.0.0.0";

/// Something that is made on the main thread and also used there, only later.
fn on_main(f: impl FnOnce() + 'static) -> impl FnOnce() + Send + 'static {
    struct Same<T>(T);
    // SAFETY: `later` runs it on the main thread, where it was made.
    unsafe impl<T> Send for Same<T> {}
    impl<T: FnOnce()> Same<T> {
        fn run(self) {
            (self.0)()
        }
    }
    let f = Same(f);
    move || f.run()
}

// ---- what the shared code calls ----

impl View {
    pub fn new(b: Blank, env: &Env, id: u64) -> Res<Self> {
        let inner = Inner::new(env, b.host, id, b.keep, None);
        if b.keep != Keep::Nowhere && id != POP_ID {
            env.exts.opened(&inner);
        }
        let v = Self { inner, suspended: false };
        v.paper(LOOK.get().1);
        Ok(v)
    }
    pub fn web(&self) -> Retained<Web> {
        self.inner.web()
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
    /// Follow `WARN`, starting with the next page.
    pub fn warn(&self) {
        // SAFETY: on the main thread with a live object.
        unsafe { self.web().configuration().preferences().setFraudulentWebsiteWarningEnabled(WARN.get()) };
    }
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
        self.tell_translator();
    }
    fn tell_translator(&self) {
        let (tl, quick) = TR_CFG.with_borrow(|c| c.clone());
        if quick {
            self.inner.run(&translate_js(), true);
        }
        self.post_msg(&json!({ "__gennium_tr": true, "cmd": "config", "tl": crate::translate::valid_target(&tl), "quick": quick, "dark": LOOK.get().0 }).to_string());
    }
    /// Sites that support dark mode follow Gennium's theme.
    pub fn scheme(&self) {
        let name = unsafe { if LOOK.get().0 { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua } };
        self.web().setAppearance(NSAppearance::appearanceNamed(name).as_deref());
    }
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
        let f = |s: u32| (rgb >> s & 255) as f64 / 255.0;
        let w = self.web();
        // Until the first page, the web view is see-through. From then on the color around the page is that of the page itself:
        // it shows when scrolling past its end, and behind the scroll bar.
        let met = self.inner.met.get();
        let color = (!met).then(|| NSColor::colorWithSRGBRed_green_blue_alpha(f(16), f(8), f(0), 1.0));
        // SAFETY: on the main thread.
        unsafe {
            w.setUnderPageBackgroundColor(color.as_deref());
            let _: () = msg_send![&*w, setValue: &*NSNumber::new_bool(met), forKey: ns_string!("drawsBackground")];
        }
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
        ask(&self.web(), js, apart, then);
    }
    /// What the page shows now, as the text of a picture file and its type.
    pub fn picture(&self, then: impl FnOnce(Option<(String, &'static str)>) + 'static) {
        let then = Cell::new(Some(then));
        let done = RcBlock::new(move |i: *mut NSImage, _e: *mut NSError| {
            // SAFETY: null or alive for the length of this call; the dictionary has no entries.
            let file = unsafe { i.as_ref() }.and_then(|i| i.TIFFRepresentation()).and_then(|t| NSBitmapImageRep::imageRepWithData(&t)).and_then(|b| unsafe {
                b.representationUsingType_properties(NSBitmapImageFileType::JPEG, &NSDictionary::new())
            });
            if let Some(f) = then.take() {
                f(file.map(|d| (crate::crx::b64(&d.to_vec()), "image/jpeg")));
            }
        });
        // SAFETY: on the main thread with live objects.
        unsafe {
            let how = WKSnapshotConfiguration::new(mtm());
            let wide = self.web().bounds().size.width;
            // In points, not in the pixels of the screen: enough to read, and a fraction of the size.
            how.setSnapshotWidth(Some(&NSNumber::new_f64(wide.clamp(1.0, 1280.0))));
            self.web().takeSnapshotWithConfiguration_completionHandler(Some(&how), &done);
        }
    }
    pub fn back(&self) {
        self.inner.thaw();
        unsafe { self.web().goBack() };
    }
    pub fn forward(&self) {
        self.inner.thaw();
        unsafe { self.web().goForward() };
    }
    pub fn reload(&self) {
        let missing = self.inner.missing.borrow().clone();
        if !missing.is_empty() {
            self.go(&missing);
            return;
        }
        self.inner.thaw();
        unsafe { self.web().reload() };
    }
    /// When a form did not arrive: back to the page that sent it, which is still there behind the message. What the user
    /// filled in is kept. A page nobody touched had sent it by script, and does so again from the start.
    pub fn to_form(&self) -> bool {
        let (p, url) = (&self.inner, self.inner.url());
        if url.is_empty() || !p.form.lost(&p.missing.borrow()) {
            return false;
        }
        p.missing.take();
        p.thaw();
        let w = self.web();
        if p.touched.get().is_none() {
            unsafe { w.reload() };
            return true;
        }
        post(Ev::Loading(p.id));
        post(Ev::Source(p.id, url, true));
        if let Some(t) = unsafe { w.title() }.filter(|t| !t.is_empty()) {
            post(Ev::Title(p.id, t.to_string()));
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
        Some(u)
    }
    pub fn stop(&self) {
        self.inner.thaw();
        unsafe { self.web().stopLoading() };
    }
    pub fn bounds(&self, r: RECT) {
        let f = host::frame_of(&r);
        self.inner.frame.set(f);
        self.web().setFrame(f);
        crate::find::follow(&self.web());
    }
    pub fn moved(&self) {}
    pub fn focus(&self) {
        let w = self.web();
        if let Some(win) = w.window().filter(|_| !w.isHidden()) {
            win.makeFirstResponder(Some(&w));
        }
    }
    pub fn show(&mut self, on: bool) {
        let w = self.web();
        if on {
            self.suspended = false;
            self.inner.thaw();
            // Taken out of the window when it fell asleep, even if an extension has woken it since.
            if let Some((v, _)) = host::place(self.inner.host).filter(|_| unsafe { w.superview() }.is_none()) {
                v.addSubview(&w);
            }
            if self.inner.lost.take() {
                self.reload();
            } else if self.inner.missed.take() {
                // The theme, the translation settings, its sound, or its size changed while it slept.
                self.night();
                self.tell_translator();
                self.mute(self.inner.muted.get());
                self.zoom_to(self.inner.zoom.get());
            }
        }
        self.inner.shown.set(on);
        w.setHidden(!on);
        if on && !self.inner.held.borrow().is_empty() {
            // Afterwards, because a dialog may handle events of its own.
            let me = Rc::downgrade(&self.inner);
            host::later(on_main(move || {
                let Some(me) = me.upgrade() else { return };
                me.held.take().into_iter().for_each(|t| me.talk(t));
            }));
        }
        if on {
            self.inner.env.exts.active(self.inner.id);
        } else {
            crate::find::close(&w);
        }
    }
    /// Freeze the page's scripts and timers. Not while it uses the camera or microphone: that is a call.
    pub fn suspend(&mut self) {
        let w = self.web();
        // SAFETY: on the main thread.
        if unsafe { w.cameraCaptureState() != WKMediaCaptureState::None || w.microphoneCaptureState() != WKMediaCaptureState::None } {
            return;
        }
        // Sent before the page is frozen, so it still answers.
        self.inner.typed.set(true);
        let me = Rc::downgrade(&self.inner);
        ask(&w, TYPED_JS, true, move |r| {
            if let (Some(me), Some(typed)) = (me.upgrade(), r.as_bool()) {
                me.typed.set(typed);
            }
        });
        w.removeFromSuperview();
        freeze(&w, true);
        self.inner.frozen.set(true);
        self.suspended = true;
    }
    /// Whether the page is using the camera and the microphone. WebKit asks the user itself every time, and nothing is
    /// remembered. The answer is `Ev::Site`, as on Windows.
    pub fn permits(&self, id: u64, _origin: &str) {
        let w = self.web();
        let of = |s| if s == WKMediaCaptureState::None { May::Ask } else { May::Live };
        // SAFETY: on the main thread.
        post(Ev::Site(id, unsafe { vec![of(w.cameraCaptureState()), of(w.microphoneCaptureState())] }));
    }
    /// Take the camera (0) or the microphone (1) away from the page.
    pub fn revoke(&self, what: usize, _origin: &str) {
        let w = self.web();
        // SAFETY: on the main thread.
        unsafe {
            match what {
                0 => w.setCameraCaptureState_completionHandler(WKMediaCaptureState::None, None),
                _ => w.setMicrophoneCaptureState_completionHandler(WKMediaCaptureState::None, None),
            }
        }
    }
    /// Ads and trackers stopped on this page.
    pub fn stopped(&self) -> u64 {
        self.inner.stopped.get()
    }
    /// The number of this page in `Share::pages`: that of its process. 0: none.
    pub fn place(&self) -> u64 {
        let w = self.web();
        // Not among the published methods.
        if !w.class().responds_to(sel!(_webProcessIdentifier)) {
            return 0;
        }
        let pid: i32 = unsafe { msg_send![&*w, _webProcessIdentifier] };
        pid.max(0) as u64
    }
    /// An extension may have woken it.
    pub fn sync(&mut self) {
        self.suspended &= self.inner.frozen.get();
    }
    /// Something was typed here that would be lost with the page.
    pub fn typed(&self) -> bool {
        self.inner.typed.get() || self.inner.typed_below.get()
    }
    /// What brings this page back after its view is gone. None for the pages of extensions.
    pub fn keep(&self) -> Option<Kept> {
        if !self.inner.kind.borrow().is_empty() {
            return None;
        }
        let w = self.web();
        // SAFETY: on the main thread with live objects.
        unsafe { Some(Kept(w.interactionState()?, w.configuration().websiteDataStore())) }
    }
    /// Open the page that was kept, where the user left it.
    pub fn revive(&self, k: Kept) {
        self.inner.ours.set(true);
        // SAFETY: the state comes from another view of this program.
        unsafe { self.web().setInteractionState(Some(&k.0)) };
    }
    /// WebKit frees leftover script memory by itself.
    pub fn tidy(&self) {}
    pub fn mute(&self, on: bool) {
        self.inner.quiet(on);
    }
    pub fn downloads(&self) {}
    pub fn clear_data(&self) {
        // SAFETY: on the main thread with live objects.
        let s = unsafe { self.web().configuration().websiteDataStore() };
        empty(&s);
    }
    /// Ask where to save the page, as a web archive: one file with everything in it.
    pub fn save_page(&self) {
        let w = self.web();
        let title = unsafe { w.title() }.map_or(String::new(), |t| t.to_string());
        let name = if title.trim().is_empty() { host_of(&self.source()).to_string() } else { title };
        let start = free_place(&FOLDER.with_borrow(|f| crate::media::target_dir(f)), &format!("{name}.webarchive"));
        // After this event: the dialog handles events of its own.
        host::later(on_main(move || {
            let Ok(Some(to)) = crate::save_file_as(host::hwnd(host::MAIN), &start, true) else { return };
            let done = RcBlock::new(move |d: *mut NSData, _e: *mut NSError| {
                let ok = unsafe { d.as_ref() }.is_some_and(|d| std::fs::write(&to, d.to_vec()).is_ok());
                if !ok {
                    crate::app::fail("Berkas gagal ditulis");
                }
            });
            unsafe { w.createWebArchiveDataWithCompletionHandler(&done) };
        }));
    }
    pub fn print(&self) {
        let w = self.web();
        host::later(on_main(move || {
            let Some(win) = w.window() else { return };
            // SAFETY: on the main thread. The view needs a size, or the pages come out empty.
            unsafe {
                let op = w.printOperationWithPrintInfo(&NSPrintInfo::sharedPrintInfo());
                if let Some(v) = op.view() {
                    v.setFrame(w.bounds());
                }
                op.runOperationModalForWindow_delegate_didRunSelector_contextInfo(&win, None, None, std::ptr::null_mut());
            }
        }));
    }
    /// Match the loaded extensions with the list (id, folder, on, removed).
    /// One controller serves all stores here, so the extensions are there already.
    pub fn fill_jar(&self, _want: Vec<(String, PathBuf, bool)>, _gone: Vec<String>, _fresh: bool) {}
    pub fn sync_exts(&self, want: Vec<(String, PathBuf, bool, bool)>) {
        for (id, dir, on, gone) in want {
            // WebKit loads extensions anew every time, but only the first time is news to the user.
            let seen = dir.with_extension("ada");
            match (gone, on) {
                (true, _) => {
                    let _ = std::fs::remove_file(&seen);
                    self.inner.env.exts.unload(&id);
                    post(Ev::Ext(ExtEv::Gone(id)));
                }
                (_, false) => self.inner.env.exts.unload(&id),
                _ => self.inner.env.exts.load(&id, &dir, move |id, r| {
                    let new = !seen.exists();
                    if r.is_ok() && new {
                        let _ = std::fs::write(&seen, "");
                    }
                    post(Ev::Ext(ExtEv::Added(id, r.map(|_| new))));
                }),
            }
        }
    }
    /// Reload an extension whose folder content was just replaced. `quiet`: only report failures.
    pub fn reload_ext(&self, id: String, dir: &Path, on: bool, quiet: bool) {
        let e = &self.inner.env.exts;
        e.unload(&id);
        if on {
            e.load(&id, dir, move |id, r| {
                if !quiet || r.is_err() {
                    post(Ev::Ext(ExtEv::Reloaded(id, r)));
                }
            });
        } else if !quiet {
            post(Ev::Ext(ExtEv::Reloaded(id, Ok(()))));
        }
    }
    /// Put the block lists to work, or switch them off. They are made once for every version of the package.
    pub fn use_blocker(&self, _fresh: bool) {
        rescript();
        let env = self.inner.env.clone();
        if env.rules_asked.get() {
            return self.inner.block();
        }
        let (Some(home), Some(store)) = (crate::blocker::home(), env.rule_store.clone()) else { return };
        env.rules_asked.set(true);
        env.gate.close(crate::rules::LISTS.len());
        // The number at the end counts changes of `rules.rs`.
        let cap = std::fs::read_to_string(home.join("cap")).unwrap_or_default();
        let names = crate::rules::LISTS.map(|l| format!("gennium-{cap}-{l}-3"));
        // What older versions left behind; one list takes 50 MB.
        let keep = names.clone();
        let s2 = store.clone();
        let old = RcBlock::new(move |all: *mut NSArray<NSString>| {
            let Some(all) = (unsafe { all.as_ref() }) else { return };
            for n in all.iter().filter(|n| !keep.contains(&n.to_string())) {
                unsafe { s2.removeContentRuleListForIdentifier_completionHandler(Some(&n), Some(&RcBlock::new(|_e: *mut NSError| ()))) };
            }
        });
        // SAFETY: on the main thread with live objects.
        unsafe { store.getAvailableContentRuleListIdentifiers(Some(&old)) };
        for (which, name) in crate::rules::LISTS.into_iter().zip(names) {
            fetch_rules(&env, &store, home, which, &name);
        }
    }
    /// WebKit does not tell how much a page loads; `traffic` reads it from the system instead.
    pub fn count_traffic(&self) {}
    /// User script managers work through WebKit's own `userScripts`.
    pub fn arm_scripts(&self, _names: &[String]) {}
    /// Notifications of background workers do not exist in programs that embed WebKit.
    pub fn hear_workers(&self, _id: u64) {}
    pub fn forget_notes(&self, origin: &str) {
        NOTES.with_borrow_mut(|n| n.retain(|o| o != origin));
        rescript();
    }
    pub fn dress_tools(&self) {}
    pub fn measure(&self, _wait: u32) {}
    /// Move the page's video to a small always-on-top window, or bring it back.
    pub fn pip(&self, id: u64) {
        let done = RcBlock::new(move |r: *mut AnyObject, _e: *mut NSError| {
            let r = unsafe { r.as_ref() }.and_then(|r| r.downcast_ref::<NSString>()).map_or(String::new(), |s| s.to_string());
            post(Ev::Pip(id, r == "on", r == "off"));
        });
        // SAFETY: on the main thread with live objects.
        unsafe { self.web().callAsyncJavaScript_arguments_inFrame_inContentWorld_completionHandler(&NSString::from_str(PIP_JS), None, None, &world(), Some(&done)) };
    }
    /// Reader Mode: reduce the page to a clean article column, or restore it.
    pub fn reader(&self, dark: bool) {
        ask(&self.web(), &READER_JS.replace("__DARK__", if dark { "1" } else { "0" }), true, |_| ());
    }
    /// Ask whether this page is a long read that suits Reader Mode.
    pub fn ask_readable(&self, id: u64) {
        ask(&self.web(), READABLE_JS, true, move |r| post(Ev::Readable(id, r == true)));
    }
    /// Ask the page which videos and sounds it contains.
    pub fn ask_media(&self, id: u64) {
        ask(&self.web(), crate::media::PAGE_JS, true, move |r| post(Ev::MediaPage(id, r)));
    }
    /// Cookies this tab would send to `url`, as a `Cookie` header.
    pub fn cookies_for(&self, url: &str, done: impl FnOnce(String) + 'static) {
        let (host, path) = (host_of(url).split(':').next().unwrap_or("").to_ascii_lowercase(), url.splitn(4, '/').nth(3).map_or("/".into(), |p| format!("/{p}")));
        let (secure, done) = (url.starts_with("https:"), Cell::new(Some(done)));
        let got = RcBlock::new(move |l: std::ptr::NonNull<NSArray<NSHTTPCookie>>| {
            let fits = |c: &NSHTTPCookie| {
                let (d, p) = (c.domain().to_string().to_ascii_lowercase(), c.path().to_string());
                let site = match d.strip_prefix('.') {
                    Some(b) => host == b || host.ends_with(&d),
                    None => host == d,
                };
                site && (secure || !c.isSecure()) && (path == p || path.starts_with(&p) && (p.ends_with('/') || path[p.len()..].starts_with(['/', '?'])))
            };
            let all: Vec<String> = unsafe { l.as_ref() }.iter().filter(|c| fits(c)).map(|c| format!("{}={}", c.name(), c.value())).collect();
            if let Some(f) = done.take() {
                f(all.join("; "));
            }
        });
        // SAFETY: on the main thread with live objects.
        unsafe { self.web().configuration().websiteDataStore().httpCookieStore().getAllCookies(&got) };
    }
    pub fn zoom_now(&self) -> f64 {
        self.inner.zoom.get()
    }
    pub fn zoom(&self, step: f64) {
        self.zoom_to(if step == 0.0 { 1.0 } else { (self.zoom_now() + step).clamp(0.3, 4.0) });
    }
    pub fn zoom_to(&self, z: f64) {
        self.inner.scale(z);
    }
}

/// Stop everything on a page, or let it go on. The published way is only a wish: WebKit lowers the priority of a page
/// that is in no window, but its timers keep running. The method behind it really stops them.
fn freeze(w: &Web, on: bool) {
    let policy = if on { WKInactiveSchedulingPolicy::Suspend } else { WKInactiveSchedulingPolicy::None };
    // SAFETY: on the main thread; the methods are only called where they exist, with the block they expect.
    unsafe {
        w.configuration().preferences().setInactiveSchedulingPolicy(policy);
        if w.respondsToSelector(sel!(_suspendPage:)) && w.respondsToSelector(sel!(_resumePage:)) {
            let done = RcBlock::new(|_ok: Bool| ());
            let _: () = if on { msg_send![w, _suspendPage: &*done] } else { msg_send![w, _resumePage: &*done] };
        }
    }
}

/// Have WebKit load one of the block lists, or make it first. Every open page gets it when it is there.
fn fetch_rules(env: &Env, store: &Retained<WKContentRuleListStore>, home: &'static Path, which: &'static str, name: &str) {
    fn changed(env: &Env) {
        env.rules_now.set(env.rules_now.get() + 1);
        ALL.with_borrow(|a| a.iter().filter_map(Weak::upgrade).collect::<Vec<_>>()).iter().for_each(|i| i.block());
    }
    fn have(env: &Env, l: Retained<WKContentRuleList>) {
        env.rules.borrow_mut().push(l);
        changed(env);
    }
    let (env, s2, name) = (env.clone(), store.clone(), name.to_string());
    let title = NSString::from_str(&name);
    let found = RcBlock::new(move |l: *mut WKContentRuleList, _e: *mut NSError| {
        let env = env.clone();
        if let Some(l) = unsafe { Retained::retain(l) } {
            have(&env, l);
            return env.gate.ready();
        }
        // Not compiled yet.
        if which != crate::rules::LISTS[0] {
            return make_rules(&s2, home, which, &name, move |l| {
                l.into_iter().for_each(|l| have(&env, l));
                env.gate.ready();
            });
        }
        let (store, name, short) = (s2.clone(), name.clone(), name.replace(which, crate::rules::FIRST));
        make_rules(&s2, home, crate::rules::FIRST, &short.clone(), move |l| {
            env.stand_in.replace(l);
            changed(&env);
            env.gate.ready();
            let s2 = store.clone();
            make_rules(&store, home, which, &name, move |l| {
                let Some(l) = l else { return };
                if env.stand_in.take().is_some() {
                    unsafe { s2.removeContentRuleListForIdentifier_completionHandler(Some(&NSString::from_str(&short)), Some(&RcBlock::new(|_e: *mut NSError| ()))) };
                }
                have(&env, l);
            });
        });
    });
    // SAFETY: on the main thread with live objects.
    unsafe { store.lookUpContentRuleListForIdentifier_completionHandler(Some(&title), Some(&found)) };
}

/// Compile a list and keep it under this name.
fn make_rules(store: &Retained<WKContentRuleListStore>, home: &'static Path, which: &'static str, name: &str, then: impl FnOnce(Option<Retained<WKContentRuleList>>) + 'static) {
    let (store, title, then) = (store.clone(), NSString::from_str(name), Cell::new(Some(then)));
    let made = RcBlock::new(move |l: *mut WKContentRuleList, e: *mut NSError| {
        let l = unsafe { Retained::retain(l) };
        if l.is_none() {
            eprintln!("Gennium: {}", unsafe { e.as_ref() }.map_or(String::new(), |e| e.to_string()));
        }
        if let Some(f) = then.take() {
            f(l);
        }
    });
    let compile = on_text(move |text| {
        // SAFETY: on the main thread with live objects.
        unsafe { store.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(Some(&title), Some(&NSString::from_str(&text)), Some(&made)) };
    });
    std::thread::spawn(move || {
        // Without a text the compiler only reports the mistake, and the pages stop waiting.
        let text = crate::rules::convert(home, which).unwrap_or_default();
        host::later(move || compile(text));
    });
}

fn on_text(f: impl FnOnce(String) + 'static) -> impl FnOnce(String) + Send + 'static {
    struct Same<T>(T);
    // SAFETY: made on the main thread, and `later` runs it there.
    unsafe impl<T> Send for Same<T> {}
    impl<T: FnOnce(String)> Same<T> {
        fn run(self, s: String) {
            (self.0)(s)
        }
    }
    let f = Same(f);
    move |s| f.run(s)
}

impl Drop for View {
    fn drop(&mut self) {
        let id = self.inner.id;
        // Closing a tab ends its downloads, as the question before it says.
        let mine: Vec<_> = LOADS.with_borrow(|l| l.iter().filter(|l| l.tab == id && l.end.get().is_none()).cloned().collect());
        mine.iter().for_each(|l| _ = unsafe { l.Cancel() });
        LOADS.with_borrow_mut(|l| l.retain(|l| l.tab != id));
        crate::find::close(&self.web());
        self.inner.env.exts.closed(id);
    }
}

/// The version of WebKit.
pub fn version() -> &'static str {
    static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let b = NSBundle::bundleWithIdentifier(ns_string!("com.apple.WebKit"));
        let v = b.and_then(|b| b.objectForInfoDictionaryKey(ns_string!("CFBundleVersion")));
        v.and_then(|v| v.downcast::<NSString>().ok()).map_or(String::new(), |v| v.to_string())
    })
}

/// Normal and private windows do not share an engine here.
pub fn running(_dir: &Path) -> bool {
    false
}

pub fn wait_exit(_pid: u32, _ms: u32) {}

// ---- memory ----

unsafe extern "C" {
    fn proc_listallpids(to: *mut c_void, size: i32) -> i32;
    fn proc_name(pid: i32, to: *mut c_void, size: u32) -> i32;
    fn proc_pid_rusage(pid: i32, flavor: i32, to: *mut c_void) -> i32;
    fn responsibility_get_pid_responsible_for_pid(pid: i32) -> i32;
}

/// The memory of a process, as Activity Monitor shows it.
fn footprint(pid: i32) -> Option<u64> {
    // `rusage_info_v2`: an id of 16 bytes, then numbers of which the eighth is the footprint.
    let mut b = [0u64; 40];
    // SAFETY: larger than the structure asked for.
    (unsafe { proc_pid_rusage(pid, 2, b.as_mut_ptr() as _) } == 0).then_some(b[2 + 7])
}

/// The processes WebKit started for Gennium: number and name.
fn helpers() -> Vec<(i32, String)> {
    let me = std::process::id() as i32;
    let mut pids = vec![0i32; 8192];
    // SAFETY: the sizes are those of the buffers.
    unsafe {
        let n = proc_listallpids(pids.as_mut_ptr() as _, pids.len() as i32 * 4).max(0) as usize;
        pids.truncate(n);
        pids.into_iter()
            .filter(|p| *p > 0 && *p != me)
            .filter_map(|pid| {
                let mut b = [0u8; 128];
                let k = proc_name(pid, b.as_mut_ptr() as _, 128).max(0) as usize;
                let name = String::from_utf8_lossy(&b[..k]);
                (name.starts_with("com.apple.WebKit") && responsibility_get_pid_responsible_for_pid(pid) == me).then(|| (pid, name.into_owned()))
            })
            .collect()
    }
}

/// WebKit tells the process of a page at once; see `View::place`.
pub fn trace(_env: Option<&Env>) {}
pub fn changed() -> bool {
    false
}

/// Memory of Gennium itself, and then of each process WebKit started for it.
pub fn memory_report(env: Option<&Env>) -> Vec<Share> {
    let mut out = vec![Share { bytes: footprint(std::process::id() as i32).unwrap_or(0), pages: vec![] }];
    if env.is_some() {
        out.extend(helpers().into_iter().filter_map(|(pid, _)| Some(Share { bytes: footprint(pid)?, pages: vec![pid as u64] })));
    }
    out
}

// ---- traffic and electricity ----

/// Electricity a process has used on the processor, in billionths of a joule, as macOS measures it.
fn energy(pid: i32) -> Option<u64> {
    // `rusage_info_v6`: an id of 16 bytes, then numbers of which the forty-first is `ri_energy_nj`.
    let mut b = [0u64; 64];
    // SAFETY: larger than the structure asked for.
    (unsafe { proc_pid_rusage(pid, 6, b.as_mut_ptr() as _) } == 0).then_some(b[2 + 40])
}

/// The connections in a table of `nettop`, each with the bytes it has received and sent. Those inside this Mac are left
/// out, such as the ones between WebKit and the proxy for encrypted DNS.
fn connections(table: &str) -> HashMap<String, u64> {
    table
        .lines()
        .filter_map(|l| {
            let mut p = l.split(',');
            let (name, got, sent) = (p.next()?, p.next()?, p.next()?);
            let far = name.split_once("<->")?.1;
            (!["127.", "::1.", "localhost"].iter().any(|h| far.starts_with(h))).then(|| Some((name.to_string(), got.parse::<u64>().ok()? + sent.parse::<u64>().ok()?)))?
        })
        .collect()
}

/// Bytes that Gennium and WebKit moved over the network, and joules their processes used, since Gennium started.
/// Only `nettop` of macOS sees all connections of WebKit, so it is asked for one short look now and then, on another
/// thread: often while pages load (`soon`), hardly ever while nothing moves. What it sees counts at the next call.
pub fn traffic(env: Option<&Env>, soon: bool) -> (u64, f64) {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    static BYTES: AtomicU64 = AtomicU64::new(0);
    static BUSY: AtomicBool = AtomicBool::new(false);
    /// Seconds until the next look.
    static PAUSE: AtomicU64 = AtomicU64::new(0);
    static OPEN: std::sync::Mutex<Option<HashMap<String, u64>>> = std::sync::Mutex::new(None);
    #[derive(Default)]
    struct Count { used: HashMap<i32, u64>, nano: u64, looked: Option<std::time::Instant> }
    thread_local!(static COUNT: RefCell<Count> = RefCell::default());
    let mut pids = vec![(std::process::id() as i32, String::new())];
    if env.is_some() {
        pids.extend(helpers());
    }
    COUNT.with_borrow_mut(|c| {
        let used: HashMap<i32, u64> = pids.iter().filter_map(|p| Some((p.0, energy(p.0)?))).collect();
        c.nano += used.iter().map(|(p, e)| e.saturating_sub(c.used.get(p).copied().unwrap_or(0))).sum::<u64>();
        c.used = used;
        let due = soon || c.looked.is_none_or(|t| t.elapsed().as_secs() >= PAUSE.load(Relaxed));
        if env.is_some() && due && !BUSY.swap(true, Relaxed) {
            c.looked = Some(std::time::Instant::now());
            let who: Vec<String> = pids.iter().filter(|p| p.1.is_empty() || p.1.contains("Networking")).flat_map(|p| ["-p".into(), p.0.to_string()]).collect();
            std::thread::spawn(move || {
                let r = std::process::Command::new("/usr/bin/nettop").args(["-n", "-x", "-L", "1", "-s", "1", "-J", "bytes_in,bytes_out"]).args(who).stdin(std::process::Stdio::null()).output();
                if let (Ok(r), Ok(mut open)) = (r, OPEN.lock()) {
                    let now = connections(&String::from_utf8_lossy(&r.stdout));
                    let old = open.get_or_insert_default();
                    let new: u64 = now.iter().map(|(k, b)| b.saturating_sub(old.get(k).copied().unwrap_or(0))).sum();
                    BYTES.fetch_add(new, Relaxed);
                    PAUSE.store(if new > 20_000 { 8 } else { (PAUSE.load(Relaxed) * 2).clamp(8, 60) }, Relaxed);
                    *old = now;
                }
                BUSY.store(false, Relaxed);
            });
        }
        (BYTES.load(Relaxed), c.nano as f64 / 1e9)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memori_sendiri() {
        let m = footprint(std::process::id() as i32).unwrap();
        assert!(m > 1 << 20 && m < 4 << 30, "{m}");
    }

    #[test]
    fn lalu_lintas_dan_listrik() {
        let c = connections(
            ",bytes_in,bytes_out,\ncom.apple.WebKi.1038,2698624,528825,\ntcp4 192.0.2.7:50001<->198.51.100.9:443,1039026,26261,\n\
             quic6 2001:db8::7.50002<->2001:db8::9.443,226759,12258,\ntcp4 127.0.0.1:60001<->127.0.0.1:8953,900,900,\ntcp6 ::1.60002<->::1.8953,900,900,\nrusak<->x,,\n",
        );
        assert!(c.len() == 2 && c.values().sum::<u64>() == 1_039_026 + 26_261 + 226_759 + 12_258, "{c:?}");
        // Without web engine nobody is asked about connections, but the processor has worked for this test.
        // A virtual Mac, such as those of GitHub, has no meter: there it stays at zero.
        let vm = std::process::Command::new("/usr/sbin/sysctl").args(["-n", "kern.hv_vmm_present"]).output().unwrap().stdout == b"1\n";
        let (bytes, joules) = traffic(None, true);
        assert!(bytes == 0 && (joules > 0.0 || vm) && joules < 10_000.0, "{bytes} {joules}");
    }

    #[test]
    fn galat_halaman() {
        assert!(why_failed(-1003).unwrap().0.contains("tidak ditemukan") && why_failed(-1202).unwrap().0.contains("tidak aman"));
        assert!(why_failed(-1009).is_some() && why_failed(-999).is_none() && why_failed(0).is_none() && why_failed(102).is_none());
    }
}
