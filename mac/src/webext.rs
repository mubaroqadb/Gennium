//! Extensions, run by WebKit itself. What the engine needs to know about Gennium's tabs is told here; the list of
//! extensions, their installation, and their buttons belong to the shared code.
use crate::app::{post, Ev};
use crate::engine::{file_url, uuid_of, Inner, EXT};
use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadOnly, Message};
use objc2_app_kit::NSPopoverBehavior;
use objc2_foundation::*;
use objc2_web_kit::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use std::rc::{Rc, Weak};
use windows::core::Error;
use windows::host::{self, mtm};
use windows::Win32::Foundation::{HWND, RECT};

type Tab = ProtocolObject<dyn WKWebExtensionTab>;
type Window = ProtocolObject<dyn WKWebExtensionWindow>;
type Done = DynBlock<dyn Fn(*mut NSError)>;
/// What an extension that asked for a new tab wants to be told.
type Opened = RcBlock<dyn Fn(*mut Tab, *mut NSError)>;

struct State {
    ctrl: Retained<WKWebExtensionController>,
    /// The controller only holds its delegate weakly.
    hear: RefCell<Option<Retained<Hear>>>,
    window: RefCell<Option<Retained<Win>>>,
    known: RefCell<HashMap<String, Retained<WKWebExtensionContext>>>,
    /// Being read right now, each under a number of its own: one that was unloaded meanwhile must not start.
    coming: RefCell<HashMap<String, u64>>,
    count: Cell<u64>,
    tabs: RefCell<Vec<Retained<One>>>,
    active: Cell<u64>,
    /// Extensions that asked for a new tab and wait to hear which one it became.
    asked: RefCell<Vec<Opened>>,
    /// Pages of extensions that were opened before their extension was there.
    waiting: RefCell<Vec<(String, Weak<Inner>, String)>>,
    /// Pages an extension offers to websites: files, and the sites they are for.
    offers: RefCell<HashMap<String, Vec<Offer>>>,
    /// The button that was pressed: its popup opens there.
    anchor: Cell<(HWND, RECT)>,
}

/// One entry of `web_accessible_resources`.
type Offer = (Vec<String>, Vec<Retained<WKWebExtensionMatchPattern>>);

fn offered(dir: &Path) -> Vec<Offer> {
    let m: serde_json::Value = std::fs::read(dir.join("manifest.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let list = |v: &serde_json::Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect() };
    // SAFETY: on the main thread.
    let site = |s: String| unsafe { WKWebExtensionMatchPattern::initWithString_error(WKWebExtensionMatchPattern::alloc(mtm()), &NSString::from_str(&s)).ok() };
    let all = m["web_accessible_resources"].as_array().into_iter().flatten();
    all.map(|e| (list(&e["resources"]), list(&e["matches"]).into_iter().filter_map(site).collect())).collect()
}

pub struct Exts(Rc<State>);

impl Exts {
    pub fn new(dir: &Path, store: &WKWebsiteDataStore) -> Self {
        // SAFETY: on the main thread with live objects.
        unsafe {
            thread_local!(static ONCE: Cell<bool> = const { Cell::new(false) });
            if !ONCE.replace(true) {
                WKWebExtensionMatchPattern::registerCustomURLScheme(ns_string!("chrome-extension"), mtm());
            }
            let how = WKWebExtensionControllerConfiguration::configurationWithIdentifier(&uuid_of(dir, "ekstensi"), mtm());
            how.setDefaultWebsiteDataStore(Some(store));
            let ctrl = WKWebExtensionController::initWithConfiguration(WKWebExtensionController::alloc(mtm()), &how);
            let s = Rc::new(State {
                ctrl, hear: Default::default(), window: Default::default(), known: Default::default(), coming: Default::default(), count: Default::default(), tabs: Default::default(),
                active: Cell::new(0), asked: Default::default(), waiting: Default::default(), offers: Default::default(), anchor: Cell::new((HWND::default(), RECT::default())),
            });
            let hear = Hear::new(Rc::downgrade(&s));
            let window = Win::new(Rc::downgrade(&s));
            s.ctrl.setDelegate(Some(ProtocolObject::from_ref(&*hear)));
            s.ctrl.didOpenWindow(ProtocolObject::from_ref(&*window));
            s.ctrl.didFocusWindow(Some(ProtocolObject::from_ref(&*window)));
            s.hear.replace(Some(hear));
            s.window.replace(Some(window));
            Self(s)
        }
    }

    /// Pages made with this configuration can be reached by extensions.
    pub fn attach(&self, c: &WKWebViewConfiguration) {
        unsafe { c.setWebExtensionController(Some(&self.0.ctrl)) };
    }

    /// The configuration for the extension's own pages.
    pub fn setup(&self, id: &str) -> Option<Retained<WKWebViewConfiguration>> {
        self.0.known.borrow().get(id).and_then(|c| unsafe { c.webViewConfiguration() })
    }

    /// True when the extension is loaded. Otherwise the page opens as soon as it is.
    pub fn ready(&self, id: &str, page: Weak<Inner>, url: &str) -> bool {
        let there = self.0.known.borrow().contains_key(id);
        if !there {
            self.0.waiting.borrow_mut().push((id.into(), page, url.into()));
        }
        there
    }

    /// This page of an extension may be opened by the page at `from`.
    pub fn offers(&self, url: &str, from: &str) -> bool {
        let Some((id, path)) = url.strip_prefix(EXT).and_then(|r| r.split_once('/')) else { return false };
        let path = path.split(['?', '#']).next().unwrap_or("");
        let Some(from) = NSURL::URLWithString(&NSString::from_str(from)) else { return false };
        let all = self.0.offers.borrow();
        // SAFETY: on the main thread with live objects.
        all.get(id).into_iter().flatten().any(|(files, sites)| files.iter().any(|f| crate::crx::fits(f, path)) && sites.iter().any(|s| unsafe { s.matchesURL(Some(&from)) }))
    }

    pub fn load(&self, id: &str, dir: &Path, then: impl FnOnce(String, windows::core::Result<()>) + 'static) {
        if self.0.known.borrow().contains_key(id) || self.0.coming.borrow().contains_key(id) {
            return;
        }
        let number = self.0.count.get() + 1;
        self.0.count.set(number);
        self.0.coming.borrow_mut().insert(id.into(), number);
        self.0.offers.borrow_mut().insert(id.into(), offered(dir));
        let (me, id, then) = (Rc::downgrade(&self.0), id.to_string(), Cell::new(Some(then)));
        let made = RcBlock::new(move |x: *mut WKWebExtension, e: *mut NSError| {
            let Some(me) = me.upgrade() else { return };
            if me.coming.borrow().get(&id) != Some(&number) {
                return;
            }
            me.coming.borrow_mut().remove(&id);
            // SAFETY: null or alive for the length of this call.
            let r = match unsafe { x.as_ref() } {
                Some(x) => me.start(&id, x),
                None => Err(Error::new(unsafe { e.as_ref() }.map_or(String::new(), |e| e.localizedDescription().to_string()))),
            };
            let ok = r.is_ok();
            if let Some(f) = then.take() {
                f(id.clone(), r);
            }
            if ok {
                let open: Vec<_> = me.waiting.borrow_mut().extract_if(.., |w| w.0 == id).collect();
                open.iter().filter_map(|w| Some((w.1.upgrade()?, &w.2))).for_each(|(p, u)| _ = p.go(u));
            }
        });
        // SAFETY: on the main thread.
        unsafe { WKWebExtension::extensionWithResourceBaseURL_completionHandler(&file_url(dir), &made, mtm()) };
    }

    /// What WebKit has to say about every extension, for a script; see `uji.rs`.
    #[cfg(feature = "uji")]
    pub fn report(&self) {
        for (id, c) in self.0.known.borrow().iter() {
            // SAFETY: on the main thread with live objects.
            unsafe {
                let e: Vec<String> = c.errors().iter().chain(c.webExtension().errors().iter()).map(|e| e.localizedDescription().to_string()).collect();
                eprintln!("ekstensi {id}: {} {e:?}", c.webExtension().displayName().map_or(String::new(), |n| n.to_string()));
                let id = id.clone();
                c.loadBackgroundContentWithCompletionHandler(&RcBlock::new(move |e: *mut NSError| eprintln!("latar {id}: {}", e.as_ref().map_or("jalan".into(), |e| e.localizedDescription().to_string()))));
            }
        }
    }

    pub fn unload(&self, id: &str) {
        self.0.coming.borrow_mut().remove(id);
        if let Some(c) = self.0.known.borrow_mut().remove(id) {
            let _ = unsafe { self.0.ctrl.unloadExtensionContext_error(&c) };
        }
    }

    /// Press the button of an extension that sits at `r` in the window `h`.
    pub fn press(&self, id: &str, h: HWND, r: RECT) {
        let Some(c) = self.0.known.borrow().get(id).cloned() else { return };
        self.0.anchor.set((h, r));
        let t = self.0.tab(self.0.active.get());
        let t = t.as_ref().map(|t| ProtocolObject::from_ref(&**t));
        // SAFETY: on the main thread with live objects.
        unsafe {
            if let Some(t) = t {
                c.userGesturePerformedInTab(t); // what `activeTab` waits for
            }
            c.performActionForTab(t);
        }
    }

    // ---- news about tabs ----

    pub fn opened(&self, page: &Rc<Inner>) {
        let t = One::new(page.id, Rc::downgrade(page), Rc::downgrade(&self.0));
        self.0.tabs.borrow_mut().push(t.clone());
        unsafe { self.0.ctrl.didOpenTab(ProtocolObject::from_ref(&*t)) };
        let first = (!self.0.asked.borrow().is_empty()).then(|| self.0.asked.borrow_mut().remove(0));
        if let Some(f) = first {
            let t: &Tab = ProtocolObject::from_ref(&*t);
            f.call((t as *const Tab as *mut Tab, std::ptr::null_mut()));
        }
    }

    pub fn closed(&self, id: u64) {
        let t = self.0.tab(id);
        self.0.tabs.borrow_mut().retain(|t| t.ivars().id != id);
        if let Some(t) = t {
            unsafe { self.0.ctrl.didCloseTab_windowIsClosing(ProtocolObject::from_ref(&*t), false) };
        }
    }

    pub fn active(&self, id: u64) {
        let old = self.0.tab(self.0.active.replace(id));
        if let Some(t) = self.0.tab(id) {
            let old = old.as_ref().filter(|o| o.ivars().id != id).map(|o| ProtocolObject::from_ref(&**o));
            unsafe { self.0.ctrl.didActivateTab_previousActiveTab(ProtocolObject::from_ref(&*t), old) };
        }
    }

    /// Title, address, or loading changed.
    pub fn touched(&self, id: u64) {
        if let Some(t) = self.0.tab(id) {
            let what = WKWebExtensionTabChangedProperties::Title | WKWebExtensionTabChangedProperties::URL | WKWebExtensionTabChangedProperties::Loading;
            unsafe { self.0.ctrl.didChangeTabProperties_forTab(what, ProtocolObject::from_ref(&*t)) };
        }
    }
}

impl State {
    fn tab(&self, id: u64) -> Option<Retained<One>> {
        self.tabs.borrow().iter().find(|t| t.ivars().id == id).cloned()
    }

    fn start(&self, id: &str, x: &WKWebExtension) -> windows::core::Result<()> {
        let yes = WKWebExtensionContextPermissionStatus::GrantedExplicitly;
        // SAFETY: on the main thread with live objects.
        unsafe {
            let c = WKWebExtensionContext::contextForExtension(x);
            c.setUniqueIdentifier(&NSString::from_str(id));
            if let Some(u) = NSURL::URLWithString(&NSString::from_str(&format!("{EXT}{id}/"))) {
                c.setBaseURL(&u);
            }
            c.setInspectable(true);
            // The user has agreed to these in the question before the installation.
            for p in x.requestedPermissions() {
                c.setPermissionStatus_forPermission(yes, &p);
            }
            // How `mac/ekstensi.js` asks whether the computer is idle. Nothing else answers, so it opens no other door.
            // `requestedPermissions` leaves out what WebKit does not know, such as this one.
            let asked = x.manifest().objectForKey(ns_string!("permissions")).and_then(|l| l.downcast::<NSArray>().ok());
            let idle = asked.is_some_and(|l| l.iter().any(|p| p.downcast_ref::<NSString>().is_some_and(|p| p.to_string() == "idle")));
            if let Some(p) = WKWebExtensionPermissionNativeMessaging.filter(|_| idle) {
                c.setPermissionStatus_forPermission(yes, p);
            }
            for p in x.allRequestedMatchPatterns() {
                c.setPermissionStatus_forMatchPattern(yes, &p);
            }
            self.ctrl.loadExtensionContext_error(&c).map_err(|e| Error::new(e.localizedDescription().to_string()))?;
            self.known.borrow_mut().insert(id.into(), c);
        }
        Ok(())
    }
}

// ---- one tab ----

pub struct Facts {
    id: u64,
    page: Weak<Inner>,
    state: Weak<State>,
}

define_class!(
    // SAFETY: a plain object on the main thread that answers questions about a tab.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumTab"]
    #[ivars = Facts]
    struct One;

    unsafe impl NSObjectProtocol for One {}

    unsafe impl WKWebExtensionTab for One {
        #[unsafe(method_id(windowForWebExtensionContext:))]
        fn window(&self, _c: &WKWebExtensionContext) -> Option<Retained<Window>> {
            self.ivars().state.upgrade().and_then(|s| s.window.borrow().clone()).map(ProtocolObject::from_retained)
        }
        #[unsafe(method(indexInWindowForWebExtensionContext:))]
        fn index(&self, _c: &WKWebExtensionContext) -> usize {
            self.ivars().state.upgrade().and_then(|s| s.tabs.borrow().iter().position(|t| t.ivars().id == self.ivars().id)).unwrap_or(0)
        }
        #[unsafe(method_id(webViewForWebExtensionContext:))]
        fn web(&self, _c: &WKWebExtensionContext) -> Option<Retained<WKWebView>> {
            self.ivars().page.upgrade().map(|p| Retained::into_super(p.web()))
        }
        #[unsafe(method(isSelectedForWebExtensionContext:))]
        fn selected(&self, _c: &WKWebExtensionContext) -> bool {
            self.ivars().state.upgrade().is_some_and(|s| s.active.get() == self.ivars().id)
        }
        #[unsafe(method(activateForWebExtensionContext:completionHandler:))]
        fn activate(&self, _c: &WKWebExtensionContext, done: &Done) {
            post(Ev::Front(self.ivars().id));
            done.call((std::ptr::null_mut(),));
        }
        #[unsafe(method(closeForWebExtensionContext:completionHandler:))]
        fn close(&self, _c: &WKWebExtensionContext, done: &Done) {
            post(Ev::CloseTab(self.ivars().id));
            done.call((std::ptr::null_mut(),));
        }
        // By default WebKit tells the web view itself, which must not happen while the tab sleeps.
        #[unsafe(method(loadURL:forWebExtensionContext:completionHandler:))]
        fn load(&self, u: &NSURL, _c: &WKWebExtensionContext, done: &Done) {
            self.wake(done, |p| _ = p.go(&u.absoluteString().map_or(String::new(), |u| u.to_string())));
        }
        #[unsafe(method(reloadFromOrigin:forWebExtensionContext:completionHandler:))]
        fn reload(&self, whole: bool, _c: &WKWebExtensionContext, done: &Done) {
            self.wake(done, |p| unsafe { _ = if whole { p.web().reloadFromOrigin() } else { p.web().reload() } });
        }
        #[unsafe(method(goBackForWebExtensionContext:completionHandler:))]
        fn back(&self, _c: &WKWebExtensionContext, done: &Done) {
            self.wake(done, |p| _ = unsafe { p.web().goBack() });
        }
        #[unsafe(method(goForwardForWebExtensionContext:completionHandler:))]
        fn forward(&self, _c: &WKWebExtensionContext, done: &Done) {
            self.wake(done, |p| _ = unsafe { p.web().goForward() });
        }
        #[unsafe(method(setZoomFactor:forWebExtensionContext:completionHandler:))]
        fn zoom(&self, z: f64, _c: &WKWebExtensionContext, done: &Done) {
            if let Some(p) = self.ivars().page.upgrade() {
                p.scale(z);
            }
            done.call((std::ptr::null_mut(),));
        }
        // Clicking the button of an extension lets it work with this page.
        #[unsafe(method(shouldGrantPermissionsOnUserGestureForWebExtensionContext:))]
        fn grants(&self, _c: &WKWebExtensionContext) -> bool {
            true
        }
    }
);

impl One {
    fn wake(&self, done: &Done, act: impl FnOnce(&Inner)) {
        if let Some(p) = self.ivars().page.upgrade() {
            p.thaw();
            act(&p);
        }
        done.call((std::ptr::null_mut(),));
    }
    fn new(id: u64, page: Weak<Inner>, state: Weak<State>) -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(Facts { id, page, state });
        // SAFETY: NSObject's initializer.
        unsafe { msg_send![super(this), init] }
    }
}

// ---- the window ----

define_class!(
    // SAFETY: a plain object on the main thread that answers questions about the window.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumTabWindow"]
    #[ivars = Weak<State>]
    struct Win;

    unsafe impl NSObjectProtocol for Win {}

    unsafe impl WKWebExtensionWindow for Win {
        #[unsafe(method_id(tabsForWebExtensionContext:))]
        fn tabs(&self, _c: &WKWebExtensionContext) -> Retained<NSArray<Tab>> {
            let all: Vec<Retained<Tab>> = self.ivars().upgrade().map(|s| s.tabs.borrow().iter().cloned().map(ProtocolObject::from_retained).collect()).unwrap_or_default();
            NSArray::from_retained_slice(&all)
        }
        #[unsafe(method_id(activeTabForWebExtensionContext:))]
        fn active(&self, _c: &WKWebExtensionContext) -> Option<Retained<Tab>> {
            self.ivars().upgrade().and_then(|s| s.tab(s.active.get())).map(ProtocolObject::from_retained)
        }
        #[unsafe(method(windowTypeForWebExtensionContext:))]
        fn kind(&self, _c: &WKWebExtensionContext) -> WKWebExtensionWindowType {
            WKWebExtensionWindowType::Normal
        }
        #[unsafe(method(windowStateForWebExtensionContext:))]
        fn state(&self, _c: &WKWebExtensionContext) -> WKWebExtensionWindowState {
            if host::is_full() { WKWebExtensionWindowState::Fullscreen } else { WKWebExtensionWindowState::Normal }
        }
        #[unsafe(method(isPrivateForWebExtensionContext:))]
        fn private(&self, _c: &WKWebExtensionContext) -> bool {
            false
        }
        #[unsafe(method(frameForWebExtensionContext:))]
        fn frame(&self, _c: &WKWebExtensionContext) -> NSRect {
            host::place(host::hwnd(host::MAIN)).map_or(NSRect::ZERO, |p| p.1.frame())
        }
        #[unsafe(method(screenFrameForWebExtensionContext:))]
        fn screen(&self, _c: &WKWebExtensionContext) -> NSRect {
            host::place(host::hwnd(host::MAIN)).and_then(|p| p.1.screen()).map_or(NSRect::ZERO, |s| s.frame())
        }
    }
);

impl Win {
    fn new(s: Weak<State>) -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(s);
        // SAFETY: NSObject's initializer.
        unsafe { msg_send![super(this), init] }
    }
}

// ---- requests of extensions ----

define_class!(
    // SAFETY: a plain object on the main thread that WebKit asks on behalf of extensions.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumExtensions"]
    #[ivars = Weak<State>]
    struct Hear;

    unsafe impl NSObjectProtocol for Hear {}

    unsafe impl WKWebExtensionControllerDelegate for Hear {
        #[unsafe(method_id(webExtensionController:openWindowsForExtensionContext:))]
        fn windows(&self, _w: &WKWebExtensionController, _c: &WKWebExtensionContext) -> Retained<NSArray<Window>> {
            NSArray::from_retained_slice(&self.window().into_iter().collect::<Vec<_>>())
        }
        #[unsafe(method_id(webExtensionController:focusedWindowForExtensionContext:))]
        fn focused(&self, _w: &WKWebExtensionController, _c: &WKWebExtensionContext) -> Option<Retained<Window>> {
            self.window()
        }
        #[unsafe(method(webExtensionController:openNewTabUsingConfiguration:forExtensionContext:completionHandler:))]
        fn new_tab(&self, _w: &WKWebExtensionController, how: &WKWebExtensionTabConfiguration, _c: &WKWebExtensionContext, done: &DynBlock<dyn Fn(*mut Tab, *mut NSError)>) {
            // SAFETY: on the main thread.
            let (url, front) = unsafe { (how.url(), how.shouldBeActive()) };
            let from = self.ivars().upgrade().map_or(0, |s| s.active.get());
            match url.and_then(|u| u.absoluteString()).map(|u| u.to_string()) {
                // The tab in front is not the one that asks, so what it may open does not count.
                Some(u) if !crate::store::may_open("", &u) => {
                    let e = unsafe { NSError::errorWithDomain_code_userInfo(ns_string!("Gennium"), 1, None) };
                    done.call((std::ptr::null_mut(), Retained::as_ptr(&e) as *mut _));
                }
                Some(u) => {
                    if let Some(s) = self.ivars().upgrade() {
                        s.asked.borrow_mut().push(done.copy());
                    }
                    post(if front { Ev::OpenTab(from, u) } else { Ev::OpenBack(from, u) });
                }
                None => {
                    post(Ev::Cmd(crate::app::Cmd::NewTab));
                    done.call((std::ptr::null_mut(), std::ptr::null_mut()));
                }
            }
        }
        #[unsafe(method(webExtensionController:openOptionsPageForExtensionContext:completionHandler:))]
        fn options(&self, _w: &WKWebExtensionController, c: &WKWebExtensionContext, done: &Done) {
            if let Some(u) = unsafe { c.optionsPageURL() }.and_then(|u| u.absoluteString()) {
                post(Ev::OpenTab(self.ivars().upgrade().map_or(0, |s| s.active.get()), u.to_string()));
            }
            done.call((std::ptr::null_mut(),));
        }
        #[unsafe(method(webExtensionController:promptForPermissions:inTab:forExtensionContext:completionHandler:))]
        fn permissions(
            &self, _w: &WKWebExtensionController, all: &NSSet<WKWebExtensionPermission>, _t: Option<&Tab>, c: &WKWebExtensionContext,
            done: &DynBlock<dyn Fn(std::ptr::NonNull<NSSet<WKWebExtensionPermission>>, *mut NSDate)>,
        ) {
            let names = all.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ");
            let (all, done) = (all.retain(), done.copy());
            ask(c, &names, move |yes| {
                let l = if yes { all } else { NSSet::new() };
                done.call((std::ptr::NonNull::from(&*l), std::ptr::null_mut()));
            });
        }
        #[unsafe(method(webExtensionController:promptForPermissionToAccessURLs:inTab:forExtensionContext:completionHandler:))]
        fn addresses(
            &self, _w: &WKWebExtensionController, all: &NSSet<NSURL>, _t: Option<&Tab>, c: &WKWebExtensionContext,
            done: &DynBlock<dyn Fn(std::ptr::NonNull<NSSet<NSURL>>, *mut NSDate)>,
        ) {
            let names = all.iter().filter_map(|u| u.host()).map(|h| h.to_string()).collect::<Vec<_>>().join(", ");
            let (all, done) = (all.retain(), done.copy());
            ask(c, &names, move |yes| {
                let l = if yes { all } else { NSSet::new() };
                done.call((std::ptr::NonNull::from(&*l), std::ptr::null_mut()));
            });
        }
        #[unsafe(method(webExtensionController:promptForPermissionMatchPatterns:inTab:forExtensionContext:completionHandler:))]
        fn patterns(
            &self, _w: &WKWebExtensionController, all: &NSSet<WKWebExtensionMatchPattern>, _t: Option<&Tab>, c: &WKWebExtensionContext,
            done: &DynBlock<dyn Fn(std::ptr::NonNull<NSSet<WKWebExtensionMatchPattern>>, *mut NSDate)>,
        ) {
            let names = all.iter().map(|p| unsafe { p.string() }.to_string()).collect::<Vec<_>>().join(", ");
            let (all, done) = (all.retain(), done.copy());
            ask(c, &names, move |yes| {
                let l = if yes { all } else { NSSet::new() };
                done.call((std::ptr::NonNull::from(&*l), std::ptr::null_mut()));
            });
        }
        #[unsafe(method(webExtensionController:sendMessage:toApplicationWithIdentifier:forExtensionContext:replyHandler:))]
        fn native(&self, _w: &WKWebExtensionController, m: &AnyObject, to: Option<&NSString>, _c: &WKWebExtensionContext, reply: &DynBlock<dyn Fn(*mut AnyObject, *mut NSError)>) {
            if to.is_none_or(|t| t.to_string() != "gennium.idle") {
                let e = unsafe { NSError::errorWithDomain_code_userInfo(ns_string!("Gennium"), 1, None) };
                return reply.call((std::ptr::null_mut(), Retained::as_ptr(&e) as *mut _));
            }
            let secs: Option<Retained<NSNumber>> = m.downcast_ref::<NSDictionary>().and_then(|d| d.objectForKey(ns_string!("secs"))).and_then(|n| n.downcast().ok());
            let r = NSString::from_str(&crate::shell::rest_state(secs.map_or(60, |n| n.as_i64())));
            reply.call((Retained::as_ptr(&r) as *mut AnyObject, std::ptr::null_mut()));
        }
        #[unsafe(method(webExtensionController:presentPopupForAction:forExtensionContext:completionHandler:))]
        fn popup(&self, _w: &WKWebExtensionController, a: &WKWebExtensionAction, _c: &WKWebExtensionContext, done: &Done) {
            let at = self.ivars().upgrade().map(|s| s.anchor.get());
            // SAFETY: on the main thread.
            if let (Some((h, r)), Some(p)) = (at, unsafe { a.popupPopover() }) {
                if let Some((v, _)) = host::place(h) {
                    p.setBehavior(NSPopoverBehavior::Transient);
                    // The content counts downward, so its lower edge is "MaxY".
                    p.showRelativeToRect_ofView_preferredEdge(host::frame_of(&r), &v, NSRectEdge::MaxY);
                }
            }
            done.call((std::ptr::null_mut(),));
        }
    }
);

impl Hear {
    fn new(s: Weak<State>) -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(s);
        // SAFETY: NSObject's initializer.
        unsafe { msg_send![super(this), init] }
    }
    fn window(&self) -> Option<Retained<Window>> {
        self.ivars().upgrade().and_then(|s| s.window.borrow().clone()).map(ProtocolObject::from_retained)
    }
}

/// An extension wants more than it was installed with.
fn ask(c: &WKWebExtensionContext, what: &str, then: impl FnOnce(bool) + 'static) {
    let name = unsafe { c.webExtension().displayName() }.map_or(String::new(), |n| n.to_string());
    let text = crate::lang::trf("{} meminta izin tambahan: {}", &[&name, &what]);
    let window = host::place(host::hwnd(host::MAIN)).map(|p| p.1);
    crate::dialogs::question(window.as_deref(), &text, "Izinkan", then);
}
