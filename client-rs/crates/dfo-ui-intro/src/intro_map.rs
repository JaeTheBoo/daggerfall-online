//! The intro film's authored Iliac Bay, ported from `src/ui/intro/introMap.js`: the strokes that carve the bay out
//! of a landmass (normalised 0..1, x east, y south), the seeded value noise and its octave and ridged sums. Data-free:
//! the front door runs before ARENA2 is read.

/// `INTRO_MAP_SEED`.
pub const INTRO_MAP_SEED: u32 = 0x111ac;

/// One stroke of `STROKES`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stroke {
    /// A meridian with a wobble: everything west of it is sea.
    West {
        x: f64,
        wobble: f64,
        period: f64,
    },
    /// A segment whose radius lerps end to end.
    Capsule {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        r0: f64,
        r1: f64,
    },
    Disc {
        x: f64,
        y: f64,
        r: f64,
    },
}

/// `STROKES`, in cut order: eltheric, mouth, throat, head, ilessan, tigonus, abibon.
// the JS's own numbers; one happens to sit near 1/pi
#[allow(clippy::approx_constant)]
pub const STROKES: [Stroke; 7] = [
    Stroke::West { x: 0.15, wobble: 0.055, period: 2.3 },
    Stroke::Capsule { x0: 0.1, y0: 0.5, x1: 0.42, y1: 0.48, r0: 0.23, r1: 0.15 },
    Stroke::Capsule { x0: 0.42, y0: 0.48, x1: 0.7, y1: 0.44, r0: 0.15, r1: 0.088 },
    Stroke::Disc { x: 0.735, y: 0.432, r: 0.092 },
    Stroke::Disc { x: 0.33, y: 0.318, r: 0.078 },
    Stroke::Disc { x: 0.47, y: 0.648, r: 0.07 },
    Stroke::Capsule { x0: 0.17, y0: 0.7, x1: 0.3, y1: 0.665, r0: 0.055, r1: 0.038 },
];

/// `BALFIERA`: land put back after every cut.
pub const BALFIERA: (f64, f64, f64) = (0.452, 0.47, 0.052);

/// `lcg(seed)`: pixelGround's constants, answering 0..1.
pub fn lcg(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        s as f64 / 4294967296.0
    }
}

/// `makeNoise(seed)`: a 256x256 lattice of f32 randoms, smooth-sampled and wrapped.
#[derive(Clone)]
pub struct Noise {
    g: Vec<f32>,
}

impl Noise {
    pub fn new(seed: u32) -> Noise {
        let mut rnd = lcg(seed);
        Noise { g: (0..256 * 256).map(|_| rnd() as f32).collect() }
    }

    fn at(&self, x: i64, y: i64) -> f64 {
        self.g[((y & 255) * 256 + (x & 255)) as usize] as f64
    }

    pub fn sample(&self, x: f64, y: f64) -> f64 {
        let (xi, yi) = (x.floor(), y.floor());
        let (xf, yf) = (x - xi, y - yi);
        let u = xf * xf * (3.0 - 2.0 * xf);
        let v = yf * yf * (3.0 - 2.0 * yf);
        let (xi, yi) = (xi as i64, yi as i64);
        let (a, b, c, d) = (self.at(xi, yi), self.at(xi + 1, yi), self.at(xi, yi + 1), self.at(xi + 1, yi + 1));
        a + (b - a) * u + (c + (d - c) * u - (a + (b - a) * u)) * v
    }
}

/// `octaveNoise(noise, x, y, oct, lac, gain)`: 0..1.
pub fn octave_noise(n: &Noise, x: f64, y: f64, oct: u32, lac: f64, gain: f64) -> f64 {
    let (mut sum, mut amp, mut norm, mut f) = (0.0, 1.0, 0.0, 1.0);
    for _ in 0..oct {
        sum += amp * n.sample(x * f, y * f);
        norm += amp;
        amp *= gain;
        f *= lac;
    }
    sum / norm
}

/// `ridged(noise, x, y, oct)`.
pub fn ridged(n: &Noise, x: f64, y: f64, oct: u32) -> f64 {
    let (mut sum, mut amp, mut norm, mut f) = (0.0, 1.0, 0.0, 1.0);
    for _ in 0..oct {
        let r = 1.0 - (2.0 * n.sample(x * f, y * f) - 1.0).abs();
        sum += amp * r * r;
        norm += amp;
        amp *= 0.5;
        f *= 2.0;
    }
    sum / norm
}

/// `capsuleDist`: negative inside.
pub fn capsule_dist(px: f64, py: f64, [x0, y0, x1, y1, r0, r1]: [f64; 6]) -> f64 {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let l = dx * dx + dy * dy;
    let len2 = if l == 0.0 { 1e-9 } else { l };
    let t = (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0);
    let (cx, cy) = (x0 + dx * t, y0 + dy * t);
    (px - cx).hypot(py - cy) - (r0 + (r1 - r0) * t)
}

/// `seaDistance(nx, ny)`: negative in the sea, positive on land, before the noise.
pub fn sea_distance(nx: f64, ny: f64) -> f64 {
    let mut d: f64 = 1.0;
    for s in STROKES {
        let sd = match s {
            Stroke::West { x, wobble, period } => nx - (x + wobble * (ny * std::f64::consts::PI * period).sin()),
            Stroke::Capsule { x0, y0, x1, y1, r0, r1 } => capsule_dist(nx, ny, [x0, y0, x1, y1, r0, r1]),
            Stroke::Disc { x, y, r } => (nx - x).hypot(ny - y) - r,
        };
        if sd < d {
            d = sd;
        }
    }
    let bd = (nx - BALFIERA.0).hypot(ny - BALFIERA.1) - BALFIERA.2;
    if -bd > d {
        d = -bd;
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balfiera_is_land_and_the_mouth_is_sea() {
        assert!(sea_distance(0.452, 0.47) > 0.0);
        assert!(sea_distance(0.3, 0.49) < 0.0);
        assert!(sea_distance(0.9, 0.9) > 0.0);
    }

    #[test]
    fn noise_is_in_range_and_tiles() {
        let n = Noise::new(INTRO_MAP_SEED);
        let v = octave_noise(&n, 3.3, 7.7, 5, 2.0, 0.5);
        assert!((0.0..=1.0).contains(&v));
        assert_eq!(n.sample(1.5, 2.25), n.sample(257.5, 258.25));
    }
}
