//! Relations with macOS and other browsers; the counterpart of the Windows parts of `src/shell.rs`.
use objc2::AnyThread;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::*;
use std::ffi::{c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Open an address or a file the way a double click would.
pub fn open(what: &str) {
    let _ = std::process::Command::new("/usr/bin/open").arg(what).spawn();
}

/// Open the folder of a file with the file selected.
pub fn show_file(f: &Path) {
    let _ = std::process::Command::new("/usr/bin/open").arg("-R").arg(f).spawn();
}

/// The settings of macOS for notifications.
pub fn open_notes() {
    open("x-apple.systempreferences:com.apple.Notifications-Settings.extension");
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| ".".into()))
}

/// Where programs keep their data, and so also other browsers their profiles.
pub fn data() -> PathBuf {
    home().join("Library/Application Support")
}
pub use data as profiles;

pub fn downloads() -> PathBuf {
    home().join("Downloads")
}

/// The name of the program macOS would open an address with. None: there is none.
pub fn program_for(url: &str) -> Option<String> {
    let u = NSURL::URLWithString(&NSString::from_str(url))?;
    let app = NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&u).and_then(|a| a.path());
    #[cfg(feature = "uji")] // lets a script see the question without a program that would really open
    if app.is_none() && url.starts_with("gennium-uji") {
        return Some("Uji".into());
    }
    let name = NSFileManager::defaultManager().displayNameAtPath(&*app?).to_string();
    Some(name.strip_suffix(".app").unwrap_or(&name).into())
}

/// The application Gennium runs from; none when the bare program was started.
fn bundle() -> Option<objc2::rc::Retained<NSURL>> {
    let b = NSBundle::mainBundle();
    b.bundleIdentifier().map(|_| b.bundleURL())
}

/// Gennium is already the default browser for https addresses.
pub fn is_default() -> bool {
    let Some(own) = bundle() else { return false };
    let Some(any) = NSURL::URLWithString(ns_string!("https://example.com/")) else { return false };
    let now = NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&any);
    now.and_then(|u| u.path()).is_some_and(|p| Some(p) == own.path())
}

/// macOS asks the user itself; the answer covers http and https.
pub fn ask_default() -> windows::core::Result<()> {
    let own = bundle().ok_or_else(|| windows::core::Error::new("Gennium.app"))?;
    for scheme in ["https", "http"] {
        NSWorkspace::sharedWorkspace().setDefaultApplicationAtURL_toOpenURLsWithScheme_completionHandler(&own, &NSString::from_str(scheme), None);
    }
    Ok(())
}

type Homes = Vec<(&'static str, PathBuf)>;

/// Where browsers based on Chromium and on Firefox keep their profiles.
pub fn browsers(root: &Path, _: &Path) -> (Homes, Homes) {
    let at = |l: &[(&'static str, &str)]| l.iter().map(|(n, p)| (*n, root.join(p))).collect();
    let chromiums = at(&[
        ("Chrome", "Google/Chrome"),
        ("Edge", "Microsoft Edge"),
        ("Brave", "BraveSoftware/Brave-Browser"),
        ("Arc", "Arc/User Data"),
        ("Helium", "net.imput.helium"),
        ("Vivaldi", "Vivaldi"),
        ("Chromium", "Chromium"),
        ("Yandex", "Yandex/YandexBrowser"),
        ("Opera", "com.operasoftware.Opera"),
        ("Opera GX", "com.operasoftware.OperaGX"),
    ]);
    let foxes = at(&[("Firefox", "Firefox/Profiles"), ("LibreWolf", "librewolf/Profiles"), ("Waterfox", "Waterfox/Profiles"), ("Zen", "zen/Profiles")]);
    (chromiums, foxes)
}

type Db = *mut c_void;

#[link(name = "sqlite3")]
unsafe extern "system" {
    fn sqlite3_open_v2(file: *const c_char, db: *mut Db, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close(db: Db) -> c_int;
    fn sqlite3_prepare_v2(db: Db, sql: *const c_char, n: c_int, q: *mut Db, tail: *mut *const c_char) -> c_int;
    fn sqlite3_step(q: Db) -> c_int;
    fn sqlite3_finalize(q: Db) -> c_int;
    fn sqlite3_column_text(q: Db, i: c_int) -> *const u8;
    fn sqlite3_column_bytes(q: Db, i: c_int) -> c_int;
}

type Open = unsafe extern "system" fn(*const c_char, *mut Db, c_int, *const c_char) -> c_int;
type Prepare = unsafe extern "system" fn(Db, *const c_char, c_int, *mut Db, *mut *const c_char) -> c_int;
type One = unsafe extern "system" fn(Db) -> c_int;
type Text = unsafe extern "system" fn(Db, c_int) -> *const u8;
type Size = unsafe extern "system" fn(Db, c_int) -> c_int;

/// The SQLite that comes with macOS: open, close, prepare, step, finalize, text, and size of a column.
pub fn sqlite() -> (Open, One, Prepare, One, One, Text, Size) {
    (sqlite3_open_v2, sqlite3_close, sqlite3_prepare_v2, sqlite3_step, sqlite3_finalize, sqlite3_column_text, sqlite3_column_bytes)
}

/// How long the user has not touched the mouse or keyboard.
pub fn idle_ms() -> u32 {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: i32, kind: u32) -> f64;
    }
    // Of the whole session, and any kind of input.
    (unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) } * 1000.0).clamp(0.0, u32::MAX as f64) as u32
}

/// When the screen was last seen locked, in milliseconds since 1970.
static LOCKED: AtomicU64 = AtomicU64::new(0);

/// Look whether the screen is locked. Called every few seconds, so that a lock in between is not missed.
pub fn watch_lock() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGSessionCopyCurrentDictionary() -> *mut NSDictionary<NSString, NSObject>;
    }
    // SAFETY: null, or a dictionary that belongs to us.
    let d = unsafe { objc2::rc::Retained::from_raw(CGSessionCopyCurrentDictionary()) };
    let on = d.and_then(|d| d.objectForKey(ns_string!("CGSSessionScreenIsLocked"))).and_then(|v| v.downcast::<NSNumber>().ok()).is_some_and(|v| v.as_bool());
    if on {
        LOCKED.store(millis(), Relaxed);
    }
    on
}

fn millis() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// The answer to `mac/ekstensi.js`: whether the computer has been idle for `secs` seconds or is locked, what time it is,
/// and when the screen was last locked.
pub fn rest_state(secs: i64) -> String {
    let state = match () {
        _ if watch_lock() => "locked",
        _ if idle_ms() as i64 >= secs.max(15) * 1000 => "idle",
        _ => "active",
    };
    serde_json::json!({ "state": state, "time": millis(), "locked": LOCKED.load(Relaxed) }).to_string()
}

/// The language macOS speaks, such as `en-ID`.
pub fn system_language() -> String {
    NSLocale::preferredLanguages().firstObject().map_or(String::new(), |l| l.to_string())
}

/// Language and region of the user, such as `id-ID`.
pub fn region() -> String {
    NSLocale::currentLocale().localeIdentifier().to_string().split('@').next().unwrap_or("").replace('_', "-")
}

/// Mark a file as coming from the internet, so that macOS checks it before it is opened.
pub fn mark_web(path: &Path, host: &str) {
    unsafe extern "C" {
        fn setxattr(path: *const c_char, name: *const c_char, value: *const c_void, size: usize, position: u32, options: c_int) -> c_int;
    }
    if host.is_empty() || host.starts_with("localhost") || host.starts_with("127.") {
        return;
    }
    let Ok(file) = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()) else { return };
    let v = format!("0081;{:x};{};{}", crate::store::now(), crate::look::NAME, NSUUID::init(NSUUID::alloc()).UUIDString());
    // XATTR_CREATE: a mark that is already there stays.
    unsafe { setxattr(file.as_ptr(), c"com.apple.quarantine".as_ptr(), v.as_ptr() as _, v.len(), 0, 2) };
}
