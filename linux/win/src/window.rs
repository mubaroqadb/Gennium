//! The window functions of Win32 that the shared code calls.
use crate::base::*;
use crate::clock::MaybeText;
use crate::host::{self, hwnd, win, Kind, Win, MAIN};
use gtk4::prelude::*;
use gtk4::{self as gtk, gio, pango};
use std::ffi::c_void;
use std::rc::Rc;

pub use crate::names::*;

fn gone() -> Error {
    Error::new("window")
}

fn size(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT { left: x, top: y, right: x + w, bottom: y + h }
}

/// Class "EDIT" makes a text box in its parent; any other class a window without a frame.
pub unsafe fn CreateWindowExW(
    _ex: WINDOW_EX_STYLE, class: PCWSTR, _title: Option<PCWSTR>, style: WINDOW_STYLE, x: i32, y: i32, w: i32, h: i32, parent: Option<HWND>, _menu: Option<HMENU>,
    _inst: Option<HINSTANCE>, _param: Option<*const c_void>,
) -> Result<HWND> {
    let (parent, r) = (parent.ok_or_else(gone)?, size(x, y, w, h));
    if class.text() == "EDIT" {
        return host::edit(parent, &r, style.contains(WS_VISIBLE)).ok_or_else(gone);
    }
    Ok(host::panel(&r))
}

pub unsafe fn DestroyWindow(h: HWND) -> Result<()> {
    host::destroy(h);
    Ok(())
}

pub unsafe fn GetClientRect(h: HWND, r: &mut RECT) -> Result<()> {
    let w = win(h).ok_or_else(gone)?;
    // A panel has its size before it is shown.
    let (wide, tall) = match &w.kind {
        Kind::Panel(_) => (w.frame.get().right - w.frame.get().left, w.frame.get().bottom - w.frame.get().top),
        _ => host::size_of(&w),
    };
    *r = size(0, 0, wide, tall);
    Ok(())
}

pub unsafe fn GetWindowRect(h: HWND, r: &mut RECT) -> Result<()> {
    let w = win(h).ok_or_else(gone)?;
    *r = match &w.kind {
        Kind::Panel(_) => w.frame.get(),
        _ => {
            let (x, y) = host::size_of(&w);
            size(0, 0, x, y)
        }
    };
    Ok(())
}

pub unsafe fn SetWindowPos(h: HWND, _after: Option<HWND>, x: i32, y: i32, cx: i32, cy: i32, how: SET_WINDOW_POS_FLAGS) -> Result<()> {
    let w = win(h).ok_or_else(gone)?;
    match &w.kind {
        Kind::Field(f) => w.stage.put(f.upcast_ref(), size(x, y, cx, cy)),
        Kind::Panel(_) => host::place(&w, size(x, y, cx, cy)),
        Kind::Main(_) => {}
    }
    if how.contains(SWP_SHOWWINDOW) {
        host::show(&w, true);
    }
    Ok(())
}

pub unsafe fn ShowWindow(h: HWND, how: SHOW_WINDOW_CMD) -> BOOL {
    let Some(w) = win(h) else { return BOOL(0) };
    match (&w.kind, how) {
        (_, SW_HIDE) => host::show(&w, false),
        (Kind::Main(m), SW_MINIMIZE) => m.minimize(),
        (Kind::Main(m), SW_MAXIMIZE) => m.maximize(),
        (Kind::Main(m), SW_RESTORE) if m.is_maximized() => m.unmaximize(),
        _ => host::show(&w, true),
    }
    BOOL(1)
}

pub unsafe fn IsWindowVisible(h: HWND) -> BOOL {
    win(h).is_some_and(|w| match &w.kind {
        Kind::Main(m) => m.is_visible(),
        Kind::Panel(p) => p.is_visible(),
        Kind::Field(f) => f.get_visible(),
    }).into()
}

pub unsafe fn IsZoomed(_h: HWND) -> BOOL {
    host::main_widget().is_some_and(|m| m.is_maximized()).into()
}

pub unsafe fn IsIconic(_h: HWND) -> BOOL {
    let state = host::main_widget().and_then(|m| m.surface()?.downcast::<gtk::gdk::Toplevel>().ok()).map(|t| t.state());
    state.is_some_and(|s| s.contains(gtk::gdk::ToplevelState::MINIMIZED)).into()
}

/// Only the size: nobody is told where the window is.
pub unsafe fn GetWindowPlacement(_h: HWND, p: &mut WINDOWPLACEMENT) -> Result<()> {
    let m = host::main_widget().ok_or_else(gone)?;
    let (w, h) = m.default_size();
    p.rcNormalPosition = size(0, 0, w, h);
    p.showCmd = if m.is_maximized() { SW_SHOWMAXIMIZED } else { SW_SHOWNORMAL }.0 as u32;
    Ok(())
}

pub unsafe fn SetWindowPlacement(_h: HWND, p: &WINDOWPLACEMENT) -> Result<()> {
    let (m, r) = (host::main_widget().ok_or_else(gone)?, p.rcNormalPosition);
    m.set_default_size(r.right - r.left, r.bottom - r.top);
    Ok(())
}

pub unsafe fn GetWindowLongPtrW(_h: HWND, _what: WINDOW_LONG_PTR_INDEX) -> isize {
    0
}

pub unsafe fn SetWindowLongPtrW(_h: HWND, _what: WINDOW_LONG_PTR_INDEX, _value: isize) -> isize {
    0
}

fn title(h: HWND) -> String {
    win(h).map_or(String::new(), |w| match &w.kind {
        Kind::Field(f) => f.text().to_string(),
        Kind::Main(m) => m.title().map_or(String::new(), |t| t.to_string()),
        Kind::Panel(_) => String::new(),
    })
}

pub unsafe fn GetWindowTextLengthW(h: HWND) -> i32 {
    title(h).encode_utf16().count() as i32
}

/// Like Windows, the text ends with a zero and is cut to fit.
pub unsafe fn GetWindowTextW(h: HWND, to: &mut [u16]) -> i32 {
    let room = to.len().saturating_sub(1);
    let t: Vec<u16> = title(h).encode_utf16().take(room).collect();
    to[..t.len()].copy_from_slice(&t);
    if let Some(end) = to.get_mut(t.len()) {
        *end = 0;
    }
    t.len() as i32
}

pub unsafe fn SetWindowTextW(h: HWND, t: impl Text) -> Result<()> {
    let (w, t) = (win(h).ok_or_else(gone)?, t.text());
    match &w.kind {
        // Letters an input method is still working on are left alone.
        Kind::Field(f) if !w.composing.get() => {
            w.marked.set(None);
            host::QUIET.set(true);
            f.set_text(&t);
            host::QUIET.set(false);
        }
        Kind::Main(m) => m.set_title(Some(&t)),
        _ => {}
    }
    Ok(())
}

/// Windows counts in UTF-16, GTK in characters.
fn chars(t: &str, wide: usize) -> i32 {
    let mut n = 0;
    t.chars().take_while(|c| {
        n += c.len_utf16();
        n <= wide
    }).count() as i32
}

fn wide(t: &str, chars: i32) -> u32 {
    t.chars().take(chars.max(0) as usize).map(|c| c.len_utf16() as u32).sum()
}

/// The messages that text boxes understand.
pub unsafe fn SendMessageW(h: HWND, msg: u32, a: Option<WPARAM>, b: Option<LPARAM>) -> LRESULT {
    let Some(w) = win(h) else { return LRESULT(0) };
    let Kind::Field(f) = &w.kind else { return LRESULT(0) };
    let (a, b) = (a.unwrap_or_default().0, b.unwrap_or_default().0);
    match msg {
        WM_SETFONT => {
            // Fonts are made in pixels; a box counts in points.
            if let Some(font) = (a as *const pango::FontDescription).as_ref() {
                let mut d = font.clone();
                d.set_absolute_size(d.size() as f64 / host::scale());
                let all = pango::AttrList::new();
                all.insert(pango::AttrFontDesc::new(&d));
                f.set_attributes(Some(&all));
            }
        }
        WM_SETTEXT => {
            let _ = SetWindowTextW(h, PCWSTR(b as *const u16));
        }
        EM_SETSEL if !w.composing.get() => {
            let t = f.text();
            let (from, to) = (chars(&t, a), if b < 0 { t.chars().count() as i32 } else { chars(&t, b as usize) });
            f.select_region(from, to);
            w.marked.set((from != to).then(|| (from, to, host::TOUCHED.get())));
        }
        EM_GETSEL => {
            let t = f.text();
            let (x, y) = f.selection_bounds().unwrap_or((f.position(), f.position()));
            if let (Some(from), Some(to)) = ((a as *mut u32).as_mut(), (b as *mut u32).as_mut()) {
                (*from, *to) = (wide(&t, x), wide(&t, y));
            }
        }
        WM_CUT | WM_COPY | WM_PASTE => {
            let what = match msg {
                WM_CUT => "clipboard.cut",
                WM_COPY => "clipboard.copy",
                _ => "clipboard.paste",
            };
            let _ = f.activate_action(what, None);
        }
        _ => {}
    }
    LRESULT(0)
}

/// May be called from any thread.
pub unsafe fn PostMessageW(h: Option<HWND>, msg: u32, a: WPARAM, b: LPARAM) -> Result<()> {
    let id = h.unwrap_or_default().0 as isize;
    host::later(move || {
        let h = hwnd(id);
        match win(h) {
            Some(w) if matches!(w.kind, Kind::Field(_)) => _ = SendMessageW(h, msg, Some(a), Some(b)),
            Some(_) => _ = host::tell(host::Event::Posted(h, msg, a.0, b.0)),
            None => {}
        }
    });
    Ok(())
}

pub unsafe fn SetTimer(h: Option<HWND>, id: usize, ms: u32, _f: Option<*const c_void>) -> usize {
    host::timer(h.unwrap_or_default().0 as isize, id, Some(ms));
    id
}

pub unsafe fn KillTimer(h: Option<HWND>, id: usize) -> Result<()> {
    host::timer(h.unwrap_or_default().0 as isize, id, None);
    Ok(())
}

pub unsafe fn InvalidateRect(h: Option<HWND>, _r: Option<*const RECT>, _erase: bool) -> BOOL {
    if let Some(w) = win(h.unwrap_or_default()).filter(|w| !matches!(w.kind, Kind::Field(_))) {
        w.stage.queue_draw();
    }
    BOOL(1)
}

/// Text is measured without a surface, so there is nothing to hand out.
pub unsafe fn GetDC(_h: Option<HWND>) -> HDC {
    HDC::default()
}

pub unsafe fn ReleaseDC(_h: Option<HWND>, _dc: HDC) -> i32 {
    1
}

/// Only the color of the text boxes is ever kept this way, and that is set in `host::dress`; any handle will do.
pub unsafe fn CreateSolidBrush(c: COLORREF) -> HBRUSH {
    HBRUSH((c.0 as usize + 1) as *mut c_void)
}

pub unsafe fn CreateRectRgn(_left: i32, _top: i32, _right: i32, _bottom: i32) -> HGDIOBJ {
    HGDIOBJ::default()
}

pub unsafe fn CreateRoundRectRgn(_left: i32, _top: i32, _right: i32, _bottom: i32, _w: i32, _h: i32) -> HGDIOBJ {
    HGDIOBJ::default()
}

pub unsafe fn SetWindowRgn(_h: HWND, _r: Option<HGDIOBJ>, _redraw: bool) -> i32 {
    1
}

pub unsafe fn DeleteObject(_o: HGDIOBJ) -> BOOL {
    BOOL(1)
}

fn corner(w: &Rc<Win>) -> (i32, i32) {
    (w.frame.get().left, w.frame.get().top)
}

pub unsafe fn ClientToScreen(h: HWND, p: &mut POINT) -> BOOL {
    let Some(w) = win(h) else { return BOOL(0) };
    let (x, y) = corner(&w);
    *p = POINT { x: p.x + x, y: p.y + y };
    BOOL(1)
}

pub unsafe fn ScreenToClient(h: HWND, p: &mut POINT) -> BOOL {
    let Some(w) = win(h) else { return BOOL(0) };
    let (x, y) = corner(&w);
    *p = POINT { x: p.x - x, y: p.y - y };
    BOOL(1)
}

pub unsafe fn GetCursorPos(p: &mut POINT) -> Result<()> {
    *p = host::MOUSE.get();
    Ok(())
}

pub unsafe fn MonitorFromWindow(h: HWND, _how: MONITOR_FROM_FLAGS) -> HMONITOR {
    HMONITOR(h.0)
}

/// Menus stay within the width of the window, and may be as tall as the screen; the system moves them when they would
/// leave it.
pub unsafe fn GetMonitorInfoW(_m: HMONITOR, i: &mut MONITORINFO) -> BOOL {
    let Some(w) = win(hwnd(MAIN)) else { return BOOL(0) };
    let ((x, y), (_, tall)) = (host::size_of(&w), host::screen());
    i.rcMonitor = size(0, 0, x, y.max(tall));
    i.rcWork = i.rcMonitor;
    BOOL(1)
}

/// Only the height of the usable screen is asked for.
pub unsafe fn GetSystemMetrics(_what: SYSTEM_METRICS_INDEX) -> i32 {
    host::screen().1
}

pub unsafe fn SetFocus(h: Option<HWND>) -> Result<HWND> {
    let (h, old) = (h.unwrap_or_default(), host::focus());
    if h != old {
        let w = win(h).ok_or_else(gone)?;
        match &w.kind {
            Kind::Field(f) => f.grab_focus_without_selecting(),
            _ => w.stage.grab_focus(),
        };
    }
    Ok(old)
}

pub unsafe fn GetFocus() -> HWND {
    host::focus()
}

pub unsafe fn SetCapture(h: HWND) -> HWND {
    hwnd(host::CAPTURE.replace(h.0 as isize))
}

pub unsafe fn ReleaseCapture() -> Result<()> {
    host::CAPTURE.set(0);
    Ok(())
}

pub unsafe fn SetForegroundWindow(h: HWND) -> BOOL {
    if h == hwnd(MAIN) {
        host::main_widget().iter().for_each(|m| m.present());
    }
    BOOL(1)
}

/// Null while another program is in front.
pub unsafe fn GetForegroundWindow() -> HWND {
    if host::main_widget().is_some_and(|m| m.is_active()) { hwnd(MAIN) } else { HWND::default() }
}

pub unsafe fn GetWindowThreadProcessId(h: HWND, pid: Option<*mut u32>) -> u32 {
    if let Some(p) = pid.filter(|_| !h.is_invalid()) {
        *p = std::process::id();
    }
    0
}

pub unsafe fn MessageBoxW(_h: Option<HWND>, text: impl Text, title: impl Text, how: MESSAGEBOX_STYLE) -> i32 {
    let buttons: &[&str] = if how.contains(MB_YESNO) { &["Yes", "No"] } else { &["OK"] };
    let a = gtk::AlertDialog::builder().modal(true).message(title.text()).detail(text.text()).buttons(buttons).build();
    let answer = host::wait(|done| a.choose(host::main_widget().as_ref(), gio::Cancellable::NONE, move |choice| done(choice)));
    if how.contains(MB_YESNO) {
        if matches!(answer, Some(Ok(0))) { IDYES } else { IDNO }
    } else { 1 }
}

/// Open an address in the default browser, or a file with its program.
pub unsafe fn ShellExecuteW(_h: Option<HWND>, _verb: PCWSTR, what: impl Text, _args: impl MaybeText, _dir: impl MaybeText, _how: SHOW_WINDOW_CMD) -> HINSTANCE {
    let what = what.text();
    let url = if what.contains("://") { what } else { gio::File::for_path(&what).uri().to_string() };
    let ok = gio::AppInfo::launch_default_for_uri(&url, gio::AppLaunchContext::NONE).is_ok();
    HINSTANCE(if ok { 33 } else { 2 } as *mut c_void)
}

/// The panels are always round.
pub unsafe fn DwmSetWindowAttribute(_h: HWND, _what: DWMWINDOWATTRIBUTE, _v: *const c_void, _n: u32) -> Result<()> {
    Ok(())
}

/// The boxes follow the look of their window; see `host::frame_look`.
pub unsafe fn SetWindowTheme(_h: HWND, _app: PCWSTR, _ids: Option<PCWSTR>) -> Result<()> {
    Ok(())
}
