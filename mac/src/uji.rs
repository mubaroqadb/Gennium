//! For checking the interface by script, without touching the mouse and keyboard of whoever sits at the Mac. Only in
//! builds with `--features uji`. The file named by GENNIUM_UJI (a FIFO) takes one command per line:
//!
//! ```text
//! klik X Y     press and release the left button; positions are points from the top left
//! dobel X Y    double click        kanan X Y   right button        tengah X Y  middle button
//! klikcmd X Y  with Command held   klikshift X Y  with Shift held   status      write the state of the window to stderr
//! geser X Y    move the mouse      tarik X Y X2 Y2   drag
//! gulir X Y N  scroll by N points
//! tombol CODE [cmd] [shift] [alt] [ctrl]   a key by its number
//! ketik TEXT   type a text into whatever has the keyboard
//! js TEXT      run a script on the page in front
//! buka URL     open a page in a tab behind the one in front
//! dialog [T]   write the texts of the open dialog to stderr, then press the button or box titled T
//! ekstensi     write to stderr which extensions run, and their errors
//! keluar       Quit, as chosen in the menu
//! kunci        which window has the keyboard, to stderr
//! tab N        bring the tab with this number to the front, from 0
//! tab          write what every tab is doing to stderr
//! padamkan     free the memory of all other tabs
//! cari TEXT    search the settings or bookmarks; their box only takes keys in the window of the user
//! ekspor FILE  as if this file was chosen for the export of all data
//! impor FILE   the same for the import
//! bookmark FILE   as if this file was chosen for the import of bookmarks
//! usik         ask everything of the tabs that sleep; a frozen page must not end the program
//! ```
//! Clicks go to the menu or dialog when one is open, and to the main window otherwise.
use objc2::rc::Retained;
use objc2_app_kit::*;
use objc2_foundation::*;
use std::io::BufRead;
use windows::host::{self, mtm};

pub fn start() {
    let Some(path) = std::env::var_os("GENNIUM_UJI") else { return };
    std::thread::spawn(move || loop {
        let Ok(f) = std::fs::File::open(&path) else { return };
        for l in std::io::BufReader::new(f).lines().map_while(Result::ok) {
            host::later(move || run(&l));
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
    });
}

fn target() -> Option<Retained<NSWindow>> {
    let app = NSApplication::sharedApplication(mtm());
    let (_, menu) = crate::POPS.get();
    host::place(menu).map(|p| p.1).filter(|w| w.isVisible()).or_else(|| app.modalWindow()).or_else(|| host::place(host::hwnd(host::MAIN)).map(|p| p.1))
}

fn mouse(kind: NSEventType, x: f64, y: f64, clicks: isize) {
    press(kind, x, y, clicks, NSEventModifierFlags::empty());
}

fn press(kind: NSEventType, x: f64, y: f64, clicks: isize, flags: NSEventModifierFlags) {
    let Some(w) = target() else { return };
    let tall = w.contentView().map_or(0.0, |v| v.frame().size.height);
    let e = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        kind, NSPoint::new(x, tall - y), flags, NSProcessInfo::processInfo().systemUptime(), w.windowNumber(), None, 0, clicks, 1.0,
    );
    if let Some(e) = e {
        NSApplication::sharedApplication(mtm()).postEvent_atStart(&e, false);
    }
}

fn glide(x: f64, y: f64) {
    let Some(w) = target() else { return };
    let Some(v) = w.contentView() else { return };
    let e = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::MouseMoved, NSPoint::new(x, v.frame().size.height - y), NSEventModifierFlags::empty(), NSProcessInfo::processInfo().systemUptime(), w.windowNumber(), None, 0, 0, 1.0,
    );
    if let Some(e) = e {
        v.mouseMoved(&e);
    }
}

fn middle(x: f64, y: f64) {
    use objc2_core_graphics::{CGEvent, CGEventField, CGEventType, CGMouseButton};
    let Some(w) = target() else { return };
    let tall = w.contentView().map_or(0.0, |v| v.frame().size.height);
    let at = w.convertPointToScreen(NSPoint::new(x, tall - y));
    let floor = NSScreen::screens(mtm()).firstObject().map_or(0.0, |s| s.frame().size.height);
    for kind in [CGEventType::OtherMouseDown, CGEventType::OtherMouseUp] {
        let e = CGEvent::new_mouse_event(None, kind, NSPoint::new(at.x, floor - at.y), CGMouseButton::Center);
        CGEvent::set_integer_value_field(e.as_deref(), CGEventField::MouseEventClickState, 1);
        CGEvent::set_integer_value_field(e.as_deref(), CGEventField::MouseEventWindowUnderMousePointer, w.windowNumber() as i64);
        CGEvent::set_integer_value_field(e.as_deref(), CGEventField(51), w.windowNumber() as i64);
        if let Some(e) = e.and_then(|e| NSEvent::eventWithCGEvent(&e)) {
            w.sendEvent(&e);
        }
    }
}

fn key(code: u16, text: &str, flags: NSEventModifierFlags) {
    let Some(w) = NSApplication::sharedApplication(mtm()).keyWindow().or_else(target) else { return };
    let t = NSString::from_str(text);
    for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
        let e = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            kind, NSPoint::ZERO, flags, NSProcessInfo::processInfo().systemUptime(), w.windowNumber(), None, &t, &t, false, code,
        );
        if let Some(e) = e {
            NSApplication::sharedApplication(mtm()).postEvent_atStart(&e, false);
        }
    }
}

/// Everything inside a view, at any depth.
fn parts(v: &NSView) -> Vec<Retained<NSView>> {
    v.subviews().iter().flat_map(|s| [vec![s.clone()], parts(&s)].concat()).collect()
}

fn run(l: &str) {
    let (what, rest) = l.split_once(' ').unwrap_or((l, ""));
    let n: Vec<f64> = rest.split(' ').filter_map(|v| v.parse().ok()).collect();
    use NSEventType as T;
    match (what, n.as_slice()) {
        ("klik", [x, y]) => [T::MouseMoved, T::LeftMouseDown, T::LeftMouseUp].into_iter().for_each(|k| mouse(k, *x, *y, 1)),
        ("dobel", [x, y]) => [(T::LeftMouseDown, 1), (T::LeftMouseUp, 1), (T::LeftMouseDown, 2), (T::LeftMouseUp, 2)].into_iter().for_each(|k| mouse(k.0, *x, *y, k.1)),
        ("kanan", [x, y]) => [T::RightMouseDown, T::RightMouseUp].into_iter().for_each(|k| mouse(k, *x, *y, 1)),
        ("klikshift", [x, y]) => [T::LeftMouseDown, T::LeftMouseUp].into_iter().for_each(|k| press(k, *x, *y, 1, NSEventModifierFlags::Shift)),
        ("klikcmd", [x, y]) => [T::LeftMouseDown, T::LeftMouseUp].into_iter().for_each(|k| press(k, *x, *y, 1, NSEventModifierFlags::Command)),
        // The number of the button cannot be given to an NSEvent, so the handler of the page is called with one from below.
        ("tengah", [x, y]) => middle(*x, *y),
        ("status", _) => {
            if let Some((_, w)) = host::place(host::hwnd(host::MAIN)) {
                let a = NSApplication::sharedApplication(mtm());
                let seen = w.occlusionState().contains(NSWindowOcclusionState::Visible);
                eprintln!("status: aktif={} kunci={} utama={} penuh={} terlihat={seen}", a.isActive(), w.isKeyWindow(), w.isMainWindow(), host::is_full());
            }
        }
        // The system only reports movements to the window in use, so this goes to the view itself.
        ("geser", [x, y]) => glide(*x, *y),
        ("tarik", [x, y, x2, y2]) => {
            mouse(T::LeftMouseDown, *x, *y, 1);
            (1..=8).for_each(|i| mouse(T::LeftMouseDragged, x + (x2 - x) * i as f64 / 8.0, y + (y2 - y) * i as f64 / 8.0, 1));
            mouse(T::LeftMouseUp, *x2, *y2, 1);
        }
        ("gulir", [_, _, by]) => _ = crate::hear(host::Event::Wheel((by * 120.0 / 90.0) as i32)),
        ("tombol", [code, ..]) => {
            let mut f = NSEventModifierFlags::empty();
            for (w, m) in [("cmd", NSEventModifierFlags::Command), ("shift", NSEventModifierFlags::Shift), ("alt", NSEventModifierFlags::Option), ("ctrl", NSEventModifierFlags::Control)] {
                if rest.split(' ').any(|r| r == w) {
                    f |= m;
                }
            }
            key(*code as u16, match *code as u16 { 36 => "\r", 53 => "\u{1b}", 48 => "\t", _ => "" }, f);
        }
        ("ketik", _) => rest.chars().for_each(|c| key(0, &c.to_string(), NSEventModifierFlags::empty())),
        ("js", _) => crate::with(|a| a.open_web().iter().for_each(|w| unsafe { w.evaluateJavaScript_completionHandler(&NSString::from_str(rest), None) })),
        ("dialog", _) => {
            let sheet = host::place(host::hwnd(host::MAIN)).and_then(|p| p.1.attachedSheet());
            let all = sheet.and_then(|s| s.contentView()).map(|v| parts(&v)).unwrap_or_default();
            let (buttons, texts): (Vec<_>, Vec<_>) = all.into_iter().partition(|v| v.downcast_ref::<NSButton>().is_some());
            let words = texts.iter().filter_map(|v| Some(v.downcast_ref::<NSTextField>()?.stringValue().to_string())).filter(|t| !t.is_empty());
            let names = buttons.iter().filter_map(|v| v.downcast_ref::<NSButton>()).filter(|b| !b.isHidden() && !b.title().is_empty());
            eprintln!("dialog: {:?} {:?}", words.collect::<Vec<_>>(), names.clone().map(|b| b.title().to_string()).collect::<Vec<_>>());
            for b in names.filter(|b| b.title().to_string() == rest) {
                unsafe { b.performClick(None) };
            }
        }
        ("ekstensi", _) => crate::with(|a| _ = a.open_web().and_then(|w| crate::engine::inner_of(&w)).map(|p| p.report_exts())),
        ("keluar", _) => NSApplication::sharedApplication(mtm()).terminate(None),
        ("kunci", _) => {
            let k = NSApplication::sharedApplication(mtm()).keyWindow();
            eprintln!("kunci: {:?} utama: {:?}", k.map(|w| (w.windowNumber(), w.isVisible(), w.className().to_string())), host::place(host::hwnd(host::MAIN)).map(|p| p.1.windowNumber()));
        }
        ("tab", [n]) => crate::app::post(crate::app::Ev::Cmd(crate::app::Cmd::TabN(*n as usize))),
        ("tab", _) => crate::with(|a| eprintln!("tab: {}", a.tab_states())),
        ("cari", _) => {
            crate::with(|a| _ = unsafe { windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(a.seek_box(), &windows::core::HSTRING::from(rest)) });
            crate::app::post(crate::app::Ev::Seek);
        }
        ("ekspor", _) => crate::app::post(crate::app::Ev::DataOut(rest.into())),
        ("impor", _) => crate::app::post(crate::app::Ev::DataIn(rest.into())),
        ("bookmark", _) => crate::app::post(crate::app::Ev::Import(String::new(), rest.into())),
        ("padamkan", _) => crate::app::post(crate::app::Ev::Douse),
        ("usik", _) => crate::with(|a| eprintln!("usik: {} tab", a.disturb_sleepers())),
        ("buka", _) => crate::with(|a| {
            if let Some(from) = a.open_web().and_then(|w| crate::engine::inner_of(&w)) {
                crate::app::post(crate::app::Ev::OpenBack(from.id, rest.into()));
            }
        }),
        _ => eprintln!("uji: {l}"),
    }
}
