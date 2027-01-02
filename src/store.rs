//! Stored data (settings, bookmarks, history, session), the address parser, and the block list.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const HISTORY_MAX: usize = 5000;

/// The place in this list is what the settings remember, so new ones go at the end.
pub const ENGINES: [(&str, &str); 8] = [
    ("Google", "https://www.google.com/search?q="),
    ("DuckDuckGo", "https://duckduckgo.com/?q="),
    ("Bing", "https://www.bing.com/search?q="),
    ("Brave", "https://search.brave.com/search?q="),
    ("Ecosia", "https://www.ecosia.org/search?q="),
    ("Kagi", "https://kagi.com/search?q="),
    ("Startpage", "https://www.startpage.com/sp/search?query="),
    ("Qwant", "https://www.qwant.com/?q="),
];

/// The order they are shown in: those that put privacy first, then the others.
pub const ENGINE_ORDER: [usize; ENGINES.len()] = [1, 5, 6, 3, 4, 7, 0, 2];

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub engine: usize,
    pub adblock: bool,
    /// Seconds before an inactive tab is put to sleep.
    pub sleep_secs: u64,
    /// Minutes before a sleeping tab is dropped from memory entirely. 0 = never.
    pub discard_min: u64,
    pub restore: bool,
    pub bookmark_bar: bool,
    /// The bookmarks bar only shows on the start page.
    pub bar_home: bool,
    /// "tema:N" or "file:file-name" in the data folder.
    pub wallpaper: String,
    pub accent: usize,
    /// 0 = follow Windows, 1 = dark, 2 = light.
    pub mode: u8,
    /// The first wallpaper follows memory use and the time of day.
    pub live_wall: bool,
    /// MB; above this, other tabs are put to sleep at once. 0 = no limit.
    pub mem_limit: u64,
    /// Minutes until a Meteor tab burns out.
    pub burn_min: u64,
    /// Index in `lang::LANGS`; 0 = English.
    pub lang: usize,
    /// Index in `ui::DNS`, and a DoH address typed by the user.
    pub dns: usize,
    pub dns_own: String,
    /// Ask GitHub whether there is a new version.
    pub updates: bool,
    /// The first-run welcome has been completed.
    pub welcomed: bool,
    /// Tabs line up downwards on the left side.
    pub side_tabs: bool,
    /// The vertical tabs stay closed until the cursor touches the edge of the window.
    pub side_shut: bool,
    /// A shorter tab bar and toolbar.
    pub compact: bool,
    /// Visible toolbar buttons, one bit per button (in the order of `ui::TOOLS`).
    pub tools: u32,
    /// Visible parts of the start page, one bit per part (in the order of `ui::HOMES`).
    pub home: u32,
    /// Sites whose tabs are never put to sleep, including their subdomains.
    pub awake: Vec<String>,
    /// Vertical tabs show only icons, and widen when the cursor touches them.
    pub side_slim: bool,
    /// Target language for translation; empty = same as the interface.
    pub tr_lang: String,
    /// The translate button appears when text on a page is selected.
    pub tr_quick: bool,
    /// The web cache is not written to disk, which reduces writes to the SSD.
    pub ram_cache: bool,
    /// The bookmarks bar shows only logos, without names. Folders keep their names.
    pub mark_icons: bool,
    /// Video and sound on a page wait until the user touches the page.
    pub no_autoplay: bool,
    /// Shortcuts the user changed: a name from `keys::ACTS` and the new keys.
    pub keys: Vec<(String, u32)>,
    /// Destination folder for downloads; empty = "Gennium Downloads" inside the Windows Downloads folder.
    pub downloads: String,
    /// Ask where to save each file.
    pub ask_dl: bool,
    /// Hand downloads to Mister Download Manager; see `src/mister.rs`.
    pub mister: bool,
    /// The web engine draws without the graphics card.
    pub no_gpu: bool,
    /// Sites without a dark mode are darkened while Gennium itself is dark.
    pub web_dark: bool,
    /// Menu icons use the theme color instead of one color each.
    pub plain_icons: bool,
    /// Websites may not ask for or show notifications.
    pub no_notes: bool,
    /// Origins the user allowed to show notifications.
    pub notes: Vec<String>,
    /// Search addresses added by the user, with `%s` where the words go.
    pub searches: Vec<String>,
    /// The one from `searches` in use; empty = `engine`.
    pub search_own: String,
    /// Websites open without encryption only when the user says so; see `climb.rs`.
    pub https_first: bool,
    /// The web engine warns about dangerous sites and downloads; see `engine::WARN`.
    pub warn_sites: bool,
    /// Gennium does not offer to save passwords, because something else keeps them; see `engine::KEEP`.
    pub no_passwords: bool,
    /// The address box does not complete site names.
    pub no_complete: bool,
    /// The AI agents that may use Gennium, by the names in `agent::KNOWN`.
    pub agents: Vec<String>,
    /// Those that have connected before: they know Gennium already.
    pub agents_met: Vec<String>,
    /// Size of Gennium's own interface in percent; web pages have their own zoom.
    pub scale: u32,
}

/// Buttons visible from the start: forward through extensions. History, Bookmarks, and Downloads follow when
/// chosen.
pub const TOOLS_DEFAULT: u32 = 0x7b;

/// Every part of the start page except the 12-hour clock.
pub const HOME_DEFAULT: u32 = 0b11101;

impl Default for Settings {
    fn default() -> Self {
        Self {
            engine: 1, // DuckDuckGo
            adblock: true,
            sleep_secs: 30,
            discard_min: 0,
            restore: true,
            bookmark_bar: false,
            bar_home: false,
            wallpaper: "tema:0".into(),
            accent: 0,
            mode: 0,
            live_wall: true,
            mem_limit: 800,
            burn_min: 10,
            lang: 0,
            dns: 0,
            dns_own: String::new(),
            updates: true,
            welcomed: false,
            side_tabs: true,
            side_shut: false,
            compact: false,
            tools: TOOLS_DEFAULT,
            home: HOME_DEFAULT,
            awake: Vec::new(),
            side_slim: false,
            tr_lang: String::new(),
            tr_quick: false,
            ram_cache: false,
            mark_icons: false,
            no_autoplay: false,
            keys: Vec::new(),
            downloads: String::new(),
            ask_dl: false,
            mister: false,
            no_gpu: false,
            web_dark: false,
            plain_icons: false,
            no_notes: false,
            notes: Vec::new(),
            searches: Vec::new(),
            search_own: String::new(),
            https_first: true,
            warn_sites: true,
            no_passwords: false,
            no_complete: false,
            agents: Vec::new(),
            agents_met: Vec::new(),
            scale: 100,
        }
    }
}

impl Settings {
    /// Place on the list of the user's own search engine in use.
    pub fn own_search(&self) -> Option<usize> {
        self.searches.iter().position(|u| *u == self.search_own)
    }
    pub fn search_base(&self) -> &str {
        match self.own_search() {
            Some(i) => &self.searches[i],
            None => ENGINES.get(self.engine).unwrap_or(&ENGINES[0]).1,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[derive(Default)]
pub struct Bookmark {
    pub url: String,
    pub title: String,
    /// Folder name, empty when outside any folder. A folder exists as long as it has content.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub folder: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Visit {
    pub url: String,
    pub title: String,
    pub time: u64,
}

/// One tab saved for the session: address, title, and whether it is pinned or in a color group.
#[derive(Clone, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub group: u8,
    /// The container it is in; 0: none.
    #[serde(default)]
    pub jar: u32,
}

/// Tab group: color (1..=6), name, and whether it is collapsed.
#[derive(Clone, Serialize, Deserialize)]
pub struct Group {
    pub color: u8,
    pub name: String,
    #[serde(default)]
    pub collapsed: bool,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Session {
    pub tabs: Vec<SavedTab>,
    pub active: usize,
    #[serde(default)]
    pub groups: Vec<Group>,
}

/// Last window position: left, top, right, bottom, and whether it was maximized. The last one is missing in files up to
/// version 1.4.5; macOS counts the pixels in another way since then.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Place(pub i32, pub i32, pub i32, pub i32, pub bool, #[serde(default)] pub bool);

/// Not known on macOS.
#[cfg(not(windows))]
pub fn package() -> Option<String> {
    None
}

/// Package family name when Gennium was installed from the Microsoft Store (MSIX), otherwise None.
#[cfg(windows)]
pub fn package() -> Option<String> {
    let (mut b, mut n) = ([0u16; 128], 128u32);
    let r = unsafe {
        windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName(&mut n, Some(windows::core::PWSTR(b.as_mut_ptr())))
    };
    (r.0 == 0 && n > 1).then(|| String::from_utf16_lossy(&b[..n as usize - 1]))
}

/// The base data folder (the main profile). Named profiles are nested under `profiles/`.
fn base_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("GENNIUM_DATA") {
        return d.into();
    }
    #[cfg(not(windows))]
    let local = crate::shell::data();
    #[cfg(windows)]
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()));
    // Store package: Windows does not redirect LocalState, so Gennium and WebView2 see the same files.
    if let Some(p) = package() {
        return local.join("Packages").join(p).join("LocalState");
    }
    // Portable mode: a "data" folder next to gennium.exe.
    if let Some(d) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("data"))) {
        if d.is_dir() {
            return d;
        }
    }
    local.join(crate::look::NAME)
}

/// Strip unsafe characters from a profile name (prevents leaving the folder, limits the length).
pub fn clean_profile(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .take(40)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Data folder of a profile. `None`, empty, or "default" means the main profile (the base).
pub fn data_dir_for(profile: Option<&str>) -> PathBuf {
    let base = base_dir();
    if let Some(name) = profile {
        let clean = clean_profile(name);
        if !clean.is_empty() && clean != "default" {
            // Windows ignores letter case: "work" and "Work" are the same folder, so use the spelling that already
            // exists to keep two processes from opening the same data.
            let known = profiles().into_iter().find(|p| p.to_lowercase() == clean.to_lowercase());
            return base.join("profiles").join(known.unwrap_or(clean));
        }
    }
    base
}

/// Names of the existing named profiles (besides the main one), sorted alphabetically.
pub fn profiles() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(base_dir().join("profiles"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    v.sort();
    v
}

pub fn load<T: DeserializeOwned>(dir: &Path, name: &str) -> Option<T> {
    let path = dir.join(name);
    let raw = std::fs::read(&path).ok()?;
    match serde_json::from_slice(&raw) {
        Ok(v) => Some(v),
        Err(_) => {
            // Never overwrite a damaged file silently: keep a copy.
            let _ = std::fs::rename(&path, dir.join(format!("{name}.rusak")));
            None
        }
    }
}

/// Write to a temporary file and then swap, so that the old data is safe if this fails halfway.
pub fn save<T: Serialize + ?Sized>(dir: &Path, name: &str, value: &T) -> bool {
    let tmp = dir.join(format!("{name}.tmp"));
    serde_json::to_vec(value)
        .ok()
        .and_then(|raw| std::fs::write(&tmp, raw).ok())
        .and_then(|_| std::fs::rename(&tmp, dir.join(name)).ok())
        .is_some()
}

/// Open data that Windows encrypted for this user (DPAPI).
#[cfg(windows)]
pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};
    let mut input = data.to_vec();
    let indata = CRYPT_INTEGER_BLOB { cbData: input.len() as u32, pbData: input.as_mut_ptr() };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(&indata, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok()?;
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(out.pbData as _)));
        Some(v)
    }
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn encode_query(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Turn what the user typed into a URL, or into a search when it is not an address. Pasted text becomes one line:
/// an address broken across lines is joined again, a sentence gets spaces.
pub fn one_line(t: &str) -> String {
    let t: String = t.trim().chars().take(32_000).collect();
    let lower = t.to_ascii_lowercase();
    let glue = if lower.starts_with("http://") || lower.starts_with("https://") { "" } else { " " };
    t.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(glue)
}

/// `base`: see `search`.
pub fn resolve(input: &str, base: &str) -> String {
    let text = input.trim();
    let lower = text.to_ascii_lowercase();
    if ["http://", "https://", "file:///", crate::look::SCHEME, "view-source:", "chrome-extension://"].iter().any(|p| lower.starts_with(p))
        || lower == "about:blank"
    {
        return text.to_string();
    }
    let b = text.as_bytes();
    if b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/') {
        let path = text.replace('\\', "/").replace('%', "%25").replace(' ', "%20").replace('#', "%23");
        return format!("file:///{path}");
    }
    if !text.contains(char::is_whitespace) {
        let host_port = text.split(['/', '?', '#']).next().unwrap_or("");
        let (host, port) = match host_port.rsplit_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (host_port, None),
        };
        let port_ok = port.is_none_or(|p| p.parse::<u16>().is_ok());
        let local = host.eq_ignore_ascii_case("localhost");
        let ip = host.parse::<std::net::Ipv4Addr>().is_ok();
        let tld_ok = host.rsplit_once('.').is_some_and(|(name, tld)| {
            !name.is_empty() && tld.chars().count() >= 2 && tld.chars().all(|c| c.is_alphabetic() || c == '-')
                || tld.starts_with("xn--")
        });
        let chars_ok = !host.starts_with('.')
            && !host.contains("..")
            && host.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '.' || c == '_');
        if port_ok && (local || ip) {
            return format!("http://{text}");
        }
        if port_ok && chars_ok && tld_ok {
            return format!("https://{text}");
        }
    }
    search(text, base)
}

/// What the user typed names a site but not whether to use encryption: the address with which `climb.rs` tries that first
/// and then asks. Other addresses stay as they are.
pub fn undecided(input: &str, url: String) -> String {
    match url.strip_prefix("https://") {
        Some(rest) if input.trim() == rest => format!("http://{rest}"),
        _ => url,
    }
}

/// Search address for `text`, even when it looks like a site address. `base` comes from `Settings::search_base`:
/// the words replace `%s`, or go at the end when there is none.
pub fn search(text: &str, base: &str) -> String {
    let words = encode_query(text.trim());
    match base.split_once("%s") {
        // The words may be part of a path, where `+` is not a space.
        Some((a, b)) => format!("{a}{}{b}", words.replace('+', "%20")),
        None => format!("{base}{words}"),
    }
}

/// Tidy up a search address typed by the user, with `%s` where the words go. None when it cannot be used.
pub fn search_template(t: &str) -> Option<String> {
    let mut t = t.trim().replace("{searchTerms}", "%s");
    if t.ends_with('=') && !t.contains("%s") {
        t.push_str("%s");
    }
    // Words in the site name would send every search to a different site.
    let (site, words) = t.split_once("%s")?;
    let site = resolve(site, "");
    let good = (site.starts_with("http://") || site.starts_with("https://"))
        && !host_of(&site).is_empty()
        && site.split_once("://").is_some_and(|x| x.1.contains(['/', '?']))
        && !(site.clone() + words).contains(|c: char| c.is_whitespace() || c.is_control());
    good.then(|| format!("{site}%s{words}"))
}

/// Complete the start of a site name with a site the user knows: bookmarked, or visited more than once.
/// Returns the completed text and the address to open.
pub fn complete(q: &str, marks: &[Bookmark], history: &[Visit]) -> Option<(String, String)> {
    if q.len() < 2 || !q.bytes().all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b)) {
        return None;
    }
    let low = q.to_ascii_lowercase();
    // Name, address of the site, and how well the user knows it.
    let mut known: Vec<(&str, &str, u32)> = Vec::new();
    // The newest visit comes first, so its address wins between http and https.
    let all = history.iter().rev().map(|v| (v.url.as_str(), 1)).chain(marks.iter().map(|m| (m.url.as_str(), 2)));
    for (url, worth) in all {
        let Some(rest) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else { continue };
        let full = rest.split(['/', '?', '#']).next().unwrap_or("");
        let name = if low.starts_with("www") { full } else { full.strip_prefix("www.").unwrap_or(full) };
        if name.len() <= low.len() || !name.starts_with(&low) || full.contains('@') {
            continue;
        }
        match known.iter_mut().find(|k| k.0 == name) {
            Some(k) => k.2 += worth,
            None => known.push((name, &url[..url.len() - rest.len() + full.len()], worth)),
        }
    }
    let mut best: Option<(&str, &str, u32)> = None;
    for k in known {
        if k.2 >= 2 && best.is_none_or(|b| k.2 > b.2) {
            best = Some(k);
        }
    }
    best.map(|(name, site, _)| (format!("{q}{}", &name[q.len()..]), format!("{site}/")))
}

/// Ctrl+Enter in the address box: "site" becomes https://www.site.com. None when it is not one plain word.
pub fn dotcom(text: &str) -> Option<String> {
    let t = text.trim();
    let ok = !t.is_empty() && !t.starts_with('-') && !t.ends_with('-') && t.chars().all(|c| c.is_alphanumeric() || c == '-');
    ok.then(|| format!("https://www.{}.com", t.to_lowercase()))
}

pub fn host_of(url: &str) -> &str {
    let rest = url.split_once("://").map_or("", |x| x.1);
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = auth.rsplit_once('@').map_or(auth, |x| x.1);
    host.split(':').next().unwrap_or("")
}

/// Whether the page at `from` may open `to` in another tab. Files of this computer are only for pages that are files
/// themselves, and an address that carries its own content could pass for a site, so neither opens from a website.
pub fn may_open(from: &str, to: &str) -> bool {
    let kind = |u: &str| u.split_once(':').map_or("", |x| x.0).trim().to_ascii_lowercase();
    match kind(to).as_str() {
        "http" | "https" | "blob" | "about" | "chrome-extension" => true,
        "file" => kind(from) == "file",
        _ => false,
    }
}

/// Site name from user input or a page address, without `www.`. None when it is not a site name.
pub fn site_of(text: &str) -> Option<String> {
    let t = text.trim().to_lowercase();
    let t = if t.contains("://") { t } else { format!("https://{t}") };
    let h = host_of(&t).trim_start_matches("*.").trim_start_matches("www.").trim_matches('.').to_string();
    let ok = (h.contains('.') || h == "localhost") && h.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_'));
    ok.then_some(h)
}

/// Whether this address belongs to one of the listed sites, or to a subdomain of one.
pub fn on_site(list: &[String], url: &str) -> bool {
    if list.is_empty() {
        return false;
    }
    let h = host_of(url).to_lowercase();
    list.iter().any(|d| h == *d || h.strip_suffix(d.as_str()).is_some_and(|r| r.ends_with('.')))
}

/// Third-party ad and tracker domains. Blocking them saves memory and data.
pub const BLOCKED: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "googleadservices.com", "google-analytics.com",
    "adservice.google.com", "amazon-adsystem.com", "adnxs.com", "adsrvr.org", "criteo.com",
    "criteo.net", "taboola.com", "outbrain.com", "rubiconproject.com", "pubmatic.com", "openx.net",
    "casalemedia.com", "scorecardresearch.com", "quantserve.com", "moatads.com", "adform.net",
    "smartadserver.com", "bidswitch.net", "yieldmo.com", "sharethrough.com", "3lift.com",
    "teads.tv", "mgid.com", "revcontent.com", "propellerads.com", "popads.net", "popcash.net",
    "adsterra.com", "exoclick.com", "hotjar.com", "mouseflow.com", "fullstory.com",
    "crazyegg.com", "chartbeat.com", "adcolony.com", "serving-sys.com", "media.net",
    "zedo.com", "adroll.com", "demdex.net", "bluekai.com", "innity.com", "innity.net",
    "googletagservices.com", "googletagmanager.com", "app-measurement.com", "branch.io", "amplitude.com",
    "mixpanel.com", "segment.io", "segment.com", "heapanalytics.com", "kissmetrics.com", "ads-twitter.com",
    "static.ads-twitter.com", "analytics.tiktok.com", "ads.tiktok.com", "pixel.spotify.com",
    "adeventtracker.spotify.com", "analytics.spotify.com", "ads.yahoo.com", "advertising.com",
    // Additional ad exchanges and networks (broader coverage, Brave style).
    "2mdn.net", "indexww.com", "contextweb.com", "lijit.com", "sonobi.com", "spotxchange.com",
    "spotx.tv", "adsafeprotected.com", "adsymptotic.com", "agkn.com", "rlcdn.com", "crwdcntrl.net",
    "everesttech.net", "gumgum.com", "districtm.io", "sharethrough.com", "yieldlab.net",
    "improvedigital.com", "onetag.com", "richaudience.com", "adyoulike.com", "connatix.com",
    "vidazoo.com", "aniview.com", "primis.tech", "smaato.net", "inmobi.com", "applovin.com",
    "vungle.com", "chartboost.com", "mopub.com", "tapad.com", "liadm.com", "id5-sync.com",
    "pubnative.net", "adkernel.com", "smartclip.net", "adtelligent.com", "yieldmo.com",
    // Additional trackers and analytics.
    "clarity.ms", "mc.yandex.ru", "matomo.cloud", "stats.wp.com", "quantcast.com",
    "cxense.com", "permutive.com", "tynt.com", "parsely.com", "nr-data.net", "bugsnag.com",
    // Popunders and aggressive ads.
    "juicyads.com", "trafficjunky.com", "hilltopads.net", "clickadu.com", "a-mo.net",
    "admaven.com", "mgid.net", "revcontent.net",
];

/// The file of a saved site logo (favicon), so that bookmarks keep their logo after reopening.
pub fn icon_file(dir: &Path, host: &str) -> PathBuf {
    let folder = dir.join("ikon");
    let _ = std::fs::create_dir_all(&folder);
    let safe: String = host.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    folder.join(format!("{safe}.png"))
}

/// Scripts of an ad network that changes its domain all the time but keeps the shape of its addresses. They cover the
/// page or send the whole tab to an advertiser. `#` stands for 32 characters, checked again in `is_ad_script`.
pub const AD_SCRIPTS: [&str; 3] = ["*://*/?/#", "*://*/??/#", "*://*/#/invoke.js"];

/// `/22/<32 hex digits>` or `/<32 hex digits>/invoke.js`, loaded from another site than `page`.
pub fn is_ad_script(url: &str, page: &str) -> bool {
    let key = |s: &str| s.len() == 32 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let path: Vec<&str> = url.split_once("://").map_or("", |x| x.1).split('/').skip(1).collect();
    let shape = match path[..] {
        [k, "invoke.js"] => key(k),
        [n, k] => matches!(n.len(), 1 | 2) && n.bytes().all(|b| b.is_ascii_digit()) && key(k),
        _ => false,
    };
    let base = |h: &str| h.rsplitn(3, '.').take(2).collect::<Vec<_>>().join(".");
    shape && base(host_of(url)) != base(host_of(page))
}

pub fn is_blocked(url: &str) -> bool {
    let host = host_of(url).to_ascii_lowercase();
    BLOCKED.iter().any(|d| host == *d || host.strip_suffix(d).is_some_and(|p| p.ends_with('.')))
}

/// One row in the bookmark list. The number is the bookmark's index; for a folder, that of its first bookmark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entry {
    Up,
    Folder(usize, usize),
    Mark(usize),
}

/// Between the name of a folder and that of the folder inside it.
const IN: &str = " / ";

/// True when folder `f` is `dir` or lies inside it. Everything lies inside the top level.
pub fn inside(f: &str, dir: &str) -> bool {
    dir.is_empty() || f.strip_prefix(dir).is_some_and(|r| r.is_empty() || r.starts_with(IN))
}

/// The folder to show in `dir` for a bookmark further down in `f`.
pub fn step<'a>(f: &'a str, dir: &str) -> &'a str {
    let from = if dir.is_empty() { 0 } else { dir.len() + IN.len() };
    f.get(from..).and_then(|r| r.find(IN)).map_or(f, |n| &f[..from + n])
}

/// The name of a folder without those around it.
pub fn leaf(f: &str) -> &str {
    f.rsplit(IN).next().unwrap_or(f)
}

/// The folder around `f`; empty for the top level.
pub fn above(f: &str) -> &str {
    f.rfind(IN).map_or("", |n| &f[..n])
}

/// The path of folder `f` counted from `dir`, which holds it.
pub fn below<'a>(f: &'a str, dir: &str) -> &'a str {
    let rest = &f[dir.len()..];
    rest.strip_prefix(IN).unwrap_or(rest)
}

/// The path of folder `name` in `dir`.
pub fn within(dir: &str, name: &str) -> String {
    if dir.is_empty() || name.is_empty() { format!("{dir}{name}") } else { format!("{dir}{IN}{name}") }
}

/// Every folder, also those that only hold other folders.
pub fn folders(marks: &[Bookmark]) -> std::collections::BTreeSet<&str> {
    let mut all = std::collections::BTreeSet::new();
    for m in marks {
        let mut f = m.folder.as_str();
        while !f.is_empty() && all.insert(f) {
            f = above(f);
        }
    }
    all
}

/// The content of folder `dir`, or the top level when empty: a folder appears where its first bookmark is.
pub fn entries(marks: &[Bookmark], dir: &str) -> Vec<Entry> {
    let mut out = if dir.is_empty() { vec![] } else { vec![Entry::Up] };
    let mut at: std::collections::HashMap<&str, usize> = Default::default();
    for (i, m) in marks.iter().enumerate().filter(|(_, m)| inside(&m.folder, dir)) {
        let f = step(&m.folder, dir);
        if m.folder == dir {
            out.push(Entry::Mark(i));
        } else if let Some(Entry::Folder(_, n)) = at.get(f).and_then(|k| out.get_mut(*k)) {
            *n += 1;
        } else {
            at.insert(f, out.len());
            out.push(Entry::Folder(i, 1));
        }
    }
    out
}

/// Bookmarks whose title or address contains every word of `words`, from all folders.
pub fn seek_marks(marks: &[Bookmark], words: &str) -> Vec<Entry> {
    let words = words.to_lowercase();
    let words: Vec<&str> = words.split_whitespace().collect();
    let fits = |m: &Bookmark| {
        let (t, u) = (m.title.to_lowercase(), m.url.to_lowercase());
        words.iter().all(|w| t.contains(w) || u.contains(w))
    };
    (0..marks.len()).filter(|i| fits(&marks[*i])).map(Entry::Mark).collect()
}

/// Bookmarks on their way to another folder: each with the folders that come along, when it lies in one that moves.
pub type Load = std::collections::BTreeMap<usize, String>;

/// Move bookmarks to the end of folder `to`, without moving the folder itself. Empty: take them out of their folder.
pub fn move_marks(marks: &mut Vec<Bookmark>, load: &Load, to: &str) {
    let Some((start, first)) = load.keys().next().and_then(|i| Some((*i, marks.get(*i)?.folder.clone()))) else { return };
    let (mut block, mut rest) = (Vec::new(), Vec::new());
    for (i, m) in std::mem::take(marks).into_iter().enumerate() {
        match load.get(&i) {
            Some(along) => block.push(Bookmark { folder: within(to, along), ..m }),
            None => rest.push(m),
        }
    }
    let near = if to.is_empty() { &first } else { to };
    let at = rest.iter().rposition(|b| b.folder == near).map_or(start, |k| k + 1);
    rest.splice(at..at, block);
    *marks = rest;
}

/// Folder `old` with everything in it becomes `new`. Empty: what it holds moves to the top level.
pub fn rename_folder(marks: &mut [Bookmark], old: &str, new: &str) {
    for m in marks.iter_mut().filter(|m| inside(&m.folder, old)) {
        m.folder = within(new, below(&m.folder, old));
    }
}

/// Drag bookmark `from` to the place of bookmark `to`, both shown in folder `dir`; `whole`: the folder that holds it
/// there moves along. Bookmarks outside `dir` stay put. Returns the new position.
pub fn shift_mark(marks: &mut [Bookmark], from: usize, to: usize, whole: bool, dir: &str) -> usize {
    let at: Vec<usize> = (0..marks.len()).filter(|i| inside(&marks[*i].folder, dir)).collect();
    let folder = step(&marks[from].folder, dir).to_string();
    let mine = |i: usize, m: &Bookmark| if whole { inside(&m.folder, &folder) } else { i == from };
    if mine(to, &marks[to]) || !at.contains(&from) || !at.contains(&to) {
        return from;
    }
    let (mut block, mut rest) = (Vec::new(), Vec::new());
    let mut place = (to > from) as usize;
    for i in &at {
        let m = std::mem::take(&mut marks[*i]);
        if mine(*i, &m) {
            block.push(m);
        } else {
            place += (*i < to) as usize;
            rest.push(m);
        }
    }
    rest.splice(place..place, block);
    for (i, m) in at.iter().zip(rest) {
        marks[*i] = m;
    }
    at[place]
}

/// Find suggestions for the address box: bookmarks first, then recent history.
pub fn suggest(q: &str, marks: &[Bookmark], history: &[Visit], max: usize) -> Vec<Bookmark> {
    let q = q.trim().to_lowercase();
    let mut out: Vec<Bookmark> = Vec::new();
    if q.is_empty() {
        return out;
    }
    let all = marks
        .iter()
        .map(|b| (&b.url, &b.title))
        .chain(history.iter().rev().map(|v| (&v.url, &v.title)));
    for (url, title) in all {
        if (url.to_lowercase().contains(&q) || title.to_lowercase().contains(&q))
            && !out.iter().any(|o| o.url == *url)
        {
            out.push(Bookmark { url: url.clone(), title: title.clone(), ..Default::default() });
            if out.len() == max {
                break;
            }
        }
    }
    out
}

/// Tidy up a DoH server address. "1.1.1.1" or just a server name is completed into a full address.
pub fn doh_url(t: &str) -> Option<String> {
    let t = t.trim().trim_end_matches('/');
    let rest = t.strip_prefix("https://").unwrap_or(t);
    let (host, path) = rest.split_once('/').map_or((rest, "dns-query"), |(h, p)| (h, p));
    let good = host.contains('.')
        && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:".contains(c))
        && path.chars().all(|c| c.is_ascii_graphic());
    good.then(|| format!("https://{host}/{path}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    const G: &str = ENGINES[0].1;

    /// The place of the window from an older version is still read, and known as one.
    #[test]
    fn letak_jendela() {
        let old: Place = serde_json::from_str("[180,49,1380,829,false]").unwrap();
        assert!((old.0, old.2, old.4, old.5) == (180, 1380, false, false));
        let new = Place(1, 2, 3, 4, true, true);
        assert!(serde_json::from_str::<Place>(&serde_json::to_string(&new).unwrap()).unwrap() == new);
    }

    #[test]
    fn typed_without_https() {
        let u = |t: &str| undecided(t, resolve(t, G));
        assert_eq!((u("a.example/x"), u("https://a.example/")), ("http://a.example/x".into(), "https://a.example/".into()));
        assert_eq!((u(" a.example "), u("dua kata")), ("http://a.example".into(), format!("{G}dua+kata")));
    }

    #[test]
    fn local_files_stay_closed() {
        let web = "https://a.test/";
        for to in ["https://b.test/", "http://192.0.2.1/", "blob:https://a.test/1", "about:blank", "chrome-extension://abc/p.html"] {
            assert!(may_open(web, to), "{to}");
        }
        for to in ["file:///etc/hosts", "FILE:///C:/", " file:///etc/hosts", "data:text/html,x", "javascript:alert(1)", "view-source:file:///", "gennium://settings", ""] {
            assert!(!may_open(web, to), "{to}");
        }
        assert!(may_open("file:///a/index.html", "file:///a/b.html") && !may_open("", "file:///a") && !may_open("data:text/html,x", "file:///a"));
    }

    #[test]
    fn ad_scripts_by_shape() {
        let (k, page) = ("7c5d18168169efd7dba1a2b646b19c78", "https://s0ft4pc.com/a/b");
        for u in [format!("https://bellnewyork.org/22/{k}"), format!("https://x.com/1/{k}"), format!("//x.com/{k}/invoke.js").replacen("//", "https://", 1)] {
            assert!(is_ad_script(&u, page), "{u}");
        }
        for u in [
            format!("https://s0ft4pc.com/22/{k}"),
            format!("https://cdn.s0ft4pc.com/22/{k}"),
            format!("https://x.com/22/{k}.js"),
            format!("https://x.com/js/{k}"),
            format!("https://x.com/a/22/{k}"),
            format!("https://x.com/22/{}", k.to_uppercase()),
            format!("https://x.com/{k}/main.js"),
            "https://x.com/22/jquery".into(),
        ] {
            assert!(!is_ad_script(&u, page), "{u}");
        }
    }

    #[test]
    fn geser_bookmark() {
        let buat = |t: &str| t.split(' ').map(|w| {
            let (f, n) = w.split_once('/').unwrap_or(("", w));
            Bookmark { url: n.into(), title: n.into(), folder: f.into() }
        }).collect::<Vec<_>>();
        let geser = |t: &str, a, b, whole, dir| {
            let mut m = buat(t);
            let at = shift_mark(&mut m, a, b, whole, dir);
            (m.iter().map(|m| m.title.as_str()).collect::<Vec<_>>().join(""), at)
        };
        assert_eq!(geser("a b c d", 0, 2, false, ""), ("bcad".into(), 2));
        assert_eq!(geser("a b c d", 3, 1, false, ""), ("adbc".into(), 1));
        assert_eq!(geser("a F/x b F/y c", 1, 4, true, ""), ("abcxy".into(), 3));
        assert_eq!(geser("a F/x b F/y c", 1, 0, true, ""), ("xyabc".into(), 0));
        assert_eq!(geser("a F/x b F/y F/z", 1, 4, false, "F"), ("aybzx".into(), 4));
        assert_eq!(geser("a F/x b F/y F/z", 4, 1, false, "F"), ("azbxy".into(), 1));
        assert_eq!(geser("a F/x F/y b", 0, 1, false, ""), ("xayb".into(), 1));
        assert_eq!(geser("F/x F/y", 0, 1, true, ""), ("xy".into(), 0));
        // A folder in a folder moves with what it holds, and whatever lies elsewhere stays put.
        let m = |n: &str, f: &str| Bookmark { url: n.into(), title: n.into(), folder: f.into() };
        let mut l = [m("x", "F"), m("a", ""), m("y", "F / G"), m("z", "F / G / H"), m("w", "F")];
        assert_eq!(shift_mark(&mut l, 2, 0, true, "F"), 0);
        assert_eq!(l.iter().map(|m| m.title.as_str()).collect::<String>(), "yazxw");
    }

    #[test]
    fn situs_anti_tidur() {
        let s = |t: &str| site_of(t).unwrap_or_default();
        assert_eq!((s(" https://WWW.Spotify.com/x?y "), s("*.discord.com"), s("web.whatsapp.com:443/a")), ("spotify.com".into(), "discord.com".into(), "web.whatsapp.com".into()));
        assert_eq!((s(""), s("musik saya"), s("spotify"), s("localhost:80")), ("".into(), "".into(), "".into(), "localhost".into()));
        let l = ["spotify.com".to_string()];
        assert!(on_site(&l, "https://open.spotify.com/a") && on_site(&l, "https://www.spotify.com") && on_site(&l, "https://spotify.com/"));
        assert!(!on_site(&l, "https://notspotify.com/") && !on_site(&l, "https://spotify.com.evil.net/") && !on_site(&[], "https://spotify.com"));
    }

    #[test]
    fn seek_bookmark() {
        let m = |t: &str, u: &str, f: &str| Bookmark { title: t.into(), url: u.into(), folder: f.into() };
        let l = [m("Resep Kopi", "https://dapur.id/kopi", ""), m("GitHub", "https://github.com/", "Kerja"), m("Émile", "https://x.org/KOPI", "Kerja")];
        let hits = |q: &str| seek_marks(&l, q).iter().map(|e| if let Entry::Mark(i) = e { *i } else { 99 }).collect::<Vec<_>>();
        assert_eq!(hits("kopi"), [0, 2]);
        assert_eq!(hits("KOPI resep"), [0]);
        assert_eq!(hits("github.com"), [1]);
        assert_eq!(hits("émile"), [2]);
        assert!(hits("kopi github").is_empty());
    }

    #[test]
    fn folder_bookmark() {
        let b = |u: &str, f: &str| Bookmark { url: u.into(), title: u.into(), folder: f.into() };
        let m = [b("1", ""), b("2", "A"), b("3", "B"), b("4", "A"), b("5", "")];
        assert_eq!(entries(&m, ""), [Entry::Mark(0), Entry::Folder(1, 2), Entry::Folder(2, 1), Entry::Mark(4)]);
        assert_eq!(entries(&m, "A"), [Entry::Up, Entry::Mark(1), Entry::Mark(3)]);
        let mut l = m.to_vec();
        let load = |l: &[(usize, &str)]| l.iter().map(|(i, f)| (*i, f.to_string())).collect::<Load>();
        move_marks(&mut l, &load(&[(0, "")]), "B");
        assert_eq!(l.iter().map(|b| b.url.as_str()).collect::<String>(), "23145");
        assert_eq!(entries(&l, ""), [Entry::Folder(0, 2), Entry::Folder(1, 2), Entry::Mark(4)]);
        move_marks(&mut l, &load(&[(0, "")]), "");
        assert_eq!(l.iter().map(|b| b.url.as_str()).collect::<String>(), "31425");
        move_marks(&mut l, &load(&[(0, ""), (2, "A"), (4, "")]), "C");
        assert_eq!(l.iter().map(|b| format!("{}{} ", b.url, b.folder)).collect::<String>(), "3C 4C / A 5C 1B 2 ");
        // Folders in folders: each level shows only what is right in it, and counts everything below.
        let n = [b("1", "X / Y / Z"), b("2", "X"), b("3", "XY"), b("4", "X / Y"), b("5", "X / W")];
        assert_eq!(entries(&n, ""), [Entry::Folder(0, 4), Entry::Folder(2, 1)]);
        assert_eq!(entries(&n, "X"), [Entry::Up, Entry::Folder(0, 2), Entry::Mark(1), Entry::Folder(4, 1)]);
        assert_eq!(entries(&n, "X / Y"), [Entry::Up, Entry::Folder(0, 1), Entry::Mark(3)]);
        assert_eq!((step("X / Y / Z", ""), step("X / Y / Z", "X"), step("X", "")), ("X", "X / Y", "X"));
        assert_eq!((leaf("X / Y"), leaf("X"), above("X / Y / Z"), above("X")), ("Y", "X", "X / Y", ""));
        assert_eq!((below("X / Y / Z", "X"), below("X", "X"), below("X / Y", "")), ("Y / Z", "", "X / Y"));
        assert_eq!(folders(&n).into_iter().collect::<Vec<_>>(), ["X", "X / W", "X / Y", "X / Y / Z", "XY"]);
        let named = |old: &str, new: &str| {
            let mut n = n.to_vec();
            rename_folder(&mut n, old, new);
            n.into_iter().map(|m| m.folder).collect::<Vec<_>>()
        };
        assert_eq!(named("X", "Q"), ["Q / Y / Z", "Q", "XY", "Q / Y", "Q / W"]);
        assert_eq!(named("X", ""), ["Y / Z", "", "XY", "Y", "W"]);
        assert_eq!(named("X / Y", "X"), ["X / Z", "X", "XY", "X", "X / W"]);
        // Files from old versions without folders still load, and bookmarks without one are written as before.
        let old: Bookmark = serde_json::from_str(r#"{"url":"u","title":"t"}"#).unwrap();
        assert!(old.folder.is_empty() && !serde_json::to_string(&old).unwrap().contains("folder"));
    }

    #[test]
    fn alamat_dns() {
        assert_eq!(doh_url(" 1.1.1.1 ").as_deref(), Some("https://1.1.1.1/dns-query"));
        assert_eq!(doh_url("https://dns.nextdns.io/abc12").as_deref(), Some("https://dns.nextdns.io/abc12"));
        assert_eq!(doh_url("http://dns.google/dns-query"), None);
        assert_eq!(doh_url("https://"), None);
        assert_eq!(doh_url("bukan alamat"), None);
    }

    #[test]
    fn alamat_dan_pencarian() {
        assert_eq!(resolve("youtube.com", G), "https://youtube.com");
        assert_eq!(resolve(" https://a.b/c ", G), "https://a.b/c");
        assert_eq!(resolve("localhost:3000/x", G), "http://localhost:3000/x");
        assert_eq!(resolve("192.168.1.1", G), "http://192.168.1.1");
        assert_eq!(resolve("tokopedia.com/cari?q=a", G), "https://tokopedia.com/cari?q=a");
        assert_eq!(resolve("C:\\a b\\x.html", G), "file:///C:/a%20b/x.html");
        assert_eq!(dotcom(" Gennium ").as_deref(), Some("https://www.gennium.com"));
        assert!(dotcom("dua kata").is_none() && dotcom("situs.id").is_none() && dotcom("").is_none());
        assert_eq!(search("situs.com & b", G), "https://www.google.com/search?q=situs.com+%26+b");
        assert_eq!(resolve("harga beras", G), "https://www.google.com/search?q=harga+beras");
        assert_eq!(resolve("1+1=2 & é", ENGINES[1].1), "https://duckduckgo.com/?q=1%2B1%3D2+%26+%C3%A9");
        let mut all = ENGINE_ORDER;
        all.sort();
        assert!(all.iter().enumerate().all(|(i, e)| i == *e) && ENGINES[0].0 == "Google" && ENGINES[4].0 == "Ecosia");
        assert_eq!(search("a b", ENGINES[6].1), "https://www.startpage.com/sp/search?query=a+b");
        assert!(resolve("javascript:alert(1)", G).starts_with("https://www.google.com/search"));
        assert!(resolve("3.14", G).starts_with("https://www.google.com/search"));
        assert!(resolve("node.js:abc", G).starts_with("https://www.google.com/search"));
    }

    #[test]
    fn own_search_engines() {
        let own = "https://s.example/cari/%s?a=1";
        assert_eq!(search("a b+c/é", own), "https://s.example/cari/a%20b%2Bc%2F%C3%A9?a=1");
        assert_eq!(search("%s", own), "https://s.example/cari/%25s?a=1");
        assert_eq!(resolve("situs.com", own), "https://situs.com");
        assert_eq!(search_template(" kagi.com/search?q=%s ").as_deref(), Some("https://kagi.com/search?q=%s"));
        assert_eq!(search_template("localhost:8080/search?q=").as_deref(), Some("http://localhost:8080/search?q=%s"));
        assert_eq!(search_template("https://x.y/?q={searchTerms}").as_deref(), Some("https://x.y/?q=%s"));
        for bad in ["", "kagi.com", "https://%s.com/", "%s", "javascript:%s", "file:///c/%s", "https://a.b/c d?q=%s", "https:///?q=%s"] {
            assert_eq!(search_template(bad), None, "{bad}");
        }
        let mut s = Settings { engine: 99, ..Default::default() };
        assert_eq!(s.search_base(), G);
        s.search_own = own.into();
        assert_eq!(s.search_base(), G); // not on the list
        s.searches.push(own.into());
        assert_eq!(s.search_base(), own);
    }

    #[test]
    fn completes_known_sites() {
        let v = |u: &str| Visit { url: u.into(), title: String::new(), time: 1 };
        let h = vec![v("https://www.youtube.com/a"), v("https://www.youtube.com/b"), v("https://youth.org/"), v("http://localhost:3000/x"), v("http://localhost:3000/y"), v("gennium://settings")];
        let m = vec![Bookmark { url: "https://yo.example/p".into(), ..Default::default() }];
        let got = |q: &str| complete(q, &m, &h);
        assert_eq!(got("you"), Some(("youtube.com".into(), "https://www.youtube.com/".into())));
        assert_eq!(got("YOu"), Some(("YOutube.com".into(), "https://www.youtube.com/".into())));
        assert_eq!(got("www.yo"), Some(("www.youtube.com".into(), "https://www.youtube.com/".into())));
        assert_eq!(got("yo.").map(|x| x.1).as_deref(), Some("https://yo.example/"));
        assert_eq!(got("loc"), Some(("localhost:3000".into(), "http://localhost:3000/".into())));
        // One visit is not enough, and neither is one letter. Nothing is left to add to a full name.
        for q in ["yout h", "youth", "y", "", "youtube.com", "youtube.com/", "tube", "é1"] {
            assert_eq!(got(q), None, "{q}");
        }
    }

    #[test]
    fn blokir_hanya_domain_yang_tepat() {
        assert!(is_blocked("https://ad.doubleclick.net/x"));
        assert!(is_blocked("https://doubleclick.net"));
        assert!(!is_blocked("https://notdoubleclick.net/"));
        assert!(!is_blocked("https://example.com/?u=https://ad.doubleclick.net/"));
        assert!(!is_blocked("https://www.youtube.com/watch?v=1"));
        assert!(!is_blocked("https://doubleclick.net@example.com/"));
    }

    #[test]
    fn saran_tanpa_duplikat() {
        let m = vec![Bookmark { url: "https://y.com/".into(), title: "YouTube".into(), ..Default::default() }];
        let h = vec![
            Visit { url: "https://y.com/".into(), title: "YouTube".into(), time: 1 },
            Visit { url: "https://z.com/you".into(), title: "Z".into(), time: 2 },
        ];
        assert_eq!(suggest("YOU", &m, &h, 7).len(), 2);
        assert_eq!(suggest("you", &m, &h, 1).len(), 1);
        assert!(suggest("  ", &m, &h, 7).is_empty());
    }

    #[test]
    fn simpan_muat_dan_berkas_rusak() {
        let d = std::env::temp_dir().join(format!("gennium-uji-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let s = Settings { engine: 2, ..Default::default() };
        assert!(save(&d, "a.json", &s) && save(&d, "a.json", &s));
        assert_eq!(load::<Settings>(&d, "a.json").unwrap().engine, 2);
        std::fs::write(d.join("a.json"), b"{rusak").unwrap();
        assert!(load::<Settings>(&d, "a.json").is_none());
        assert!(d.join("a.json.rusak").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
