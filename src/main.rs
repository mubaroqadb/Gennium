#![cfg_attr(not(test), windows_subsystem = "windows")]
//! Gennium: a light browser for Windows. The window, tabs, and all built-in pages are drawn directly by Rust;
//! WebView2 only starts when a site is opened.
mod app;
mod blocker;
mod carbon;
mod climb;
mod crx;
mod doh;
mod engine;
mod gfx;
mod icon;
mod inspeksi;
mod keys;
mod lang;
mod logo;
mod look;
mod media;
mod note;
mod orbs;
mod passwords;
mod scene;
mod shell;
mod shop;
mod store;
mod translate;
mod torrent;
mod update;
mod web;
mod ytdlp;

use app::{dispatch, drain, key_to_cmd, App, Ev, APP, MAIN, SETTING_TEXT, WM_DRAIN};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use windows::core::{w, BOOL, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, SetClipboardData, COPYDATASTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("GenniumJendela");
const POPUP: PCWSTR = w!("GenniumSaran");
const MENU: PCWSTR = w!("GenniumMenu");
pub const EXTWIN: PCWSTR = w!("GenniumEkstensi");
const COPY_ID: usize = 0x4d414459;

fn main() {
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
        } else if !a.starts_with("--") {
            url = Some(a);
        }
    }
    let dir = store::data_dir_for(profile.as_deref());
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if let Err(e) = std::fs::create_dir_all(&dir) {
            fatal(&format!("Folder data tidak bisa dibuat:\n{}\n\n{e}", dir.display()));
            return;
        }
        // One normal window per data folder, so that histories do not overwrite each other.
        let mut h = DefaultHasher::new();
        dir.hash(&mut h);
        let tag = HSTRING::from(format!("Gennium-{:016x}", h.finish()));
        if !private {
            let _mutex = CreateMutexW(None, false, &tag); // deliberately kept alive until the process ends
            if GetLastError() == ERROR_ALREADY_EXISTS {
                hand_over(&tag, url);
                return;
            }
        }
        if let Err(e) = run(dir, private, url, &tag) {
            fatal(&format!("{} gagal dibuka.\n\n{e}", crate::look::NAME));
        }
        if let Err(e) = update::finish() {
            fatal(&format!("{}\n\n{e}", lang::tr("Pembaruan gagal. Coba lagi nanti.")));
        }
    }
}

fn fatal(t: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(t), w!("Gennium"), MB_OK | MB_ICONERROR) };
}

/// Hand the address over to the window that is already open.
unsafe fn hand_over(tag: &HSTRING, url: Option<String>) {
    let mut after = None;
    while let Ok(hwnd) = FindWindowExW(None, after, CLASS, PCWSTR::null()) {
        after = Some(hwnd);
        if GetPropW(hwnd, tag).is_invalid() {
            continue;
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
        if let Some(u) = &url {
            let c = COPYDATASTRUCT { dwData: COPY_ID, cbData: u.len() as u32, lpData: u.as_ptr() as *mut _ };
            SendMessageW(hwnd, WM_COPYDATA, None, Some(LPARAM(&c as *const _ as isize)));
        }
        return;
    }
}

/// True when Windows uses dark mode for applications.
pub fn system_dark() -> bool {
    let (mut v, mut n) = (1u32, 4u32);
    let _ = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut _ as *mut _),
            Some(&mut n),
        )
    };
    v == 0
}

/// Match the window frame with the application theme (title color: Windows 11 only).
pub unsafe fn frame_mode(hwnd: HWND, dark: bool, bar: u32) {
    let (on, cap) = (BOOL::from(dark), gfx::cr(bar));
    let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &on as *const _ as *const _, 4);
    let _ = DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, &cap as *const _ as *const _, 4);
    // Bezel-less look: remove the window border line (DWMWA_COLOR_NONE). The resize frame remains but is
    // invisible, so the window can still be resized.
    let none: u32 = 0xFFFF_FFFE;
    let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, &none as *const _ as *const _, 4);
}

/// Windows' own menu (right-click in an input box) turns dark or light like Gennium. The functions only have
/// ordinals in uxtheme; when they are missing, the menu simply stays as usual.
pub fn menu_mode(dark: bool) {
    use windows::core::PCSTR;
    use windows::Win32::System::LibraryLoader::GetProcAddress;
    unsafe {
        let Ok(lib) = GetModuleHandleW(w!("uxtheme.dll")) else { return };
        let (Some(set), Some(flush)) = (GetProcAddress(lib, PCSTR(135 as *const u8)), GetProcAddress(lib, PCSTR(136 as *const u8))) else { return };
        let set: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set);
        let flush: unsafe extern "system" fn() = std::mem::transmute(flush);
        set(if dark { 2 } else { 3 }); // ForceDark, ForceLight
        flush();
    }
}

/// Make the window with everything in it, but do not show it yet: the window, its address box, and whether it was
/// maximized the last time.
unsafe fn open(dir: PathBuf, private: bool, url: Option<String>, tag: &HSTRING) -> windows::core::Result<(HWND, HWND, bool)> {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    gfx::startup();
    let inst: HINSTANCE = GetModuleHandleW(None)?.into();
    let base = WNDCLASSW {
        hInstance: inst,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        hIcon: LoadIconW(Some(inst), PCWSTR(1 as _)).unwrap_or_default(),
        lpszClassName: CLASS,
        lpfnWndProc: Some(main_proc),
        style: CS_DBLCLKS,
        ..Default::default()
    };
    RegisterClassW(&base);
    RegisterClassW(&WNDCLASSW { lpszClassName: POPUP, lpfnWndProc: Some(popup_proc), style: CS_DROPSHADOW, ..base });
    RegisterClassW(&WNDCLASSW { lpszClassName: MENU, lpfnWndProc: Some(menu_proc), style: CS_DROPSHADOW, ..base });
    RegisterClassW(&WNDCLASSW { lpszClassName: EXTWIN, lpfnWndProc: Some(ext_proc), style: CS_DROPSHADOW, ..base });

    let dpi = GetDpiForSystem() as i32;
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0), CLASS, w!("Gennium"), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
        CW_USEDEFAULT, CW_USEDEFAULT, 1200 * dpi / 96, 780 * dpi / 96, None, None, Some(inst), None,
    )?;
    MAIN.set(hwnd);
    if !private {
        let _ = SetPropW(hwnd, tag, Some(HANDLE(1 as _)));
    }
    let edit = CreateWindowExW(
        WINDOW_EX_STYLE(0), w!("EDIT"), None, WS_CHILD | WS_VISIBLE | WINDOW_STYLE((ES_AUTOHSCROLL | ES_CENTER) as u32),
        0, 0, 10, 10, Some(hwnd), Some(HMENU(1 as _)), Some(inst), None,
    )?;
    let popup = CreateWindowExW(
        WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, POPUP, None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, Some(inst), None,
    )?;
    let engine_popup = CreateWindowExW(
        WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, POPUP, None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, Some(inst), None,
    )?;
    let dialog_edit = CreateWindowExW(
        WINDOW_EX_STYLE(0), w!("EDIT"), None, WS_CHILD | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
        0, 0, 10, 10, Some(popup), Some(HMENU(3 as _)), Some(inst), None,
    )?;
    let menu = CreateWindowExW(
        WS_EX_TOOLWINDOW, MENU, None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, Some(inst), None,
    )?;
    let menu_sub = CreateWindowExW(
        WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, MENU, None, WS_POPUP, 0, 0, 10, 10, Some(hwnd), None, Some(inst), None,
    )?;
    // Let the popup's HRGN provide its complete rounded contour. DWM's own rounded frame can otherwise
    // add a second, tighter corner stroke around the custom shape.
    let custom_popup_corners = DWMWCP_DONOTROUND;
    let _ = DwmSetWindowAttribute(popup, DWMWA_WINDOW_CORNER_PREFERENCE, &custom_popup_corners as *const _ as *const _, 4);
    let no_popup_border: u32 = 0xFFFF_FFFE;
    let _ = DwmSetWindowAttribute(popup, DWMWA_BORDER_COLOR, &no_popup_border as *const _ as *const _, 4);
    let _ = DwmSetWindowAttribute(engine_popup, DWMWA_WINDOW_CORNER_PREFERENCE, &custom_popup_corners as *const _ as *const _, 4);
    let _ = DwmSetWindowAttribute(engine_popup, DWMWA_BORDER_COLOR, &no_popup_border as *const _ as *const _, 4);
    let round = DWMWCP_ROUND;
    let _ = DwmSetWindowAttribute(menu, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
    let _ = DwmSetWindowAttribute(menu_sub, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
    let app = App::new(hwnd, edit, dialog_edit, popup, engine_popup, menu, menu_sub, dir, private, GetDpiForWindow(hwnd));
    APP.set(Some(app));
    // A tab has to exist first: ShowWindow triggers WM_SIZE immediately.
    APP.with_borrow_mut(|a| a.as_mut().unwrap().start(url));
    let big = APP.with_borrow_mut(|a| a.as_mut().unwrap().saved_place()).is_some_and(|p| {
        let r = RECT { left: p.0, top: p.1, right: p.2, bottom: p.3 };
        // The monitor may have been unplugged: the title bar must stay reachable.
        let bar = RECT { bottom: r.top + 40, ..r };
        if r.right - r.left < 200 || r.bottom - r.top < 200 || MonitorFromRect(&bar, MONITOR_DEFAULTTONULL).is_invalid() {
            return false;
        }
        let wp = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, showCmd: SW_HIDE.0 as u32, rcNormalPosition: r, ..Default::default() };
        let _ = SetWindowPlacement(hwnd, &wp);
        p.4
    });
    // Apply WM_NCCALCSIZE: the default title bar disappears and the tab bar moves to the top.
    let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    Ok((hwnd, edit, big))
}

unsafe fn run(dir: PathBuf, private: bool, url: Option<String>, tag: &HSTRING) -> windows::core::Result<()> {
    let (hwnd, edit, big) = open(dir, private, url, tag)?;
    let _ = ShowWindow(hwnd, if big { SW_SHOWMAXIMIZED } else { SW_SHOWDEFAULT });
    drain();
    SetTimer(Some(hwnd), 1, 5000, None);

    let mut m = MSG::default();
    while GetMessageW(&mut m, None, 0, 0).0 > 0 {
        if !pre_translate(&m, hwnd, edit) {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    app::release_downloads();
    Ok(())
}

/// Keyboard shortcuts and special keys of the address box. True when the message has been handled.
unsafe fn pre_translate(m: &MSG, hwnd: HWND, edit: HWND) -> bool {
    // Ctrl+Backspace deletes one word in every input box. The Win32 EDIT control would insert a box character
    // instead.
    let down = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0;
    let dialog_edit = APP.with_borrow(|a| a.as_ref().map_or(HWND::default(), App::newtab_dialog_edit));
    if m.message == WM_MOUSEWHEEL {
        let (picker, open) = APP.with_borrow(|a| a.as_ref().map_or((HWND::default(), false), |a| (a.engine_picker_window(), a.engine_picker_is_open())));
        if open {
            let mut r = RECT::default();
            if IsWindowVisible(picker).as_bool() && GetWindowRect(picker, &mut r).is_ok()
                && m.pt.x >= r.left && m.pt.x < r.right && m.pt.y >= r.top && m.pt.y < r.bottom
            {
                let delta = ((m.wParam.0 >> 16) & 0xffff) as u16 as i16 as i32;
                dispatch(Ev::EnginePickerWheel(delta));
                return true;
            }
        }
    }
    let address_edit = m.hwnd == edit || m.hwnd == dialog_edit;
    if m.message == WM_KEYDOWN && m.wParam.0 == VK_BACK.0 as usize && down(VK_CONTROL) && !down(VK_MENU) && is_edit(m.hwnd) {
        delete_word(m.hwnd);
        return true;
    }
    // The search box of the bookmark page; other input boxes have no number of their own.
    let seek = !address_edit && GetDlgCtrlID(m.hwnd) == app::SEEK_ID && is_edit(m.hwnd);
    let arc_name_edit = APP.with_borrow(|a| a.as_ref().map_or(HWND::default(), App::arc_name_edit));
    if m.hwnd == arc_name_edit && matches!(m.message, WM_CHAR | WM_IME_CHAR) {
        let replace = APP.with_borrow(|a| {
            a.as_ref().is_some_and(App::arc_inline_replace_pending)
        });
        let ch = m.wParam.0 as u16;
        if replace && (ch >= 0x20 || ch == VK_BACK.0) {
            dispatch(Ev::ArcRenameTyping);
            let _ = SetWindowTextW(m.hwnd, w!(""));
            let parent = GetParent(m.hwnd).unwrap_or(hwnd);
            let _ = InvalidateRect(Some(parent), None, false);
            let _ = UpdateWindow(parent);
            if m.message == WM_CHAR {
                SendMessageW(m.hwnd, WM_CHAR, Some(m.wParam), Some(m.lParam));
                let _ = InvalidateRect(Some(m.hwnd), None, false);
                let _ = UpdateWindow(m.hwnd);
                return true;
            }
            let _ = InvalidateRect(Some(m.hwnd), None, false);
            let _ = UpdateWindow(m.hwnd);
        }
        return false;
    }
    // Enter and Esc in a dialog's input box apply to the dialog, not to the box.
    let key = VIRTUAL_KEY(m.wParam.0 as u16);
    if m.message == WM_KEYDOWN && m.hwnd == arc_name_edit {
        match key {
            VK_RETURN => dispatch(Ev::ArcRenameCommit),
            VK_ESCAPE => dispatch(Ev::ArcRenameCancel),
            _ => {
                let replace = APP.with_borrow(|a| {
                    a.as_ref().is_some_and(App::arc_inline_replace_pending)
                });
                let clipboard_edit = down(VK_CONTROL) && matches!(key, VK_V | VK_X);
                let delete = key == VK_DELETE;
                if replace && (clipboard_edit || delete) {
                    dispatch(Ev::ArcRenameTyping);
                    SendMessageW(
                        m.hwnd,
                        0x00B1,
                        Some(WPARAM(0)),
                        Some(LPARAM(-1)),
                    );
                }
                return false;
            }
        }
        return true;
    }
    if m.message == WM_KEYDOWN && !address_edit && !seek && matches!(key, VK_RETURN | VK_ESCAPE) && is_edit(m.hwnd) {
        dispatch(Ev::PopKey(key.0));
        return true;
    }
    if m.hwnd != hwnd && !address_edit && !seek {
        return false;
    }
    if m.message == WM_LBUTTONDOWN && address_edit && GetFocus() != m.hwnd {
        let _ = SetFocus(Some(m.hwnd));
        return true;
    }
    // The address box's right-click menu is drawn by Gennium itself.
    if address_edit && (m.message == WM_RBUTTONDOWN || m.message == WM_RBUTTONUP) {
        if m.message == WM_RBUTTONUP {
            dispatch(Ev::EditMenu);
        }
        return true;
    }
    if m.message != WM_KEYDOWN && m.message != WM_SYSKEYDOWN {
        return false;
    }
    let vk = m.wParam.0 as u16;
    if let Some(c) = key_to_cmd(vk) {
        dispatch(Ev::Cmd(c));
        return true;
    }
    if !address_edit && m.message == WM_KEYDOWN {
        let ctrl = down(VK_CONTROL);
        let ev = match key {
            VK_F if ctrl => Ev::SeekFocus,
            VK_A if ctrl && seek => {
                SendMessageW(m.hwnd, 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1)));
                return true;
            }
            VK_RETURN if seek => Ev::SeekOpen,
            VK_ESCAPE if seek => Ev::SeekClear,
            // Home and End move the cursor while typing.
            VK_HOME | VK_END if seek || ctrl => return false,
            VK_PRIOR | VK_NEXT | VK_HOME | VK_END | VK_UP | VK_DOWN if !ctrl => Ev::Scroll(key.0),
            _ => return false,
        };
        dispatch(ev);
        return true;
    }
    if address_edit {
        // Ctrl+A: select all text in the address box. The Win32 EDIT control does not do this by itself, so we
        // send EM_SETSEL(0, -1) manually.
        if VIRTUAL_KEY(vk) == VK_A && GetKeyState(VK_CONTROL.0 as i32) < 0 {
            SendMessageW(m.hwnd, 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1)));
            return true;
        }
        if VIRTUAL_KEY(vk) == VK_V && GetKeyState(VK_CONTROL.0 as i32) < 0 && GetKeyState(VK_SHIFT.0 as i32) < 0 {
            dispatch(Ev::PasteGo);
            return true;
        }
        // Vietnamese input programs erase letters with made-up Backspace keys, which have no scan code. The
        // completed part has to go first, or the key would only remove that.
        if VIRTUAL_KEY(vk) == VK_BACK && (m.lParam.0 >> 16) & 0xff == 0 {
            dispatch(Ev::UrlRetype);
            return false;
        }
        let ev = match VIRTUAL_KEY(vk) {
            VK_APPS => Ev::EditMenu,
            VK_RETURN if down(VK_CONTROL) => Ev::UrlCom,
            VK_RETURN => Ev::UrlEnter,
            VK_ESCAPE => Ev::UrlEsc,
            VK_DOWN => Ev::UrlArrow(1),
            VK_UP => Ev::UrlArrow(-1),
            _ => return false,
        };
        dispatch(ev);
        return true;
    }
    false
}

/// The direction of an input box follows its content: Arabic is read from the right, web addresses still from the
/// left. Right-aligned when the content is Arabic, or when the whole layout is mirrored.
pub fn edit_side(h: HWND) {
    let mut t = [0u16; 256];
    unsafe {
        let n = GetWindowTextW(h, &mut t).max(0) as usize;
        let text = String::from_utf16_lossy(&t[..n]);
        let read = gfx::starts_right(&text) || text.is_empty() && lang::rtl();
        let mut new = WINDOW_EX_STYLE(0);
        if read {
            new |= WS_EX_RTLREADING;
        }
        if read || lang::rtl() {
            new |= WS_EX_RIGHT;
        }
        let old = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let new = old & !((WS_EX_RIGHT | WS_EX_RTLREADING).0 as app::Long) | new.0 as app::Long;
        if new != old {
            SetWindowLongPtrW(h, GWL_EXSTYLE, new);
            let _ = InvalidateRect(Some(h), None, true);
        }
    }
}

unsafe fn is_edit(h: HWND) -> bool {
    let mut b = [0u16; 16];
    let n = GetClassNameW(h, &mut b).max(0) as usize;
    String::from_utf16_lossy(&b[..n]).eq_ignore_ascii_case("edit")
}

/// Delete the selected text, or one word to the left of the cursor. Can be undone with Ctrl+Z.
unsafe fn delete_word(h: HWND) {
    let (mut a, mut b) = (0u32, 0u32);
    SendMessageW(h, 0x00B0 /* EM_GETSEL */, Some(WPARAM(&mut a as *mut _ as usize)), Some(LPARAM(&mut b as *mut _ as isize)));
    if a == b {
        let mut t = vec![0u16; GetWindowTextLengthW(h).max(0) as usize + 1];
        let n = GetWindowTextW(h, &mut t).max(0) as usize;
        let from = word_start(&t[..n], b as usize);
        SendMessageW(h, 0x00B1 /* EM_SETSEL */, Some(WPARAM(from)), Some(LPARAM(b as isize)));
    }
    let none = [0u16];
    SendMessageW(h, 0x00C2 /* EM_REPLACESEL */, Some(WPARAM(1)), Some(LPARAM(none.as_ptr() as isize)));
}

/// Start of the word to the left of `at`: skips spaces, then a run of letters and digits, or of punctuation.
fn word_start(t: &[u16], at: usize) -> usize {
    // 0 = space, 1 = letter or digit (also parts of an emoji), 2 = punctuation.
    let kind = |c: u16| match char::from_u32(c as u32) {
        Some(c) if c.is_whitespace() => 0,
        Some(c) if !c.is_alphanumeric() && c != '_' && c.is_ascii() => 2,
        _ => 1,
    };
    let mut i = at.min(t.len());
    while i > 0 && kind(t[i - 1]) == 0 {
        i -= 1;
    }
    if i > 0 {
        let k = kind(t[i - 1]);
        while i > 0 && kind(t[i - 1]) == k {
            i -= 1;
        }
    }
    i
}

#[cfg(test)]
mod kata {
    #[test]
    fn hapus_satu_kata() {
        let f = |s: &str| {
            let t: Vec<u16> = s.encode_utf16().collect();
            String::from_utf16(&t[..super::word_start(&t, t.len())]).unwrap()
        };
        assert_eq!(f("harga beras"), "harga ");
        assert_eq!(f("harga beras  "), "harga ");
        assert_eq!(f("https://situs.com"), "https://situs.");
        assert_eq!(f("https://"), "https");
        assert_eq!(f("مرحبا بك"), "مرحبا ");
        assert_eq!(f("a 😀"), "a ");
        assert_eq!(f(""), "");
    }
}

fn xy(l: LPARAM) -> (i32, i32) {
    (l.0 as i16 as i32, (l.0 >> 16) as i16 as i32)
}

/// A point in the window, measured from the side where reading begins, like the whole layout.
fn point(hwnd: HWND, x: i32, y: i32) -> (i32, i32) {
    let mut r = RECT::default();
    let _ = unsafe { GetClientRect(hwnd, &mut r) };
    (gfx::side_x(x, 1, r.right), y)
}

fn at_xy(hwnd: HWND, l: LPARAM) -> (i32, i32) {
    let (x, y) = xy(l);
    point(hwnd, x, y)
}

/// Same as `at_xy`, from a screen point.
fn client_xy(hwnd: HWND, l: LPARAM) -> (i32, i32) {
    let (x, y) = xy(l);
    let mut p = POINT { x, y };
    let _ = unsafe { ScreenToClient(hwnd, &mut p) };
    point(hwnd, p.x, p.y)
}

/// Thickness of the invisible frame at the window edges.
unsafe fn frame_px(hwnd: HWND) -> i32 {
    let d = GetDpiForWindow(hwnd).max(96);
    GetSystemMetricsForDpi(SM_CYSIZEFRAME, d) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, d)
}

unsafe fn hit_test(hwnd: HWND, lp: LPARAM) -> u32 {
    let (x, y) = client_xy(hwnd, lp);
    let at = APP.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.strip_at(x, y)))).unwrap_or(0);
    let mut r = RECT::default();
    let _ = GetClientRect(hwnd, &mut r);
    let edge = frame_px(hwnd);
    if at != 0 && y < edge * 2 / 3 && !IsZoomed(hwnd).as_bool() {
        let x = gfx::side_x(x, 1, r.right); // the window edges are not mirrored
        return if x < edge * 2 { HTTOPLEFT } else if x > r.right - edge * 2 { HTTOPRIGHT } else { HTTOP };
    }
    match at {
        1 => HTCAPTION,
        2 => HTMAXBUTTON, // makes Windows 11 show the Snap layouts
        _ => HTCLIENT,
    }
}

unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_DRAIN => drain(),
        app::WM_SCENE => dispatch(Ev::SceneReady),
        app::WM_EXT => dispatch(Ev::ExtMsg),
        app::WM_TRANSLATE => dispatch(Ev::TrMsg),
        app::WM_MEDIA => dispatch(Ev::MediaMsg),
        app::WM_LB => dispatch(Ev::LbMsg),
        app::WM_SUGGEST => dispatch(Ev::SuggestMsg),
        app::WM_TORRENT => dispatch(Ev::DlTick),
        app::WM_NOTE => dispatch(note::from_window(wp.0, lp.0)),
        app::WM_UPDATE => dispatch(Ev::Update),
        WM_KEYDOWN => dispatch(Ev::Key(wp.0 as u16)),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut ps);
            APP.with(|a| {
                if let Ok(mut a) = a.try_borrow_mut() {
                    if let Some(a) = a.as_mut() {
                        a.paint(dc);
                    }
                }
            });
            let _ = EndPaint(hwnd, &ps);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_CTLCOLOREDIT => return edit_colors(hwnd, msg, wp, lp),
        WM_COMMAND if lp.0 != 0 && (wp.0 & 0xffff) as i32 == app::ARC_NAME_ID => {
            if (wp.0 >> 16) as u32 == EN_KILLFOCUS {
                dispatch(Ev::ArcRenameCommit);
            }
        }
        WM_COMMAND if lp.0 != 0 => {
            let code = (wp.0 >> 16) as u32;
            if code == EN_CHANGE {
                edit_side(HWND(lp.0 as _));
            }
            match code {
                EN_CHANGE | EN_SETFOCUS | EN_KILLFOCUS if (wp.0 & 0xffff) as i32 == app::SEEK_ID => {
                    if !SETTING_TEXT.get() {
                        dispatch(Ev::Seek);
                    }
                }
                EN_CHANGE if !SETTING_TEXT.get() => dispatch(Ev::UrlTyped),
                EN_SETFOCUS => dispatch(Ev::UrlFocus),
                EN_KILLFOCUS => dispatch(Ev::UrlBlur),
                _ => {}
            }
        }
        WM_SIZE => dispatch(Ev::Size(wp.0 as u32 == SIZE_MINIMIZED)),
        WM_MOVE => dispatch(Ev::Moved),
        WM_SETFOCUS => dispatch(Ev::Focus),
        WM_TIMER => dispatch(match wp.0 {
            2 => Ev::Anim,
            3 => Ev::DlTick,
            4 => Ev::Peek,
            5 => Ev::SideTick,
            6 => Ev::Climbing,
            _ => Ev::Tick,
        }),
        WM_SETTINGCHANGE => dispatch(Ev::Theme),
        WM_NCCALCSIZE if wp.0 != 0 => {
            // The left, right, and bottom frame stay with Windows; the top is used by the tab bar.
            let p = &mut *(lp.0 as *mut NCCALCSIZE_PARAMS);
            let top = p.rgrc[0].top;
            let r = DefWindowProcW(hwnd, msg, wp, lp);
            let framed = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0;
            p.rgrc[0].top = top + if framed && IsZoomed(hwnd).as_bool() { frame_px(hwnd) } else { 0 };
            return r;
        }
        WM_NCHITTEST => {
            let r = DefWindowProcW(hwnd, msg, wp, lp);
            return if r.0 as u32 == HTCLIENT { LRESULT(hit_test(hwnd, lp) as isize) } else { r };
        }
        WM_NCMOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: hwnd, dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut t);
            let (x, y) = client_xy(hwnd, lp);
            dispatch(Ev::MouseMove(x, y, false));
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_NCMOUSELEAVE => {
            dispatch(Ev::MouseLeave);
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if wp.0 as u32 == HTMAXBUTTON => {
            let (x, y) = client_xy(hwnd, lp);
            dispatch(Ev::MouseDown(x, y, 0));
        }
        WM_NCLBUTTONUP if wp.0 as u32 == HTMAXBUTTON => {
            let (x, y) = client_xy(hwnd, lp);
            dispatch(Ev::MouseUp(x, y));
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            SetCapture(hwnd);
            let (x, y) = at_xy(hwnd, lp);
            dispatch(Ev::MouseDown(x, y, 0));
        }
        WM_LBUTTONUP => {
            let _ = ReleaseCapture();
            let (x, y) = at_xy(hwnd, lp);
            dispatch(Ev::MouseUp(x, y));
        }
        WM_MBUTTONDOWN => {
            let (x, y) = at_xy(hwnd, lp);
            dispatch(Ev::MouseDown(x, y, 1));
        }
        WM_RBUTTONUP => {
            let (x, y) = at_xy(hwnd, lp);
            dispatch(Ev::MouseDown(x, y, 2));
        }
        WM_SETCURSOR if lp.0 as u16 as u32 == HTCLIENT => {
            let resize = APP.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.downloads_resize_cursor()))).unwrap_or(false);
            if resize {
                SetCursor(LoadCursorW(None, IDC_SIZEWE).ok());
                return LRESULT(1);
            }
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut t);
            let (x, y) = at_xy(hwnd, lp);
            dispatch(Ev::MouseMove(x, y, wp.0 & 1 != 0));
        }
        WM_MOUSELEAVE => dispatch(Ev::MouseLeave),
        WM_MOUSEWHEEL => {
            let (x, y) = client_xy(hwnd, lp);
            dispatch(Ev::WheelAt((wp.0 >> 16) as i16 as i32, x, y));
        }
        // Windows tells the parent window when a mouse button is pressed over a web page.
        WM_PARENTNOTIFY if wp.0 & 0xffff == WM_XBUTTONDOWN as usize && (wp.0 >> 16) & 1 != 0 => {
            let (x, y) = at_xy(hwnd, lp);
            dispatch(Ev::WebBack(x, y));
        }
        WM_XBUTTONUP => {
            dispatch(Ev::Cmd(if (wp.0 >> 16) & 1 != 0 { app::Cmd::Back } else { app::Cmd::Forward }));
            return LRESULT(1);
        }
        WM_DPICHANGED => {
            let r = *(lp.0 as *const RECT);
            dispatch(Ev::Dpi(wp.0 as u32 & 0xffff));
            let _ = SetWindowPos(
                hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        WM_GETMINMAXINFO => {
            let d = app::min_dpi(GetDpiForWindow(hwnd).max(96) as i32);
            (*(lp.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: 480 * d / 96, y: 360 * d / 96 };
        }
        WM_COPYDATA => {
            let c = &*(lp.0 as *const COPYDATASTRUCT);
            if c.dwData == COPY_ID && !c.lpData.is_null() && c.cbData < 8192 {
                let b = std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize);
                app::post(Ev::Go(String::from_utf8_lossy(b).into_owned()));
            }
            return LRESULT(1);
        }
        WM_ENDSESSION => dispatch(Ev::Save),
        WM_CLOSE => dispatch(Ev::Cmd(app::Cmd::Quit)),
        WM_DESTROY => {
            let app = APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.take()));
            drop(app);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}

fn popup_dialog_open() -> Option<bool> {
    APP.with(|a| a.try_borrow().ok().map(|a| a.as_ref().is_some_and(App::newtab_dialog_open)))
}

fn popup_state(hwnd: HWND) -> Option<(bool, bool, bool, bool)> {
    APP.with(|a| {
        a.try_borrow().ok().map(|a| a.as_ref().map_or((false, false, false, false), |a| (
            hwnd == a.engine_picker_window(),
            a.newtab_dialog_open(),
            a.engine_picker_is_open(),
            a.should_keep_newtab_on_deactivate(),
        )))
    })
}

fn popup_engine_row(hwnd: HWND, y: i32) -> Option<usize> {
    APP.with(|a| {
        a.try_borrow().ok().and_then(|a| {
            a.as_ref().and_then(|a| {
                if hwnd == a.engine_picker_window() { a.engine_picker_row_at(y) } else { None }
            })
        })
    })
}

unsafe extern "system" fn popup_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut ps);
            APP.with(|a| {
                if let Ok(a) = a.try_borrow() {
                    if let Some(a) = a.as_ref() {
                        if hwnd == a.engine_picker_window() { a.paint_engine_picker(dc); }
                        else { a.paint_suggest(dc); }
                    }
                }
            });
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_CTLCOLOREDIT => return edit_colors(hwnd, msg, wp, lp),
        WM_MOUSEACTIVATE => {
            let dialog = popup_dialog_open().unwrap_or(false);
            let engine_picker = popup_state(hwnd).is_some_and(|s| s.0);
            LRESULT(if engine_picker || !dialog { MA_NOACTIVATE as isize } else { MA_ACTIVATE as isize })
        }
        WM_ACTIVATE if wp.0 & 0xffff == WA_INACTIVE as usize => {
            if let Some((engine_picker, dialog, picker_open, keep)) = popup_state(hwnd) {
                if engine_picker { dispatch(Ev::EnginePickerHover(None)); }
                else if dialog {
                    if !keep {
                        if picker_open { dispatch(Ev::UrlEsc); } else { dispatch(Ev::DialogClose); }
                    }
                }
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_SHOWWINDOW if lp.0 == SW_PARENTOPENING.0 as isize => LRESULT(0), // suggestions do not come back
        WM_LBUTTONDOWN => {
            let (x, y) = xy(lp);
            let engine_picker = popup_state(hwnd).is_some_and(|s| s.0);
            if engine_picker {
                let row = popup_engine_row(hwnd, y);
                if let Some(row) = row { dispatch(Ev::EnginePickerClick(row)); }
            } else if let Some(dialog) = popup_dialog_open() {
                if dialog { dispatch(Ev::DialogClick(x, y)); } else { dispatch(Ev::SuggestClick(y)); }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE if popup_state(hwnd).is_some_and(|s| s.0) => {
            let (_, y) = xy(lp);
            let row = popup_engine_row(hwnd, y);
            dispatch(Ev::EnginePickerHover(row));
            let mut track = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut track);
            LRESULT(0)
        }
        WM_MOUSELEAVE if popup_state(hwnd).is_some_and(|s| s.0) => {
            dispatch(Ev::EnginePickerHover(None));
            LRESULT(0)
        }
        WM_MOUSEWHEEL if popup_state(hwnd).is_some_and(|s| s.0) => {
            let delta = ((wp.0 >> 16) & 0xffff) as u16 as i16 as i32;
            dispatch(Ev::EnginePickerWheel(delta));
            LRESULT(0)
        }
        WM_COMMAND if lp.0 != 0 && (wp.0 >> 16) as u32 == EN_CHANGE && !SETTING_TEXT.get() => {
            edit_side(HWND(lp.0 as _));
            let dialog = popup_dialog_open().unwrap_or(false);
            if dialog { dispatch(Ev::UrlTyped); }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// The window of our own menus and dialogs. Input boxes use Gennium's theme colors, in the main window as well as in
/// dialogs.
unsafe fn edit_colors(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (fg, bg, brush) = app::EDIT_COLORS.get();
    if brush.is_invalid() {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let dc = HDC(wp.0 as _);
    SetTextColor(dc, fg);
    if GetDlgCtrlID(HWND(lp.0 as _)) == app::ARC_NAME_ID {
        let (row_bg, row_brush) = app::ARC_INLINE_EDIT_COLORS.get();
        if !row_brush.is_invalid() {
            SetBkColor(dc, row_bg);
            return LRESULT(row_brush.0 as isize);
        }
    }
    SetBkColor(dc, bg);
    LRESULT(brush.0 as isize)
}

unsafe extern "system" fn menu_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut ps);
            APP.with(|a| {
                if let Ok(mut a) = a.try_borrow_mut() {
                    if let Some(a) = a.as_mut() {
                        a.paint_menu_window(hwnd, dc);
                    }
                }
            });
            let _ = EndPaint(hwnd, &ps);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_CTLCOLOREDIT => return edit_colors(hwnd, msg, wp, lp),
        WM_MOUSEMOVE => {
            let mut cursor = POINT::default();
            let _ = GetCursorPos(&mut cursor);
            let (x, y) = APP.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.menu_parent_xy(cursor.x, cursor.y))).unwrap_or((0, 0)));
            dispatch(Ev::PopMove(x, y));
        }
        WM_COMMAND if lp.0 != 0 && (wp.0 >> 16) as u32 == EN_CHANGE => edit_side(HWND(lp.0 as _)),
        WM_LBUTTONUP => {
            let mut cursor = POINT::default();
            let _ = GetCursorPos(&mut cursor);
            let (x, y) = APP.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.menu_parent_xy(cursor.x, cursor.y))).unwrap_or((0, 0)));
            dispatch(Ev::PopClick(x, y));
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
            // With the mouse captured, a click outside the menu closes it (like a native Windows menu).
            let mut cursor = POINT::default();
            let _ = GetCursorPos(&mut cursor);
            let keep_open = APP.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.menu_capture_contains(cursor.x, cursor.y))).unwrap_or(false));
            if !keep_open {
                dispatch(Ev::PopKey(VK_ESCAPE.0));
            }
        }
        WM_CAPTURECHANGED => dispatch(Ev::PopKey(VK_ESCAPE.0)),
        WM_KEYDOWN => dispatch(Ev::PopKey(wp.0 as u16)),
        // Keys with Alt arrive as system keys. Alt+F4 still closes the dialog.
        WM_SYSKEYDOWN if app::KEYS_WAIT.get() && wp.0 as u16 != VK_F4.0 => dispatch(Ev::PopKey(wp.0 as u16)),
        WM_SYSKEYUP | WM_SYSCHAR if app::KEYS_WAIT.get() => {}
        WM_ACTIVATE if wp.0 & 0xffff == 0 => dispatch(Ev::PopBlur),
        WM_CLOSE => dispatch(Ev::PopKey(VK_ESCAPE.0)),
        // Windows hides this window together with a minimized Gennium and shows it again afterwards, even when the
        // menu was closed in between. That left an empty window on top that took every click.
        WM_SHOWWINDOW if lp.0 == SW_PARENTOPENING.0 as isize && !app::POP_OPEN.get() => {}
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}

/// An extension's small window: its content belongs to the web engine, and it closes when it loses focus.
unsafe extern "system" fn ext_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_ACTIVATE && wp.0 & 0xffff == 0 || msg == WM_CLOSE {
        app::post(Ev::Ext(app::ExtEv::Blur(hwnd.0 as isize)));
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

/// Dialog for choosing a wallpaper image.
pub fn pick_image(owner: HWND) -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let title = HSTRING::from(lang::tr("Pilih wallpaper"));
    let filter: Vec<u16> = "JPG, PNG, BMP\0*.jpg;*.jpeg;*.png;*.bmp\0\0".encode_utf16().collect();
    let mut o = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY,
        ..Default::default()
    };
    if !unsafe { GetOpenFileNameW(&mut o) }.as_bool() {
        return None;
    }
    let n = buf.iter().position(|c| *c == 0)?;
    Some(String::from_utf16_lossy(&buf[..n]).into())
}

/// Dialog for HTML bookmark files, to open or save.
fn marks_dialog(owner: HWND, title: &str, save: bool) -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    if save {
        for (d, c) in buf.iter_mut().zip("bookmarks.html".encode_utf16()) {
            *d = c;
        }
    }
    let title = HSTRING::from(title);
    let filter: Vec<u16> = "HTML\0*.html;*.htm\0\0".encode_utf16().collect();
    let mut o = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: w!("html"),
        Flags: OFN_NOCHANGEDIR | OFN_HIDEREADONLY | if save { OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST } else { OFN_FILEMUSTEXIST },
        ..Default::default()
    };
    if !unsafe { if save { GetSaveFileNameW(&mut o) } else { GetOpenFileNameW(&mut o) } }.as_bool() {
        return None;
    }
    let n = buf.iter().position(|c| *c == 0)?;
    Some(String::from_utf16_lossy(&buf[..n]).into())
}

/// Shorten the file name until the whole path fits in the Windows dialog, which refuses to open with a longer one.
/// The extension stays. `None`: the folder alone is already too long.
fn fit_path(p: &std::path::Path) -> Option<PathBuf> {
    const MAX: usize = 259;
    let wide = |s: &str| s.encode_utf16().count();
    let over = wide(&p.to_string_lossy()).saturating_sub(MAX);
    if over == 0 {
        return Some(p.into());
    }
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut stem = p.file_stem()?.to_string_lossy().into_owned();
    let keep = wide(&stem).checked_sub(over).filter(|n| *n > 0)?;
    while wide(&stem) > keep {
        stem.pop();
    }
    let stem = stem.trim_end();
    (!stem.is_empty()).then(|| p.with_file_name(format!("{stem}{ext}")))
}

/// Dialog for where to save a download, starting from a suggested path. `over`: ask before replacing a file.
/// `Ok(None)`: the user canceled. `Err`: Windows could not open the dialog.
pub fn save_file_as(owner: HWND, start: &std::path::Path, over: bool) -> Result<Option<PathBuf>, ()> {
    let short = fit_path(start).unwrap_or_else(|| start.file_name().unwrap_or_default().into());
    // When the suggested folder is refused, try once more with only the name.
    save_dialog(owner, &short, over).or_else(|_| save_dialog(owner, std::path::Path::new(short.file_name().unwrap_or_default()), over))
}

fn save_dialog(owner: HWND, start: &std::path::Path, over: bool) -> Result<Option<PathBuf>, ()> {
    use std::os::windows::ffi::OsStrExt;
    let mut buf = [0u16; 4096];
    for (d, c) in buf[..4095].iter_mut().zip(start.as_os_str().encode_wide()) {
        *d = c;
    }
    let ext = start.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    let all = lang::tr("Semua berkas");
    let kind = if ext.is_empty() { String::new() } else { format!("{}\0*.{ext}\0", ext.to_uppercase()) };
    let filter: Vec<u16> = format!("{kind}{all}\0*.*\0\0").encode_utf16().collect();
    let (title, ext) = (HSTRING::from(lang::tr("Simpan sebagai")), HSTRING::from(ext));
    let mut o = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: PCWSTR(ext.as_ptr()),
        Flags: OFN_NOCHANGEDIR | OFN_HIDEREADONLY | OFN_PATHMUSTEXIST | if over { OFN_OVERWRITEPROMPT } else { OPEN_FILENAME_FLAGS(0) },
        ..Default::default()
    };
    if !unsafe { GetSaveFileNameW(&mut o) }.as_bool() {
        return if unsafe { CommDlgExtendedError() }.0 == 0 { Ok(None) } else { Err(()) };
    }
    let n = buf.iter().position(|c| *c == 0).ok_or(())?;
    Ok(Some(String::from_utf16_lossy(&buf[..n]).into()))
}

pub fn pick_marks(owner: HWND) -> Option<PathBuf> {
    marks_dialog(owner, lang::tr("Impor bookmark"), false)
}

pub fn save_marks_as(owner: HWND) -> Option<PathBuf> {
    marks_dialog(owner, lang::tr("Ekspor bookmark"), true)
}

// Written out here so that one more library feature does not have to be built.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalAlloc(flags: u32, size: usize) -> *mut std::ffi::c_void;
    fn GlobalFree(h: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    fn GlobalLock(h: *mut std::ffi::c_void) -> *const u16;
    fn GlobalUnlock(h: *mut std::ffi::c_void) -> i32;
    fn GlobalSize(h: *mut std::ffi::c_void) -> usize;
}

const CF_TEXT16: u32 = 13; // CF_UNICODETEXT

pub fn clip_has_text() -> bool {
    unsafe { IsClipboardFormatAvailable(CF_TEXT16) }.is_ok()
}

/// Text on the clipboard; empty when there is none or another application is using it.
pub fn clip_text(owner: HWND) -> String {
    unsafe {
        if OpenClipboard(Some(owner)).is_err() {
            return String::new();
        }
        let mut out = String::new();
        if let Ok(h) = GetClipboardData(CF_TEXT16) {
            let g = h.0;
            let p = GlobalLock(g);
            if !p.is_null() {
                // The length comes from the memory size: text from other applications does not always end with a
                // zero.
                let all = std::slice::from_raw_parts(p, GlobalSize(g) / 2);
                let n = all.iter().position(|c| *c == 0).unwrap_or(all.len());
                out = String::from_utf16_lossy(&all[..n]);
                let _ = GlobalUnlock(g);
            }
        }
        let _ = CloseClipboard();
        out
    }
}

/// Put text on the clipboard.
pub fn set_clip(owner: HWND, text: &str) -> bool {
    let t: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        if OpenClipboard(Some(owner)).is_err() {
            return false;
        }
        let g = GlobalAlloc(2 /* GMEM_MOVEABLE */, t.len() * 2);
        let p = if g.is_null() { std::ptr::null() } else { GlobalLock(g) };
        let mut ok = false;
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(t.as_ptr(), p as *mut u16, t.len());
            let _ = GlobalUnlock(g);
            // Once this succeeds, the memory belongs to Windows.
            ok = EmptyClipboard().is_ok() && SetClipboardData(CF_TEXT16, Some(HANDLE(g))).is_ok();
        }
        if !ok && !g.is_null() {
            GlobalFree(g);
        }
        let _ = CloseClipboard();
        ok
    }
}

/// Folder dialog. None when canceled.
pub fn pick_folder(owner: HWND, title: &str) -> windows::core::Result<Option<PathBuf>> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        d.SetOptions(d.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
        d.SetTitle(&HSTRING::from(title))?;
        match d.Show(Some(owner)) {
            Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => return Ok(None),
            r => r?,
        }
        let p = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        Ok(path.map(PathBuf::from))
    }
}

/// Dialog for choosing a `.crx` extension file to install manually.
pub fn pick_crx(owner: HWND) -> Option<PathBuf> {
    pick_file(owner, lang::tr("Pilih berkas ekstensi (.crx)"), "Ekstensi Chrome (.crx)\0*.crx\0\0")
}

pub fn pick_torrent(owner: HWND) -> Option<PathBuf> {
    pick_file(owner, "Open a BitTorrent file", "BitTorrent files (*.torrent)\0*.torrent\0All files (*.*)\0*.*\0\0")
}

pub fn pick_data(owner: HWND) -> Option<PathBuf> {
    pick_file(owner, lang::tr("Impor data Gennium"), "JSON\0*.json\0\0")
}

pub fn pick_csv(owner: HWND) -> Option<PathBuf> {
    pick_file(owner, lang::tr("Impor kata sandi"), "CSV\0*.csv\0\0")
}

fn pick_file(owner: HWND, title: &str, filter: &str) -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let title = HSTRING::from(title);
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let mut o = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY,
        ..Default::default()
    };
    if !unsafe { GetOpenFileNameW(&mut o) }.as_bool() {
        return None;
    }
    let n = buf.iter().position(|c| *c == 0)?;
    Some(String::from_utf16_lossy(&buf[..n]).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn long_names_fit_the_save_dialog() {
        let len = |p: &Path| p.to_string_lossy().encode_utf16().count();
        let short = Path::new("C:\\Users\\a\\Downloads\\x.pdf");
        assert_eq!(fit_path(short).as_deref(), Some(short));
        let dir = Path::new("C:\\Users\\a").join("d".repeat(80));
        for name in ["x".repeat(240), "é–🌋".repeat(60)] {
            let p = fit_path(&dir.join(name + ".pdf")).unwrap();
            assert!(len(&p) <= 259 && p.parent() == Some(&dir) && p.extension().is_some_and(|e| e == "pdf"));
        }
        assert_eq!(fit_path(&Path::new("C:\\").join("d".repeat(300)).join("x.pdf")), None);
    }

    /// Run with GENNIUM_PRATINJAU=folder to save pictures of the built-in pages and a Meteor tab, painted as on the screen.
    /// With GENNIUM_SITUS=address also of that site, its panel, the memory page, and an address that does not exist.
    /// Works without a screen, for example over SSH.
    #[test]
    fn halaman() {
        let Some(to) = std::env::var_os("GENNIUM_PRATINJAU").map(PathBuf::from) else { return };
        let dir = std::env::temp_dir().join(format!("gennium-halaman-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("pengaturan.json"), r#"{"welcomed":true,"lang":0,"updates":false,"restore":false}"#).unwrap();
        // Handle what was posted; the wallpaper is painted by another thread and arrives as a message.
        let settle = |ms: u64| unsafe {
            let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
            while std::time::Instant::now() < end {
                let mut m = MSG::default();
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&m);
                }
                drain();
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        unsafe {
            let (hwnd, ..) = open(dir.clone(), false, None, &HSTRING::from("gennium-halaman")).unwrap();
            let save = |name: &str, s: &gfx::Surface| {
                // 0x00BBGGRR in, 0x00RRGGBB out.
                let px: Vec<u32> = (0..s.w * s.h).map(|i| GetPixel(s.dc, i % s.w, i / s.w).0.swap_bytes() >> 8).collect();
                std::fs::write(to.join(format!("{name}.bmp")), scene::bmp(&px, s.w as usize, s.h as usize)).unwrap();
            };
            let shot = |name: &str| {
                let mut r = RECT::default();
                let _ = GetClientRect(hwnd, &mut r);
                let s = gfx::Surface::new(GetDC(None), r.right, r.bottom);
                for _ in 0..3 {
                    APP.with_borrow_mut(|a| a.as_mut().unwrap().paint(s.dc));
                    settle(700);
                }
                APP.with_borrow_mut(|a| a.as_mut().unwrap().paint(s.dc));
                save(name, &s);
            };
            settle(500);
            shot("awal");
            for page in ["history", "bookmarks", "downloads", "extensions"] {
                dispatch(Ev::Go(format!("gennium://{page}")));
                shot(page);
            }
            dispatch(Ev::Go("gennium://settings".into()));
            shot("tampilan");
            dispatch(Ev::Section(9));
            shot("tentang");
            dispatch(Ev::Cmd(app::Cmd::Burn));
            shot("meteor");
            if let Ok(url) = std::env::var("GENNIUM_SITUS") {
                dispatch(Ev::Go(url));
                settle(9000);
                shot("situs");
                println!("{}", std::fs::read_to_string(dir.join("riwayat.json")).unwrap_or_default());
                // The panel behind the lock.
                if let Some((x, y)) = APP.with_borrow(|a| a.as_ref().unwrap().lock_at()) {
                    dispatch(Ev::MouseMove(x, y, false));
                    dispatch(Ev::MouseDown(x, y, 0));
                    dispatch(Ev::MouseUp(x, y));
                    settle(1200);
                    if let Some(s) = APP.with_borrow(|a| a.as_ref().unwrap().menu_picture()) {
                        save("panel", &s);
                    }
                    dispatch(Ev::PopKey(VK_ESCAPE.0));
                }
                dispatch(Ev::Cmd(app::Cmd::NewTab));
                dispatch(Ev::Go("gennium://memory".into()));
                settle(2500);
                shot("memori");
                dispatch(Ev::Cmd(app::Cmd::NewTab));
                dispatch(Ev::Go("https://tidak-ada-gennium.example/".into()));
                settle(4000);
                shot("galat");
            }
            // Close like a user does; otherwise the pages are only dropped after this thread's storage is gone.
            let _ = DestroyWindow(hwnd);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
