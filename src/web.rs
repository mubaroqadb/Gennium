//! Requests to other servers, for everything Gennium itself asks: updates, extensions, logos, translations.
use crate::store::host_of;
use std::ffi::c_void;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::*;

/// 32 random bytes as text.
pub fn random() -> Option<String> {
    let mut b = [0u8; 32];
    let good = unsafe { BCryptGenRandom(None, &mut b, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_ok();
    good.then(|| b.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn sha256(s: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let _ = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, s, &mut out) };
    out
}

struct H(*mut c_void);
impl Drop for H {
    fn drop(&mut self) {
        if !self.0.is_null() {
            let _ = unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

pub fn http(method: &str, url: &str, headers: &str, body: &[u8]) -> Result<Vec<u8>, String> {
    http_max(method, url, headers, body, 20_000_000)
}

/// Redirects are followed here and not by the system, so that every host on the way is looked up as the user chose. Never
/// from an address with encryption to one without.
pub fn http_max(method: &str, url: &str, headers: &str, body: &[u8], max: usize) -> Result<Vec<u8>, String> {
    let (mut method, mut url, mut headers, mut body) = (method, url.to_string(), headers.to_string(), body);
    for _ in 0..8 {
        let (code, to) = match once(method, &url, &headers, body, max)? {
            Reply::Body(b) => return Ok(b),
            Reply::Elsewhere(code, to) => (code, to),
        };
        let next = crate::media::resolve_url(&url, &to);
        let safe = |u: &str| u.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://"));
        if to.is_empty() || safe(&url) && !safe(&next) {
            return Err(format!("HTTP {code}"));
        }
        let drop = |headers: &str, name: &str| headers.split("\r\n").filter(|l| !l.to_ascii_lowercase().starts_with(name)).collect::<Vec<_>>().join("\r\n");
        // What was sent to one host is not for another.
        if host_of(&next) != host_of(&url) {
            headers = drop(&headers, "authorization:");
        }
        if !matches!(code, 307 | 308) && method != "GET" {
            (method, body, headers) = ("GET", &[], drop(&headers, "content-type:"));
        }
        url = next;
    }
    Err("HTTP 310".into())
}

enum Reply {
    Body(Vec<u8>),
    /// The code, and the address it names.
    Elsewhere(u32, String),
}

fn once(method: &str, url: &str, headers: &str, body: &[u8], max: usize) -> Result<Reply, String> {
    let (scheme, rest) = url.split_once("://").ok_or("alamat")?;
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let tls = scheme == "https";
    let (host, port) = match host.split_once(':') {
        Some((h, p)) => (h, p.parse().map_err(|_| "port")?),
        None => (host, if tls { 443 } else { 80 }),
    };
    let e = |e: windows::core::Error| e.to_string();
    unsafe {
        let s = H(WinHttpOpen(&HSTRING::from(crate::look::NAME), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0));
        let _ = WinHttpSetTimeouts(s.0, 10_000, 10_000, 15_000, 15_000);
        let c = H(WinHttpConnect(s.0, &HSTRING::from(host), port, 0));
        let flags = if tls { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let r = H(WinHttpOpenRequest(
            c.0, &HSTRING::from(method), &HSTRING::from(if path.is_empty() { "/" } else { path }),
            PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags,
        ));
        if r.0.is_null() {
            return Err("koneksi".into());
        }
        #[cfg(windows)]
        if !crate::doh::guide(r.0, host) {
            return Err("DNS".into());
        }
        WinHttpSetOption(Some(r.0 as *const c_void), WINHTTP_OPTION_DISABLE_FEATURE, Some(&WINHTTP_DISABLE_REDIRECTS.to_ne_bytes())).map_err(e)?;
        let h: Vec<u16> = headers.encode_utf16().collect();
        let data = (!body.is_empty()).then_some(body.as_ptr() as *const c_void);
        WinHttpSendRequest(r.0, (!h.is_empty()).then_some(&h[..]), data, body.len() as u32, body.len() as u32, 0).map_err(e)?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(e)?;
        let (mut code, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(
            r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(),
            Some(&mut code as *mut _ as *mut _), &mut n, std::ptr::null_mut(),
        )
        .map_err(e)?;
        if matches!(code, 301 | 302 | 303 | 307 | 308) {
            return Ok(Reply::Elsewhere(code, location(r.0)));
        }
        let mut out = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut got = 0;
            WinHttpReadData(r.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut got).map_err(e)?;
            if got == 0 {
                break;
            }
            out.extend_from_slice(&buf[..got as usize]);
            if out.len() > max {
                return Err("jawaban terlalu besar".into());
            }
        }
        if code != 200 {
            return Err(format!("HTTP {code}"));
        }
        Ok(Reply::Body(out))
    }
}

/// The address an answer sends us to.
fn location(r: *mut c_void) -> String {
    let mut size = 0u32;
    // SAFETY: the first call only reports the length in bytes; the second writes no more than that.
    unsafe {
        let _ = WinHttpQueryHeaders(r, WINHTTP_QUERY_LOCATION, PCWSTR::null(), None, &mut size, std::ptr::null_mut());
        if size == 0 || size > 65_536 {
            return String::new();
        }
        let mut b = vec![0u16; size as usize / 2 + 1];
        if WinHttpQueryHeaders(r, WINHTTP_QUERY_LOCATION, PCWSTR::null(), Some(b.as_mut_ptr() as *mut _), &mut size, std::ptr::null_mut()).is_err() {
            return String::new();
        }
        String::from_utf16_lossy(&b[..(size as usize / 2).min(b.len())]).trim_end_matches('\0').trim().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn acak_dan_sidik() {
        let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let (a, b) = (random().unwrap(), random().unwrap());
        assert!(a.len() == 64 && a != b);
    }

    /// Two servers on this computer stand in for two hosts.
    #[test]
    fn alihan() {
        let (a, b) = (TcpListener::bind("127.0.0.1:0").unwrap(), TcpListener::bind("127.0.0.1:0").unwrap());
        let (pa, pb) = (a.local_addr().unwrap().port(), b.local_addr().unwrap().port());
        let serve = |l: TcpListener, n: usize, f: fn(&str, u16) -> String, other: u16| {
            std::thread::spawn(move || {
                (0..n)
                    .map(|_| {
                        let (mut c, _) = l.accept().unwrap();
                        let mut buf = [0u8; 4096];
                        let n = c.read(&mut buf).unwrap();
                        let req = String::from_utf8_lossy(&buf[..n]).into_owned();
                        c.write_all(f(&req, other).as_bytes()).unwrap();
                        req
                    })
                    .collect::<Vec<_>>()
            })
        };
        let first = serve(a, 3, |r, p| {
            let to = |c: &str, l: String| format!("HTTP/1.1 {c} X\r\nLocation: {l}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            match r.split(' ').nth(1).unwrap() {
                "/a" => to("302", "/b".into()),
                "/b" => to("301", format!("http://localhost:{p}/c")),
                _ => to("302", String::new()),
            }
        }, pb);
        let second = serve(b, 1, |_, _| "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhalo!".into(), 0);
        let r = http("POST", &format!("http://127.0.0.1:{pa}/a"), "Authorization: Bearer rahasia\r\nContent-Type: text/plain\r\nX-Uji: ya", b"isi");
        assert_eq!(r.as_deref(), Ok(&b"halo!"[..]));
        assert_eq!(http("GET", &format!("http://127.0.0.1:{pa}/kosong"), "", &[]), Err("HTTP 302".into()));
        let (first, second) = (first.join().unwrap(), second.join().unwrap());
        assert!(first[0].starts_with("POST /a") && first[0].contains("Bearer rahasia"));
        assert!(first[1].starts_with("GET /b") && first[1].contains("Bearer rahasia") && !first[1].contains("text/plain"));
        assert!(second[0].starts_with("GET /c") && !second[0].contains("rahasia") && second[0].contains("X-Uji: ya"));
    }
}
