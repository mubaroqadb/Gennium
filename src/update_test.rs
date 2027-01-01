use super::*;
use std::io::{Read, Write};

#[test]
fn banding_versi() {
    assert!(newer("v1.0.1", "1.0.0") && newer("1.10", "1.9.9") && newer("2", "1.99.99"));
    assert!(!newer("1.0.0", "1.0.0") && !newer("0.9", "1.0.0") && !newer("beta", "1.0.0") && !newer("1.0.0.1", "1.0.0"));
}

#[test]
fn sumber_rilis() {
    let (api, trusted) = at("https://github.com/orang/proyek/").unwrap();
    assert_eq!(api, "https://api.github.com/repos/orang/proyek/releases/latest");
    assert_eq!(trusted, "https://github.com/orang/proyek/releases/download/");
    assert!(source().is_some() && page().is_some_and(|p| p.ends_with("latest")));
    assert!(at("").is_none() && at("https://lain.test/orang/proyek").is_none());
}

/// The installers in one line check a release with the same key as Gennium itself.
#[test]
fn kunci_pemasang() {
    for script in [include_str!("../setup/install.sh"), include_str!("../setup/install.ps1")] {
        assert!(script.contains(KEY) && script.contains("@VERSION@"));
    }
}

/// The public half of a key that was thrown away, and what it signed: the file below as version 9.1.0.
const TRIED: &str = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEFUL5SgepzHkeHaQTZjCG9aJEHMSSobNWkTP76bQvzqouuyDEwThMeHNBWk+Gqp5e1WgnHdfZynLdQdFVHVwL8Q==";
const SIG: &str = if SMALL {
    "MEQCIAq/HbLsnLy7s2BkNqG2mHH17txe58h9VG39yTYPdq6wAiB0TNWmaTCS3580VT1zpTEPN4hqQFbuK8zXE27qCjFEuw=="
} else if cfg!(windows) {
    "MEQCIDYzzQkn6k+uE5D9m37t4LsPg0fBZCv3n2s8B+8xrgaXAiB7Qtzwu/pQMRckDYMYyujGzQbZpy59TBTj5eDEUU4yyA=="
} else if cfg!(target_os = "macos") {
    "MEUCIQCudJDF5UyvsF+1BAG4e1TROkEIEmDamv3MAHJ5+vpwPAIgYhekbnyOLViQqN/rbQypE1NvMbgpM4qpiEi/G10Co2I="
} else if cfg!(target_arch = "aarch64") {
    "MEQCIFPovEnjhQY8RWhWGIU/Qh8hQkpZrQMsn2wPZhzwlIWaAiAePCXP82m0yH/m/aZC7zxpHAqjkt1ED/MEHtjEV7ez3g=="
} else {
    "MEQCID1tumPQnDVMEfUlM7/oV+8wN3Zn8K9CxHjK+mehtpg9AiAXyHRXUJPP+sJ0IRHWgexTTdESawy9eVj37lX+tzb3CQ=="
};

/// A fake server replaces GitHub. Only the signed file of the version it was signed for is offered, and only from there.
#[test]
fn unduh_dan_cocokkan_sidik() {
    let srv = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/", srv.local_addr().unwrap());
    let good: String = sha256(b"ISI INSTALLER").iter().map(|b| format!("{b:02X}")).collect();
    let json = |tag: &str, sha: &str, host: &str, sig: &str| {
        let sig = if sig.is_empty() { String::new() } else { format!(r#",{{"name":"{FILE}.sig","browser_download_url":"{base}{sig}"}}"#) };
        format!(r#"{{"tag_name":"{tag}","assets":[{{"name":"{FILE}","browser_download_url":"{host}setup","digest":"sha256:{sha}"}}{sig}]}}"#)
    };
    let pages = [
        json("v9.1.0", &good, &base, "sig"),
        json("v9.1.0", &"0".repeat(64), &base, "sig"),
        json("v9.1.0", &good, "http://lain.test/", "sig"),
        json("v9.2.0", &good, &base, "sig"), // the same file again under a new number
        json("v9.1.0", &good, &base, ""),
        json("v9.1.0", &good, &base, "rusak"),
    ];
    std::thread::spawn(move || {
        for c in srv.incoming() {
            let mut c = c.unwrap();
            let mut b = [0u8; 2048];
            let n = c.read(&mut b).unwrap();
            let req = String::from_utf8_lossy(&b[..n]).into_owned();
            let body = match req.split(' ').nth(1).unwrap() {
                "/setup" => "ISI INSTALLER",
                "/sig" => SIG,
                "/rusak" => "bukan tanda tangan",
                p => &pages[p[1..].parse::<usize>().unwrap()],
            };
            write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    let dir = std::env::temp_dir().join(format!("gennium-uji-update-{}", std::process::id()));
    let mut n = ask(TRIED, &format!("{base}0"), &base).unwrap();
    assert_eq!(n.version, "9.1.0");
    let f = fetch(&n, &dir).unwrap();
    assert_eq!(std::fs::read(&f).unwrap(), b"ISI INSTALLER");
    std::fs::remove_file(&f).unwrap();
    for i in 1..6 {
        assert!(ask(TRIED, &format!("{base}{i}"), &base).is_none(), "{i}");
    }
    // Signed, but not with the key of Gennium.
    assert!(check(&format!("{base}0"), &base).is_none());
    // The server hands out another file than the one that was signed.
    n.sha = "0".repeat(64);
    assert!(fetch(&n, &dir).is_err() && !f.exists());
    let _ = std::fs::remove_dir(&dir);
}
