//! Gennium for macOS. The window, tabs, and all built-in pages are drawn by the same Rust code as on Windows; this is
//! where the events of macOS reach it, and where the parts live that Windows and macOS do differently.
#[path = "../../src/app.rs"]
#[allow(dead_code)] // some of it only has a use on Windows
mod app;
#[path = "../../src/blocker.rs"]
#[allow(dead_code)] // some of it only has a use on Windows
mod blocker;
mod bundle;
#[path = "../../src/carbon.rs"]
mod carbon;
#[path = "../../src/climb.rs"]
mod climb;
#[path = "../../src/crx.rs"]
mod crx;
mod dialogs;
mod dns;
#[path = "../../src/doh.rs"]
mod doh;
mod engine;
mod find;
mod gfx;
#[path = "../../src/icon.rs"]
mod icon;
mod inspeksi;
#[path = "../../src/jar.rs"]
mod jar;
mod keys;
#[path = "../../src/lang.rs"]
mod lang;
#[path = "../../src/logo.rs"]
mod logo;
#[path = "../../src/look.rs"]
mod look;
#[path = "../../src/mcp.rs"]
mod mcp;
#[path = "../../src/mister.rs"]
mod mister;
#[path = "../../src/media.rs"]
mod media;
mod menu;
mod note;
#[path = "../../src/passwords.rs"]
#[allow(dead_code)] // some of it only has a use on Windows
mod passwords;
mod renew;
mod rules;
#[path = "../../src/scene.rs"]
mod scene;
mod secret;
#[path = "../../src/shell.rs"]
#[allow(dead_code)] // some of it only has a use on Windows
mod shell;
#[path = "../../src/shop.rs"]
mod shop;
#[path = "../../src/socks.rs"]
mod socks;
#[path = "../../src/store.rs"]
#[allow(dead_code)] // some of it only has a use on Windows
mod store;
#[path = "../../src/translate.rs"]
mod translate;
#[path = "../../src/update.rs"]
mod update;
#[cfg(feature = "uji")]
mod uji;
#[path = "../../src/web.rs"]
mod web;
#[path = "../../src/zip.rs"]
mod zip;
#[path = "../../src/webkit.rs"]
mod webkit;
mod webext;

use app::{dispatch, drain, App, Cmd, Ev, APP, MAIN, SETTING_TEXT};
pub use dialogs::{pick_crx, pick_csv, pick_data, pick_folder, pick_image, pick_marks, save_file_as, save_marks_as};
use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::{Cell, RefCell};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use windows::core::{w, HSTRING, PCWSTR};
use windows::host::{self, mtm, Event};
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const EXTWIN: PCWSTR = w!("GenniumEkstensi");
/// Place of "About" among the sections of the settings.
pub const ABOUT: usize = 9;

thread_local! {
    /// The suggestion list and the window for menus and dialogs.
    static POPS: Cell<(HWND, HWND)> = const { Cell::new((HWND(std::ptr::null_mut()), HWND(std::ptr::null_mut()))) };
    /// The address box, and the search box of Gennium's own pages.
    static EDITS: Cell<(HWND, HWND)> = const { Cell::new((HWND(std::ptr::null_mut()), HWND(std::ptr::null_mut()))) };
    /// The main window is gone, so nothing keeps macOS from ending the program.
    static OVER: Cell<bool> = const { Cell::new(false) };
    /// macOS is asking right now whether the program may end.
    static ENDING: Cell<bool> = const { Cell::new(false) };
}

fn main() {
    // Started by an AI agent, to talk with the window that is open.
    if std::env::args().any(|a| a == "--mcp") {
        let profile = std::env::args().find_map(|a| a.strip_prefix("--profile=").map(str::to_string)).filter(|p| !p.is_empty());
        return mcp::speak(store::data_dir_for(profile.as_deref()));
    }
    if logo::serve() {
        return;
    }
    let mut private = false;
    let mut url = None;
    let mut profile: Option<String> = None;
    for a in std::env::args().skip(1) {
        if a == "--private" {
            private = true;
        } else if let Some(p) = a.strip_prefix("--profile=") {
            if !p.is_empty() {
                profile = Some(p.to_string());
            }
        } else if !a.starts_with('-') && (a.contains("://") || Path::new(&a).exists()) {
            url = Some(a);
        }
    }
    let app = NSApplication::sharedApplication(mtm());
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let dir = store::data_dir_for(profile.as_deref());
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return fatal(&format!("Folder data tidak bisa dibuat:\n{}\n\n{e}", dir.display()));
    }
    // One normal window per data folder, so that histories do not overwrite each other.
    let mut h = DefaultHasher::new();
    dir.hash(&mut h);
    let tag = format!("Gennium-{:016x}", h.finish());
    let _lock = match lock(&dir) {
        _ if private => None,
        Some(f) => Some(f),
        None => return hand_over(&tag, url),
    };
    let hear = Hear::new();
    app.setDelegate(Some(ProtocolObject::from_ref(&*hear)));
    if !private {
        listen(&tag);
    }
    if let Err(e) = run(dir, private, url) {
        return fatal(&format!("{} gagal dibuka.\n\n{e}", look::NAME));
    }
    let _menus = menu::build();
    #[cfg(feature = "uji")]
    uji::start();
    app.run();
}

fn fatal(t: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(t), &HSTRING::from(look::NAME), MB_OK | MB_ICONERROR) };
}

/// Held for as long as this Gennium runs. None: another one has it.
fn lock(dir: &Path) -> Option<std::fs::File> {
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join("kunci")).ok()?;
    f.try_lock().is_ok().then_some(f)
}

/// Hand the address over to the window that is already open.
fn hand_over(tag: &str, url: Option<String>) {
    let info = NSDictionary::from_slices(&[ns_string!("url")], &[&*NSString::from_str(url.as_deref().unwrap_or(""))]);
    // SAFETY: only texts, which may travel between programs.
    unsafe {
        NSDistributedNotificationCenter::defaultCenter().postNotificationName_object_userInfo_deliverImmediately(
            &NSString::from_str(tag), None, Some(info.cast_unchecked()), true,
        );
    }
}

fn listen(tag: &str) {
    let f = block2::RcBlock::new(|n: std::ptr::NonNull<NSNotification>| {
        let url = unsafe { n.as_ref() }.userInfo().and_then(|i| i.objectForKey(ns_string!("url"))).and_then(|u| u.downcast::<NSString>().ok());
        unsafe { _ = SetForegroundWindow(MAIN.get()) };
        if let Some(u) = url.map(|u| u.to_string()).filter(|u| !u.is_empty()) {
            app::post(Ev::Go(u));
        }
    });
    // SAFETY: the block has the declared shape; it listens until the program ends.
    let o = unsafe {
        NSDistributedNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(Some(&NSString::from_str(tag)), None, Some(&NSOperationQueue::mainQueue()), &f)
    };
    std::mem::forget(o);
}

fn run(dir: PathBuf, private: bool, url: Option<String>) -> windows::core::Result<()> {
    host::listen(hear);
    let hwnd = host::main_window(1200.0, 780.0);
    MAIN.set(hwnd);
    let none = WINDOW_EX_STYLE(0);
    unsafe {
        let edit = CreateWindowExW(none, w!("EDIT"), None, WS_CHILD | WS_VISIBLE, 0, 0, 10, 10, Some(hwnd), None, None, None)?;
        let popup = CreateWindowExW(none, w!("GenniumSaran"), None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, None, None)?;
        let menu = CreateWindowExW(none, w!("GenniumMenu"), None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, None, None)?;
        POPS.set((popup, menu));
        let app = App::new(hwnd, edit, popup, menu, dir, private, host::dpi());
        EDITS.set((edit, app.seek_box()));
        [edit, app.seek_box()].into_iter().for_each(edit_side);
        APP.set(Some(app));
        // A tab has to exist first: showing the window asks for a painting immediately.
        APP.with_borrow_mut(|a| a.as_mut().unwrap().start(url));
        if let Some(p) = APP.with_borrow_mut(|a| a.as_mut().unwrap().saved_place()) {
            // Up to version 1.4.5 it was kept in the pixels of the screen that the window was on.
            let old = RECT { left: p.0, top: p.1, right: p.2, bottom: p.3 };
            let k = if p.5 { None } else { NSScreen::screens(mtm()).iter().map(|s| (s.backingScaleFactor(), s)).find(|(k, s)| on(s, &old, *k)) };
            let k = k.map_or(1.0, |(k, _)| host::KEPT / k);
            let [left, top, right, bottom] = [p.0, p.1, p.2, p.3].map(|v| (v as f64 * k) as i32);
            let r = RECT { left, top, right, bottom };
            // The screen may have been unplugged: the title bar must stay reachable.
            if r.right - r.left >= 400 && r.bottom - r.top >= 400 && reachable(&r) {
                let _ = SetWindowPlacement(hwnd, &WINDOWPLACEMENT { rcNormalPosition: r, ..Default::default() });
            }
        }
        let _ = ShowWindow(hwnd, SW_SHOW);
        drain();
        SetTimer(Some(hwnd), 1, 5000, None);
    }
    Ok(())
}

/// The upper edge of a window is on one of the screens.
fn reachable(r: &RECT) -> bool {
    NSScreen::screens(mtm()).iter().any(|s| on(&s, r, host::KEPT))
}

/// The same for one screen, with `k` pixels in a point.
fn on(s: &NSScreen, r: &RECT, k: f64) -> bool {
    let tall = NSScreen::screens(mtm()).firstObject().map_or(0.0, |s| s.frame().size.height);
    let (x, y) = ((r.left + r.right) as f64 / 2.0 / k, tall - (r.top + 20) as f64 / k);
    let f = s.visibleFrame();
    x >= f.origin.x && x < f.origin.x + f.size.width && y >= f.origin.y && y < f.origin.y + f.size.height
}

// ---- events ----

fn with(f: impl FnOnce(&mut App)) {
    APP.with(|a| {
        if let Ok(mut a) = a.try_borrow_mut() {
            if let Some(a) = a.as_mut() {
                f(a);
            }
        }
    });
}

/// A point in the window, measured from the side where reading begins, like the whole layout.
fn point(h: HWND, x: i32, y: i32) -> (i32, i32) {
    let mut r = RECT::default();
    let _ = unsafe { GetClientRect(h, &mut r) };
    (gfx::side_x(x, 1, r.right), y)
}

fn repaint() {
    let _ = unsafe { InvalidateRect(Some(MAIN.get()), None, false) };
}

fn hear(e: Event) -> bool {
    let main = MAIN.get();
    let (popup, menu) = POPS.get();
    let (edit, seek) = EDITS.get();
    match e {
        Event::Paint(h, dc) if h == main => with(|a| a.paint(dc)),
        Event::Paint(h, dc) if h == popup => with(|a| a.paint_suggest(dc)),
        Event::Paint(h, dc) if h == menu => with(|a| a.paint_pop(dc)),
        Event::Paint(..) => {}
        _ if APP.with(|a| a.try_borrow().is_ok_and(|a| a.is_none())) => {} // too early, or too late
        Event::Size(min) => dispatch(Ev::Size(min)),
        Event::Moved => dispatch(Ev::Moved),
        Event::Dpi(d) => {
            host::set_least(least().0, least().1);
            dispatch(Ev::Dpi(d));
        }
        Event::Theme => dispatch(Ev::Theme),
        Event::Active(h, on) => match (h, on) {
            // A box that is being edited keeps the keyboard when the user comes back.
            (h, true) if h == main => {
                let f = unsafe { GetFocus() };
                if f != edit && f != seek {
                    dispatch(Ev::Focus);
                }
            }
            (h, false) if h == main => dispatch(Ev::UrlBlur),
            (h, false) if h == menu => dispatch(Ev::PopBlur),
            _ => {}
        },
        Event::Down(h, x, y, button, clicks) if h == main => {
            let (lx, ly) = point(h, x, y);
            let mut empty = false;
            with(|a| empty = a.strip_at(lx, ly) == 1);
            if button == 0 && empty {
                dispatch(Ev::UrlBlur);
                if clicks == 2 { host::title_double() } else { host::drag() }
            } else {
                dispatch(Ev::MouseDown(lx, ly, button));
            }
        }
        Event::Down(h, _, y, 0, _) if h == popup => dispatch(Ev::SuggestClick(y)),
        Event::Down(..) => {}
        Event::Up(h, x, y) if h == main || h == menu => {
            let (x, y) = point(h, x, y);
            dispatch(if h == main { Ev::MouseUp(x, y) } else { Ev::PopClick(x, y) });
        }
        Event::Up(..) => {}
        Event::Move(h, x, y, left) if h == main || h == menu => {
            let (x, y) = point(h, x, y);
            dispatch(if h == main { Ev::MouseMove(x, y, left) } else { Ev::PopMove(x, y) });
        }
        Event::Move(..) => {}
        Event::Leave(h) if h == main => dispatch(Ev::MouseLeave),
        Event::Leave(_) => {}
        Event::Wheel(d) => dispatch(Ev::Wheel(d)),
        Event::Side(back) => dispatch(Ev::Cmd(if back { Cmd::Back } else { Cmd::Forward })),
        Event::Outside(_) => dispatch(Ev::PopKey(VK_ESCAPE.0)),
        Event::Before(h, vk, _) => return before(h, vk),
        Event::Key(h, vk) if h == menu => dispatch(Ev::PopKey(vk)),
        Event::Key(_, vk) => dispatch(Ev::Key(vk)),
        Event::Typed(h) => {
            edit_side(h);
            if h == edit && !SETTING_TEXT.get() {
                dispatch(Ev::UrlTyped);
            } else if h == seek && !SETTING_TEXT.get() {
                dispatch(Ev::Seek);
            }
        }
        Event::Focus(h, on) => {
            if h == edit && !on {
                dispatch(Ev::UrlBlur);
            } else if h == seek {
                dispatch(Ev::Seek);
            }
            repaint();
        }
        Event::EditKey(h, vk) => return edit_key(h, vk),
        Event::EditClick(h) if h == edit => {
            dispatch(Ev::Cmd(Cmd::FocusUrl));
            return true;
        }
        Event::EditClick(_) => return false,
        // The address box's right-click menu is drawn by Gennium itself.
        Event::EditMenu(h) if h == edit => {
            dispatch(Ev::EditMenu);
            return true;
        }
        Event::EditMenu(_) => return false,
        Event::Timer(_, n) => dispatch(match n {
            2 => Ev::Anim,
            3 => Ev::DlTick,
            4 => Ev::Peek,
            5 => Ev::SideTick,
            6 => Ev::Climbing,
            _ => Ev::Tick,
        }),
        Event::Posted(_, msg, a, b) => match msg {
            app::WM_DRAIN => drain(),
            app::WM_SCENE => dispatch(Ev::SceneReady),
            app::WM_AGENT => dispatch(Ev::AgentMsg),
            app::WM_HAND => dispatch(Ev::Handed),
            app::WM_EXT => dispatch(Ev::ExtMsg),
            app::WM_TRANSLATE => dispatch(Ev::TrMsg),
            app::WM_MEDIA => dispatch(Ev::MediaMsg),
            app::WM_NOTE => dispatch(note::from_window(a, b)),
            app::WM_UPDATE => dispatch(Ev::Update),
            _ => {}
        },
        Event::Close(h) if h == menu => dispatch(Ev::PopKey(VK_ESCAPE.0)),
        Event::Close(_) => dispatch(Ev::Cmd(Cmd::Quit)),
        Event::FullEnd => dispatch(Ev::Cmd(Cmd::Unfull)),
        Event::Gone => {
            // Not here: the application is still in the middle of handling the event that closed it.
            host::later(end);
        }
    }
    true
}

fn end() {
    let app = APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.take()));
    drop(app);
    app::release_downloads();
    OVER.set(true);
    if !ENDING.get() {
        NSApplication::sharedApplication(mtm()).terminate(None);
    }
}

/// Keyboard shortcuts, before the page or a text box sees the key. True when it has been handled. `h` is null while a
/// web page has the keyboard.
fn before(h: HWND, vk: u16) -> bool {
    let key = VIRTUAL_KEY(vk);
    let chord = keys::held(vk);
    let (cmd, plain) = (chord & keys::CTRL != 0, chord & (keys::CTRL | keys::ALT | keys::REAL) == 0);
    let (_, menu) = POPS.get();
    let (edit, seek) = EDITS.get();
    if h == menu {
        dispatch(Ev::PopKey(vk));
        return true;
    }
    // A text box in a dialog.
    if app::POP_OPEN.get() {
        return false;
    }
    if h == edit && chord == keys::CTRL | keys::SHIFT | VK_V.0 as u32 {
        dispatch(Ev::PasteGo);
        return true;
    }
    if h == edit && cmd && key == VK_RETURN {
        dispatch(Ev::UrlCom);
        return true;
    }
    if let Some(c) = app::key_to_cmd(vk) {
        // Editors on the web save with it too, so the page goes first; what it leaves alone reaches the menu bar.
        if c == Cmd::SavePage && h.is_invalid() {
            return false;
        }
        dispatch(Ev::Cmd(c));
        return true;
    }
    // The rest is for Gennium's own pages.
    if h != MAIN.get() && h != seek {
        return false;
    }
    if let Some(ev) = app::picks::key(vk, chord & keys::CTRL != 0).filter(|_| h != seek) {
        dispatch(ev);
        return true;
    }
    let ev = match key {
        VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_UP | VK_DOWN if h == seek && matches!(key, VK_HOME | VK_END) || !plain => return false,
        VK_PRIOR | VK_NEXT | VK_HOME | VK_END | VK_UP | VK_DOWN => Ev::Scroll(vk),
        _ => return false,
    };
    dispatch(ev);
    true
}

fn edit_key(h: HWND, vk: u16) -> bool {
    let (edit, seek) = EDITS.get();
    let ev = match VIRTUAL_KEY(vk) {
        VK_RETURN if h == edit => Ev::UrlEnter,
        VK_ESCAPE if h == edit => Ev::UrlEsc,
        VK_DOWN if h == edit => Ev::UrlArrow(1),
        VK_UP if h == edit => Ev::UrlArrow(-1),
        VK_RETURN if h == seek => Ev::SeekOpen,
        VK_ESCAPE if h == seek => Ev::SeekClear,
        // Enter and Esc in a dialog's box apply to the dialog.
        VK_RETURN | VK_ESCAPE if h != seek => Ev::PopKey(vk),
        _ => return false,
    };
    dispatch(ev);
    true
}

/// Command+F: in the page, or in the list Gennium shows.
pub fn find_here() {
    let mut page = None;
    with(|a| page = a.open_web());
    match page {
        Some(w) => find::open(&w),
        None => dispatch(Ev::SeekFocus),
    }
}

define_class!(
    // SAFETY: a plain object on the main thread that hears about the program as a whole.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumApplication"]
    #[ivars = RefCell<()>]
    struct Hear;

    unsafe impl NSObjectProtocol for Hear {}

    unsafe impl NSApplicationDelegate for Hear {
        // Only now does macOS listen when the program asks to come to the front.
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn ready(&self, _n: &NSNotification) {
            #[cfg(not(feature = "uji"))] // a script does not take the screen away from its user
            unsafe { _ = SetForegroundWindow(MAIN.get()) };
        }
        #[unsafe(method(application:openURLs:))]
        fn open(&self, _a: &NSApplication, urls: &NSArray<NSURL>) {
            for u in urls.iter().filter_map(|u| u.absoluteString()) {
                app::post(Ev::Go(u.to_string()));
            }
        }
        #[unsafe(method(applicationShouldTerminate:))]
        fn may_end(&self, _a: &NSApplication) -> NSApplicationTerminateReply {
            if !OVER.get() {
                ENDING.set(true);
                dispatch(Ev::Cmd(Cmd::Quit));
                // The window is gone unless there is a question to answer first.
                if host::place(MAIN.get()).is_none() {
                    end();
                }
                ENDING.set(false);
            }
            if OVER.get() { NSApplicationTerminateReply::TerminateNow } else { NSApplicationTerminateReply::TerminateCancel }
        }
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn again(&self, _a: &NSApplication, _any: bool) -> bool {
            unsafe {
                if IsIconic(MAIN.get()).as_bool() {
                    let _ = ShowWindow(MAIN.get(), SW_RESTORE);
                }
                let _ = SetForegroundWindow(MAIN.get());
            }
            false
        }
        #[unsafe(method(applicationSupportsSecureRestorableState:))]
        fn secure(&self, _a: &NSApplication) -> bool {
            true
        }
    }
);

impl Hear {
    fn new() -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(RefCell::new(()));
        // SAFETY: NSObject's initializer.
        unsafe { msg_send![super(this), init] }
    }
}

// ---- what the shared code calls ----

/// True when macOS uses dark mode.
pub fn system_dark() -> bool {
    host::dark_mode()
}

/// Match the window with the theme. The colors of the text boxes were set just before this is called.
///
/// # Safety
/// Nothing to take care of here. The code that all systems share calls it as on Windows, where it is unsafe.
pub unsafe fn frame_mode(_h: HWND, dark: bool, bar: u32) {
    host::frame_look(dark, bar);
    let c = app::EDIT_COLORS.get().0 .0;
    host::set_ink((c & 0xff) << 16 | c & 0xff00 | c >> 16 & 0xff);
    host::set_least(least().0, least().1);
}

/// The menus of text boxes follow their window.
pub fn menu_mode(_dark: bool) {}

/// Smallest size of the window in points.
fn least() -> (f64, f64) {
    let k = app::min_dpi(96) as f64 / 96.0;
    (560.0 * k, 360.0 * k)
}

/// The direction of a text box follows its content: Arabic is read from the right, web addresses still from the left.
pub fn edit_side(h: HWND) {
    let mut t = [0u16; 256];
    let n = unsafe { GetWindowTextW(h, &mut t) }.max(0) as usize;
    let text = String::from_utf16_lossy(&t[..n]);
    host::edit_side(h, gfx::starts_right(&text) || lang::rtl());
}

pub fn full_screen(on: bool) {
    // Only when Gennium itself changes its mind: the green button has a full screen of its own, with the toolbar.
    thread_local!(static WAS: Cell<bool> = const { Cell::new(false) });
    if WAS.replace(on) != on {
        host::set_full(on);
    }
}

pub fn set_lights(y: f64) {
    thread_local!(static WAS: Cell<f64> = const { Cell::new(0.0) });
    if WAS.replace(y) != y {
        host::set_lights(y);
    }
}

/// Room for the window buttons of macOS, in pixels. They are not there in full screen.
pub fn lights_w(dpi: i32) -> i32 {
    if host::is_full() { 0 } else { 72 * dpi / 96 }
}

fn board() -> Retained<NSPasteboard> {
    NSPasteboard::generalPasteboard()
}

pub fn clip_has_text() -> bool {
    !clip_text(MAIN.get()).is_empty()
}

pub fn clip_text(_owner: HWND) -> String {
    board().stringForType(unsafe { NSPasteboardTypeString }).map_or(String::new(), |s| s.to_string())
}

/// Put text on the clipboard.
pub fn set_clip(_owner: HWND, text: &str) -> bool {
    let b = board();
    b.clearContents();
    b.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString })
}
