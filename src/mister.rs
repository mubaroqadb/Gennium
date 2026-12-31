//! Hands downloads to Mister Download Manager by Ahmed Nefzaoui, when it is installed and the user has switched that on.
//! It is a program of its own, under the GNU General Public License v3; nothing of it is in Gennium. Its documentation
//! describes how other programs reach it (`docs/command-line.md`, "The automation API"): while it runs, a file in its data
//! folder names a port of this computer and a key, and it takes one line of JSON per download.
//! See <https://github.com/anefzaoui/misterdownloadmanager>.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub const NAME: &str = "Mister Download Manager";
pub const BY: &str = "Ahmed Nefzaoui";
pub const SITE: &str = "https://misterdownloadmanager.com/";
pub const SOURCE: &str = "https://github.com/anefzaoui/misterdownloadmanager";

/// A file that a page gave, and what another program needs to ask for it as the page did.
#[derive(Clone, Default)]
pub struct File {
    pub tab: u64,
    /// The address that was asked for, and the one that answered.
    pub url: String,
    pub last: String,
    pub name: String,
    pub mime: String,
    pub size: u64,
    pub agent: String,
    /// It answers a form, which cannot be sent twice.
    pub form: bool,
    /// The page that is shown there, not the one on its way.
    pub page: String,
    pub cookies: String,
}

impl File {
    /// Whether somebody else can ask for it as well.
    pub fn free(&self) -> bool {
        !self.form && (self.url.starts_with("https://") || self.url.starts_with("http://"))
    }
}

/// How long the program may take to start; the download waits meanwhile.
const START: Duration = Duration::from_secs(20);
/// Not more than one start at a time.
static STARTING: Mutex<()> = Mutex::new(());
/// What became of the downloads that were offered.
static DONE: Mutex<Vec<(u64, bool)>> = Mutex::new(Vec::new());

pub fn done() -> Vec<(u64, bool)> {
    DONE.lock().map(|mut d| std::mem::take(&mut *d)).unwrap_or_default()
}

// ---- where it is ----

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Its data folder, which `MDM_DATA_DIR` moves, for it as for us.
fn folder() -> Option<PathBuf> {
    if let Some(d) = var("MDM_DATA_DIR") {
        return Some(d);
    }
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    };
    Some(base?.join("misterdownloadmanager"))
}

/// The program, or on a Mac its bundle.
fn program() -> Option<PathBuf> {
    let all: Vec<PathBuf> = if cfg!(windows) {
        [var("LOCALAPPDATA").map(|d| d.join("Programs")), var("ProgramFiles"), var("ProgramW6432"), var("ProgramFiles(x86)")]
            .into_iter()
            .flatten()
            .map(|d| d.join(NAME).join("misterdownloadmanager.exe"))
            .collect()
    } else if cfg!(target_os = "macos") {
        let own = var("HOME").map(|h| h.join("Applications"));
        own.into_iter().chain(["/Applications".into()]).map(|d| d.join(format!("{NAME}.app"))).collect()
    } else {
        let own = var("HOME").map(|h| h.join(".local/bin"));
        own.into_iter().chain(["/usr/bin".into(), "/usr/local/bin".into()]).map(|d| d.join("misterdownloadmanager")).collect()
    };
    all.into_iter().find(|p| p.exists())
}

/// It is on this computer.
pub fn here() -> bool {
    program().is_some()
}

/// Start it. `quiet`: without its window, as it asks browsers to.
fn start(quiet: bool) -> std::io::Result<()> {
    let p = program().ok_or(std::io::ErrorKind::NotFound)?;
    // Through the Finder, so that macOS asks for permissions in its name and not in ours.
    let mut c = if cfg!(target_os = "macos") { Command::new("/usr/bin/open") } else { Command::new(&p) };
    if cfg!(target_os = "macos") {
        c.args(quiet.then_some("-g")).arg(&p);
    }
    if quiet {
        c.args(cfg!(target_os = "macos").then_some("--args")).arg("/fromhost");
    }
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    let mut child = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    // Nobody waits for it, but its end has to be taken note of.
    std::thread::spawn(move || _ = child.wait());
    Ok(())
}

/// Open its window.
pub fn show() -> std::io::Result<()> {
    start(false)
}

// ---- what is said ----

/// What a site may learn about the page that a request comes from: all of it on the same site, else only which site it is,
/// and nothing where the encryption ends.
fn referer(page: &str, url: &str) -> String {
    let origin = |u: &str| u.splitn(4, '/').take(3).collect::<Vec<_>>().join("/").to_ascii_lowercase();
    let page = page.split('#').next().unwrap_or("");
    match () {
        _ if !page.starts_with("http") || page.starts_with("https:") && !url.starts_with("https:") => String::new(),
        _ if origin(page) == origin(url) => page.into(),
        _ => origin(page) + "/",
    }
}

fn line(key: &str, id: &str, f: &File) -> String {
    let text = |t: &str| if t.is_empty() { Value::Null } else { t.into() };
    let mut v = json!({
        "token": key, "id": id, "url": f.url, "name": text(&f.name), "mime": text(&f.mime), "cookies": text(&f.cookies), "user_agent": text(&f.agent),
        "referer": text(&referer(&f.page, &f.url)), "page_url": text(if f.page.starts_with("http") { &f.page } else { "" }),
        "final_url": if f.last == f.url { Value::Null } else { text(&f.last) }, "size": if f.size == 0 { Value::Null } else { f.size.into() },
    });
    if let Some(v) = v.as_object_mut() {
        v.retain(|_, v| !v.is_null());
    }
    v.to_string()
}

enum Said {
    /// Nobody is there.
    Nobody,
    /// What was answered; empty when the answer did not come.
    This(String),
}

fn say(port: u16, line: &str, wait: Duration) -> Said {
    let Ok(mut s) = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_millis(500)) else { return Said::Nobody };
    let mut got = String::new();
    let _ = s.set_read_timeout(Some(wait)).and_then(|_| writeln!(s, "{line}")).and_then(|_| BufReader::new(s.take(1 << 20)).read_line(&mut got));
    Said::This(got.trim_end().into())
}

/// The port and the key, once it is certain that the program listens there. The file stays when the program has ended, and
/// another one may have that port by then: it must not be given cookies. A question that Mister Download Manager does not
/// know is one that it answers in its own way.
fn door(dir: &Path) -> Option<(u16, String)> {
    let v: Value = serde_json::from_slice(&std::fs::read(dir.join("ipc.json")).ok()?).ok()?;
    let (port, key) = (u16::try_from(v["port"].as_u64()?).ok()?, v["token"].as_str()?.to_string());
    let Said::This(a) = say(port, &json!({ "token": key, "query": "gennium" }).to_string(), Duration::from_secs(3)) else { return None };
    let own = matches!(a.as_str(), "busy" | "timeout") || serde_json::from_str::<Value>(&a).is_ok_and(|a| a["error"].is_string());
    #[cfg(windows)]
    if let (true, Some(pid)) = (own, v["pid"].as_u64()) {
        // Its window may come to the front.
        let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid as u32) };
    }
    own.then_some((port, key))
}

/// Give it the file, if need be after starting it. It has the file when this is true.
fn hand(dir: &Path, f: &File, start: impl Fn() -> bool) -> bool {
    let Some(id) = crate::web::random() else { return false };
    let mut at = door(dir);
    if at.is_none() {
        let Ok(_one) = STARTING.lock() else { return false };
        at = door(dir);
        if at.is_none() && start() {
            let since = Instant::now();
            while at.is_none() && since.elapsed() < START {
                std::thread::sleep(Duration::from_millis(150));
                at = door(dir);
            }
        }
    }
    let Some((port, key)) = at else { return false };
    let line = line(&key, &id, f);
    // A line whose answer did not come may be sent again: by its number the program knows it, and takes it once.
    for _ in 0..20 {
        match say(port, &line, Duration::from_secs(10)) {
            Said::Nobody => return false,
            Said::This(a) if a == "ok" => return true,
            Said::This(a) if a.is_empty() || a == "busy" || a == "timeout" => std::thread::sleep(Duration::from_millis(250)),
            Said::This(_) => return false,
        }
    }
    false
}

/// A download on its way there. Dropped without cookies, because the tab was closed for example, it goes without them.
pub struct Offer(Option<(u64, File, isize, u32)>);

impl Offer {
    /// `msg` is posted to the window when `done` has news of number `n`.
    pub fn new(n: u64, f: File, hwnd: HWND, msg: u32) -> Self {
        Self(Some((n, f, hwnd.0 as isize, msg)))
    }
    pub fn with(mut self, cookies: String) {
        if let Some(o) = &mut self.0 {
            o.1.cookies = cookies;
        }
    }
}

impl Drop for Offer {
    fn drop(&mut self) {
        let Some((n, f, hwnd, msg)) = self.0.take() else { return };
        std::thread::spawn(move || {
            let ok = folder().is_some_and(|d| hand(&d, &f, || start(true).is_ok()));
            if let Ok(mut d) = DONE.lock() {
                d.push((n, ok));
            }
            let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), msg, WPARAM(0), LPARAM(0)) };
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::Arc;

    #[test]
    fn asal_unduhan() {
        let r = referer;
        assert_eq!(r("https://a.com/x?y#z", "https://a.com/f.zip"), "https://a.com/x?y");
        assert_eq!(r("https://a.com/x?y", "https://cdn.a.com/f.zip"), "https://a.com/");
        assert_eq!((r("https://a.com/x", "http://a.com/f.zip"), r("gennium://home", "https://a.com/f")), (String::new(), String::new()));
    }

    #[test]
    fn yang_bisa_diminta_lagi() {
        let f = |url: &str, form| File { url: url.into(), form, ..Default::default() }.free();
        assert!(f("https://a.com/f.zip", false) && f("http://a.com/f.zip", false));
        assert!(!f("https://a.com/f.zip", true) && !f("blob:https://a.com/1", false) && !f("data:text/plain,x", false) && !f("", false));
    }

    /// A stand-in for the program: it answers questions, and says `answers` to the downloads, one after the other.
    fn stand_in(dir: &Path, own: bool, answers: &'static [&'static str]) -> Arc<Mutex<Vec<Value>>> {
        std::fs::create_dir_all(dir).unwrap();
        let door = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        std::fs::write(dir.join("ipc.json"), json!({ "port": door.local_addr().unwrap().port(), "token": "kunci", "pid": 1 }).to_string()).unwrap();
        let got = Arc::new(Mutex::new(Vec::new()));
        let all = got.clone();
        std::thread::spawn(move || {
            let mut answers = answers.iter();
            for s in door.incoming() {
                let mut s = s.unwrap();
                let mut l = String::new();
                BufReader::new(s.try_clone().unwrap()).read_line(&mut l).unwrap();
                let v: Value = serde_json::from_str(&l).unwrap();
                assert_eq!(v["token"], "kunci");
                let a = if v["query"].is_string() { if own { r#"{"error":"unknown question","code":"api-off"}"# } else { "HTTP/1.1 400" } } else { answers.next().unwrap() };
                all.lock().unwrap().push(v);
                let _ = writeln!(s, "{a}");
            }
        });
        got
    }

    fn dir(n: &str) -> PathBuf {
        std::env::temp_dir().join(format!("gennium-mdm-{n}-{}", std::process::id()))
    }

    #[test]
    fn diserahkan_sekali() {
        let d = dir("a");
        let got = stand_in(&d, true, &["busy", "ok", "too-large"]);
        let f = File { url: "https://a.com/f.zip".into(), last: "https://cdn.b.com/1".into(), name: "f.zip".into(), size: 7, page: "https://a.com/x".into(), cookies: "a=1; b=\"2\"".into(), ..Default::default() };
        assert!(hand(&d, &f, || panic!("it runs already")));
        {
            let got = got.lock().unwrap();
            let sent: Vec<_> = got.iter().filter(|v| v["url"].is_string()).collect();
            assert!(sent.len() == 2 && sent[0]["id"] == sent[1]["id"] && sent[0]["id"].as_str().unwrap().len() == 64);
            assert_eq!((&sent[1]["cookies"], &sent[1]["final_url"], &sent[1]["referer"], &sent[1]["size"]), (&json!("a=1; b=\"2\""), &json!("https://cdn.b.com/1"), &json!("https://a.com/x"), &json!(7)));
            assert!(sent[1].get("mime").is_none() && sent[1].get("user_agent").is_none());
        }
        // Refused: Gennium downloads it itself.
        assert!(!hand(&d, &f, || panic!("it runs already")));
        let _ = std::fs::remove_dir_all(d);
    }

    /// Another program has the port that the file still names: it learns nothing but the old key.
    #[test]
    fn bukan_mdm_tidak_diberi_apa_apa() {
        let d = dir("b");
        let got = stand_in(&d, false, &[]);
        let f = File { url: "https://a.com/f.zip".into(), cookies: "rahasia=1".into(), ..Default::default() };
        assert!(!hand(&d, &f, || false));
        assert!(!got.lock().unwrap().is_empty() && !got.lock().unwrap().iter().any(|v| v.to_string().contains("rahasia") || v["url"].is_string()));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn dinyalakan_dulu() {
        let d = dir("c");
        let f = File { url: "https://a.com/f.zip".into(), ..Default::default() };
        assert!(!hand(&d, &f, || false));
        assert!(hand(&d, &f, || {
            stand_in(&d, true, &["ok"]);
            true
        }));
        let _ = std::fs::remove_dir_all(d);
    }
}
