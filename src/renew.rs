//! A portable Gennium on Windows puts a new version in its own place. By then `src/update.rs` has downloaded its package and
//! checked the signature. Windows does not let a running program be overwritten, but it may be renamed: so the old files step
//! aside, and come back if anything goes wrong. No installer has to run for it, and no copy of Gennium from another folder.
use std::io::{Error, Result};
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId};

const EXE: &str = "Gennium.exe";
/// Gennium.exe comes last, because it only takes the lists that it was built with. The texts stay away where they are not.
const PARTS: [(&str, bool); 5] = [("LICENSE.txt", false), ("NOTICE.txt", false), ("THIRD-PARTY.txt", false), ("blocker.zip", true), (EXE, true)];
/// The new files wait in this folder next to the old ones, so they only have to be renamed.
const WAIT: &str = "Gennium.new";

fn folder() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.into())
}

/// Gennium may write into its folder.
pub fn able() -> bool {
    folder().is_some_and(|f| {
        let new = f.join(WAIT);
        std::fs::create_dir_all(&new).is_ok() && std::fs::remove_dir_all(&new).is_ok()
    })
}

/// Private windows and other profiles are programs of their own, made from the same files.
pub fn others() -> bool {
    let file = |pid| unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut b, mut n) = ([0; 1024], 1024);
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        r.ok().and_then(|_| PathBuf::from(std::ffi::OsString::from_wide(&b[..n as usize])).canonicalize().ok())
    };
    let (own, mut last) = (file(std::process::id()), None);
    // SAFETY: Windows checks the window, and the place for the number of its program is there.
    while let Ok(w) = unsafe { FindWindowExW(None, last, crate::CLASS, PCWSTR::null()) } {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(w, Some(&mut pid)) };
        if pid != std::process::id() && own.is_some() && file(pid) == own {
            return true;
        }
        last = Some(w);
    }
    false
}

/// Open the package next to the old files.
pub fn stage(package: &Path) -> std::result::Result<PathBuf, String> {
    let new = folder().ok_or(EXE)?.join(WAIT);
    let _ = std::fs::remove_dir_all(&new);
    let raw = std::fs::read(package).map_err(|e| e.to_string())?;
    let whole = crate::zip::unpack(&raw, &new, 100_000_000).is_some() && PARTS.iter().all(|p| new.join("Gennium").join(p.0).is_file());
    if !whole {
        let _ = std::fs::remove_dir_all(&new);
        return Err(package.display().to_string());
    }
    Ok(new)
}

/// The new files take their place, and Gennium opens again. `free` runs before that: whatever two of them cannot share.
pub fn finish(new: &Path, free: impl FnOnce()) -> Result<()> {
    let exe = std::env::current_exe()?;
    let done = swap(new, &exe);
    let _ = std::fs::remove_dir_all(new);
    let done = done?;
    free();
    let args = std::env::args().filter(|a| a.starts_with("--profile="));
    std::process::Command::new(&exe).args(args).spawn().map(|_| ()).inspect_err(|_| back(&done))
}

/// Where a file came from or goes to, and the name under which the old one stepped aside.
type Moved = (PathBuf, PathBuf);

fn swap(new: &Path, exe: &Path) -> Result<Vec<Moved>> {
    let mut done = Vec::new();
    for (name, needed) in PARTS {
        // The user may have given the program another name.
        let at = if name == EXE { exe.to_path_buf() } else { exe.with_file_name(name) };
        if !needed && !at.exists() {
            continue;
        }
        let aside = at.with_file_name(format!("{name}.{}.old", std::process::id()));
        let r = if at.exists() { take(&at, &aside) } else { Ok(()) };
        if r.is_ok() {
            done.push((at.clone(), aside));
        }
        if let Err(e) = r.and_then(|_| take(&new.join("Gennium").join(name), &at)) {
            back(&done);
            return Err(Error::new(e.kind(), format!("{}: {e}", at.display())));
        }
    }
    Ok(done)
}

/// Rename a file. A virus scanner may still be reading it, so it gets three seconds.
fn take(from: &Path, to: &Path) -> Result<()> {
    let mut tries = 0;
    loop {
        match std::fs::rename(from, to) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound && tries < 30 => tries += 1,
            r => return r,
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// The old files take their place again.
fn back(done: &[Moved]) {
    for (at, aside) in done.iter().rev() {
        let _ = std::fs::remove_file(at);
        let _ = take(aside, at);
    }
}

/// What stepped aside was still in use, so the new version clears it away.
pub fn tidy() {
    folder().iter().for_each(|f| clear(f));
}

fn clear(folder: &Path) {
    for f in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        let id = |part: &str| Some(name.strip_prefix(part)?.strip_prefix('.')?.strip_suffix(".old")?.parse::<u32>().is_ok());
        if PARTS.iter().any(|p| id(p.0) == Some(true)) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("gennium-renew-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let new = dir.join(WAIT);
        std::fs::create_dir_all(new.join("Gennium/data")).unwrap();
        for (name, _) in PARTS {
            std::fs::write(new.join("Gennium").join(name), format!("new {name}")).unwrap();
        }
        let exe = dir.join("My browser.exe");
        for name in ["My browser.exe", "LICENSE.txt", "Mine.old", "Gennium.exe.mine.old"] {
            std::fs::write(dir.join(name), "old").unwrap();
        }
        (dir, new, exe)
    }
    fn read(f: PathBuf) -> String {
        std::fs::read_to_string(f).unwrap_or_default()
    }

    #[test]
    fn files_change_places() {
        let (dir, new, exe) = setup("swap");
        let done = swap(&new, &exe).unwrap();
        assert_eq!((read(exe.clone()), read(dir.join("blocker.zip")), read(dir.join("LICENSE.txt"))), ("new Gennium.exe".into(), "new blocker.zip".into(), "new LICENSE.txt".into()));
        assert!(!dir.join("NOTICE.txt").exists() && !dir.join("data").exists(), "only what was there, and what Gennium needs");
        back(&done);
        assert_eq!((read(exe.clone()), read(dir.join("LICENSE.txt"))), ("old".into(), "old".into()));
        assert!(!dir.join("blocker.zip").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn old_files_come_back() {
        let (dir, new, exe) = setup("back");
        std::fs::remove_file(new.join("Gennium").join(EXE)).unwrap();
        assert!(swap(&new, &exe).is_err());
        assert_eq!((read(exe), read(dir.join("LICENSE.txt"))), ("old".into(), "old".into()));
        assert!(!dir.join("blocker.zip").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_own_leftovers_go() {
        let (dir, new, exe) = setup("tidy");
        swap(&new, &exe).unwrap();
        clear(&dir);
        let left = std::fs::read_dir(&dir).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().ends_with(".old")).count();
        assert_eq!((left, read(dir.join("Mine.old")), read(dir.join("Gennium.exe.mine.old"))), (2, "old".into(), "old".into()));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
