//! The window functions of Win32 that the shared code calls.
use crate::base::*;
use crate::clock::MaybeText;
use crate::host::{self, hwnd, win, MAIN};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::ffi::c_void;

pub use crate::names::*;

fn gone() -> Error {
    Error::new("window")
}

fn size(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT { left: x, top: y, right: x + w, bottom: y + h }
}

/// Class "EDIT" makes a text box in its parent; any other class a window without a frame. Those named like the
/// suggestion list never take the keyboard.
pub unsafe fn CreateWindowExW(
    _ex: WINDOW_EX_STYLE, class: PCWSTR, _title: Option<PCWSTR>, style: WINDOW_STYLE, x: i32, y: i32, w: i32, h: i32, parent: Option<HWND>, _menu: Option<HMENU>,
    _inst: Option<HINSTANCE>, _param: Option<*const c_void>,
) -> Result<HWND> {
    let (parent, r) = (parent.ok_or_else(gone)?, size(x, y, w, h));
    if class.text() == "EDIT" {
        return host::edit(parent, &r, style.contains(WS_VISIBLE)).ok_or_else(gone);
    }
    Ok(host::panel(parent, &r, class.text() != "GenniumSaran"))
}

pub unsafe fn DestroyWindow(h: HWND) -> Result<()> {
    host::destroy(h);
    Ok(())
}

pub unsafe fn GetClientRect(h: HWND, r: &mut RECT) -> Result<()> {
    let w = win(h).ok_or_else(gone)?;
    let (s, k) = (w.view.bounds().size, host::scale());
    *r = size(0, 0, (s.width * k).round() as i32, (s.height * k).round() as i32);
    Ok(())
}

pub unsafe fn GetWindowRect(h: HWND, r: &mut RECT) -> Result<()> {
    *r = host::screen_rect(win(h).ok_or_else(gone)?.window.frame());
    Ok(())
}

pub unsafe fn SetWindowPos(h: HWND, _after: Option<HWND>, x: i32, y: i32, cx: i32, cy: i32, how: SET_WINDOW_POS_FLAGS) -> Result<()> {
    let w = win(h).ok_or_else(gone)?;
    let r = size(x, y, cx, cy);
    match &w.field {
        Some(f) => {
            let to = host::part(&r);
            if f.frame() != to {
                f.setFrame(to);
            }
        }
        None if h == hwnd(MAIN) => {}
        None => w.window.setFrame_display(host::from_screen(&r), true),
    }
    if how.contains(SWP_SHOWWINDOW) {
        host::show(&w, true);
    }
    Ok(())
}

pub unsafe fn ShowWindow(h: HWND, how: SHOW_WINDOW_CMD) -> BOOL {
    let Some(w) = win(h) else { return BOOL(0) };
    match how {
        SW_HIDE => host::show(&w, false),
        SW_MINIMIZE => w.window.miniaturize(None),
        SW_RESTORE if w.window.isMiniaturized() => w.window.deminiaturize(None),
        SW_MAXIMIZE => {
            if !w.window.isZoomed() {
                w.window.zoom(None);
            }
        }
        SW_RESTORE => {
            if w.window.isZoomed() {
                w.window.zoom(None);
            }
        }
        _ => host::show(&w, true),
    }
    BOOL(1)
}

pub unsafe fn IsWindowVisible(h: HWND) -> BOOL {
    win(h).is_some_and(|w| w.field.as_ref().map_or_else(|| w.window.isVisible(), |f| !f.isHidden())).into()
}

pub unsafe fn IsZoomed(h: HWND) -> BOOL {
    win(h).is_some_and(|w| w.window.isZoomed()).into()
}

pub unsafe fn IsIconic(h: HWND) -> BOOL {
    win(h).is_some_and(|w| w.window.isMiniaturized()).into()
}

/// In full screen, the place from before it, as if that were a normal window.
pub unsafe fn GetWindowPlacement(h: HWND, p: &mut WINDOWPLACEMENT) -> Result<()> {
    let w = win(h).ok_or_else(gone)?;
    p.rcNormalPosition = host::NORMAL.get().unwrap_or_else(|| host::screen_rect(w.window.frame()));
    p.showCmd = if w.window.isMiniaturized() { SW_SHOWMINIMIZED } else { SW_SHOWNORMAL }.0 as u32;
    Ok(())
}

pub unsafe fn SetWindowPlacement(h: HWND, p: &WINDOWPLACEMENT) -> Result<()> {
    win(h).ok_or_else(gone)?.window.setFrame_display(host::from_screen(&p.rcNormalPosition), true);
    Ok(())
}

pub unsafe fn GetWindowLongPtrW(_h: HWND, _what: WINDOW_LONG_PTR_INDEX) -> isize {
    0
}

pub unsafe fn SetWindowLongPtrW(_h: HWND, _what: WINDOW_LONG_PTR_INDEX, _value: isize) -> isize {
    0
}

fn title(h: HWND) -> String {
    win(h).map(|w| w.field.as_ref().map_or_else(|| w.window.title().to_string(), |f| host::editor(f).map_or_else(|| f.stringValue().to_string(), |e| e.string().to_string()))).unwrap_or_default()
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
    let w = win(h).ok_or_else(gone)?;
    let s = NSString::from_str(&t.text());
    match &w.field {
        None => w.window.setTitle(&s),
        // Letters an input method is still working on are left alone.
        Some(f) if host::composing(f) => {}
        Some(f) => match host::editor(f) {
            Some(e) => e.setString(&s),
            None => f.setStringValue(&s),
        },
    }
    Ok(())
}

/// The messages that text boxes understand.
pub unsafe fn SendMessageW(h: HWND, msg: u32, a: Option<WPARAM>, b: Option<LPARAM>) -> LRESULT {
    let Some(w) = win(h) else { return LRESULT(0) };
    let Some(f) = &w.field else { return LRESULT(0) };
    let (a, b) = (a.unwrap_or_default().0, b.unwrap_or_default().0);
    let len = title(h).encode_utf16().count();
    match msg {
        WM_SETFONT => {
            // Fonts are made in pixels; a box counts in points. A CTFont is an NSFont.
            if let Some(font) = (a as *const NSFont).as_ref() {
                f.setFont(Some(&NSFont::systemFontOfSize(font.pointSize() / host::scale())));
            }
        }
        WM_SETTEXT => {
            let _ = SetWindowTextW(h, PCWSTR(b as *const u16));
        }
        EM_SETSEL if !host::composing(f) => {
            let from = a.min(len);
            let to = if b < 0 { len } else { (b as usize).min(len) };
            if let Some(e) = host::editor(f) {
                e.setSelectedRange(NSRange::new(from.min(to), to.abs_diff(from)));
            }
        }
        EM_GETSEL => {
            let r = host::editor(f).map_or(NSRange::new(0, 0), |e| e.selectedRange());
            if let (Some(from), Some(to)) = ((a as *mut u32).as_mut(), (b as *mut u32).as_mut()) {
                (*from, *to) = (r.location as u32, (r.location + r.length) as u32);
            }
        }
        WM_CUT | WM_COPY | WM_PASTE => {
            if let Some(e) = host::editor(f) {
                match msg {
                    WM_CUT => e.cut(None),
                    WM_COPY => e.copy(None),
                    _ => e.paste(None),
                }
            }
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
            Some(w) if w.field.is_some() => _ = SendMessageW(h, msg, Some(a), Some(b)),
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
    if let Some(w) = win(h.unwrap_or_default()).filter(|w| w.field.is_none()) {
        w.view.setNeedsDisplay(true);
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

/// Only the color of the text boxes is ever kept this way, and AppKit has its own; any handle will do.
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

pub unsafe fn ClientToScreen(h: HWND, p: &mut POINT) -> BOOL {
    let Some(w) = win(h) else { return BOOL(0) };
    *p = host::outside(&w, *p);
    BOOL(1)
}

pub unsafe fn ScreenToClient(h: HWND, p: &mut POINT) -> BOOL {
    let Some(w) = win(h) else { return BOOL(0) };
    *p = host::inside(&w, *p);
    BOOL(1)
}

pub unsafe fn GetCursorPos(p: &mut POINT) -> Result<()> {
    *p = host::screen_point(NSEvent::mouseLocation());
    Ok(())
}

pub unsafe fn MonitorFromWindow(h: HWND, _how: MONITOR_FROM_FLAGS) -> HMONITOR {
    HMONITOR(h.0)
}

/// `rcWork` leaves out the menu bar and the Dock.
pub unsafe fn GetMonitorInfoW(m: HMONITOR, i: &mut MONITORINFO) -> BOOL {
    let Some(s) = win(HWND(m.0)).and_then(|w| w.window.screen()).or_else(|| NSScreen::mainScreen(host::mtm())) else { return BOOL(0) };
    (i.rcMonitor, i.rcWork) = (host::screen_rect(s.frame()), host::screen_rect(s.visibleFrame()));
    BOOL(1)
}

/// Only the height of the usable screen is asked for.
pub unsafe fn GetSystemMetrics(_what: SYSTEM_METRICS_INDEX) -> i32 {
    let mut i = MONITORINFO::default();
    let _ = GetMonitorInfoW(HMONITOR(MAIN as *mut c_void), &mut i);
    i.rcWork.bottom - i.rcWork.top
}

pub unsafe fn SetFocus(h: Option<HWND>) -> Result<HWND> {
    let (h, old) = (h.unwrap_or_default(), host::focus());
    if h != old {
        let w = win(h).ok_or_else(gone)?;
        match &w.field {
            Some(f) => w.window.makeFirstResponder(Some(f)),
            None => w.window.makeFirstResponder(Some(&w.view)),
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
    let Some(w) = win(h) else { return BOOL(0) };
    if h == hwnd(MAIN) {
        #[allow(deprecated)] // the newer call only asks politely, which is not enough after a click on a notification
        NSApplication::sharedApplication(host::mtm()).activateIgnoringOtherApps(true);
    }
    w.window.makeKeyAndOrderFront(None);
    BOOL(1)
}

/// Null while another program is in front.
pub unsafe fn GetForegroundWindow() -> HWND {
    let app = NSApplication::sharedApplication(host::mtm());
    let Some(key) = app.keyWindow().filter(|_| app.isActive()) else { return HWND::default() };
    hwnd(host::WINS.with_borrow(|w| w.values().find(|w| w.field.is_none() && w.window == key).map_or(MAIN, |w| w.id)))
}

pub unsafe fn GetWindowThreadProcessId(h: HWND, pid: Option<*mut u32>) -> u32 {
    if let Some(p) = pid.filter(|_| !h.is_invalid()) {
        *p = std::process::id();
    }
    0
}

pub unsafe fn MessageBoxW(_h: Option<HWND>, text: impl Text, title: impl Text, how: MESSAGEBOX_STYLE) -> i32 {
    let a = NSAlert::new(host::mtm());
    a.setMessageText(&NSString::from_str(&title.text()));
    a.setInformativeText(&NSString::from_str(&text.text()));
    a.setAlertStyle(if how.contains(MB_ICONERROR) { NSAlertStyle::Critical } else { NSAlertStyle::Informational });
    if how.contains(MB_YESNO) {
        a.addButtonWithTitle(&NSString::from_str("Yes"));
        a.addButtonWithTitle(&NSString::from_str("No"));
        if a.runModal() == NSAlertFirstButtonReturn { IDYES } else { IDNO }
    } else {
        a.runModal();
        1
    }
}

/// Open an address in the default browser, or a file with its program.
pub unsafe fn ShellExecuteW(_h: Option<HWND>, _verb: PCWSTR, what: impl Text, _args: impl MaybeText, _dir: impl MaybeText, _how: SHOW_WINDOW_CMD) -> HINSTANCE {
    let what = what.text();
    let url = if what.contains("://") { NSURL::URLWithString(&NSString::from_str(&what)) } else { Some(NSURL::fileURLWithPath(&NSString::from_str(&what))) };
    let ok = url.is_some_and(|u| NSWorkspace::sharedWorkspace().openURL(&u));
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
