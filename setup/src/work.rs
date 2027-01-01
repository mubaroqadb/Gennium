//! The installer's real work: files, shortcuts, and the Windows application list. Everything is per user.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use windows::core::{w, Interface, Result as Win, HSTRING, PCWSTR, PWSTR};
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::{FindResourceW, LoadResource, LockResource, SizeofResource};
use windows::Win32::System::Registry::*;
use windows::Win32::System::RestartManager::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;

const KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gennium");

/// What belongs into the folder, with Gennium.exe last: it only takes the lists it was built with. Both are ordinary
/// resources (see build.rs) so that antivirus programs and curious users can find and inspect them.
const PARTS: [(&str, usize); 2] = [("blocker.zip", 2), ("Gennium.exe", 1)];

fn part(id: usize) -> &'static [u8] {
    unsafe {
        let r = FindResourceW(None, PCWSTR(id as _), PCWSTR(10 as _)); // RT_RCDATA
        let n = SizeofResource(None, r) as usize;
        match LoadResource(None, r) {
            Ok(g) if n > 0 => std::slice::from_raw_parts(LockResource(g) as *const u8, n),
            _ => &[],
        }
    }
}

/// The application is open, so its files cannot be replaced.
pub const BUSY: &str = "Tutup Gennium dulu, lalu coba lagi";

fn env(name: &str) -> PathBuf {
    std::env::var_os(name).unwrap_or_default().into()
}
pub fn home() -> PathBuf {
    env("LOCALAPPDATA").join("Programs").join("Gennium")
}
pub fn data() -> PathBuf {
    env("LOCALAPPDATA").join("Gennium")
}
fn links() -> [PathBuf; 2] {
    let desk = unsafe { SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None) }
        .ok()
        .map(|p| unsafe {
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as _));
            PathBuf::from(s)
        })
        .unwrap_or_default();
    [desk.join("Gennium.lnk"), env("APPDATA").join("Microsoft\\Windows\\Start Menu\\Programs\\Gennium.lnk")]
}

/// WebView2 Runtime is installed for all users or for this user.
pub fn has_webview() -> bool {
    let id = "Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    [(HKEY_LOCAL_MACHINE, "SOFTWARE\\WOW6432Node\\"), (HKEY_LOCAL_MACHINE, "SOFTWARE\\"), (HKEY_CURRENT_USER, "Software\\")].iter().any(|(root, pre)| {
        let (mut b, mut n) = ([0u16; 64], 128u32);
        let k = HSTRING::from(format!("{pre}{id}"));
        let r = unsafe { RegGetValueW(*root, &k, w!("pv"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
        let v = String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1).min(64)]);
        r.is_ok() && !v.is_empty() && v != "0.0.0.0"
    })
}

/// An installed Gennium: its exe and version. The exe must really exist, not just its registration.
pub fn installed() -> Option<(PathBuf, String)> {
    let exe = home().join("Gennium.exe");
    if !exe.exists() {
        return None;
    }
    let (mut b, mut n) = ([0u16; 64], 128u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, w!("DisplayVersion"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    let v = if r.is_ok() { String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1).min(64)]) } else { String::new() };
    Some((exe, v))
}

/// Version order for comparison. An unreadable version counts as the oldest.
pub fn order(v: &str) -> [u32; 3] {
    let mut n = [0; 3];
    for (o, p) in n.iter_mut().zip(v.split('.')) {
        *o = p.parse().unwrap_or(0);
    }
    n
}

fn link(at: &Path, exe: &Path) -> Win<()> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe))?;
        l.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe)))?;
        l.SetDescription(w!("Gennium Browser"))?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true)
    }
}

fn set(name: PCWSTR, v: &str) {
    let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KEY, name, REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2) };
}
fn set_num(name: PCWSTR, v: u32) {
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KEY, name, REG_DWORD.0, Some(&v as *const u32 as _), 4) };
}

/// Wait until the exe is no longer in use. A file that does not exist counts as free.
fn free(exe: &Path, wait: Duration) -> bool {
    let end = Instant::now() + wait;
    loop {
        if !exe.exists() || std::fs::OpenOptions::new().write(true).open(exe).is_ok() {
            return true;
        }
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// How long Gennium may take to quit once its window is gone. It holds finished downloads for up to 8 seconds.
const QUITS: Duration = Duration::from_secs(10);

/// The same for Gennium itself; `wait` is for its window to close. Versions up to 1.4.0 never quit after they had shown a
/// notification: the window is gone, but the process stays and keeps the exe. What is left of it is ended, never one with
/// a window.
fn closed(exe: &Path, wait: Duration, quits: Duration) -> bool {
    let start = Instant::now();
    let mut bare: Option<Instant> = None;
    while !free(exe, Duration::ZERO) {
        if has_window() {
            bare = None;
            if start.elapsed() > wait {
                return false;
            }
        } else if bare.get_or_insert_with(Instant::now).elapsed() > quits {
            return end(exe) && free(exe, Duration::from_secs(3));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    true
}

/// End what still runs of this program. The Restart Manager does it, the part of Windows that is made for installers: it
/// knows which programs hold a file and closes them. Going through all programs to end one is what malware does, and virus
/// scanners took the installer for it. Nothing is ended when another program holds the file too.
fn end(exe: &Path) -> bool {
    let (mut id, mut key) = (0, [0u16; CCH_RM_SESSION_KEY as usize + 1]);
    let file = HSTRING::from(exe);
    let mut all = vec![RM_PROCESS_INFO::default(); 16];
    let (mut needed, mut n, mut why) = (0, all.len() as u32, 0);
    // SAFETY: the name of the session gets the room it needs, and the list is as long as `n` says.
    unsafe {
        if RmStartSession(&mut id, None, PWSTR(key.as_mut_ptr())).is_err() {
            return false;
        }
        let known = RmRegisterResources(id, Some(&[PCWSTR(file.as_ptr())]), None, None).is_ok()
            && RmGetList(id, &mut needed, &mut n, Some(all.as_mut_ptr()), &mut why).is_ok();
        let ours = known && n > 0 && all[..n as usize].iter().all(|p| String::from_utf16_lossy(&p.strAppName).starts_with("Gennium"));
        let done = ours && RmShutdown(id, RmForceShutdown.0 as u32, None).is_ok();
        let _ = RmEndSession(id);
        done
    }
}

/// Whether Gennium shows a window.
fn has_window() -> bool {
    unsafe { FindWindowExW(None, None, w!("GenniumJendela"), None) }.is_ok()
}

/// Write next to it first and then swap, so that the old exe stays intact when the disk is full.
fn put(dir: &Path) -> Result<(), String> {
    for (name, id) in PARTS {
        let (file, all) = (dir.join(name), part(id));
        if all.is_empty() {
            return Err(name.into());
        }
        let new = file.with_extension("new");
        let r = std::fs::write(&new, all).and_then(|_| std::fs::rename(&new, &file));
        if r.is_err() {
            let _ = std::fs::remove_file(&new);
        }
        r.map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn install(desktop: bool, start: bool, lang: usize, step: impl Fn(f32)) -> Result<PathBuf, String> {
    let dir = home();
    let exe = dir.join("Gennium.exe");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if !closed(&exe, Duration::from_millis(1500), QUITS) {
        return Err(BUSY.into());
    }
    step(0.2);
    put(&dir)?;
    step(0.6);
    let un = dir.join("Uninstall.exe");
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    if me != un {
        std::fs::copy(&me, &un).map_err(|e| e.to_string())?;
    }
    step(0.75);
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    for (at, on) in links().iter().zip([desktop, start]) {
        if on {
            link(at, &exe).map_err(|e| e.to_string())?;
        }
    }
    step(0.9);
    let q = |p: &Path| format!("\"{}\"", p.display());
    set(w!("DisplayName"), "Gennium");
    set(w!("DisplayVersion"), env!("CARGO_PKG_VERSION"));
    set(w!("Publisher"), "Gennium");
    set(w!("DisplayIcon"), &q(&exe));
    set(w!("InstallLocation"), &dir.display().to_string());
    set(w!("UninstallString"), &format!("{} --uninstall", q(&un)));
    set(w!("QuietUninstallString"), &format!("{} --uninstall --silent", q(&un)));
    set_num(w!("NoModify"), 1);
    set_num(w!("NoRepair"), 1);
    set_num(w!("EstimatedSize"), ((PARTS.iter().map(|p| part(p.1).len()).sum::<usize>() + std::fs::metadata(&un).map_or(0, |m| m.len() as usize)) / 1024) as u32);
    // The language chosen in the installer is used by Gennium when it first opens.
    let cfg = data().join("pengaturan.json");
    if !cfg.exists() {
        let _ = std::fs::create_dir_all(data()).and_then(|_| std::fs::write(&cfg, format!("{{\"lang\":{lang}}}")));
    }
    step(1.0);
    Ok(exe)
}

/// Replace the exe that called for the update after it has closed. Shortcuts and data are not touched.
pub fn update(exe: &Path, step: impl Fn(f32)) -> Result<PathBuf, String> {
    if !exe.file_name().is_some_and(|n| n.eq_ignore_ascii_case("gennium.exe")) || !exe.exists() {
        return Err(exe.display().to_string());
    }
    if !closed(exe, Duration::from_secs(20), QUITS) {
        return Err(BUSY.into());
    }
    step(0.4);
    put(exe.parent().unwrap_or(exe))?;
    step(0.8);
    if exe == home().join("Gennium.exe") {
        let _ = std::env::current_exe().and_then(|me| std::fs::copy(me, home().join("Uninstall.exe")));
        set(w!("DisplayVersion"), env!("CARGO_PKG_VERSION"));
    }
    step(1.0);
    Ok(exe.into())
}

/// Only Gennium's own files are deleted; the installation folder is removed when it is empty.
pub fn uninstall(with_data: bool, step: impl Fn(f32)) -> Result<PathBuf, String> {
    let dir = home();
    let exe = dir.join("Gennium.exe");
    if !closed(&exe, Duration::from_millis(1500), QUITS) {
        return Err(BUSY.into());
    }
    let gone = |p: &Path| match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    };
    for (name, _) in PARTS {
        gone(&dir.join(name))?;
    }
    step(0.3);
    let un = dir.join("Uninstall.exe");
    if std::env::current_exe().is_ok_and(|me| me == un) {
        // Silent mode runs directly from here. A running exe cannot be deleted, but it can be moved.
        // The temporary folder may be on another drive, where moving is impossible: then it goes next door.
        let name = format!("{ASIDE}{}.exe", std::process::id());
        std::fs::rename(&un, std::env::temp_dir().join(&name)).or_else(|_| std::fs::rename(&un, dir.with_file_name(&name))).map_err(|e| e.to_string())?;
    } else {
        // The original Uninstall.exe has just closed itself; give it a moment.
        free(&un, Duration::from_secs(5));
        gone(&un)?;
    }
    let _ = std::fs::remove_dir(&dir);
    step(0.5);
    for l in links() {
        gone(&l)?;
    }
    let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, KEY) };
    // The browser registration Gennium creates when the user makes it the default.
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Classes\\GenniumHTML"));
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Classes\\AppUserModelId\\Gennium.Browser"));
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Clients\\StartMenuInternet\\Gennium"));
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, w!("Software\\RegisteredApplications"), w!("Gennium"));
    }
    step(0.7);
    if with_data && data().exists() {
        std::fs::remove_dir_all(data()).map_err(|e| e.to_string())?;
    }
    step(1.0);
    Ok(dir)
}

/// An exe cannot delete itself, so uninstalling runs from a copy in the temporary folder.
pub fn move_to_temp() -> bool {
    let Ok(me) = std::env::current_exe() else { return false };
    if me.parent() != Some(home().as_path()) {
        return false;
    }
    let copy = std::env::temp_dir().join(format!("{ASIDE}{}.exe", std::process::id()));
    std::fs::copy(&me, &copy).is_ok() && Command::new(&copy).arg("--uninstall").spawn().is_ok()
}

/// Name of an uninstaller that was moved or copied out of the installation folder.
const ASIDE: &str = "gennium-uninstall-";

/// Delete uninstallers left behind by an earlier run. A running program cannot delete itself, and starting a
/// hidden command prompt to do it afterwards is what malware does, so the file simply waits in the temporary
/// folder. The one that is running is still in use and stays.
pub fn tidy() {
    for dir in [Some(std::env::temp_dir()), home().parent().map(PathBuf::from)].into_iter().flatten() {
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            let id = name.strip_prefix(ASIDE).and_then(|n| n.strip_suffix(".exe"));
            if id.is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())) {
                let _ = std::fs::remove_file(f.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::process::CommandExt;

    /// Not a test: a program that stays, for the one below.
    #[test]
    #[ignore]
    fn stay() {
        std::thread::sleep(Duration::from_secs(20));
    }

    /// A Gennium that has closed its window but does not quit must not stand in the way of an update.
    #[test]
    fn what_is_left_is_ended() {
        let dir = std::env::temp_dir().join(format!("gennium-sisa-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("Gennium.exe");
        assert!(closed(&exe, Duration::ZERO, Duration::ZERO)); // not there at all
        std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        // Without a console, like Gennium itself.
        let mut left = Command::new(&exe).args(["--exact", "work::tests::stay", "--ignored"]).creation_flags(8).stdout(std::process::Stdio::null()).spawn().unwrap();
        std::thread::sleep(Duration::from_millis(500));
        assert!(!free(&exe, Duration::ZERO) && !has_window());
        let start = Instant::now();
        assert!(closed(&exe, Duration::ZERO, Duration::from_secs(2)));
        assert!(start.elapsed() > Duration::from_secs(2) && left.try_wait().unwrap().is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
