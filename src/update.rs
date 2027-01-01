//! Updates: read the latest release on GitHub, download its installer, and match the SHA-256 digest. The repository
//! address comes from `repository` in Cargo.toml. On Windows the installer takes over, or `src/renew.rs` for a portable
//! Gennium; on macOS `mac/src/renew.rs`. On Linux, and wherever Gennium may not replace itself, the user downloads the new
//! version from the page of the release.
//!
//! A release only counts when its file is signed with the key of the one who publishes Gennium. That key is not on GitHub,
//! so whoever takes over the account there cannot send an update. `tools/sign.sh` makes the signature.
use crate::crx::{signed, unb64, whole};
use crate::web::{http, http_max, sha256};
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct News {
    pub version: String,
    url: String,
    sha: String,
}

pub enum Msg {
    News(News),
    Ready(PathBuf),
    Failed(String),
}

/// For a 32-bit Windows, which has files of its own.
const SMALL: bool = cfg!(all(windows, target_pointer_width = "32"));

const FILE: &str = if SMALL {
    "Gennium-Portable-32bit.zip"
} else if cfg!(windows) {
    "Gennium-Portable.zip"
} else if cfg!(target_os = "macos") {
    "Gennium.dmg"
} else if cfg!(target_arch = "aarch64") {
    "Gennium-arm64.deb"
} else {
    "Gennium.deb"
};

/// Whether this is the Gennium that the installer of Windows put there.
fn installed() -> bool {
    let here = || std::env::current_exe().ok()?.canonicalize().ok();
    let place = || PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Programs\\Gennium\\Gennium.exe").canonicalize().ok();
    cfg!(windows) && here().is_some_and(|h| place() == Some(h))
}

/// The file that brings this Gennium up to date. An installed one on Windows gets the installer.
fn file() -> &'static str {
    match installed() {
        true if SMALL => "Gennium-32bit.msi",
        true => "Gennium.msi",
        false => FILE,
    }
}

/// The public half of the key, in the usual form for one on the curve P-256.
const KEY: &str = match option_env!("GENNIUM_UJI_KUNCI") {
    Some(k) => k, // only for test builds
    None => "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEmwXDp/5b7aIvo+S44z5i1cm5CuPzfQvxKKbvbnzuKVjjEbB3/wo4pIUsyEmvLfBvOkQPx37gxiEHDuNcSHUOyg==",
};

/// `sig` says that the file with this digest is the one of this version. An old file does not pass for a new one.
fn genuine(key: &str, version: &str, file: &str, sha: &str, sig: &[u8]) -> bool {
    let text = format!("Gennium {version} {file} {sha}");
    let (Some(key), Some(sig)) = (unb64(key), std::str::from_utf8(sig).ok().and_then(unb64)) else { return false };
    signed(&key, &sig, &whole(text.into_bytes()), true)
}

/// (release API address, trusted prefix of download addresses)
pub fn source() -> Option<(String, String)> {
    if let Some(t) = option_env!("GENNIUM_UJI_UPDATE") {
        return Some((format!("{t}latest"), t.into())); // only for test builds
    }
    at(env!("CARGO_PKG_REPOSITORY"))
}

/// None while Gennium has no address for its releases.
fn at(repo: &str) -> Option<(String, String)> {
    let repo = repo.trim_end_matches('/');
    let path = repo.strip_prefix("https://github.com/")?;
    Some((format!("https://api.github.com/repos/{path}/releases/latest"), format!("{repo}/releases/download/")))
}

/// The page of the latest release.
pub fn page() -> Option<String> {
    source().map(|(_, files)| format!("{}latest", files.trim_end_matches("download/")))
}

/// Gennium can install a new version by itself.
pub fn by_itself() -> bool {
    #[cfg(windows)]
    return installed() || crate::renew::able();
    #[cfg(target_os = "macos")]
    return crate::renew::place().is_some();
    #[cfg(target_os = "linux")]
    false
}

/// Another Gennium runs from the files that are about to be replaced. The installer of Windows deals with that by itself.
pub fn others() -> bool {
    #[cfg(windows)]
    return !installed() && crate::renew::others();
    #[cfg(target_os = "macos")]
    return crate::renew::others();
    #[cfg(target_os = "linux")]
    false
}

fn numbers(v: &str) -> Option<[u32; 3]> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let mut n = [0; 3];
    for (i, p) in v.split('.').enumerate() {
        *n.get_mut(i)? = p.parse().ok()?;
    }
    Some(n)
}

/// True when `new` is newer than `now`. An unreadable version does not count as newer.
fn newer(new: &str, now: &str) -> bool {
    matches!((numbers(new), numbers(now)), (Some(a), Some(b)) if a > b)
}

/// The latest release, when it is newer than this version and its file is signed.
pub fn check(api: &str, trusted: &str) -> Option<News> {
    #[cfg(windows)]
    crate::renew::tidy();
    ask(KEY, api, trusted)
}

fn ask(key: &str, api: &str, trusted: &str) -> Option<News> {
    let raw = http("GET", api, "Accept: application/vnd.github+json", &[]).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    let tag = v.get("tag_name")?.as_str()?;
    if !newer(tag, env!("CARGO_PKG_VERSION")) {
        return None;
    }
    let all = v.get("assets")?.as_array()?;
    let find = |name: &str| all.iter().find(|a| a.get("name").and_then(|n| n.as_str()) == Some(name));
    let address = |a: &serde_json::Value| {
        let url = a.get("browser_download_url")?.as_str()?;
        url.to_ascii_lowercase().starts_with(&trusted.to_ascii_lowercase()).then(|| url.to_string())
    };
    let file = file();
    let a = find(file)?;
    let (url, sha) = (address(a)?, a.get("digest")?.as_str()?.strip_prefix("sha256:")?.to_ascii_lowercase());
    let sig = http_max("GET", &address(find(&format!("{file}.sig"))?)?, "", &[], 1000).ok()?;
    let version = tag.trim_start_matches(['v', 'V']);
    genuine(key, version, file, &sha, &sig).then(|| News { version: version.into(), url, sha })
}

/// Download the installer into `dir`. A file whose digest does not match is never written.
pub fn fetch(n: &News, dir: &Path) -> Result<PathBuf, String> {
    let raw = http("GET", &n.url, "", &[])?;
    let got: String = sha256(&raw).iter().map(|b| format!("{b:02x}")).collect();
    if got != n.sha {
        return Err("SHA-256".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let file = dir.join(file());
    std::fs::write(&file, raw).map_err(|e| e.to_string())?;
    Ok(file)
}

/// Whatever takes time and can be done while Gennium is still open. The result is for `start`.
pub fn prepare(file: PathBuf, _version: &str) -> Result<PathBuf, String> {
    #[cfg(target_os = "macos")]
    let file = {
        let new = crate::renew::stage(&file, _version);
        let _ = file.parent().map(std::fs::remove_dir_all);
        new?
    };
    #[cfg(windows)]
    let file = if installed() {
        file
    } else {
        let new = crate::renew::stage(&file);
        let _ = file.parent().map(std::fs::remove_dir_all);
        new?
    };
    Ok(file)
}

/// Let the new version take over. Gennium has to quit right after that, and is opened again.
pub fn start(ready: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    return crate::renew::start(ready);
    #[cfg(windows)]
    {
        *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(ready.into());
        Ok(())
    }
    #[cfg(target_os = "linux")]
    Err(ready.display().to_string()) // `by_itself` says no
}

/// What waits for the end of Gennium: an installer of Windows, or the folder with the files for a portable Gennium.
#[cfg(windows)]
static LAST: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// The last thing Gennium does. Windows would ask to close it if the installer came while it is still there. `free`: see
/// `renew::finish`.
#[cfg(windows)]
pub fn finish(free: impl FnOnce()) -> std::io::Result<()> {
    let Some(ready) = LAST.lock().unwrap_or_else(|e| e.into_inner()).take() else { return Ok(()) };
    if !installed() {
        return crate::renew::finish(&ready, free);
    }
    let msiexec = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("System32\\msiexec.exe");
    std::process::Command::new(msiexec).arg("/i").arg(ready).arg("/passive").spawn().map(|_| ())
}

#[cfg(test)]
#[path = "update_test.rs"]
mod tests;
