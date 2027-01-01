//! Relations with the desktop and other browsers; the counterpart of the Windows parts of `src/shell.rs`.
use gtk4::prelude::*;
use gtk4::{gio, glib};
use std::ffi::{c_char, c_int, c_void};
use std::path::{Path, PathBuf};

/// Name of the file that describes Gennium to the desktop.
pub const ID: &str = "io.github.mubaroqadb.Gennium";

/// Open an address or a file the way a double click would.
pub fn open(what: &str) {
    let url = if what.contains(':') && !what.starts_with('/') { what.to_string() } else { gio::File::for_path(what).uri().to_string() };
    let _ = gio::AppInfo::launch_default_for_uri(&url, gio::AppLaunchContext::NONE);
}

/// Open the folder of a file with the file selected. Not every file manager can do that; then only the folder.
pub fn show_file(f: &Path) {
    let url = gio::File::for_path(f).uri().to_string();
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE);
    let shown = bus.and_then(|b| {
        b.call_sync(
            Some("org.freedesktop.FileManager1"), "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1", "ShowItems",
            Some(&(vec![url], "").to_variant()), None, gio::DBusCallFlags::NONE, 3000, gio::Cancellable::NONE,
        )
    });
    if let (Err(_), Some(d)) = (shown, f.parent()) {
        open(&d.to_string_lossy());
    }
}

/// The settings of the desktop for notifications.
pub fn open_notes() {
    for (program, page) in [("gnome-control-center", "notifications"), ("systemsettings", "kcm_notifications")] {
        if std::process::Command::new(program).arg(page).spawn().is_ok() {
            return;
        }
    }
}

/// The name of the program that would open an address. None: there is none.
pub fn program_for(url: &str) -> Option<String> {
    let app = gio::AppInfo::default_for_uri_scheme(url.split(':').next()?)?;
    Some(app.display_name().to_string())
}

fn own() -> Option<gio::AppInfo> {
    let name = format!("{ID}.desktop");
    gio::AppInfo::all().into_iter().find(|a| a.id().is_some_and(|i| i == name))
}

/// Gennium is already the default browser for https addresses.
pub fn is_default() -> bool {
    gio::AppInfo::default_for_uri_scheme("https").and_then(|a| a.id()).is_some_and(|i| i == format!("{ID}.desktop"))
}

/// Make Gennium the default browser. It has to be installed for that.
pub fn ask_default() -> windows::core::Result<()> {
    let e = |e: String| windows::core::Error::new(e);
    let own = own().ok_or_else(|| e(format!("{ID}.desktop")))?;
    for kind in ["x-scheme-handler/https", "x-scheme-handler/http", "text/html"] {
        own.set_as_default_for_type(kind).map_err(|x| e(x.message().into()))?;
    }
    Ok(())
}

fn home() -> PathBuf {
    glib::home_dir()
}

/// Where programs keep their data.
pub fn data() -> PathBuf {
    glib::user_data_dir()
}

/// The folder below which other browsers keep their profiles.
pub fn profiles() -> PathBuf {
    home()
}

pub fn downloads() -> PathBuf {
    glib::user_special_dir(glib::UserDirectory::Downloads).unwrap_or_else(|| home().join("Downloads"))
}

type Homes = Vec<(&'static str, PathBuf)>;

/// Where browsers based on Chromium and on Firefox keep their profiles, also those from Snap and Flatpak.
pub fn browsers(root: &Path, _: &Path) -> (Homes, Homes) {
    let at = |l: &[(&'static str, &str)]| l.iter().map(|(n, p)| (*n, root.join(p))).collect();
    let chromiums = at(&[
        ("Chrome", ".config/google-chrome"),
        ("Chrome", ".var/app/com.google.Chrome/config/google-chrome"),
        ("Edge", ".config/microsoft-edge"),
        ("Brave", ".config/BraveSoftware/Brave-Browser"),
        ("Brave", "snap/brave/current/.config/BraveSoftware/Brave-Browser"),
        ("Brave", ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser"),
        ("Helium", ".config/net.imput.helium"),
        ("Vivaldi", ".config/vivaldi"),
        ("Chromium", ".config/chromium"),
        ("Chromium", "snap/chromium/common/chromium"),
        ("Chromium", ".var/app/org.chromium.Chromium/config/chromium"),
        ("Yandex", ".config/yandex-browser"),
        ("Opera", ".config/opera"),
    ]);
    let foxes = at(&[
        ("Firefox", ".mozilla/firefox"),
        ("Firefox", ".config/mozilla/firefox"),
        ("Firefox", "snap/firefox/common/.mozilla/firefox"),
        ("Firefox", ".var/app/org.mozilla.firefox/.mozilla/firefox"),
        ("LibreWolf", ".librewolf"),
        ("Waterfox", ".waterfox"),
        ("Zen", ".zen"),
    ]);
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

/// The SQLite that WebKitGTK uses as well: open, close, prepare, step, finalize, text, and size of a column.
pub fn sqlite() -> (Open, One, Prepare, One, One, Text, Size) {
    (sqlite3_open_v2, sqlite3_close, sqlite3_prepare_v2, sqlite3_step, sqlite3_finalize, sqlite3_column_text, sqlite3_column_bytes)
}

pub use windows::host::idle_ms;

/// Only extensions ask whether the screen is locked, and there are none.
pub fn watch_lock() -> bool {
    false
}

/// Empty when no language is set up, which these settings call "C".
fn spoken(keys: &[&str]) -> String {
    let v = keys.iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).unwrap_or_default();
    let v = v.split(['.', '@', ':']).next().unwrap_or("").replace('_', "-");
    if v == "C" || v == "POSIX" { String::new() } else { v }
}

/// The language of the desktop, such as `en-ID`.
pub fn system_language() -> String {
    spoken(&["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"])
}

/// Language and region of the user, such as `id-ID`.
pub fn region() -> String {
    spoken(&["LC_ALL", "LC_MESSAGES", "LANG"])
}

/// Linux checks no files for where they came from.
pub fn mark_web(_path: &Path, _host: &str) {}

/// Give up everything that opening a picture does not need: from here on the kernel refuses all calls but those for
/// memory, for reading the picture, and for answering. False: that failed, and nothing may be opened.
pub fn lock_in() -> bool {
    // A picture that breaks this process is just no logo.
    extern "C" fn leave(_: c_int) {
        unsafe { libc::_exit(1) }
    }
    const ALLOWED: [i64; 24] = [
        libc::SYS_read, libc::SYS_write, libc::SYS_readv, libc::SYS_writev, libc::SYS_close, libc::SYS_exit, libc::SYS_exit_group, libc::SYS_rt_sigreturn, libc::SYS_rt_sigprocmask,
        libc::SYS_rt_sigaction, libc::SYS_sigaltstack, libc::SYS_mmap, libc::SYS_munmap, libc::SYS_mremap, libc::SYS_mprotect, libc::SYS_madvise, libc::SYS_brk, libc::SYS_futex,
        libc::SYS_clock_gettime, libc::SYS_getrandom, libc::SYS_sched_yield, libc::SYS_restart_syscall, libc::SYS_fstat, libc::SYS_lseek,
    ];
    const ARCH: u32 = if cfg!(target_arch = "aarch64") { 0xC000_00B7 } else { 0xC000_003E };
    let step = |code: u32, k: u32, jt: u8, jf: u8| libc::sock_filter { code: code as u16, jt, jf, k };
    let (load, equal, answer) = (libc::BPF_LD | libc::BPF_W | libc::BPF_ABS, libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K, libc::BPF_RET | libc::BPF_K);
    let refuse = libc::SECCOMP_RET_ERRNO | libc::EPERM as u32;
    // The kind of processor decides what the numbers mean, so it is compared first.
    let mut rules = vec![step(load, 4, 0, 0), step(equal, ARCH, 1, 0), step(answer, refuse, 0, 0), step(load, 0, 0, 0)];
    for n in ALLOWED {
        rules.extend([step(equal, n as u32, 0, 1), step(answer, libc::SECCOMP_RET_ALLOW, 0, 0)]);
    }
    rules.push(step(answer, refuse, 0, 0));
    let all = libc::sock_fprog { len: rules.len() as u16, filter: rules.as_mut_ptr() };
    // SAFETY: the handler only ends the process; the limits and the rules have the declared shapes, and the kernel copies them.
    unsafe {
        for n in [libc::SIGILL, libc::SIGTRAP, libc::SIGABRT, libc::SIGFPE, libc::SIGBUS, libc::SIGSEGV, libc::SIGSYS, libc::SIGXCPU] {
            libc::signal(n, leave as extern "C" fn(c_int) as libc::sighandler_t);
        }
        libc::setrlimit(libc::RLIMIT_CPU, &libc::rlimit { rlim_cur: 4, rlim_max: 4 }) == 0
            && libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) == 0
            && libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &all as *const _) == 0
    }
}
