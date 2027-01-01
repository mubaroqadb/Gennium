//! Opens ZIP packages, in a process of its own like the `tar` of the other systems: the one who started it watches how
//! large the result gets, and ends it when that is too much.
use gtk4::gio::prelude::*;
use gtk4::{gio, glib};
use std::io::{Read, Write};
use std::path::{Component, Path};

const FLAG: &str = "--unzip";

pub fn command() -> std::process::Command {
    if cfg!(test) {
        return std::process::Command::new("bsdtar"); // a test is another program, which does not know the word
    }
    let mut c = std::process::Command::new(std::env::current_exe().unwrap_or_default());
    c.arg(FLAG);
    c
}

/// Runs in the other process, instead of everything else: `--unzip -xf FILE -C FOLDER`. False: this one is the browser.
pub fn serve() -> bool {
    let a: Vec<_> = std::env::args_os().skip(1).collect();
    if a.first().is_none_or(|f| f != FLAG) {
        return false;
    }
    let done = a.len() == 5 && std::fs::read(&a[2]).ok().and_then(|raw| unpack(&raw, Path::new(&a[4]))).is_some();
    std::process::exit(if done { 0 } else { 1 });
}

/// None: this is no such package, or one of its names leaves the folder.
fn unpack(raw: &[u8], to: &Path) -> Option<()> {
    let two = |at: usize| Some(u16::from_le_bytes(raw.get(at..at + 2)?.try_into().ok()?) as usize);
    let four = |at: usize| Some(u32::from_le_bytes(raw.get(at..at + 4)?.try_into().ok()?) as usize);
    // The list of files is at the end, and the place of the list behind it, followed by at most 64 KB of comment.
    let end = (raw.len().saturating_sub(65_557)..=raw.len().checked_sub(22)?).rev().find(|i| raw[*i..].starts_with(b"PK\x05\x06"))?;
    let (count, mut at) = (two(end + 10)?, four(end + 16)?);
    for _ in 0..count {
        if !raw.get(at..)?.starts_with(b"PK\x01\x02") {
            return None;
        }
        let (how, size, name, more, note, start) = (two(at + 10)?, four(at + 20)?, two(at + 28)?, two(at + 30)?, two(at + 32)?, four(at + 42)?);
        let path = Path::new(std::str::from_utf8(raw.get(at + 46..at + 46 + name)?).ok()?);
        at += 46 + name + more + note;
        if !path.components().all(|c| matches!(c, Component::Normal(_))) || path.as_os_str().to_string_lossy().contains('\\') {
            return None;
        }
        let file = to.join(path);
        if path.as_os_str().to_string_lossy().ends_with('/') {
            std::fs::create_dir_all(&file).ok()?;
            continue;
        }
        std::fs::create_dir_all(file.parent()?).ok()?;
        // The names and additions in front of the content may be longer than in the list.
        let from = start + 30 + two(start + 26)? + two(start + 28)?;
        let body = raw.get(from..from + size)?;
        let mut out = std::fs::File::create(&file).ok()?;
        match how {
            0 => out.write_all(body).ok()?,
            8 => {
                let s = gio::MemoryInputStream::from_bytes(&glib::Bytes::from(body));
                let mut s = gio::ConverterInputStream::new(&s, &gio::ZlibDecompressor::new(gio::ZlibCompressorFormat::Raw)).into_read();
                let mut b = [0; 65_536];
                loop {
                    match s.read(&mut b).ok()? {
                        0 => break,
                        n => out.write_all(&b[..n]).ok()?,
                    }
                }
            }
            _ => return None,
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buka_paket() {
        let dir = std::env::temp_dir().join(format!("gennium-zip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(unpack(include_bytes!("../../assets/blocker.zip"), &dir).is_some());
        assert!(std::fs::read_dir(&dir).unwrap().flatten().any(|f| f.metadata().unwrap().len() > 100_000));
        for bad in [&b""[..], b"PK\x05\x06", &[0; 100], &include_bytes!("../../assets/blocker.zip")[..5000]] {
            assert!(unpack(bad, &dir).is_none());
        }
        // A name that leaves the folder.
        let (mut raw, name) = (Vec::new(), &b"../jahat"[..]);
        raw.extend([&b"PK\x03\x04"[..], &[0; 22], &(name.len() as u16).to_le_bytes(), &[0; 2], name, b"x"].concat());
        let list = raw.len() as u32;
        raw.extend([&b"PK\x01\x02"[..], &[0; 6], &[0; 2], &[0; 8], &1u32.to_le_bytes(), &1u32.to_le_bytes(), &(name.len() as u16).to_le_bytes(), &[0; 12], &[0; 4], name].concat());
        raw.extend([&b"PK\x05\x06"[..], &[0; 4], &1u16.to_le_bytes(), &1u16.to_le_bytes(), &[0; 4], &list.to_le_bytes(), &[0; 2]].concat());
        assert!(unpack(&raw, &dir).is_none() && !dir.join("../jahat").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
