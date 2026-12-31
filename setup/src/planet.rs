//! The night sky behind the installer: the Milky Way over dark hills, and a planet with rings.
use crate::scene::*;

const INK: u32 = 0x041420;
const DEEP: u32 = 0x042631;
const TEAL: u32 = 0x4b7273;
const MIST: u32 = 0x86b9b1;
const SILVER: u32 = 0xcfd6d6;

/// Its pixels as 0x00RRGGBB. `heat` (0 to 1) makes the planet and the band of stars glow.
pub fn render(heat: f32, w: usize, h: usize) -> Vec<u32> {
    let (k, ar) = (1.0 / h as f32, w as f32 / h as f32);
    paint(w, h, move |x, y| at(x * k, y * k, ar, heat))
}

fn at(x: f32, y: f32, ar: f32, heat: f32) -> [f32; 3] {
    let power = 0.45 + heat * 1.1; // 1 at medium heat
    let mut c = ramp(&[0x020a12, INK, DEEP, 0x0f3d48, 0x356266], (y / 0.88).powf(1.45));

    // the Milky Way, from the lower left to the upper right
    let along = x * 0.80 - y * 0.60;
    let across = x * 0.60 + y * 0.80 - (0.44 + ar * 0.18) + (fbm(along * 2.0 + 3.0, 6.0, 3) - 0.47) * 0.16;
    let cloud = fbm(x * 3.4 + 2.0, y * 3.4 + 5.0, 6);
    let lane = smooth(0.40, 0.62, fbm(along * 5.0 + 9.0, across * 9.0 + 2.0, 5));
    let band = (-(across / 0.17).powi(2)).exp();
    let mist = band * smooth(0.28, 0.72, cloud) * (1.0 - 0.62 * lane * (-(across / 0.07).powi(2)).exp());
    c = add(c, mix(hex(TEAL), hex(SILVER), smooth(0.45, 0.8, cloud) * band), mist * 0.62 * (0.6 + 0.4 * power));

    // stars, closer together inside the band
    let dim = smooth(0.90, 0.35, y);
    c = add(c, [0.92, 1.0, 0.98], stars(x, y, 0.15) * dim);
    c = add(c, [0.85, 0.97, 0.95], stars(x * 1.9 + 4.0, y * 1.9 + 1.0, 0.10 + 0.34 * band) * dim * 0.7);
    c = add(c, [0.95, 1.0, 1.0], stars(x * 3.1 + 1.0, y * 3.1 + 7.0, 0.30 * band) * dim * 0.5);

    // three falling stars
    for (sx, sy, len) in [(ar * 0.20, 0.13, 0.17), (ar * 0.47, 0.055, 0.10), (ar * 0.36, 0.30, 0.07)] {
        let (px, py) = (x - sx, y - sy);
        let t = (px * 0.86 + py * 0.51) / len; // 0 at the tail, 1 at the head
        let d = (py * 0.86 - px * 0.51).abs();
        if (0.0..=1.0).contains(&t) {
            c = add(c, hex(0xe9f2f0), smooth(0.0022 * t + 0.0004, 0.0, d) * t * t);
        }
    }

    // the planet: its glow, the far half of the rings, the globe, and the near half
    let r = 0.155;
    let (dx, dy) = (x - ar * 0.785, y - 0.385);
    let far = dx.hypot(dy);
    c = add(c, hex(MIST), (-(far - r).max(0.0) * 9.0 / power).exp() * 0.30 * power);
    let (rx, ry) = (dx * 0.94 + dy * 0.34, dy * 0.94 - dx * 0.34); // tilted
    let ring = rx.hypot(ry / 0.24) / r;
    let grooves = 0.55 + 0.45 * noise(ring * 34.0, 3.0);
    let gap = 1.0 - 0.85 * (-((ring - 1.86) / 0.035).powi(2)).exp();
    let rings = smooth(1.32, 1.40, ring) * smooth(2.32, 2.16, ring) * grooves * gap;
    let ring_color = mix(hex(TEAL), hex(0xe4ebe9), smooth(1.35, 1.75, ring) * smooth(2.4, 1.8, ring));
    if ry < 0.0 {
        c = mix(c, ring_color, rings * 0.80);
    }
    if far < r + 0.004 {
        let (nx, ny) = (dx / r, dy / r);
        let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
        let light = (-0.62 * nx - 0.46 * ny + 0.63 * nz).max(0.0);
        // bands of clouds that follow the tilt
        let lat = ry / r;
        let wave = (fbm(rx / r * 1.6 + 5.0, lat * 7.0, 4) - 0.47) * 0.30;
        let strip = fbm((lat + wave) * 5.2 + 20.0, 1.0, 4);
        let skin = ramp(&[0x123f49, TEAL, 0x6fa29d, MIST, SILVER], smooth(0.22, 0.74, strip));
        let mut g = mix([0.008, 0.035, 0.055], skin, light.powf(0.85) * (0.80 + 0.20 * power.min(1.2)));
        // the shadow of the rings on the globe, and the thin air at its lit edge
        let shade = (-((lat - 0.20 + nz * 0.05) / 0.045).powi(2)).exp();
        g = mix(g, hex(INK), shade * 0.55 * smooth(0.05, 0.4, light));
        g = add(g, hex(MIST), (1.0 - nz).powi(3) * smooth(0.0, 0.5, light + 0.15) * 0.75);
        c = mix(c, g, smooth(r + 0.0015, r - 0.0015, far));
    }
    if ry >= 0.0 {
        c = mix(c, ring_color, rings * 0.88);
    }

    // a small moon
    let (mx, my) = (x - ar * 0.625, y - 0.165);
    let m = mx.hypot(my);
    if m < 0.024 {
        let nz = (1.0 - (m / 0.024).powi(2)).max(0.0).sqrt();
        let light = (-0.62 * mx / 0.024 - 0.46 * my / 0.024 + 0.63 * nz).max(0.0);
        c = mix(c, mix(hex(DEEP), hex(SILVER), light), smooth(0.024, 0.0225, m));
    }

    // haze over the horizon and two rows of hills
    let hills = ridge(x, 11.0, 0.93, 0.19, 1.9);
    if y > hills {
        let fog = smooth(hills + 0.16, hills, y);
        c = mix(hex(0x072531), hex(0x113c46), fog * 0.8);
    }
    let near = ridge(x, 37.0, 1.02, 0.18, 3.0) - 0.010 * noise(x * 110.0, 2.0);
    if y > near {
        c = mix(hex(0x041722), hex(0x010709), smooth(near, 1.0, y));
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planet_menyala() {
        let [dim, bright] = [0.0, 1.0].map(|heat| render(heat, 160, 90).iter().map(|p| (p >> 8 & 0xff) as u64).sum::<u64>());
        assert!(dim > 0 && bright > dim);
    }
}
