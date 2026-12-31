//! Extensions from the Chrome Web Store: download the package, match its owner, unpack it, and read its manifest.
use crate::web::{http_max, sha256};
use crate::lang::{tr, trf};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub const STORE: &str = "https://chromewebstore.google.com/category/extensions";
const MAX: usize = 120_000_000;
/// The most an unpacked extension may take, so that a small package cannot fill the disk.
const MAX_OPEN: u64 = 700_000_000;

#[derive(Clone, Default)]
pub struct Info {
    pub name: String,
    pub version: String,
    pub about: String,
    /// The button page and the options page, relative to the extension folder.
    pub popup: String,
    pub options: String,
    /// The page that replaces the new tab.
    pub newtab: String,
    pub icon: Option<PathBuf>,
    /// Has a button without a page: the click is passed on to the extension.
    pub click: bool,
    /// What this extension can do, in the user's language.
    pub access: Vec<String>,
    /// For user script managers: the names their isolated worlds may use.
    pub worlds: Vec<String>,
    /// Raw permissions, to find out whether an update asks for more.
    wants: Vec<String>,
}

impl Info {
    /// Captures a tab's sound or picture, such as a volume booster.
    pub fn captures(&self) -> bool {
        self.wants.iter().any(|w| w == "tabCapture")
    }
    /// What this version asks for beyond the permissions in `have`.
    fn beyond(&self, have: &[String]) -> Option<Held> {
        let more: Vec<String> = self.wants.iter().filter(|w| !covered(have, w) && !HARMLESS.contains(&w.as_str())).cloned().collect();
        let mut what = access(&more);
        // A permission without a description of its own goes by its name.
        what.extend(more.iter().filter(|w| access(std::slice::from_ref(w)).is_empty()).cloned());
        (!more.is_empty()).then(|| Held::More(self.version.clone(), more, what))
    }
}

/// Permissions that reach neither the websites nor the data of the user.
const HARMLESS: [&str; 9] = ["activeTab", "alarms", "contextMenus", "idle", "offscreen", "scripting", "sidePanel", "storage", "unlimitedStorage"];

/// How long a new version from the Chrome Web Store waits, and how long at most when more versions keep coming. A version
/// that somebody slipped into the store is usually found within a day; see docs/extension-store.md.
const WAIT: u64 = 3 * 86_400;
const LONGEST: u64 = 14 * 86_400;

/// A new version that waits. Times are seconds since 1970.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Wait {
    version: String,
    /// When Gennium first saw this version, and when it saw the first of all that have been waiting.
    since: u64,
    first: u64,
}

impl Wait {
    /// `old`: what has been waiting so far.
    fn on(version: &str, now: u64, old: Option<&Wait>) -> Wait {
        // A clock that was ahead of time must not make it wait for years.
        match old.filter(|o| o.first <= o.since && o.since <= now) {
            Some(o) if o.version == version => o.clone(),
            o => Wait { version: version.into(), since: now, first: o.map_or(now, |o| o.first) },
        }
    }
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn end(&self) -> u64 {
        (self.since + WAIT).min(self.first + LONGEST)
    }
}

/// Why a new version of an extension is not installed by itself.
#[derive(Clone, Debug)]
pub enum Held {
    /// It has only just come out.
    New(Wait),
    /// The package is damaged, or somebody else made it.
    Bad(String),
    /// It asks for more than the user agreed to: the version, the new permissions, and what they mean.
    More(String, Vec<String>, Vec<String>),
}

impl Held {
    pub fn version(&self) -> &str {
        match self {
            Held::New(Wait { version: v, .. }) | Held::Bad(v) | Held::More(v, ..) => v,
        }
    }
}

pub enum Msg {
    /// The old web engine has stopped; the new one may start.
    EngineOff,
    /// Bookmarks (None: unreadable) and history from another browser.
    Imported(Option<Vec<crate::store::Bookmark>>, Vec<crate::store::Visit>),
    /// The logo of a site (host name) was just saved.
    Icon(String),
    /// The catalog of the store was looked at, and these installed extensions are on its list of harmful ones: id and reason.
    Shop(Vec<(String, String)>),
    /// Something the user has to know.
    Say(String),
    Ready(String, Info),
    /// What the search for a new version of this extension came to: why it stays out, or None when nothing does.
    Held(String, Option<Held>),
    /// The user asked for a new version, but it is another one by now, or it asks for other permissions.
    Asks(String, Held),
    /// A fresh copy of the developer folder was prepared in `<id>.baru`.
    Fresh(String),
    Failed(String),
}

fn valid(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

/// The extension id when this address is an extension page on the Chrome Web Store.
pub fn store_id(url: &str) -> Option<&str> {
    let path = url
        .strip_prefix("https://chromewebstore.google.com/")
        .or_else(|| url.strip_prefix("https://chrome.google.com/webstore/"))?;
    let path = path.split(['?', '#']).next()?;
    path.split('/').any(|p| p == "detail").then(|| path.split('/').find(|p| valid(p)))?
}

/// The extension that a typed or pasted text stands for: an address of the Chrome Web Store, or an id.
pub fn meant(text: &str) -> Option<String> {
    let t = text.trim();
    store_id(t).or(Some(t).filter(|t| valid(t))).map(String::from)
}

pub fn folder(dir: &Path, id: &str) -> PathBuf {
    dir.join("ekstensi").join(id)
}

/// The extension id when a download is really a CRX package from the Chrome Web Store. Recognized by the file name
/// `<id>_<version>.crx` or by the CRX service address, so that an extension is installed directly instead of being
/// downloaded as a file (and then failing).
pub fn download_id(uri: &str, file: &str) -> Option<String> {
    let name = file.rsplit(['\\', '/']).next().unwrap_or(file).to_ascii_lowercase();
    let crx = name.ends_with(".crx") || uri.contains("/service/update2/crx") || uri.contains("/crx/blobs/");
    if !crx {
        return None;
    }
    let from_name = name.split(['_', '.']).next().unwrap_or("").to_string();
    let from_uri = uri
        .rsplit_once("id%3D")
        .or_else(|| uri.rsplit_once("id="))
        .map(|(_, r)| r.chars().take(32).collect::<String>().to_ascii_lowercase())
        .unwrap_or_default();
    [from_name, from_uri].into_iter().find(|c| valid(c))
}

fn varint(b: &mut &[u8]) -> Option<u64> {
    let mut v = 0;
    for i in 0..10 {
        let (x, rest) = b.split_first()?;
        *b = rest;
        v |= ((x & 0x7f) as u64) << (7 * i);
        if x & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

/// The byte fields of one protobuf message: (number, content).
fn fields(mut b: &[u8]) -> Option<Vec<(u64, &[u8])>> {
    let mut out = vec![];
    while !b.is_empty() {
        let tag = varint(&mut b)?;
        if tag & 7 != 2 {
            return None;
        }
        let n = varint(&mut b)? as usize;
        out.push((tag >> 3, b.get(..n)?));
        b = &b[n..];
    }
    Some(out)
}

/// The extension id from its public key, computed as in Chrome.
fn id_of(key: &[u8]) -> String {
    sha256(key)[..16].iter().flat_map(|b| [b >> 4, b & 15]).map(|n| (b'a' + n) as char).collect()
}

/// Split a CRX3 package into its owner's public key and its ZIP archive. Packages whose key does not belong to `id`
/// are rejected.
fn split<'a>(raw: &'a [u8], id: &str) -> Option<(&'a [u8], &'a [u8])> {
    let num = |at: usize| Some(u32::from_le_bytes(raw.get(at..at + 4)?.try_into().ok()?) as usize);
    if !raw.starts_with(b"Cr24") || num(4)? != 3 {
        return None;
    }
    let end = num(8)?.checked_add(12)?;
    let (head, zip) = (raw.get(12..end)?, raw.get(end..)?);
    let key = fields(head)?.into_iter().filter(|f| f.0 == 2 || f.0 == 3).find_map(|(_, proof)| {
        let key = fields(proof)?.into_iter().find(|f| f.0 == 1)?.1;
        (id_of(key) == id).then_some(key)
    })?;
    zip.starts_with(b"PK").then_some((key, zip))
}

/// Every signature in the package is good, as Chrome demands. The key alone proves nothing: it is public, so anybody could
/// put other files into a package under the name of a known extension.
fn genuine(raw: &[u8]) -> Option<()> {
    let size = u32::from_le_bytes(raw.get(8..12)?.try_into().ok()?) as usize;
    let end = size.checked_add(12)?;
    let (head, zip) = (raw.get(12..end)?, raw.get(end..)?);
    // The marks a ZIP reader starts from. Inside the header they could make it see another archive.
    if head.windows(4).any(|w| matches!(w, b"PK\x05\x06" | b"PK\x06\x06" | b"PK\x06\x07")) {
        return None;
    }
    let all = fields(head)?;
    let about = all.iter().find(|f| f.0 == 10000)?.1;
    let data = whole([&b"CRX3 SignedData\0"[..], &(about.len() as u32).to_le_bytes(), about, zip].concat());
    let mut any = false;
    for (kind, proof) in all.into_iter().filter(|f| f.0 == 2 || f.0 == 3) {
        let part = fields(proof)?;
        let get = |n: u64| part.iter().find(|f| f.0 == n).map(|f| f.1);
        if !signed(get(1)?, get(2)?, &data, kind == 3) {
            return None;
        }
        any = true;
    }
    any.then_some(())
}

#[cfg(not(windows))]
pub use crate::secret::{signed, whole};

/// What `signed` needs of the text that was signed: its digest.
#[cfg(windows)]
pub fn whole(data: Vec<u8>) -> [u8; 32] {
    sha256(&data)
}

/// `signature` belongs to the text with this digest and was made with the private half of `key`. `curve`: an elliptic
/// curve instead of RSA; both with SHA-256.
#[cfg(windows)]
pub fn signed(key: &[u8], signature: &[u8], digest: &[u8; 32], curve: bool) -> bool {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::*;
    // SAFETY: the decoder allocates `info`, which is freed once the key is made; the key is destroyed after its use.
    unsafe {
        let (mut info, mut n, mut k) = (std::ptr::null_mut::<CERT_PUBLIC_KEY_INFO>(), 0, BCRYPT_KEY_HANDLE::default());
        let read = CryptDecodeObjectEx(X509_ASN_ENCODING, X509_PUBLIC_KEY_INFO, key, CRYPT_DECODE_ALLOC_FLAG, None, Some(&mut info as *mut _ as *mut _), &mut n);
        if read.is_err() || info.is_null() {
            return false;
        }
        let made = CryptImportPublicKeyInfoEx2(X509_ASN_ENCODING, info, CRYPT_IMPORT_PUBLIC_KEY_FLAGS(0), None, &mut k);
        let _ = LocalFree(Some(HLOCAL(info as _)));
        if made.is_err() {
            return false;
        }
        let good = if curve {
            two_numbers(signature).is_some_and(|s| BCryptVerifySignature(k, None, digest, &s, BCRYPT_FLAGS(0)).is_ok())
        } else {
            let how = BCRYPT_PKCS1_PADDING_INFO { pszAlgId: BCRYPT_SHA256_ALGORITHM };
            BCryptVerifySignature(k, Some(&how as *const _ as *const _), digest, signature, BCRYPT_PAD_PKCS1).is_ok()
        };
        let _ = BCryptDestroyKey(k);
        good
    }
}

/// The two numbers of a signature on the curve P-256, 32 bytes each. In the package they are a sequence in DER.
#[cfg(any(windows, test))]
fn two_numbers(der: &[u8]) -> Option<[u8; 64]> {
    fn item(b: &[u8], tag: u8) -> Option<(&[u8], &[u8])> {
        let (n, rest) = (*b.get(1)? as usize, b.get(2..)?);
        (b[0] == tag && n < 0x80).then(|| rest.split_at_checked(n)).flatten()
    }
    let (inside, after) = item(der, 0x30)?;
    let (r, rest) = item(inside, 2)?;
    let (s, end) = item(rest, 2)?;
    let mut out = [0; 64];
    for (n, to) in [r, s].into_iter().zip(out.chunks_mut(32)) {
        let n = &n[n.iter().take_while(|b| **b == 0).count()..];
        let at = 32usize.checked_sub(n.len())?;
        to[at..].copy_from_slice(n);
    }
    (after.is_empty() && end.is_empty()).then_some(out)
}

/// `split`, for packages that are what they claim to be.
fn checked<'a>(raw: &'a [u8], id: &str) -> Option<(&'a [u8], &'a [u8])> {
    let parts = split(raw, id).filter(|_| header_id(raw).as_deref() == Some(id))?;
    genuine(raw).map(|_| parts)
}

/// The size of everything in a folder. None: there is something in it that is neither a file nor a folder. Links could
/// lead out of it.
fn weigh(dir: &Path) -> Option<u64> {
    let mut sum = 0;
    // What disappears in the meantime weighs nothing.
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(m) = f.path().symlink_metadata() else { continue };
        sum += match () {
            _ if m.is_dir() => weigh(&f.path())?,
            _ if m.is_file() => m.len(),
            _ => return None,
        };
    }
    Some(sum)
}

pub(crate) fn b64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

pub(crate) fn unb64(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut acc, mut bits) = (vec![], 0u32, 0);
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    (!out.is_empty()).then_some(out)
}

fn json(file: &Path) -> Option<Value> {
    let raw = std::fs::read(file).ok()?;
    serde_json::from_slice(raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&raw)).ok()
}

/// Manifest text; `__MSG_name__` is taken from the extension's language folder.
fn text(dir: &Path, m: &Value, s: &str) -> String {
    let Some(key) = s.strip_prefix("__MSG_").and_then(|s| s.strip_suffix("__")) else { return s.into() };
    let code = crate::lang::code().replace('-', "_");
    let own = m["default_locale"].as_str().unwrap_or("en");
    for l in [code.as_str(), code.split('_').next().unwrap_or("en"), own, "en"] {
        let Some(v) = json(&dir.join("_locales").join(l).join("messages.json")) else { continue };
        let hit = v.as_object().and_then(|o| o.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)));
        if let Some(t) = hit.and_then(|(_, v)| v["message"].as_str()) {
            return t.into();
        }
    }
    key.into()
}

/// Every name of the extension, in any language it provides. The web engine uses one of them.
fn names(dir: &Path, m: &Value) -> Vec<String> {
    let raw = m["name"].as_str().unwrap_or_default();
    let mut out = vec![text(dir, m, raw)];
    if let Some(key) = raw.strip_prefix("__MSG_").and_then(|s| s.strip_suffix("__")) {
        for l in std::fs::read_dir(dir.join("_locales")).into_iter().flatten().flatten() {
            let Some(v) = json(&l.path().join("messages.json")) else { continue };
            let hit = v.as_object().and_then(|o| o.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)));
            out.extend(hit.and_then(|(_, v)| v["message"].as_str()).map(String::from));
        }
    }
    out.retain(|n| !n.is_empty());
    out.sort();
    out.dedup();
    out
}

/// A file inside the extension folder; addresses that leave the folder are not used.
fn page(v: &Value) -> String {
    let p = v.as_str().unwrap_or("").trim_start_matches('/');
    if p.contains("..") || p.contains(':') || p.contains('\\') { String::new() } else { p.into() }
}

/// What these permissions of a manifest mean, in the language of the user.
pub fn access(wants: &[String]) -> Vec<String> {
    let host = |w: &&String| w.contains("://") || *w == "<all_urls>";
    let every = |w: &String| w == "<all_urls>" || w.split_once("://").is_some_and(|(_, r)| r.starts_with("*/"));
    let mut out = vec![];
    if wants.iter().any(every) {
        out.push(tr("Membaca dan mengubah isi semua situs yang kamu buka").to_string());
    } else {
        let mut sites: Vec<&str> = wants.iter().filter(host).filter_map(|w| w.split("://").nth(1)?.split('/').next()).map(|h| h.trim_start_matches("*.")).collect();
        sites.sort();
        sites.dedup();
        if !sites.is_empty() {
            let more = if sites.len() > 3 { ", …" } else { "" };
            out.push(trf("Membaca dan mengubah isi {}", &[&format!("{}{more}", sites[..sites.len().min(3)].join(", "))]));
        }
    }
    let has = |n: &[&str]| wants.iter().any(|w| n.contains(&w.as_str()));
    for (names, line) in [
        (&["tabs", "webNavigation", "history"][..], "Melihat alamat yang kamu kunjungi"),
        (&["downloads"][..], "Mengatur unduhan"),
        (&["clipboardRead"][..], "Membaca papan klip"),
        (&["proxy", "debugger"][..], "Mengendalikan koneksi atau halaman"),
        (&["nativeMessaging"][..], "Berbicara dengan aplikasi lain di komputer ini"),
        (&["management"][..], "Mengatur ekstensi lain"),
        (&["userScripts"][..], "Menjalankan skrip tambahan yang kamu pasang di dalamnya"),
    ] {
        if has(names) {
            out.push(tr(line).into());
        }
    }
    out
}

/// `path` fits a pattern in which `*` stands for anything.
pub fn fits(pattern: &str, path: &str) -> bool {
    let mut parts = pattern.trim_start_matches('/').split('*');
    let Some(mut rest) = path.trim_start_matches('/').strip_prefix(parts.next().unwrap_or("")) else { return false };
    let mut parts = parts.peekable();
    if parts.peek().is_none() {
        return rest.is_empty();
    }
    while let Some(p) = parts.next() {
        if parts.peek().is_none() {
            return rest.ends_with(p);
        }
        let Some(at) = rest.find(p) else { return false };
        rest = &rest[at + p.len()..];
    }
    true
}

/// A site matches a pattern of a manifest, such as `https://*.example.com/*`. The path is not looked at, as in Chrome.
#[cfg(any(windows, test))]
fn matches(pattern: &str, from: &str) -> bool {
    let Some((kind, _)) = from.split_once("://").filter(|f| matches!(f.0, "http" | "https")) else { return false };
    if pattern == "<all_urls>" {
        return true;
    }
    let Some((want, rest)) = pattern.split_once("://") else { return false };
    let (host, at) = (rest.split('/').next().unwrap_or("").split(':').next().unwrap_or(""), crate::store::host_of(from));
    let same = match host.strip_prefix("*.") {
        Some(d) => at == d || at.strip_suffix(d).is_some_and(|r| r.ends_with('.')),
        None => host == "*" || at == host,
    };
    (want == "*" || want == kind) && same
}

/// The page `url` of an extension may be opened by the website at `from`: the extension offers it in
/// `web_accessible_resources`. The web engine sees to that itself, except when Gennium opens the address in a new tab.
#[cfg(any(windows, test))]
pub fn offers(dir: &Path, url: &str, from: &str) -> bool {
    let Some((id, path)) = url.strip_prefix("chrome-extension://").and_then(|r| r.split_once('/')).filter(|r| valid(r.0)) else { return false };
    let path = path.split(['?', '#']).next().unwrap_or("");
    let m = json(&folder(dir, id).join("manifest.json")).unwrap_or_default();
    let any = |v: &Value, f: &dyn Fn(&str) -> bool| v.as_array().into_iter().flatten().filter_map(|x| x.as_str()).any(f);
    m["web_accessible_resources"].as_array().into_iter().flatten().any(|o| any(&o["resources"], &|p| fits(p, path)) && any(&o["matches"], &|p| matches(p, from)))
}

/// Read the manifest of an unpacked extension.
pub fn read(dir: &Path) -> Result<Info, String> {
    let m = json(&dir.join("manifest.json")).ok_or_else(|| tr("Paket ekstensinya rusak.").to_string())?;
    if m.get("theme").is_some() || m.get("app").is_some() {
        return Err(tr("Ini tema atau aplikasi Chrome, bukan ekstensi.").into());
    }
    if m["manifest_version"].as_u64() != Some(3) {
        return Err(tr("Ekstensi ini memakai format lama (Manifest V2) yang sudah tidak didukung mesin Chromium.").into());
    }
    let list = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(String::from).collect() };
    let mut wants = list(&m["permissions"]);
    wants.extend(list(&m["host_permissions"]));
    wants.extend(m["content_scripts"].as_array().into_iter().flatten().flat_map(|c| list(&c["matches"])));
    wants.sort();
    wants.dedup();
    let icon = m["icons"].as_object().and_then(|o| {
        let mut all: Vec<(i32, &Value)> = o.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v))).collect();
        all.sort_by_key(|(n, _)| if *n >= 48 { *n } else { 10_000 - n });
        let p = page(all.first()?.1);
        (!p.is_empty()).then(|| dir.join(p))
    });
    let options = page(&m["options_ui"]["page"]);
    let popup = page(&m["action"]["default_popup"]);
    let newtab = page(&m["chrome_url_overrides"]["newtab"]);
    let mut access = access(&wants);
    if !newtab.is_empty() {
        access.push(tr("Mengganti halaman tab baru").into());
    }
    Ok(Info {
        name: text(dir, &m, m["name"].as_str().unwrap_or("?")),
        version: m["version"].as_str().unwrap_or("0").into(),
        about: text(dir, &m, m["description"].as_str().unwrap_or("")),
        click: popup.is_empty() && m["action"].is_object() && m["background"]["service_worker"].is_string(),
        popup,
        options: if options.is_empty() { page(&m["options_page"]) } else { options },
        icon,
        newtab,
        access,
        worlds: if wants.iter().any(|w| w == "userScripts") { names(dir, &m) } else { Vec::new() },
        wants,
    })
}

fn address(id: &str, version: &str, response: &str) -> String {
    #[cfg(windows)]
    let engine = crate::engine::version().split(' ').next().unwrap_or("120.0.0.0");
    #[cfg(not(windows))]
    let engine = crate::engine::CHROME;
    format!(
        "https://clients2.google.com/service/update2/crx?response={response}&os=win&arch=x64&os_arch=x86_64&prod=chromiumcrx\
         &prodchannel=&prodversion={engine}&lang={}&acceptformat=crx3&x=id%3D{id}{version}%26uc",
        crate::lang::code()
    )
}

/// The extension id from the CRX3 header (signed_header_data → crx_id), for any `.crx` file.
fn header_id(raw: &[u8]) -> Option<String> {
    let num = |at: usize| Some(u32::from_le_bytes(raw.get(at..at + 4)?.try_into().ok()?) as usize);
    if !raw.starts_with(b"Cr24") || num(4)? != 3 {
        return None;
    }
    let head = raw.get(12..num(8)?.checked_add(12)?)?;
    let signed = fields(head)?.into_iter().find(|f| f.0 == 10000)?.1;
    let cid = fields(signed)?.into_iter().find(|f| f.0 == 1)?.1;
    (cid.len() == 16).then(|| cid.iter().flat_map(|b| [b >> 4, b & 15]).map(|n| (b'a' + n) as char).collect())
}

/// Prepare an extension from a `.crx` file chosen by the user (not from the store). The id is taken from the
/// package header, then its key is matched and the package is unpacked.
pub fn open_file(dir: &Path, file: &Path) -> Result<(String, Info), String> {
    let bad = || tr("Paket ekstensinya rusak.").to_string();
    // The size is checked first so that a giant file is not loaded into memory.
    if std::fs::metadata(file).map_err(|e| e.to_string())?.len() > MAX as u64 {
        return Err(bad());
    }
    let raw = std::fs::read(file).map_err(|e| e.to_string())?;
    let id = header_id(&raw).ok_or_else(bad)?;
    let (key, zip) = checked(&raw, &id).ok_or_else(bad)?;
    let (info, _) = unpack(dir, &id, key, zip, true, |_| None)?;
    Ok((id, info))
}

/// Record of a developer extension's source folder. It lives outside the extension folder, so that the package
/// content cannot forge it.
fn origin(dir: &Path, id: &str) -> PathBuf {
    dir.join("ekstensi").join(format!("{id}.asal"))
}

/// The source folder, when this extension was loaded from a folder.
pub fn source(dir: &Path, id: &str) -> Option<PathBuf> {
    std::fs::read_to_string(origin(dir, id)).ok().filter(|s| !s.is_empty()).map(PathBuf::from)
}

pub fn forget(dir: &Path, id: &str) {
    let _ = std::fs::remove_file(origin(dir, id));
}

/// Copy an extension folder. Links are skipped, and its size is limited like an ordinary package.
fn copy(from: &Path, to: &Path, depth: u32, left: &mut u64) -> Result<(), String> {
    let e = |e: std::io::Error| e.to_string();
    let big = || tr("Folder ekstensinya terlalu besar.").to_string();
    if depth > 24 {
        return Err(big());
    }
    std::fs::create_dir_all(to).map_err(e)?;
    for f in std::fs::read_dir(from).map_err(e)? {
        let f = f.map_err(e)?;
        let (kind, name) = (f.file_type().map_err(e)?, f.file_name());
        if kind.is_symlink() || name == ".git" || depth == 0 && name == "_metadata" {
            continue;
        }
        if kind.is_dir() {
            copy(&f.path(), &to.join(name), depth + 1, left)?;
        } else {
            *left = left.checked_sub(f.metadata().map_err(e)?.len() + 1).ok_or_else(big)?;
            std::fs::write(to.join(name), std::fs::read(f.path()).map_err(e)?).map_err(e)?;
        }
    }
    Ok(())
}

/// Load an extension under development from a folder. Gennium works with a copy, so the developer's files are never
/// changed. `have`: ids that are already installed.
pub fn open_folder(dir: &Path, from: &Path, have: &[String]) -> Result<(String, Info), String> {
    let m = json(&from.join("manifest.json")).ok_or_else(|| tr("Folder ini tidak berisi manifest.json yang bisa dibaca.").to_string())?;
    // Without a key of its own, the id is derived from the folder's location so that it is always the same.
    let key = m["key"].as_str().and_then(unb64).unwrap_or_else(|| sha256(from.to_string_lossy().to_lowercase().as_bytes()).to_vec());
    let id = id_of(&key);
    if have.contains(&id) {
        return Err(tr("Ekstensi ini sudah terpasang.").into());
    }
    let info = take(dir, &id, from, &key)?;
    std::fs::write(origin(dir, &id), from.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
    Ok((id, info))
}

/// Prepare the developer folder again.
pub fn reload(dir: &Path, id: &str) -> Result<(), String> {
    let from = source(dir, id).ok_or_else(|| tr("Paket ekstensinya rusak.").to_string())?;
    let key = json(&folder(dir, id).join("manifest.json")).and_then(|m| unb64(m["key"].as_str()?)).ok_or_else(|| tr("Paket ekstensinya rusak.").to_string())?;
    take(dir, id, &from, &key).map(|_| ())
}

fn take(dir: &Path, id: &str, from: &Path, key: &[u8]) -> Result<Info, String> {
    // The data folder must not be copied into itself.
    let full = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.into());
    if full(dir).starts_with(full(from)) {
        return Err(tr("Folder ekstensinya terlalu besar.").into());
    }
    prepare(dir, id, |new| copy(from, new, 0, &mut (MAX as u64)).and_then(|_| settle(new, key, true)), |_| None).map(|r| r.0)
}

/// Tab API adapter for extensions. WebView2 does not inject scripts into extension pages, so `adapt` puts it into
/// the extension's own files.
#[cfg(windows)]
fn shim(dir: &Path) -> String {
    let all = include_str!("../assets/ekstensi.js").replace("__TANDA__", &mark(dir));
    if for_idm(dir) { all + include_str!("../assets/idm.js") } else { all }
}

/// The extension of Internet Download Manager, in the shops of Chrome and of Edge.
#[cfg(windows)]
pub const IDM: [&str; 2] = ["ngpampappnmepgilojfohadhhmbhlaek", "llbjbkhnmlidjebalopleeepgdfgcpec"];
#[cfg(windows)]
fn for_idm(dir: &Path) -> bool {
    dir.file_name().is_some_and(|n| IDM.iter().any(|id| n == *id))
}

/// The secret with which the extension in the folder `dir` marks the tabs it opens; see `sign` in `assets/ekstensi.js`.
/// The same for the installed folder and the one prepared next to it.
#[cfg(any(windows, test))]
fn mark(dir: &Path) -> String {
    let file = dir.with_extension("tanda");
    let old = std::fs::read_to_string(&file).unwrap_or_default();
    if old.len() > 40 {
        return old;
    }
    // Without a secret nothing is marked, and the tab only opens when the extension offers its page to everyone.
    let new = crate::web::random().map(|r| format!("gennium-{r}")).unwrap_or_default();
    if std::fs::write(&file, &new).is_ok() { new } else { String::new() }
}

/// The address without the mark, when the extension itself opened it.
#[cfg(any(windows, test))]
pub fn unmarked<'a>(dir: &Path, url: &'a str) -> Option<&'a str> {
    let id = url.strip_prefix("chrome-extension://")?.split('/').next().filter(|i| valid(i))?;
    let mark = std::fs::read_to_string(folder(dir, id).with_extension("tanda")).ok().filter(|m| m.len() > 40)?;
    let u = url.strip_suffix(&mark)?;
    Some(u.strip_suffix('#').unwrap_or(u))
}
/// WebKit has real tabs, popups, and clicks for extensions, but not every function of Chrome.
#[cfg(not(windows))]
fn shim(dir: &Path) -> String {
    include_str!("../mac/ekstensi.js").replace("__CHROME__", crate::engine::CHROME).replace("__ADMIN__", admin(dir, crate::engine::ADBLOCK.get()))
}

/// uBlock Origin Lite, which comes with Gennium on macOS.
#[cfg(not(windows))]
pub const UBLOCK: &str = "ddkjiahejlhfcafbddmgiahcphecmpfh";

/// While Gennium blocks ads itself, uBlock does not have to hold the same two lists a second time. Its other lists stay.
#[cfg(not(windows))]
fn admin(dir: &Path, own: bool) -> &'static str {
    let ublock = dir.file_stem().is_some_and(|n| n == UBLOCK);
    if ublock && own { r#"{"rulesets":["-easylist","-easyprivacy"]}"# } else { "{}" }
}

/// Renew the adapter in the folder of an extension. True when it changed, so that the extension has to be loaded again.
#[cfg(not(windows))]
pub fn tune(dir: &Path) -> bool {
    let read = || std::fs::read(dir.join("gennium-ekstensi.js")).ok();
    let old = read();
    adapt(dir, true).is_ok() && old != read()
}
const WORKER: &str = "gennium-latar.js";
const TAG: &str = "<script src=\"/gennium-ekstensi.js\"></script>";

/// Write only when the content changed; true when it did.
fn put(file: &Path, text: &[u8]) -> std::io::Result<bool> {
    if std::fs::read(file).is_ok_and(|b| b == text) {
        return Ok(false);
    }
    std::fs::write(file, text)?;
    Ok(true)
}

/// Where the page lies in the window, for the extension in the folder `dir`; see `assets/idm.js`.
#[cfg(windows)]
pub fn tell(dir: &Path, place: &str) {
    let _ = put(&dir.join("gennium-jendela.json"), place.as_bytes());
}

/// The page with the adapter as its first script. None when nothing needs changing.
fn tagged(html: &[u8]) -> Option<Vec<u8>> {
    let low = html.to_ascii_lowercase();
    let find = |w: &str, from: usize| low[from..].windows(w.len()).position(|x| x == w.as_bytes()).map(|n| n + from);
    let script = find("<script", 0)?;
    if find("/gennium-ekstensi.js", 0).is_some() {
        return None;
    }
    let mut from = 0;
    let head = loop {
        let Some(at) = find("<head", from) else { break None };
        if low.get(at + 5).is_some_and(|c| *c == b'>' || c.is_ascii_whitespace()) {
            break find(">", at).map(|n| n + 1);
        }
        from = at + 5; // <header>
    };
    let at = head.filter(|h| *h <= script).unwrap_or(script);
    Some([&html[..at], TAG.as_bytes(), &html[at..]].concat())
}

fn pages(dir: &Path, depth: u8, changed: &mut bool) -> std::io::Result<()> {
    for f in std::fs::read_dir(dir)?.flatten() {
        let (p, kind) = (f.path(), f.file_type()?);
        if kind.is_dir() && depth < 12 {
            pages(&p, depth + 1, changed)?;
        } else if kind.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm")) {
            if let Some(new) = tagged(&std::fs::read(&p)?) {
                *changed |= put(&p, &new)?;
            }
        }
    }
    Ok(())
}

/// A slightly higher version: the web engine only re-reads a service worker when its version changes.
fn bump(v: &str) -> String {
    let mut n: Vec<u32> = v.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    let full = n.len() >= 4;
    match n.last_mut() {
        Some(l) if full => *l = if *l < 65535 { *l + 1 } else { 0 },
        _ => n.push(1),
    }
    n.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(".")
}

/// Raise the version slightly, so that a web engine started later does not use the old service worker.
pub fn nudge(dir: &Path) {
    let file = dir.join("manifest.json");
    if let Some(mut m) = json(&file) {
        m["version"] = bump(m["version"].as_str().unwrap_or("0")).into();
        let _ = std::fs::write(file, m.to_string());
    }
}

/// Install Gennium's adapter in the extension folder. Safe to run repeatedly.
/// `known`: the web engine has loaded this extension before.
pub fn adapt(dir: &Path, known: bool) -> std::io::Result<()> {
    let file = dir.join("manifest.json");
    let Some(mut m) = json(&file) else { return Ok(()) };
    let mut changed = put(&dir.join("gennium-ekstensi.js"), shim(dir).as_bytes())?;
    #[cfg(windows)]
    if for_idm(dir) {
        changed |= put(&dir.join("gennium-lihat.js"), include_bytes!("../assets/lihat.js"))?;
    }
    // The rest stands in for things WebView2 lacks and WebKit has.
    let windows = cfg!(windows) || cfg!(test);
    if windows {
        changed |= put(&dir.join("gennium-klik.html"), format!("<!doctype html><title>Gennium</title>{TAG}").as_bytes())?;
    }
    if windows && m["permissions"].as_array().is_some_and(|l| l.iter().any(|x| x == "userScripts")) {
        changed |= put(&dir.join("gennium-skrip.js"), include_bytes!("../assets/skrip.js"))?;
        changed |= put(&dir.join("gennium-kode.js"), include_bytes!("../assets/kode.js"))?;
    }
    pages(dir, 0, &mut changed)?;
    let own = page(&m["background"]["service_worker"]);
    let (base, name) = own.rsplit_once('/').map_or(("", own.as_str()), |(b, n)| (b, n));
    if !own.is_empty() && name != WORKER {
        // The wrapper goes in the same folder, so that relative addresses in the extension's code do not change.
        let url = Value::from(format!("./{}", name.replace('%', "%25").replace('#', "%23").replace('?', "%3F")));
        let code = if m["background"]["type"] == "module" {
            format!("import \"/gennium-ekstensi.js\";\nimport {url};\n")
        } else {
            format!("importScripts(\"/gennium-ekstensi.js\", {url});\n")
        };
        put(&dir.join(base).join(WORKER), code.as_bytes())?;
        m["background"]["service_worker"] = if base.is_empty() { WORKER.into() } else { format!("{base}/{WORKER}").into() };
        changed = true;
    }
    if changed {
        if known {
            m["version"] = bump(m["version"].as_str().unwrap_or("0")).into();
        }
        put(&file, m.to_string().as_bytes())?;
    }
    Ok(())
}

/// The `activeTab` permission only takes effect after a click on the browser's native button, which WebView2 does
/// not have. It is replaced by ordinary site access, which is also shown in the question before installing. Site
/// access that is only requested at run time (`optional_host_permissions`) is moved here too, because WebView2 has
/// no dialog for granting it later.
fn widen(m: &mut Value) {
    let later: Vec<Value> = m["optional_host_permissions"].as_array().cloned().unwrap_or_default();
    if !later.is_empty() {
        if !m["host_permissions"].is_array() {
            m["host_permissions"] = serde_json::json!([]);
        }
        if let Some(l) = m["host_permissions"].as_array_mut() {
            for h in later {
                if !l.contains(&h) {
                    l.push(h);
                }
            }
        }
    }
    let has = |m: &Value, k: &str, w: &str| m[k].as_array().is_some_and(|l| l.iter().any(|x| x == w));
    if has(m, "permissions", "activeTab") && has(m, "permissions", "scripting") && !has(m, "host_permissions", "<all_urls>") {
        match m["host_permissions"].as_array_mut() {
            Some(l) => l.push("<all_urls>".into()),
            None => m["host_permissions"] = serde_json::json!(["<all_urls>"]),
        }
    }
}

/// The additional site access was already approved when this extension was installed.
fn agreed(m: &Value) -> bool {
    let list = |k: &str| m[k].as_array().cloned().unwrap_or_default();
    let (later, now) = (list("optional_host_permissions"), list("host_permissions"));
    !later.is_empty() && later.iter().all(|h| now.contains(h))
}

/// Permission `w` is already covered by the permissions held now.
fn covered(have: &[String], w: &String) -> bool {
    have.contains(w) || w.contains("://") && have.iter().any(|h| h == "<all_urls>")
}

/// Download an extension and prepare it. It is not installed in the engine yet. The download comes over HTTPS from
/// Google, and the package must be signed by the owner of `id`.
pub fn fetch(dir: &Path, id: &str) -> Result<Info, String> {
    get(dir, id, true, |_| None).map(|r| r.0)
}

fn get(dir: &Path, id: &str, wide: bool, stop: impl FnOnce(&Info) -> Option<Held>) -> Result<(Info, Option<Held>), String> {
    let bad = || tr("Paket ekstensinya rusak.").to_string();
    if !valid(id) {
        return Err(bad());
    }
    let raw = download(id)?;
    let (key, zip) = checked(&raw, id).ok_or_else(bad)?;
    unpack(dir, id, key, zip, wide, stop)
}

fn download(id: &str) -> Result<Vec<u8>, String> {
    http_max("GET", &address(id, "%26installsource%3Dondemand", "redirect"), "", &[], MAX).map_err(|e| match e.as_str() {
        "HTTP 204" | "HTTP 404" => tr("Chrome Web Store tidak menyediakan ekstensi ini untuk Gennium.").into(),
        _ => e,
    })
}

/// The folder of an extension while it is being written, and once it is ready to be installed.
fn part(dir: &Path, id: &str) -> PathBuf {
    dir.join("ekstensi").join(format!("{id}.buka"))
}
fn ready(dir: &Path, id: &str) -> PathBuf {
    dir.join("ekstensi").join(format!("{id}.baru"))
}

/// Let `fill` write an extension, and make it ready unless `stop` has a reason against it. Whatever is ready is installed
/// the next time Gennium opens, so half of an extension, or one with a reason against it, must never have that name.
fn prepare(dir: &Path, id: &str, fill: impl FnOnce(&Path) -> Result<Info, String>, stop: impl FnOnce(&Info) -> Option<Held>) -> Result<(Info, Option<Held>), String> {
    // One at a time: the daily search and the user may want the same one.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock();
    let e = |e: std::io::Error| e.to_string();
    let empty = |p: &Path| if p.exists() { std::fs::remove_dir_all(p).map_err(e) } else { Ok(()) };
    let (part, ready) = (part(dir, id), ready(dir, id));
    empty(&part)?;
    std::fs::create_dir_all(&part).map_err(e)?;
    let out = fill(&part).and_then(|i| match stop(&i) {
        Some(h) => Ok((i, Some(h))),
        None => {
            empty(&ready)?;
            // On Windows a virus scanner may still be reading the files.
            let mut tries = 0;
            while let Err(x) = std::fs::rename(&part, &ready) {
                tries += 1;
                if tries == 20 {
                    return Err(e(x));
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Ok((read(&ready)?, None)) // its icon is in the folder with the new name
        }
    });
    let _ = empty(&part);
    out
}

/// Adapt the content of a freshly written folder, then read its manifest.
fn settle(new: &Path, key: &[u8], wide: bool) -> Result<Info, String> {
    let e = |e: std::io::Error| e.to_string();
    read(new)?;
    // With its original key, the extension id is the same as in Chrome.
    let file = new.join("manifest.json");
    let mut m = json(&file).unwrap_or_default();
    m["key"] = b64(key).into();
    if let Some(o) = m.as_object_mut() {
        o.remove("update_url");
    }
    if wide {
        widen(&mut m);
    }
    std::fs::write(&file, m.to_string()).map_err(e)?;
    adapt(new, false).map_err(e)?;
    read(new)
}

fn unpack(dir: &Path, id: &str, key: &[u8], zip: &[u8], wide: bool, stop: impl FnOnce(&Info) -> Option<Held>) -> Result<(Info, Option<Held>), String> {
    let e = |e: std::io::Error| e.to_string();
    let open = |new: &Path| {
        let file = new.join("paket.zip");
        std::fs::write(&file, zip).map_err(e)?;
        let quiet = std::process::Stdio::null;
        let mut run = crate::blocker::tar().arg("-xf").arg(&file).arg("-C").arg(new).stdout(quiet()).stderr(quiet()).spawn().map_err(e)?;
        let whole = loop {
            let end = run.try_wait().map_err(e)?;
            if weigh(new).is_none_or(|n| n > MAX_OPEN) {
                let _ = (run.kill(), run.wait());
                break false;
            }
            match end {
                Some(s) => break s.success(),
                None => std::thread::sleep(std::time::Duration::from_millis(40)),
            }
        };
        std::fs::remove_file(&file).map_err(e)?;
        if !whole {
            return Err(tr("Paket ekstensinya rusak.").to_string());
        }
        // The engine does not accept the store's signature folder in extensions loaded from a folder.
        let _ = std::fs::remove_dir_all(new.join("_metadata"));
        settle(new, key, wide)
    };
    let out = prepare(dir, id, open, stop)?;
    if out.1.is_none() {
        forget(dir, id); // from a package, no longer from a developer folder
    }
    Ok(out)
}

/// Install a prepared folder. The old folder is only deleted once its replacement is in place.
pub fn swap(dir: &Path, id: &str) -> std::io::Result<()> {
    let (now, new, old) = (folder(dir, id), ready(dir, id), dir.join("ekstensi").join(format!("{id}.lama")));
    if new.join("manifest.json").is_file() {
        if now.exists() {
            if old.exists() {
                std::fs::remove_dir_all(&old)?;
            }
            std::fs::rename(&now, &old)?;
        }
        if let Err(e) = std::fs::rename(&new, &now) {
            let _ = std::fs::rename(&old, &now);
            return Err(e);
        }
    }
    let _ = std::fs::remove_dir_all(old);
    Ok(())
}

pub fn discard(dir: &Path, id: &str) {
    let _ = std::fs::remove_dir_all(ready(dir, id));
}

/// When Gennium opens: clear away what was left half written, and what was ready but never installed, because the user said
/// no. `have`: the installed ones, whose new versions stay.
pub fn sweep(dir: &Path, have: &[&str]) {
    for f in std::fs::read_dir(dir.join("ekstensi")).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        if name.ends_with(".buka") || name.strip_suffix(".baru").is_some_and(|id| !have.contains(&id)) {
            let _ = std::fs::remove_dir_all(f.path());
        }
    }
}

/// Install the new version that is ready. True when there was one.
pub fn renew(dir: &Path, id: &str) -> bool {
    let new = ready(dir, id).join("manifest.json").is_file();
    swap(dir, id).is_ok() && new
}

/// Google's answer about new versions: the version and the SHA-256 of its package, or an empty version when there is none.
/// None when the answer says neither.
fn offered(xml: &str) -> Option<(&str, &str)> {
    let t = &xml[xml.find("<updatecheck")?..];
    let t = &t[..t.find('>')?];
    let says = |n: &str| t.split(&format!(" {n}=\"")).nth(1).and_then(|v| v.split('"').next()).unwrap_or("");
    match says("status") {
        "noupdate" => Some(("", "")),
        "ok" if !says("version").is_empty() => Some((says("version"), says("hash_sha256"))),
        _ => None,
    }
}

/// Extensions from old Gennium versions have not been approved for the access that replaces `activeTab`.
fn wide(dir: &Path, id: &str, now: &Info) -> bool {
    now.wants.iter().any(|w| w == "<all_urls>") || json(&folder(dir, id).join("manifest.json")).is_some_and(|m| agreed(&m))
}

/// Look for a new version of an extension and prepare it, for the next time Gennium opens. It waits first, unless `tried`
/// says that this very package was tried for the catalog. A package that is not genuine is refused, and a version that asks
/// for additional permissions waits until the user agrees. The answer says why a version stays out; None when none does.
pub fn refresh(dir: &Path, id: &str, now: &Info, wait: Option<&Wait>, tried: impl Fn(&str) -> bool) -> Result<Option<Held>, String> {
    let ask = || http_max("GET", &address(id, &format!("%26v%3D{}", now.version), "updatecheck"), "", &[], 1_000_000);
    look(dir, id, now, wait, tried, crate::store::now(), ask, || download(id))
}

#[allow(clippy::too_many_arguments)]
fn look(dir: &Path, id: &str, now: &Info, wait: Option<&Wait>, tried: impl Fn(&str) -> bool, clock: u64, ask: impl Fn() -> Result<Vec<u8>, String>, load: impl Fn() -> Result<Vec<u8>, String>) -> Result<Option<Held>, String> {
    let xml = ask()?;
    let xml = String::from_utf8_lossy(&xml);
    let (version, sum) = offered(&xml).ok_or_else(String::new)?;
    if version.is_empty() {
        // A version that is ready but no longer in the store was taken back.
        discard(dir, id);
        return Ok(None);
    }
    let prepared = read(&ready(dir, id)).ok().map(|i| i.version);
    if version == now.version || prepared.as_deref() == Some(version) {
        return Ok(None);
    }
    // What is installed or ready has had its time; a version after it starts anew.
    let wait = Wait::on(version, clock, wait.filter(|w| prepared.is_none() && w.version != now.version));
    if clock < wait.end() && !tried(sum) {
        return Ok(Some(Held::New(wait)));
    }
    let raw = load()?;
    let Some((key, zip)) = checked(&raw, id) else { return Ok(Some(Held::Bad(version.into()))) };
    // Another package may have come out since the question.
    let found: String = sha256(&raw).iter().map(|b| format!("{b:02x}")).collect();
    if clock < wait.end() && !tried(&found) {
        return Ok(Some(Held::New(wait)));
    }
    unpack(dir, id, key, zip, wide(dir, id, now), |new| agree(new, now, version, &[], clock)).map(|r| r.1)
}

/// Prepare `version` because the user asked for it, and agreed to `more` permissions than it has `now`. When it is another
/// version by the time it arrives, or it asks for yet others, the user is asked again.
pub fn accept(dir: &Path, id: &str, now: &Info, version: &str, more: &[String]) -> Result<Option<Held>, String> {
    get(dir, id, wide(dir, id, now), |new| agree(new, now, version, more, crate::store::now())).map(|r| r.1)
}

fn agree(new: &Info, now: &Info, version: &str, more: &[String], clock: u64) -> Option<Held> {
    let other = (new.version != version).then(|| Held::New(Wait::on(&new.version, clock, None)));
    other.or_else(|| new.beyond(&[&now.wants, more].concat()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alamat_toko() {
        let id = "ddkjiahejlhfcafbddmgiahcphecmpfh";
        assert_eq!(store_id(&format!("https://chromewebstore.google.com/detail/ublock-origin-lite/{id}?hl=en")), Some(id));
        assert_eq!(store_id(&format!("https://chromewebstore.google.com/detail/{id}")), Some(id));
        assert_eq!(store_id(&format!("https://chromewebstore.google.com/u/0/detail/ublock-origin-lite/{id}")), Some(id));
        assert_eq!(store_id(&format!("https://chrome.google.com/webstore/detail/ublock-origin-lite/{id}")), Some(id));
        assert_eq!(store_id("https://chromewebstore.google.com/category/extensions"), None);
        assert_eq!(store_id(&format!("https://palsu.com/detail/x/{id}")), None);
    }

    #[test]
    fn paket_crx() {
        let key = b"kunci-publik";
        let id: String = sha256(key)[..16].iter().flat_map(|b| [b >> 4, b & 15]).map(|n| (b'a' + n) as char).collect();
        let mut proof = vec![0x0a, key.len() as u8];
        proof.extend(key);
        let mut head = vec![0x12, proof.len() as u8];
        head.extend(&proof);
        let mut raw = b"Cr24\x03\0\0\0".to_vec();
        raw.extend((head.len() as u32).to_le_bytes());
        raw.extend(&head);
        raw.extend(b"PK isi");
        assert_eq!(split(&raw, &id), Some((&key[..], &b"PK isi"[..])));
        assert_eq!(split(&raw, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"), None);
        for n in 0..raw.len() - 6 {
            assert_eq!(split(&raw[..n], &id), None);
        }
        assert_eq!((b64(b"abcd"), b64(b"abc")), ("YWJjZA==".into(), "YWJj".into()));
    }

    /// A real package passes, and no longer does once anything in it is changed.
    #[test]
    fn tanda_tangan() {
        const ID: &str = "ddkjiahejlhfcafbddmgiahcphecmpfh";
        let raw = include_bytes!("../mac/ekstensi/ublock-origin-lite.crx");
        assert!(checked(raw, ID).is_some());
        assert!(checked(raw, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").is_none());
        let head = 12 + u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize;
        // In the signatures with RSA and on the curve, in the middle of the archive, and in its last byte.
        for at in [400, 1000, head - 30, head + (raw.len() - head) / 2, raw.len() - 1] {
            let mut b = raw.to_vec();
            b[at] ^= 1;
            assert!(checked(&b, ID).is_none(), "{at}");
        }
        assert!(checked(&[&raw[..], b"x"].concat(), ID).is_none());
        // The known key without any signature.
        let about = fields(&raw[12..head]).unwrap();
        let field = |n: u64, b: &[u8]| {
            let num = |mut v: u64| {
                let mut o = vec![];
                while v > 127 {
                    o.push(v as u8 | 128);
                    v >>= 7;
                }
                o.push(v as u8);
                o
            };
            [num(n << 3 | 2), num(b.len() as u64), b.to_vec()].concat()
        };
        let key = about.iter().find_map(|(n, p)| Some(fields(p)?.into_iter().find(|f| *n < 4 && f.0 == 1 && id_of(f.1) == ID)?.1)).unwrap();
        let own = about.iter().find(|f| f.0 == 10000).unwrap().1;
        for proof in [field(1, key), [field(1, key), field(2, b"")].concat(), [field(1, key), field(2, &[0; 256])].concat()] {
            let h = [field(2, &proof), field(10000, own)].concat();
            let b = [&raw[..8], &(h.len() as u32).to_le_bytes(), &h, &raw[head..]].concat();
            assert!(split(&b, ID).is_some() && checked(&b, ID).is_none());
        }
    }

    #[test]
    fn tanda_tangan_kurva() {
        let mut want = [0; 64];
        (want[31], want[32], want[63]) = (7, 0x80, 9);
        let s = [&[0x30, 38, 2, 1, 7, 2, 33, 0, 0x80][..], &[0; 30], &[9]].concat();
        assert_eq!(two_numbers(&s), Some(want));
        for bad in [&[][..], &[0x30], &[0x30, 0x80], &[0x30, 3, 2, 1, 7], &[0x31, 6, 2, 1, 7, 2, 1, 7], &[0x30, 6, 2, 1, 7, 2, 1, 7, 0], &[0x30, 7, 2, 1, 7, 2, 1, 7, 0], &[0x30, 6, 2, 9, 7, 2, 1, 7]] {
            assert_eq!(two_numbers(bad), None, "{bad:?}");
        }
        assert_eq!(two_numbers(&[&[0x30, 38, 2, 33][..], &[1; 33], &[2, 1, 1]].concat()), None);
    }

    #[cfg(not(windows))]
    #[test]
    fn daftar_iklan_sekali_saja() {
        let at = |n: &str| admin(&Path::new("/data/ekstensi").join(n), true).contains("-easylist");
        assert!(at(UBLOCK) && at(&format!("{UBLOCK}.baru")) && !at("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
        assert_eq!(admin(&Path::new("/data/ekstensi").join(UBLOCK), false), "{}");
        assert!(serde_json::from_str::<Value>(admin(Path::new(UBLOCK), true)).is_ok());
    }

    #[cfg(not(windows))]
    #[test]
    fn isi_folder() {
        let dir = std::env::temp_dir().join(format!("gennium-timbang-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("a/b")).unwrap();
        std::fs::write(dir.join("a/b/c"), "12345").unwrap();
        std::fs::write(dir.join("d"), "123").unwrap();
        assert_eq!(weigh(&dir), Some(8));
        std::os::unix::fs::symlink("/etc/hosts", dir.join("a/b/tautan")).unwrap();
        assert_eq!(weigh(&dir), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn dari_folder() {
        for t in [&b"a"[..], b"ab", b"abc", b"\xff\x00\xfe\x3f"] {
            assert_eq!(unb64(&b64(t)).as_deref(), Some(t));
        }
        assert_eq!((unb64("a*b"), unb64("")), (None, None));
        let base = std::env::temp_dir().join(format!("gennium-folder-{}", std::process::id()));
        let (from, dir) = (base.join("kode"), base.join("data"));
        std::fs::create_dir_all(from.join(".git")).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        assert!(open_folder(&dir, &from, &[]).is_err());
        let raw = r#"{"manifest_version":3,"name":"Uji","version":"1.0","update_url":"https://a"}"#;
        std::fs::write(from.join("manifest.json"), raw).unwrap();
        let (id, info) = open_folder(&dir, &from, &[]).unwrap();
        assert!(valid(&id) && info.name == "Uji");
        assert_eq!(source(&dir, &id), Some(from.clone()));
        assert_eq!(std::fs::read_to_string(from.join("manifest.json")).unwrap(), raw); // the original is untouched
        assert!(!dir.join("ekstensi").join(format!("{id}.baru/.git")).exists());
        assert!(open_folder(&dir, &from, std::slice::from_ref(&id)).is_err());
        swap(&dir, &id).unwrap();
        std::fs::write(from.join("manifest.json"), raw.replace("Uji", "Baru")).unwrap();
        reload(&dir, &id).unwrap();
        swap(&dir, &id).unwrap();
        assert_eq!(read(&folder(&dir, &id)).unwrap().name, "Baru");
        assert!(open_folder(&dir, &base, &[]).is_err() && reload(&dir, "tidakada").is_err());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn pola_berkas() {
        for (p, f) in [("/a.html", "a.html"), ("*", "x/y.js"), ("img/*", "img/a.png"), ("*.js", "x/y.js"), ("a*b*c", "a1b2c"), ("/web/*.html", "web/x.html")] {
            assert!(fits(p, f), "{p} {f}");
        }
        for (p, f) in [("/a.html", "dashboard.html"), ("a.html", "a.html2"), ("img/*", "js/a.png"), ("*.js", "x.json"), ("a*b*c", "a1c2b"), ("", "a.html")] {
            assert!(!fits(p, f), "{p} {f}");
        }
    }

    #[test]
    fn tab_ekstensi_sendiri() {
        let (dir, id) = (std::env::temp_dir().join(format!("gennium-tanda-{}", std::process::id())), "ddkjiahejlhfcafbddmgiahcphecmpfh");
        let own = folder(&dir, id);
        std::fs::create_dir_all(&own).unwrap();
        let u = format!("chrome-extension://{id}/a.html");
        assert!(unmarked(&dir, &u).is_none());
        let m = mark(&own);
        assert!(m.len() > 40 && m == mark(&own) && m == mark(&dir.join("ekstensi").join(format!("{id}.baru"))));
        assert_eq!(unmarked(&dir, &format!("{u}#{m}")), Some(&u[..]));
        assert_eq!(unmarked(&dir, &format!("{u}?q#b{m}")).map(String::from), Some(format!("{u}?q#b")));
        assert!(unmarked(&dir, &u).is_none() && unmarked(&dir, &format!("{u}#gennium-")).is_none() && unmarked(&dir, &format!("https://a.test/#{m}")).is_none());
        std::fs::write(own.with_extension("tanda"), "").unwrap();
        assert!(unmarked(&dir, &u).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn halaman_yang_ditawarkan() {
        let (dir, id) = (std::env::temp_dir().join(format!("gennium-tawar-{}", std::process::id())), "ddkjiahejlhfcafbddmgiahcphecmpfh");
        std::fs::create_dir_all(folder(&dir, id)).unwrap();
        let m = r#"{"web_accessible_resources":[{"resources":["/strict.html","img/*"],"matches":["https://*.a.test/*"]},{"resources":["umum.html"],"matches":["<all_urls>"]},{"resources":["lain.html"],"extension_ids":["*"]}]}"#;
        std::fs::write(folder(&dir, id).join("manifest.json"), m).unwrap();
        let may = |page: &str, from: &str| offers(&dir, &format!("chrome-extension://{id}/{page}"), from);
        assert!(may("strict.html?u=1", "https://a.test/x") && may("img/a.png", "https://b.a.test/") && may("umum.html#x", "http://c.test/"));
        assert!(!may("strict.html", "http://a.test/") && !may("strict.html", "https://xa.test/") && !may("strict.html", "https://a.test.evil/"));
        assert!(!may("dashboard.html", "https://a.test/") && !may("lain.html", "https://a.test/") && !may("umum.html", "file:///a") && !may("", "https://a.test/"));
        assert!(!offers(&dir, "chrome-extension://../umum.html", "https://a.test/") && !offers(&dir, "https://a.test/umum.html", "https://a.test/"));
        assert!(matches("*://b.test:8080/x", "http://b.test:8080/") && !matches("ftp://*/*", "https://a.test/") && !matches("", "https://a.test/"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn izin_dan_versi() {
        let w = |v: &[&str]| access(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>()).len();
        assert_eq!((w(&["storage"]), w(&["<all_urls>", "*://*/*", "tabs"]), w(&["https://a.com/*"])), (0, 2, 1));
        assert_eq!(offered("<app><updatecheck codebase=\"x\" hash_sha256=\"ab\" version=\"1.2\" status=\"ok\"/></app>"), Some(("1.2", "ab")));
        assert_eq!(offered("<app><updatecheck version=\"1.2\" status=\"ok\"/></app>"), Some(("1.2", "")));
        assert_eq!(offered("<app><updatecheck status=\"noupdate\"/></app>"), Some(("", "")));
        assert_eq!((offered("<app><updatecheck status=\"ok\"/></app>"), offered("<app status=\"error-unknownApplication\"/>"), offered("<html>")), (None, None, None));
        assert_eq!(page(&"../x.html".into()), "");
    }

    /// The way of a new version, with the real package of uBlock Origin Lite and a clock of our own.
    #[test]
    fn versi_baru_menunggu() {
        const ID: &str = "ddkjiahejlhfcafbddmgiahcphecmpfh";
        const DAY: u64 = 86_400;
        let raw = include_bytes!("../mac/ekstensi/ublock-origin-lite.crx");
        let hex = |b: &[u8]| sha256(b).iter().map(|b| format!("{b:02x}")).collect::<String>();
        let base = std::env::temp_dir().join(format!("gennium-tunggu-{}", std::process::id()));
        let dir = base.as_path();
        std::fs::create_dir_all(dir).unwrap();
        let file = dir.join("a.crx");
        std::fs::write(&file, raw).unwrap();
        let new = open_file(dir, &file).unwrap().1;
        discard(dir, ID);
        let old = Info { version: "1.0".into(), ..new.clone() };
        let v = new.version.as_str();
        let loads = std::cell::Cell::new(0);
        // What Google offers, what it then sends, what the catalog has tried, and the day.
        let go = |now: &Info, wait: Option<&Wait>, offer: (&str, &str), sent: &[u8], tried: &str, clock: u64| {
            let xml = format!("<updatecheck hash_sha256=\"{}\" status=\"ok\" version=\"{}\"/>", offer.1, offer.0);
            let load = || {
                loads.set(loads.get() + 1);
                Ok(sent.to_vec())
            };
            look(dir, ID, now, wait, |s| s == tried, clock, || Ok(xml.clone().into_bytes()), load).unwrap()
        };
        let waits = |h: Option<Held>| match h {
            Some(Held::New(w)) => w,
            h => panic!("{h:?}"),
        };
        let there = || (part(dir, ID).exists(), read(&ready(dir, ID)).ok().map(|i| i.version));
        let (sum, t) = (hex(raw), 1000 * DAY);

        // Three days, and not a second less. Until then nothing is downloaded.
        let w = waits(go(&old, None, (v, &sum), raw, "", t));
        assert_eq!((w.version(), w.end()), (v, t + 3 * DAY));
        assert_eq!(waits(go(&old, Some(&w), (v, &sum), raw, "", t + 2 * DAY)), w);
        assert_eq!(waits(go(&old, Some(&w), (v, &sum), raw, "", t + 3 * DAY - 1)), w);
        assert_eq!((loads.get(), there()), (0, (false, None)));
        assert!(go(&old, Some(&w), (v, &sum), raw, "", t + 3 * DAY).is_none());
        assert_eq!((loads.get(), there()), (1, (false, Some(v.into()))));
        // It is ready now: not downloaded again, and the version after it has a time of its own.
        assert!(go(&old, Some(&w), (v, &sum), raw, "", t + 4 * DAY).is_none() && loads.get() == 1);
        assert_eq!(waits(go(&old, Some(&w), ("9.1", "ab"), raw, "", t + 13 * DAY)).end(), t + 16 * DAY);
        discard(dir, ID);

        // The same when the user did not want to wait for it.
        let done = Wait { version: "1.0".into(), since: t, first: t };
        assert_eq!(waits(go(&old, Some(&done), (v, &sum), raw, "", t + 20 * DAY)).end(), t + 23 * DAY);

        // Other versions take its place: the time starts again, for two weeks at most.
        let x = waits(go(&old, Some(&w), ("9.1", "ab"), raw, "", t + 2 * DAY));
        assert_eq!((x.version(), x.end()), ("9.1", t + 5 * DAY));
        assert_eq!(waits(go(&old, Some(&x), ("9.2", "ab"), raw, "", t + 12 * DAY)).end(), t + 14 * DAY);
        // A clock that was in the future.
        assert_eq!(waits(go(&old, Some(&w), (v, &sum), raw, "", t - DAY)).end(), t + 2 * DAY);

        // The very package that was tried for the catalog comes at once, and no other under its name.
        assert!(go(&old, None, (v, &sum), raw, &sum, t).is_none());
        assert_eq!(there(), (false, Some(v.into())));
        discard(dir, ID);
        assert_eq!(waits(go(&old, None, (v, "ab"), raw, "ab", t)).version(), v);
        // After the wait yet another version arrives: that one waits.
        let late = Wait { version: "9.1".into(), since: t, first: t };
        assert_eq!(waits(go(&old, Some(&late), ("9.1", "ab"), raw, "", t + 3 * DAY)), Wait { version: v.into(), since: t + 3 * DAY, first: t + 3 * DAY });
        // Damaged, or with more permissions than the user agreed to: nothing is left that could be installed.
        let mut other = raw.to_vec();
        other[raw.len() / 2] ^= 1;
        assert!(matches!(go(&old, Some(&w), (v, &sum), &other, "", t + 3 * DAY), Some(Held::Bad(b)) if b == v));
        let less = Info { wants: vec!["storage".into()], ..old.clone() };
        assert!(matches!(go(&less, None, (v, &sum), raw, &sum, t), Some(Held::More(m, ..)) if m == v));
        assert_eq!(there(), (false, None));

        // An answer that says nothing, and no answer: what is ready stays. It goes when the store has taken it back.
        let say = |xml: &'static str| look(dir, ID, &old, None, |_| true, t, || Ok(xml.into()), || panic!());
        std::fs::create_dir_all(ready(dir, ID)).unwrap();
        assert!(say("<html>").is_err() && look(dir, ID, &old, None, |_| true, t, || Err(String::new()), || panic!()).is_err() && ready(dir, ID).exists());
        assert!(matches!(say("<updatecheck status=\"noupdate\"/>"), Ok(None)) && !ready(dir, ID).exists());

        // The user does not want to wait: only for the version and the permissions that were shown.
        assert!(agree(&new, &old, v, &[], t).is_none());
        assert!(matches!(agree(&new, &old, "9.1", &[], t), Some(Held::New(n)) if n.version() == v));
        assert!(matches!(agree(&new, &less, v, &[], t), Some(Held::More(..))) && agree(&new, &less, v, &new.wants, t).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Gennium was closed while a new version was being unpacked, or while it asked whether to install an extension.
    #[test]
    fn setengah_jadi() {
        const UNWANTED: &str = "nngceckbapebfimnlniiiahkandclblb";
        let (dir, id) = (std::env::temp_dir().join(format!("gennium-setengah-{}", std::process::id())), "ddkjiahejlhfcafbddmgiahcphecmpfh");
        let put = |p: PathBuf, v: &str| {
            std::fs::create_dir_all(&p).unwrap();
            std::fs::write(p.join("manifest.json"), format!(r#"{{"manifest_version":3,"name":"Uji","version":"{v}"}}"#)).unwrap();
        };
        let have = || read(&folder(&dir, id)).unwrap().version;
        put(folder(&dir, id), "1.0");
        put(part(&dir, id), "2.0");
        assert!(!renew(&dir, id) && have() == "1.0");
        put(ready(&dir, id), "2.0");
        put(ready(&dir, UNWANTED), "1.0");
        sweep(&dir, &[id]);
        assert!(!part(&dir, id).exists() && !ready(&dir, UNWANTED).exists() && have() == "1.0");
        assert!(renew(&dir, id) && have() == "2.0" && !renew(&dir, id));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn penyesuai() {
        let dir = std::env::temp_dir().join(format!("gennium-adapt-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("js")).unwrap();
        let manifest = |s: &str| std::fs::write(dir.join("manifest.json"), s).unwrap();
        manifest(r#"{"manifest_version":3,"version":"1.2","action":{},"background":{"service_worker":"js/a.js"},"permissions":["tabCapture"]}"#);
        std::fs::write(dir.join("js/p.html"), "<!DOCTYPE html><html><HEAD lang=x><script src=a></script>").unwrap();
        adapt(&dir, false).unwrap();
        adapt(&dir, true).unwrap(); // nothing changes the second time, not even the version
        assert_eq!(json(&dir.join("manifest.json")).unwrap()["version"], "1.2");
        assert_eq!(std::fs::read_to_string(dir.join("js/p.html")).unwrap(), format!("<!DOCTYPE html><html><HEAD lang=x>{TAG}<script src=a></script>"));
        assert_eq!(json(&dir.join("manifest.json")).unwrap()["background"]["service_worker"], "js/gennium-latar.js");
        assert_eq!(std::fs::read_to_string(dir.join("js/gennium-latar.js")).unwrap(), "importScripts(\"/gennium-ekstensi.js\", \"./a.js\");\n");
        let i = read(&dir).unwrap();
        assert!(i.click && i.captures());
        manifest(r#"{"manifest_version":3,"background":{"service_worker":"b.js","type":"module"}}"#);
        adapt(&dir, true).unwrap();
        assert_eq!(json(&dir.join("manifest.json")).unwrap()["version"], "0.1");
        assert_eq!(std::fs::read_to_string(dir.join("gennium-latar.js")).unwrap(), "import \"/gennium-ekstensi.js\";\nimport \"./b.js\";\n");
        assert!(!read(&dir).unwrap().click);
        #[cfg(windows)]
        assert!(!shim(&dir).contains("gennium-jendela.json") && IDM.iter().all(|id| shim(&dir.join(id)).contains("gennium-jendela.json")));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!((bump("1.2").as_str(), bump("1.2.3.4").as_str()), ("1.2.1", "1.2.3.5"));
        assert_eq!(tagged(b"<header></header><script>1</script>").unwrap(), format!("<header></header>{TAG}<script>1</script>").into_bytes());
        assert!(tagged(b"<p>tanpa skrip").is_none());

        let mut m = serde_json::json!({"permissions": ["activeTab", "scripting"]});
        widen(&mut m);
        widen(&mut m);
        assert_eq!(m["host_permissions"], serde_json::json!(["<all_urls>"]));
        let mut m = serde_json::json!({"permissions": ["activeTab"]});
        widen(&mut m);
        assert!(m.get("host_permissions").is_none_or(|v| v.is_null()));
        let mut m = serde_json::json!({"host_permissions": ["https://a.com/*"], "optional_host_permissions": ["https://a.com/*", "<all_urls>"]});
        assert!(!agreed(&m));
        widen(&mut m);
        widen(&mut m);
        assert_eq!(m["host_permissions"], serde_json::json!(["https://a.com/*", "<all_urls>"]));
        assert!(agreed(&m) && !agreed(&serde_json::json!({})));
        let have = ["<all_urls>".to_string()];
        let i = Info { version: "2.0".into(), wants: vec!["storage".into(), "tabs".into()], ..Default::default() };
        assert!(i.beyond(&["storage".into(), "tabs".into()]).is_none());
        assert!(matches!(i.beyond(&["storage".into()]), Some(Held::More(v, w, a)) if v == "2.0" && w == ["tabs"] && a.len() == 1));
        assert!(i.beyond(&["tabs".into()]).is_none());
        let i = Info { wants: vec!["cookies".into(), "https://a.com/*".into()], ..Default::default() };
        assert!(matches!(i.beyond(&[]), Some(Held::More(_, w, a)) if w.len() == 2 && a.len() == 2 && a[1] == "cookies"));
        assert!(covered(&have, &"file:///*".into()) && !covered(&have, &"cookies".into()) && !covered(&[], &"https://a.com/*".into()));
    }

    #[test]
    fn unduhan_crx() {
        let id = "ddkjiahejlhfcafbddmgiahcphecmpfh";
        // File name <id>_<version>.crx from the download panel (address already removed).
        assert_eq!(
            download_id("permanently-removed.invalid", &format!("C:\\Users\\a\\Downloads\\{id}_62114.crx")),
            Some(id.to_string())
        );
        // Uppercase file name from the blob redirect.
        assert_eq!(download_id("", &format!("{}_2026.crx", id.to_uppercase())), Some(id.to_string()));
        // Directly from the CRX service address.
        assert_eq!(
            download_id(&format!("https://clients2.google.com/service/update2/crx?x=id%3D{id}%26uc"), "berkas"),
            Some(id.to_string())
        );
        // Ordinary downloads are left alone.
        assert_eq!(download_id("https://contoh.com/a.zip", "a.zip"), None);
        assert_eq!(download_id("https://contoh.com/report.pdf", "report.pdf"), None);
    }

    #[test]
    fn id_dari_berkas() {
        let cid: Vec<u8> = (0u8..16).collect();
        let mut signed = vec![0x0a, 16u8]; // SignedData: field 1 (crx_id), length 16
        signed.extend(&cid);
        let mut head = vec![0x82u8, 0xf1, 0x04]; // tag field 10000, wire type 2
        head.push(signed.len() as u8);
        head.extend(&signed);
        let mut raw = b"Cr24\x03\0\0\0".to_vec();
        raw.extend((head.len() as u32).to_le_bytes());
        raw.extend(&head);
        raw.extend(b"PK isi");
        let want: String = cid.iter().flat_map(|b| [b >> 4, b & 15]).map(|n| (b'a' + n) as char).collect();
        assert_eq!(header_id(&raw), Some(want));
        assert_eq!(header_id(b"bukan crx sama sekali"), None);
    }
}
