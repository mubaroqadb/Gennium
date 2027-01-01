//! Opens ZIP packages: extensions, and the lists of the ad blocker. Gennium does it by itself on every system, so no other
//! program has to run for it, and the package never has to be written to the disk first.
use std::path::{Component, Path};

/// Write the files of a package into the folder `to`. None: it is damaged, one of its names leaves the folder, or its files
/// are larger than `max` together. What was written until then stays.
pub fn unpack(raw: &[u8], to: &Path, max: u64) -> Option<()> {
    let two = |at: usize| Some(u16::from_le_bytes(raw.get(at..at + 2)?.try_into().ok()?) as usize);
    let four = |at: usize| Some(u32::from_le_bytes(raw.get(at..at + 4)?.try_into().ok()?) as usize);
    // The list of files is at the end, and the place of the list behind it, followed by at most 64 KB of comment.
    let end = (raw.len().saturating_sub(65_557)..=raw.len().checked_sub(22)?).rev().find(|i| raw[*i..].starts_with(b"PK\x05\x06"))?;
    let (count, mut at, mut room) = (two(end + 10)?, four(end + 16)?, max);
    for _ in 0..count {
        if !raw.get(at..)?.starts_with(b"PK\x01\x02") {
            return None;
        }
        let (how, sum, packed, size) = (two(at + 10)?, four(at + 16)?, four(at + 20)?, four(at + 24)?);
        let (name, more, note, start) = (two(at + 28)?, two(at + 30)?, two(at + 32)?, four(at + 42)?);
        let name_raw = raw.get(at + 46..at + 46 + name)?;
        at += 46 + name + more + note;
        let name = String::from_utf8_lossy(name_raw);
        let path = Path::new(&*name);
        // On Windows, `a:b` is a hidden part of the file `a`.
        if name.contains(['\\', ':', '\0']) || !path.components().all(|c| matches!(c, Component::Normal(_))) {
            return None;
        }
        let file = to.join(path);
        if name.ends_with('/') {
            std::fs::create_dir_all(&file).ok()?;
            continue;
        }
        room = room.checked_sub(size as u64)?;
        // The names and additions in front of the content may be longer than in the list.
        let from = start.checked_add(30 + two(start.checked_add(26)?)? + two(start + 28)?)?;
        let body = raw.get(from..from.checked_add(packed)?)?;
        let open;
        let all = match how {
            0 if packed == size => body,
            8 => {
                open = inflate(body, size)?;
                &open
            }
            _ => return None,
        };
        if crc(all) as usize != sum {
            return None;
        }
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&file, all).ok()?;
    }
    Some(())
}

/// The checksum of ZIP.
fn crc(all: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut t = [0; 256];
        let mut i = 0;
        while i < 256 {
            let (mut c, mut n) = (i as u32, 0);
            while n < 8 {
                c = if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
                n += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    };
    !all.iter().fold(!0, |c: u32, b| TABLE[(c as u8 ^ b) as usize] ^ (c >> 8))
}

/// Reads bits, the lowest of each byte first.
struct Bits<'a> {
    from: &'a [u8],
    at: usize,
    held: u64,
    n: u32,
}

impl Bits<'_> {
    /// The next `k` bits, at most 15, without taking them. Zeros stand in for what is behind the end.
    fn look(&mut self, k: u32) -> usize {
        while self.n < k && self.at < self.from.len() {
            self.held |= (self.from[self.at] as u64) << self.n;
            self.n += 8;
            self.at += 1;
        }
        (self.held & ((1 << k) - 1)) as usize
    }
    fn skip(&mut self, k: u32) -> Option<()> {
        self.n = self.n.checked_sub(k)?;
        self.held >>= k;
        Some(())
    }
    fn take(&mut self, k: u32) -> Option<usize> {
        let v = self.look(k);
        self.skip(k).map(|_| v)
    }
}

/// A Huffman code: for every possible look at the next `bits` bits, the symbol they start with and its length.
struct Code {
    table: Vec<u16>,
    bits: u32,
}

impl Code {
    /// From the length of each symbol; 0: it does not occur.
    fn new(lengths: &[u8]) -> Option<Self> {
        let bits = (*lengths.iter().max()? as u32).max(1);
        let mut table = vec![0; 1 << bits];
        let mut next = 0usize; // the code, as long as `len`
        for len in 1..=bits {
            next <<= 1;
            for (symbol, _) in lengths.iter().enumerate().filter(|l| *l.1 as u32 == len) {
                if next >> len != 0 {
                    return None; // more symbols than there are codes
                }
                let first = next.reverse_bits() >> (usize::BITS - len);
                table[first..].iter_mut().step_by(1 << len).for_each(|e| *e = (symbol as u16) << 4 | len as u16);
                next += 1;
            }
        }
        Some(Self { table, bits })
    }
    /// A code that no symbol has leaves a length of 0 in the table.
    fn read(&self, b: &mut Bits) -> Option<usize> {
        let e = self.table[b.look(self.bits)];
        b.skip((e & 15) as u32)?;
        (e & 15 != 0).then_some((e >> 4) as usize)
    }
}

/// What DEFLATE (RFC 1951) packed, when it gives exactly `size` bytes.
fn inflate(from: &[u8], size: usize) -> Option<Vec<u8>> {
    /// The order the lengths of the lengths come in.
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    /// How long a repetition is, and how far back it is: the smallest value of each symbol, and how many bits add to it.
    const LONG: [(u16, u8); 29] = [
        (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2),
        (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0),
    ];
    const BACK: [(u16, u8); 30] = [
        (1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (7, 1), (9, 2), (13, 2), (17, 3), (25, 3), (33, 4), (49, 4), (65, 5), (97, 5), (129, 6),
        (193, 6), (257, 7), (385, 7), (513, 8), (769, 8), (1025, 9), (1537, 9), (2049, 10), (3073, 10), (4097, 11), (6145, 11),
        (8193, 12), (12289, 12), (16385, 13), (24577, 13),
    ];
    let mut b = Bits { from, at: 0, held: 0, n: 0 };
    // A false size must not ask for more memory than the content can fill: 1 byte gives at most 1032.
    let mut out: Vec<u8> = Vec::with_capacity(size.min(from.len().saturating_mul(1032)));
    loop {
        let last = b.take(1)? == 1;
        let (symbols, back) = match b.take(2)? {
            0 => {
                b.skip(b.n % 8)?;
                let (n, not) = (b.take(8)? | b.take(8)? << 8, b.take(8)? | b.take(8)? << 8);
                let at = b.at - (b.n / 8) as usize;
                let part = from.get(at..at + n).filter(|_| n ^ not == 0xffff && out.len() + n <= size)?;
                out.extend_from_slice(part);
                b = Bits { from, at: at + n, held: 0, n: 0 };
                if last {
                    break;
                }
                continue;
            }
            1 => {
                let mut l = [8; 288];
                l[144..256].fill(9);
                l[256..280].fill(7);
                (Code::new(&l)?, Code::new(&[5; 30])?)
            }
            2 => {
                let (symbols, back, lengths) = (b.take(5)? + 257, b.take(5)? + 1, b.take(4)? + 4);
                let mut l = [0; 19];
                for i in &ORDER[..lengths] {
                    l[*i] = b.take(3)? as u8;
                }
                let code = Code::new(&l)?;
                let mut l: Vec<u8> = Vec::with_capacity(symbols + back);
                while l.len() < symbols + back {
                    let (what, times) = match code.read(&mut b)? {
                        16 => (*l.last()?, 3 + b.take(2)?),
                        17 => (0, 3 + b.take(3)?),
                        18 => (0, 11 + b.take(7)?),
                        n => (n as u8, 1),
                    };
                    l.extend(std::iter::repeat_n(what, times));
                }
                if l.len() > symbols + back {
                    return None;
                }
                (Code::new(&l[..symbols])?, Code::new(&l[symbols..])?)
            }
            _ => return None,
        };
        loop {
            match symbols.read(&mut b)? {
                byte @ 0..=255 if out.len() < size => out.push(byte as u8),
                256 => break,
                n => {
                    let (min, more) = *LONG.get(n.checked_sub(257)?)?;
                    let n = min as usize + b.take(more as u32)?;
                    let (min, more) = *BACK.get(back.read(&mut b)?)?;
                    let far = min as usize + b.take(more as u32)?;
                    let start = out.len().checked_sub(far)?;
                    if out.len() + n > size {
                        return None;
                    }
                    if far >= n {
                        out.extend_from_within(start..start + n);
                    } else {
                        (start..start + n).for_each(|i| out.push(out[i])); // it repeats what it has just written
                    }
                }
            }
        }
        if last {
            break;
        }
    }
    (out.len() == size).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTS: &[u8] = include_bytes!("../assets/blocker.zip");

    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("gennium-zip-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A package of files that are not compressed, or that `how` says how.
    fn package(files: &[(&str, u16, &[u8], &[u8])]) -> Vec<u8> {
        let (mut raw, mut list) = (Vec::new(), Vec::new());
        for (name, how, packed, all) in files {
            let (start, n) = (raw.len() as u32, (name.len() as u16).to_le_bytes());
            let what = [&how.to_le_bytes()[..], &[0; 4], &crc(all).to_le_bytes(), &(packed.len() as u32).to_le_bytes(), &(all.len() as u32).to_le_bytes(), &n].concat();
            raw.extend([b"PK\x03\x04", &[20, 0, 0, 0][..], &what, &[0; 2], name.as_bytes(), packed].concat());
            list.extend([b"PK\x01\x02", &[20, 0, 20, 0, 0, 0][..], &what, &[0; 12], &start.to_le_bytes(), name.as_bytes()].concat());
        }
        let (at, n) = ((raw.len() as u32).to_le_bytes(), (files.len() as u16).to_le_bytes());
        raw.extend([&list, &b"PK\x05\x06"[..], &[0; 4], &n, &n, &(list.len() as u32).to_le_bytes(), &at, &[0; 2]].concat());
        raw
    }

    #[test]
    fn real_package() {
        let dir = folder("real");
        assert!(unpack(LISTS, &dir, 50_000_000).is_some());
        assert!(std::fs::read_to_string(dir.join("hosts.txt")).unwrap().lines().any(|l| l == "doubleclick.net"));
        assert!(unpack(LISTS, &dir, 5_000_000).is_none(), "larger than it may be");
        for bad in [&b""[..], b"PK\x05\x06", &[0; 100], &LISTS[..5000]] {
            assert!(unpack(bad, &dir, 50_000_000).is_none());
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn every_kind_of_block() {
        let dir = folder("kinds");
        // The first has the code of the standard, the second no code at all. Those of `LISTS` bring their own.
        let text = b"abcabcabcabcabcabc, and again abcabcabc";
        let fixed = [0x4b, 0x4c, 0x4a, 0x4e, 0x44, 0x45, 0x3a, 0x0a, 0x89, 0x79, 0x29, 0x0a, 0x89, 0xe9, 0x89, 0x99, 0x79, 0x0a, 0x70, 0x41, 0];
        let stored = [1, 3, 0, 0xfc, 0xff, b'x', b'y', b'z'];
        let raw = package(&[("a/", 0, b"", b""), ("a/fixed", 8, &fixed, text), ("b/stored", 8, &stored, b"xyz"), ("c", 0, b"as it is", b"as it is")]);
        assert!(unpack(&raw, &dir, 50).is_some() && unpack(&raw, &dir, 49).is_none());
        let has = |name: &str| std::fs::read(dir.join(name)).unwrap();
        assert!(has("a/fixed") == text && has("b/stored") == b"xyz" && has("c") == b"as it is");
        // Damage never goes unnoticed, and never does more than that.
        for i in 0..fixed.len() * 8 - 7 {
            let mut bad = fixed;
            bad[i / 8] ^= 1 << (i % 8);
            assert!(unpack(&package(&[("bad", 8, &bad, text)]), &dir, 50).is_none() || inflate(&bad, text.len()).as_deref() == Some(text), "bit {i}");
        }
        for n in 0..fixed.len() {
            assert_eq!(inflate(&fixed[..n], text.len()), None);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn names_stay_inside() {
        let dir = folder("names").join("inside");
        for name in ["../out", "/out", "a/../../out", "a\\..\\..\\out", "C:out", "a:b"] {
            assert!(unpack(&package(&[(name, 0, b"x", b"x")]), &dir, 9).is_none(), "{name}");
        }
        assert!(!dir.exists() && !dir.with_file_name("out").exists());
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }
}
