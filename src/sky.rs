//! A wallpaper in the colors of a storm at night. The tools come from `src/scene.rs`.
use super::*;

const INK: u32 = 0x041420;
const DEEP: u32 = 0x042631;
const TEAL: u32 = 0x4b7273;
const MIST: u32 = 0x86b9b1;

/// One bolt: how bright it is here. It starts at `(bx, top)` and leans by `lean`.
fn bolt(x: f32, y: f32, bx: f32, top: f32, end: f32, lean: f32, seed: f32) -> (f32, f32) {
    if y < top || y > end {
        return (0.0, 0.0);
    }
    let t = y - top;
    let path = |t: f32| bx + lean * t + (fbm(t * 7.0, seed, 3) - 0.45) * 0.20 * smooth(0.0, 0.06, t) + (noise(t * 46.0, seed + 5.0) - 0.5) * 0.016;
    let d = (x - path(t)).abs();
    // It comes out of the clouds, so neither the light nor the bolt starts at an edge.
    let mut core = smooth(0.0030, 0.0004, d) * smooth(0.0, 0.07, t);
    let glow = (-d * 42.0).exp() * smooth(-0.01, 0.16, t);
    // thin branches that leave the bolt and fade
    for k in 0..3 {
        let from = (end - top) * (0.18 + 0.24 * k as f32 + 0.05 * hash(seed as i32, k));
        let s = t - from;
        let long = 0.16 + 0.08 * hash(k, seed as i32);
        if (0.0..long).contains(&s) {
            let side = if (k + seed as i32) % 2 == 0 { 1.0 } else { -1.0 };
            let b = path(from) + side * s * 0.62 + (noise(s * 60.0, seed + k as f32 * 9.0) - 0.5) * 0.020;
            core = core.max(smooth(0.0018, 0.0002, (x - b).abs()) * (1.0 - s / long) * 0.55);
        }
    }
    (core, glow)
}

/// Lightning over hills and a lake.
pub fn badai(x: f32, y: f32, ar: f32) -> Rgb {
    const SHORE: f32 = 0.665;
    let water = y > SHORE;
    let ripple = if water { (noise(x * 9.0, (y - SHORE) * 210.0) - 0.5) * 0.05 * smooth(SHORE, 1.0, y).max(0.15) } else { 0.0 };
    let (sx, sy) = if water { (x + ripple, SHORE - (y - SHORE) * 1.55) } else { (x, y) };

    // clouds, lit from inside on the right
    let lit = (-((sx / ar - 0.74) * 1.9).powi(2) - ((sy - 0.24) * 1.7).powi(2)).exp();
    let cloud = fbm(sx * 1.9 + 4.0, sy * 3.1 + 2.0, 6);
    let mut c = ramp(&[INK, DEEP, 0x1f4b51, TEAL, 0x7aaea7, 0xa9cdc6], lit * 0.74 + (cloud - 0.47) * 0.85 + 0.05);
    let heavy = smooth(0.46, 0.68, fbm(sx * 1.5 + 11.0, sy * 4.2 + 8.0, 5)) * smooth(0.36, 0.02, sy);
    c = mix(c, hex(0x05202c), heavy * 0.86);
    // folds of the clouds near the light
    let fold = fbm(sx * 5.5 + cloud * 2.4, sy * 9.0 + 3.0, 5);
    c = mix(c, hex(0x2a5a5e), smooth(0.44, 0.70, fold) * smooth(0.55, 0.05, sy) * 0.50);

    let mut white = 0.0f32;
    for (bx, top, lean, seed) in [(0.615, 0.05, 0.06, 3.0), (0.705, 0.20, -0.03, 8.0), (0.795, 0.13, 0.16, 14.0), (0.935, 0.09, 0.14, 22.0)] {
        let (core, glow) = bolt(sx, sy, bx * ar, top, SHORE, lean, seed);
        c = add(c, hex(0xa9d6ce), glow * 0.24);
        white = white.max(core);
    }
    c = mix(c, [0.97, 1.0, 1.0], white * if water { 0.0 } else { 1.0 });

    let hills = ridge(sx, 52.0, 0.70, 0.26, 1.7);
    if sy > hills {
        c = mix(hex(0x03141d), hex(0x01080d), smooth(hills, SHORE, sy));
    }
    if water {
        let deep = smooth(SHORE, 1.0, y);
        c = mix(c, hex(0x03161f), 0.52 + 0.22 * deep);
        // the bolts as broken columns of light on the water
        for bx in [0.63, 0.70, 0.84, 0.97] {
            let d = (x - bx * ar).abs();
            let broken = smooth(0.52, 0.80, noise(x * 26.0, y * 190.0));
            c = add(c, hex(0xb5dbd4), smooth(0.055, 0.0, d) * broken * 0.42 * (1.0 - 0.5 * deep));
        }
    }
    // rain far away
    let rain = noise(sx * 150.0 + sy * 22.0, sy * 6.0);
    add(c, hex(MIST), smooth(0.78, 1.0, rain) * lit * 0.10 * if water { 0.0 } else { 1.0 })
}
