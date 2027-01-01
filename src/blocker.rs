//! The ad blocker package: filter lists turned into an extension that the web engine runs by itself, made by
//! `tools/filters.py`. Requests are matched inside the engine. Only the files below are read here, when a page opens.
use crate::store::host_of;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The SHA-256 of the package, which `tools/filters.py` writes too. It also names the content that is unpacked.
pub const SUM: &str = include_str!("../assets/blocker.sha256").trim_ascii_end();
/// Follows from the `key` in the package's manifest.
pub const ID: &str = "pbeapfaggooeoammikggilmegcfokige";

static HOME: OnceLock<PathBuf> = OnceLock::new();

/// On Windows the package is a file next to Gennium.exe, for everybody to look into. Inside the program, virus scanners took it
/// for a hidden load and Gennium for a miner, because the lists name the miners that they block. Another file with this name
/// does not count: next to a program in Downloads anybody could have put one.
#[cfg(windows)]
fn pack() -> Option<Cow<'static, [u8]>> {
    let dir = if cfg!(test) { concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into() } else { std::env::current_exe().ok()?.parent()?.to_path_buf() };
    let raw = std::fs::read(dir.join("blocker.zip")).ok()?;
    genuine(&raw).then_some(raw.into())
}
#[cfg(not(windows))]
fn pack() -> Option<Cow<'static, [u8]>> {
    Some(include_bytes!("../assets/blocker.zip").into())
}

#[cfg(any(windows, test))]
fn genuine(raw: &[u8]) -> bool {
    crate::web::sha256(raw).iter().map(|b| format!("{b:02x}")).collect::<String>() == SUM
}

/// Unpack the package next to the other data. `true`: its content is new, so the engine has to load it again. None: there is
/// no package, and none from before.
pub fn prepare(dir: &Path) -> Option<bool> {
    let home = dir.join("pemblokir");
    let fresh = std::fs::read_to_string(home.join("cap")).ok().as_deref() != Some(SUM) && renew(&home).is_some();
    home.join("cap").is_file().then(|| {
        let _ = HOME.set(home);
        fresh
    })
}

fn renew(home: &Path) -> Option<()> {
    let (pack, new) = (pack()?, home.with_extension("baru"));
    let _ = std::fs::remove_dir_all(&new);
    std::fs::create_dir_all(&new).ok()?;
    crate::zip::unpack(&pack, &new, 50_000_000)?;
    std::fs::write(new.join("cap"), SUM).ok()?;
    if home.exists() {
        std::fs::remove_dir_all(home).ok()?;
    }
    std::fs::rename(&new, home).ok()
}

pub fn home() -> Option<&'static PathBuf> {
    HOME.get()
}

fn text(name: &str) -> String {
    HOME.get().and_then(|h| std::fs::read_to_string(h.join(name)).ok()).unwrap_or_default()
}

/// The host itself and the domains above it: `a.b.com`, `b.com`.
pub fn parents(host: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(host), |h| h.split_once('.').map(|x| x.1)).filter(|h| h.contains('.'))
}

/// The last two labels. Close enough to tell one site from another here.
pub fn base(host: &str) -> &str {
    host.rmatch_indices('.').nth(1).map_or(host, |(i, _)| &host[i + 1..])
}

/// The line whose first field is `key`, in a text sorted by that field.
pub fn line<'a>(list: &'a str, key: &str) -> Option<&'a str> {
    let b = list.as_bytes();
    let (mut lo, mut hi) = (0, b.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        let from = b[lo..mid].iter().rposition(|c| *c == b'\n').map_or(lo, |i| lo + i + 1);
        let to = b[mid..hi].iter().position(|c| *c == b'\n').map_or(hi, |i| mid + i);
        let l = &list[from..to];
        match l.split('\t').next().unwrap_or("").cmp(key) {
            std::cmp::Ordering::Equal => return Some(l),
            std::cmp::Ordering::Less => lo = to + 1,
            std::cmp::Ordering::Greater => hi = from,
        }
    }
    None
}

fn listed(list: &str, host: &str) -> bool {
    parents(host).any(|h| line(list, h).is_some())
}

/// For private windows, where the engine runs no extensions: a request from `page` to an ad host of another site.
pub fn is_ad_request(url: &str, page: &str) -> bool {
    static HOSTS: OnceLock<String> = OnceLock::new();
    let (to, from) = (host_of(url).to_ascii_lowercase(), host_of(page));
    base(&to) != base(from) && listed(HOSTS.get_or_init(|| text("hosts.txt")), &to)
}

/// `url`, opened from `page`, is an ad. `asked`: it follows a click, so only pop-up hosts count.
pub fn is_ad_page(url: &str, page: &str, asked: bool) -> bool {
    let (to, from) = (host_of(url).to_ascii_lowercase(), host_of(page));
    !to.is_empty() && !from.is_empty() && base(&to) != base(from) && listed(&text(if asked { "popups.txt" } else { "hosts.txt" }), &to)
}

/// How many of these hosts, asked for by `page`, are ad hosts.
pub fn count_ads(hosts: &[&str], page: &str) -> u64 {
    let (list, from) = (text("hosts.txt"), base(host_of(page)));
    hosts.iter().filter(|h| base(h) != from && listed(&list, h)).count() as u64
}

/// Script that hides the ads of one site, for its pages only.
pub fn hide_script(url: &str) -> Option<String> {
    let host = host_of(url).to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }
    css_script(&text("sites.txt"), &host)
}

fn css_script(list: &str, host: &str) -> Option<String> {
    let mut css: Vec<String> = Vec::new();
    for h in parents(host) {
        let Some(l) = line(list, h) else { continue };
        let mut part = l.split('\t').skip(1).map(|p| p.split('§').filter(|s| !s.is_empty()));
        let (hide, show) = (part.next()?, part.next()?);
        css.extend(hide.map(|s| format!("{s}{{display:none!important}}")));
        css.extend(show.map(|s| format!("{s}{{display:revert!important}}")));
    }
    if css.is_empty() {
        return None;
    }
    let css = serde_json::to_string(&css).ok()?;
    Some(format!(
        "(()=>{{try{{const s=new CSSStyleSheet();for(const r of {css})try{{s.insertRule(r,s.cssRules.length)}}catch(e){{}}document.adoptedStyleSheets=[...document.adoptedStyleSheets,s]}}catch(e){{}}}})()"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_and_parents() {
        let list = "ads.com\nb.net\nz.org\n";
        assert!(listed(list, "ads.com") && listed(list, "x.y.ads.com") && listed(list, "z.org"));
        for n in 1..60 {
            let all: String = (0..n).map(|i| format!("h{i:03}.com\n")).collect();
            assert!((0..n).all(|i| listed(&all, &format!("h{i:03}.com"))) && !listed(&all, "a.com") && !listed(&all, "h0005.com") && !listed(&all, "z.com"));
        }
        assert!(!listed(list, "myads.com") && !listed(list, "com") && !listed(list, "net"));
        assert_eq!((base("a.b.c.com"), base("c.com"), base("localhost")), ("c.com", "c.com", "localhost"));
    }

    #[test]
    fn site_rules() {
        let list = "a.com\t.x§#y\t\nb.a.com\t\t.x\n";
        let s = css_script(list, "b.a.com").unwrap();
        assert!(s.contains(".x{display:revert!important}") && s.contains("#y{display:none!important}"));
        assert!(css_script(list, "c.com").is_none());
    }

    #[test]
    fn package_unpacks() {
        let dir = std::env::temp_dir().join(format!("gennium-blocker-{}", std::process::id()));
        let pack = pack().unwrap();
        assert!(genuine(&pack) && !genuine(&pack[1..]), "run tools/filters.py, which also writes assets/blocker.sha256");
        assert_eq!(prepare(&dir), Some(true));
        assert_eq!(prepare(&dir), Some(false));
        std::fs::write(dir.join("pemblokir/cap"), "older").unwrap();
        assert_eq!(prepare(&dir), Some(true));
        assert!(is_ad_page("https://x.doubleclick.net/a", "https://news.com/", false));
        assert!(!is_ad_page("https://news.com/", "https://www.news.com/", false));
        assert!(!is_ad_page("https://github.com/", "https://news.com/", false));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
