//! The shapes of Gennium's marks as outlines: the letter G with its moon, and the comet. GDI+ fills them on
//! Windows. macOS draws the logo and the comet with curves of its own, and a test there compares the two.
pub type Point = (f32, f32);

/// Points along an oval around `c`, moved outward by `out`; angles in degrees, 0 = right, clockwise.
fn along(c: Point, r: Point, out: f32, from: f32, to: f32) -> Vec<Point> {
    let n = ((to - from).abs() / 5.0).ceil().max(2.0);
    let at = |i: usize| {
        let (sin, cos) = (from + (to - from) * i as f32 / n).to_radians().sin_cos();
        // Straight away from the line, which on a flat oval is not away from its middle.
        let away = (r.1 * cos).hypot(r.0 * sin);
        (c.0 + r.0 * cos + out * r.1 * cos / away, c.1 + r.1 * sin + out * r.0 * sin / away)
    };
    (0..=n as usize).map(at).collect()
}

/// A line `t` thick along that oval.
fn band(c: Point, r: Point, t: f32, from: f32, to: f32) -> Vec<Point> {
    let mut p = along(c, r, t / 2.0, from, to);
    p.extend(along(c, r, -t / 2.0, to, from));
    p
}

pub fn disc(c: Point, r: f32) -> Vec<Point> {
    along(c, (r, r), 0.0, 0.0, 360.0)
}

/// A straight line `t` thick with round ends.
fn stick(a: Point, b: Point, t: f32) -> Vec<Point> {
    let turn = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
    let mut p = along(b, (t / 2.0, t / 2.0), 0.0, turn - 90.0, turn + 90.0);
    p.extend(along(a, (t / 2.0, t / 2.0), 0.0, turn + 90.0, turn + 270.0));
    p
}

/// The letter, which runs like an orbit, in parts that overlap; on a grid of 100 x 100.
pub fn letter() -> [Vec<Point>; 3] {
    let (c, r, open) = ((50.0, 50.0), 36.0, -73.0f32);
    let start = (c.0 + r * open.to_radians().cos(), c.1 + r * open.to_radians().sin());
    [band(c, (r, r), 14.0, open, -360.0), disc(start, 7.0), stick((59.0, 50.0), (86.0, 50.0), 14.0)]
}

/// The moon on the same orbit, where the letter opens.
pub fn moon() -> Vec<Point> {
    let turn = (-38.0f32).to_radians();
    disc((50.0 + 36.0 * turn.cos(), 50.0 + 36.0 * turn.sin()), 8.6)
}

/// A comet in a square of 1 x 1: the tab that burns out by itself, and the memory in use.
pub fn comet() -> [Vec<Point>; 4] {
    const T: f32 = 0.092;
    let tail = |a, b| stick(a, b, T);
    [tail((0.52, 0.50), (0.96, 0.06)), tail((0.33, 0.40), (0.62, 0.11)), tail((0.62, 0.69), (0.91, 0.40)), band((0.29, 0.72), (0.20, 0.20), T, 0.0, 360.0)]
}

/// A leaf, on a grid of 1 x 1: both edges and the vein, as lines.
pub fn leaf() -> Vec<Vec<Point>> {
    const T: f32 = 0.088;
    const STEPS: usize = 9;
    let (foot, tip) = ((0.25, 0.75), (0.91, 0.09));
    let mut p = vec![stick((0.08, 0.92), (0.60, 0.40), T)];
    for bend in [(0.02, 0.10), (0.90, 0.98)] {
        let at = |i: usize| {
            let t = i as f32 / STEPS as f32;
            let mix = |a: f32, b: f32, c: f32| a * (1.0 - t) * (1.0 - t) + 2.0 * b * t * (1.0 - t) + c * t * t;
            (mix(foot.0, bend.0, tip.0), mix(foot.1, bend.1, tip.1))
        };
        p.extend((0..STEPS).map(|i| stick(at(i), at(i + 1), T)));
    }
    p
}

/// How far the orbit around the icon of a tab leans, and how flat it looks from the side.
const LEAN: f32 = -0.42;
const FLAT: f32 = 0.31;

/// Half of that orbit, `t` thick: the one in front of the icon, or the one behind it. In pixels, like what follows.
pub fn orbit(c: Point, r: f32, t: f32, near: bool) -> Vec<Point> {
    let from = if near { 0.0 } else { 180.0 };
    let (sin, cos) = LEAN.sin_cos();
    band((0.0, 0.0), (r, r * FLAT), t, from, from + 180.0).into_iter().map(|(x, y)| (c.0 + x * cos - y * sin, c.1 + x * sin + y * cos)).collect()
}

/// Where a moon stands on it; from 0 to 180 degrees it is in front of the icon.
pub fn on_orbit(c: Point, r: f32, turn: f32) -> Point {
    let ((s, k), (sin, cos)) = (turn.to_radians().sin_cos(), LEAN.sin_cos());
    let (x, y) = (r * k, r * FLAT * s);
    (c.0 + x * cos - y * sin, c.1 + x * sin + y * cos)
}

/// A belt around a planet: `y` = its height, from -1 to 1, and half its thickness `t`; bent like the surface it lies on.
pub fn belt(c: Point, r: f32, y: f32, t: f32) -> Vec<Point> {
    let line = |y: f32, back: bool| {
        // The half width of the ball at that height, a little less so that its edge stays clean.
        let half = (1.0 - y * y).max(0.0).sqrt() * 0.995;
        (0..=16).map(move |i| {
            let at = if back { 1.0 - i as f32 / 8.0 } else { i as f32 / 8.0 - 1.0 };
            let (x, y) = (at * half, y + 0.16 * (1.0 - at * at) * half);
            let (sin, cos) = LEAN.sin_cos();
            (c.0 + r * (x * cos - y * sin), c.1 + r * (x * sin + y * cos))
        })
    };
    line(y - t, false).chain(line(y + t, true)).collect()
}

/// A waning moon, for what is asleep.
pub fn crescent(c: Point, r: f32) -> Vec<Point> {
    // Two circles that meet at the tips: the edge of the moon, and the shadow on it.
    let mut p = along(c, (r, r), 0.0, 40.0, 290.0);
    let (a, b) = (p[p.len() - 1], p[0]);
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    for i in 1..12 {
        let t = i as f32 / 12.0;
        let pull = 1.6 * t * (1.0 - t);
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        p.push((x + (c.0 - mid.0) * pull, y + (c.1 - mid.1) * pull));
    }
    p
}

/// A star with four points.
pub fn star(c: Point, r: f32) -> Vec<Point> {
    (0..8)
        .map(|i| {
            let ((sin, cos), r) = ((i as f32 * 45.0).to_radians().sin_cos(), if i % 2 == 0 { r } else { r * 0.36 });
            (c.0 + r * cos, c.1 + r * sin)
        })
        .collect()
}
