//! The icons of Gennium, from `assets/icons.txt`: lines that are turned into outlines once, and filled at any size.
//! Every system draws the same ones, so none of them needs an icon font.
use super::mark::{disc, Point};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Side of the grid, and how thick a line is on it.
const GRID: f32 = 18.0;
const THICK: f32 = 1.5;
/// The lines leave a margin on every side, unlike the letters of a font: this much larger than its size an icon is drawn.
pub const ROOM: f32 = 1.25;

type Outlines = Rc<Vec<Vec<Point>>>;

/// The outlines of an icon in a square of 1 x 1.
pub fn of(g: char) -> Option<Outlines> {
    thread_local! {
        static SEEN: RefCell<HashMap<char, Option<Outlines>>> = RefCell::default();
    }
    if !('\u{E000}'..='\u{F8FF}').contains(&g) {
        return None;
    }
    SEEN.with_borrow_mut(|s| s.entry(g).or_insert_with(|| read(g).map(Rc::new)).clone())
}

fn read(g: char) -> Option<Vec<Vec<Point>>> {
    let line = include_str!("../assets/icons.txt").lines().find(|l| l.split(' ').next().and_then(|c| u32::from_str_radix(c, 16).ok()) == Some(g as u32))?;
    let mut out = Vec::new();
    let words: Vec<&str> = line.split(' ').skip(1).collect();
    let mut at = 0;
    while at < words.len() {
        let kind = words[at];
        let n: Vec<f32> = words[at + 1..].iter().map_while(|w| w.parse().ok()).collect();
        at += 1 + n.len();
        shape(kind, &n, &mut out)?;
    }
    out.iter_mut().flatten().for_each(|p| *p = (p.0 / GRID, p.1 / GRID));
    Some(out)
}

fn round(c: Point, r: f32, from: f32, to: f32) -> Vec<Point> {
    let n = ((to - from).abs() / 12.0).ceil().max(1.0);
    (0..=n as usize)
        .map(|i| {
            let (sin, cos) = (from + (to - from) * i as f32 / n).to_radians().sin_cos();
            (c.0 + r * cos, c.1 + r * sin)
        })
        .collect()
}

fn star(x: f32, y: f32, r: f32) -> Vec<Point> {
    (0..=10)
        .map(|i| {
            let ((sin, cos), r) = ((i as f32 * 36.0 - 90.0).to_radians().sin_cos(), if i % 2 == 0 { r } else { r * 0.46 });
            (x + r * cos, y + r * sin)
        })
        .collect()
}

fn shape(kind: &str, n: &[f32], out: &mut Vec<Vec<Point>>) -> Option<()> {
    let line: Vec<Point> = match (kind, n) {
        ("P" | "Z", _) if n.len() >= 4 && n.len().is_multiple_of(2) => {
            let mut p: Vec<Point> = n.chunks(2).map(|p| (p[0], p[1])).collect();
            if kind == "Z" {
                p.push(p[0]);
            }
            p
        }
        ("O", &[x, y, r]) => round((x, y), r, 0.0, 360.0),
        ("A", &[x, y, r, from, to]) => round((x, y), r, from, to),
        ("C", &[ax, ay, bx, by, cx, cy, dx, dy]) => (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                let (u, mix) = (1.0 - t, |k: [f32; 4], u: f32| k[0] * u * u * u + 3.0 * k[1] * u * u * t + 3.0 * k[2] * u * t * t + k[3] * t * t * t);
                (mix([ax, bx, cx, dx], u), mix([ay, by, cy, dy], u))
            })
            .collect(),
        ("R", &[x, y, w, h, r]) => {
            let corners = [((x + r, y + r), 180.0), ((x + w - r, y + r), 270.0), ((x + w - r, y + h - r), 0.0), ((x + r, y + h - r), 90.0)];
            let mut p: Vec<Point> = corners.iter().flat_map(|(c, a)| round(*c, r, *a, a + 90.0)).collect();
            p.push(p[0]);
            p
        }
        ("S", &[x, y, r]) => star(x, y, r),
        ("T", &[x, y, r]) => {
            out.push(star(x, y, r));
            return Some(());
        }
        ("D", &[x, y, r]) => {
            out.push(disc((x, y), r));
            return Some(());
        }
        _ => return None,
    };
    // Each stretch as a box, and a dot where two of them meet or one ends.
    let t = THICK / 2.0;
    for s in line.windows(2) {
        let (a, b) = (s[0], s[1]);
        let long = (b.0 - a.0).hypot(b.1 - a.1).max(0.001);
        let (x, y) = ((b.1 - a.1) / long * t, (a.0 - b.0) / long * t);
        out.push(vec![(a.0 + x, a.1 + y), (b.0 + x, b.1 + y), (b.0 - x, b.1 - y), (a.0 - x, a.1 - y)]);
    }
    let closed = line[0] == line[line.len() - 1];
    out.extend(line.iter().skip(closed as usize).map(|p| round(*p, t, 0.0, 330.0)));
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon the code names is in the file, and stays inside its square.
    #[test]
    fn semua_ikon_ada() {
        for src in [include_str!("app.rs"), include_str!("ui.rs"), include_str!("dl.rs"), include_str!("ext.rs"), include_str!("intro.rs"), include_str!("media.rs"), include_str!("shop_page.rs"), include_str!("crx.rs"), include_str!("../setup/src/main.rs")] {
            for part in src.split("\\u{").skip(1) {
                let Some(c) = part.split('}').next().and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) else { continue };
                if ('\u{E000}'..='\u{F8FF}').contains(&c) && c != '\u{ECAD}' && c != '\u{EFFF}' {
                    assert!(of(c).is_some(), "{:X}", c as u32);
                }
            }
        }
        for l in include_str!("../assets/icons.txt").lines().filter(|l| !l.starts_with('#')) {
            let c = char::from_u32(u32::from_str_radix(l.split(' ').next().unwrap(), 16).unwrap()).unwrap();
            let all = of(c).unwrap_or_else(|| panic!("{l}"));
            assert!(all.iter().flatten().all(|p| p.0 > 0.0 && p.0 < 1.0 && p.1 > 0.0 && p.1 < 1.0), "{l}");
        }
    }
}
