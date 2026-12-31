//! Gennium for Linux. The window, tabs, and all built-in pages are drawn by the same Rust code as on Windows; this is
//! where the events of GTK reach it, and where the parts live that the systems do differently.
#[path = "../../src/app.rs"]
#[allow(dead_code)] // some of it only has a use elsewhere
mod app;
#[path = "../../src/blocker.rs"]
#[allow(dead_code)] // some of it only has a use elsewhere
mod blocker;
mod bundle;
#[path = "../../src/carbon.rs"]
mod carbon;
#[path = "../../src/climb.rs"]
mod climb;
#[path = "../../src/crx.rs"]
#[allow(dead_code)] // some of it only has a use elsewhere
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
#[path = "../../mac/src/inspeksi.rs"]
mod inspeksi;
#[path = "../../src/keys.rs"]
#[allow(dead_code)] // some of it only has a use elsewhere
mod keys;
#[path = "../../src/lang.rs"]
mod lang;
#[path = "../../src/logo.rs"]
mod logo;
#[path = "../../src/look.rs"]
mod look;
#[path = "../../src/media.rs"]
mod media;
mod note;
#[path = "../../src/passwords.rs"]
#[allow(dead_code)] // some of it only has a use elsewhere
mod passwords;
#[path = "../../mac/src/rules.rs"]
mod rules;
#[path = "../../src/orbs.rs"]
mod orbs;
#[path = "../../src/scene.rs"]
mod scene;
mod secret;
#[path = "../../src/shell.rs"]
#[allow(dead_code)] // some of it only has a use elsewhere
mod shell;
#[path = "../../src/shop.rs"]
#[allow(dead_code)] // its web engine cannot run extensions yet
mod shop;
#[path = "../../src/socks.rs"]
mod socks;
#[path = "../../src/store.rs"]
#[allow(dead_code)] // some of it only has a use elsewhere
mod store;
#[path = "../../src/translate.rs"]
mod translate;
#[path = "../../src/torrent.rs"]
mod torrent;
#[path = "../../src/update.rs"]
mod update;
#[path = "../../src/web.rs"]
mod web;
#[path = "../../src/ytdlp.rs"]
mod ytdlp;
#[path = "../../src/webkit.rs"]
#[allow(dead_code)] // some of it only has a use elsewhere
mod webkit;
mod zip;

use app::{dispatch, drain, App, Cmd, Ev, APP, MAIN, SETTING_TEXT};
pub use dialogs::{pick_crx, pick_csv, pick_data, pick_folder, pick_image, pick_marks, pick_torrent, save_file_as, save_marks_as};
use gtk4::prelude::*;
use gtk4::{self as gtk, gdk, gio, glib};
use std::cell::Cell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use windows::core::{w, HSTRING, PCWSTR};
use windows::host::{self, Event};
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const EXTWIN: PCWSTR = w!("GenniumEkstensi");

thread_local! {
    /// The suggestion list and the window for menus and dialogs.
    static POPS: Cell<(HWND, HWND)> = const { Cell::new((HWND(std::ptr::null_mut()), HWND(std::ptr::null_mut()))) };
    /// The address box, and the search box of Gennium's own pages.
    static EDITS: Cell<(HWND, HWND)> = const { Cell::new((HWND(std::ptr::null_mut()), HWND(std::ptr::null_mut()))) };
    static LOOP: glib::MainLoop = glib::MainLoop::new(None, false);
}

fn main() {
    if logo::serve() || zip::serve() {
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
        } else if !a.starts_with('-') && a.contains("://") {
            url = Some(a);
        } else if !a.starts_with('-') && Path::new(&a).exists() {
            url = Some(gio::File::for_path(&a).uri().into());
        }
    }
    // The desktop finds the name and the icon of a window by this.
    glib::set_prgname(Some(shell::ID));
    glib::set_application_name(look::NAME);
    if let Err(e) = gtk::init() {
        eprintln!("{}: {}", look::NAME, e.message);
        std::process::exit(1);
    }
    let dir = store::data_dir_for(profile.as_deref());
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return fatal(&format!("Folder data tidak bisa dibuat:\n{}\n\n{e}", dir.display()));
    }
    // One normal window per data folder, so that histories do not overwrite each other.
    let mut h = DefaultHasher::new();
    dir.hash(&mut h);
    let door = glib::user_runtime_dir().join(format!("gennium-{:016x}", h.finish()));
    let _lock = match lock(&dir) {
        _ if private => None,
        Some(f) => Some(f),
        None => return hand_over(&door, url),
    };
    if !private {
        listen(&door);
    }
    if let Err(e) = run(dir, private, url) {
        return fatal(&format!("{} gagal dibuka.\n\n{e}", look::NAME));
    }
    LOOP.with(|l| l.clone()).run();
    if !private {
        let _ = std::fs::remove_file(&door);
    }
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
fn hand_over(door: &Path, url: Option<String>) {
    if let Ok(mut s) = UnixStream::connect(door) {
        let _ = s.write_all(url.unwrap_or_default().as_bytes());
    }
}

/// The folder of the socket belongs to the user, so nobody else can send addresses.
fn listen(door: &Path) {
    let _ = std::fs::remove_file(door); // left behind by one that was ended
    let Ok(l) = UnixListener::bind(door) else { return };
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let mut url = String::new();
            let _ = s.take(100_000).read_to_string(&mut url);
            host::later(move || {
                unsafe { _ = SetForegroundWindow(MAIN.get()) };
                if !url.is_empty() {
                    app::post(Ev::Go(url));
                }
            });
        }
    });
}

fn run(dir: PathBuf, private: bool, url: Option<String>) -> windows::core::Result<()> {
    host::listen(hear);
    let hwnd = host::main_window(1200, 780, shell::ID);
    MAIN.set(hwnd);
    let none = WINDOW_EX_STYLE(0);
    unsafe {
        let edit = CreateWindowExW(none, w!("EDIT"), None, WS_CHILD | WS_VISIBLE, 0, 0, 10, 10, Some(hwnd), None, None, None)?;
        let popup = CreateWindowExW(none, w!("GenniumSaran"), None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, None, None)?;
        let menu = CreateWindowExW(none, w!("GenniumMenu"), None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, None, None)?;
        POPS.set((popup, menu));
        let engine_popup = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, w!("GenniumSaran"), None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, None, None)?;
        let dialog_edit = CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), None, WS_CHILD | WINDOW_STYLE(ES_AUTOHSCROLL as u32), 0, 0, 10, 10, Some(popup), Some(HMENU(3 as _)), None, None)?;
        let menu_sub = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, w!("GenniumMenu"), None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, None, None)?;
        let app = App::new(hwnd, edit, dialog_edit, popup, engine_popup, menu, menu_sub, dir, private, host::dpi());
        EDITS.set((edit, app.seek_box()));
        [edit, app.seek_box()].into_iter().for_each(edit_side);
        APP.set(Some(app));
        // A tab has to exist first: showing the window asks for a painting immediately.
        APP.with_borrow_mut(|a| a.as_mut().unwrap().start(url));
        if let Some(p) = APP.with_borrow_mut(|a| a.as_mut().unwrap().saved_place()) {
            // Only the size: the desktop decides where windows go.
            let r = RECT { left: 0, top: 0, right: p.2 - p.0, bottom: p.3 - p.1 };
            if r.right >= 400 && r.bottom >= 360 {
                let _ = SetWindowPlacement(hwnd, &WINDOWPLACEMENT { rcNormalPosition: r, ..Default::default() });
            }
            if p.4 {
                let _ = ShowWindow(hwnd, SW_MAXIMIZE);
            }
        }
        let _ = ShowWindow(hwnd, SW_SHOW);
        drain();
        SetTimer(Some(hwnd), 1, 5000, None);
    }
    Ok(())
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
        Event::Wheel(d) => {
            let mut p = POINT::default();
            unsafe { let _ = GetCursorPos(&mut p); let _ = ScreenToClient(MAIN.get(), &mut p); }
            dispatch(Ev::WheelAt(d, p.x, p.y));
        }
        Event::Side(back) => dispatch(Ev::Cmd(if back { Cmd::Back } else { Cmd::Forward })),
        Event::Outside(_) => dispatch(Ev::PopKey(VK_ESCAPE.0)),
        Event::Before(h, vk) => return before(h, vk),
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
        Event::Posted(_, msg, ..) => match msg {
            app::WM_DRAIN => drain(),
            app::WM_SCENE => dispatch(Ev::SceneReady),
            app::WM_EXT => dispatch(Ev::ExtMsg),
            app::WM_TRANSLATE => dispatch(Ev::TrMsg),
            app::WM_MEDIA => dispatch(Ev::MediaMsg),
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
    LOOP.with(|l| l.quit());
}

/// Keyboard shortcuts, before the page or a text box sees the key. True when it has been handled. `h` is null while a
/// web page has the keyboard.
fn before(h: HWND, vk: u16) -> bool {
    let key = VIRTUAL_KEY(vk);
    let chord = keys::held(vk);
    let (cmd, plain) = (chord & keys::CTRL != 0, chord & (keys::CTRL | keys::ALT) == 0);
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
    // What the web engine does by itself on Windows.
    let zoom = match key {
        VK_OEM_PLUS if chord & !keys::SHIFT == keys::CTRL | vk as u32 => Some(Cmd::ZoomIn),
        VK_OEM_MINUS if cmd => Some(Cmd::ZoomOut),
        VK_0 if cmd => Some(Cmd::ZoomReset),
        VK_P if chord == keys::CTRL | vk as u32 => Some(Cmd::Print),
        _ => None,
    };
    let next = matches!(key, VK_F3 | VK_G) && chord & !keys::SHIFT == if key == VK_F3 { vk as u32 } else { keys::CTRL | vk as u32 };
    if next && find::go(chord & keys::SHIFT == 0) {
        return true;
    }
    if h.is_invalid() && (chord == vk as u32 && key == VK_F12 || chord == keys::CTRL | keys::SHIFT | VK_I.0 as u32) {
        with(|a| _ = a.open_web().map(|(w, _)| engine::inspect(&w)));
        return true;
    }
    if key == VK_F && chord == keys::CTRL | vk as u32 && h != edit {
        find_here();
        return true;
    }
    let settings = (chord == keys::CTRL | VK_OEM_COMMA.0 as u32).then_some(Cmd::Settings);
    if let Some(c) = zoom.or_else(|| app::key_to_cmd(vk)).or(settings) {
        dispatch(Ev::Cmd(c));
        return true;
    }
    // The rest is for Gennium's own pages.
    if h != MAIN.get() && h != seek {
        return false;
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

/// Ctrl+F: in the page, or in the list Gennium shows.
pub fn find_here() {
    let mut page = None;
    with(|a| page = a.open_web());
    match page {
        Some((w, r)) => find::open(MAIN.get(), &w, r),
        None => dispatch(Ev::SeekFocus),
    }
}

// ---- what the shared code calls ----

/// True when the desktop uses dark mode.
pub fn system_dark() -> bool {
    host::dark_mode()
}

/// Match the window with the theme. The colors of the text boxes were set just before this is called.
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
    // Only when Gennium itself changes its mind.
    thread_local!(static WAS: Cell<bool> = const { Cell::new(false) });
    if WAS.replace(on) != on {
        host::set_full(on);
    }
}

fn board() -> Option<gdk::Clipboard> {
    gdk::Display::default().map(|d| d.clipboard())
}

pub fn clip_has_text() -> bool {
    board().is_some_and(|b| b.formats().contains_type(glib::Type::STRING))
}

/// The program that has the text hands it over, which takes a moment; after a second it is given up.
pub fn clip_text(_owner: HWND) -> String {
    let Some(b) = board().filter(|_| clip_has_text()) else { return String::new() };
    let stop = gtk::gio::Cancellable::new();
    let late = glib::timeout_add_local_once(std::time::Duration::from_secs(1), gtk::glib::clone!(#[strong] stop, move || stop.cancel()));
    let got = host::wait::<Option<String>>(|done| b.read_text_async(Some(&stop), move |r| done(r.ok().flatten().map(|t| t.to_string()))));
    if !stop.is_cancelled() {
        late.remove();
    }
    got.flatten().unwrap_or_default()
}

/// Put text on the clipboard.
pub fn set_clip(_owner: HWND, text: &str) -> bool {
    board().map(|b| b.set_text(text)).is_some()
}
