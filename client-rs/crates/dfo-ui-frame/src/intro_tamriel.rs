//! The intro film's continent (`src/ui/intro/introTamriel.js`) and the seeded noise and authored Iliac Bay it reads
//! (`src/ui/intro/introMap.js`). One field on the 320x200 picture grid: the albedo with the height in alpha (0 the sea),
//! the provinces' border mask and each texel's province. Pure and deterministic, so the same continent every boot.
//!
//! The authored geography (`world/tamriel/tamrielGeography.js`: the province rings, the mountain ranges, the Imperial
//! City's seat) is not ported to Rust yet, so [`build_tamriel_field`] takes it as a [`Geography`]. Its home is a world
//! crate (the one that ports `tamrielGeography.js` and `tamrielFrame.js`), not this UI crate. The labels, the rivers
//! and the city specks the JS also exports are plain reads of that geography and go with it.

/// `INTRO_MAP_SEED`: a constant, so two shots of the film are one continent.
pub const INTRO_MAP_SEED: u32 = 0x111ac;
pub const PICTURE_W: usize = 320;
pub const PICTURE_H: usize = 200;
pub const PIXELS_PER_PICTURE_UNIT: f64 = 18.75;
pub const KM_PER_PIXEL: f64 = 0.8192;
/// `BAY_ORIGIN`: the Bay's authored fit on the Tamriel grid, in Bay pixels.
pub const BAY_ORIGIN: [f64; 2] = [862.0, 975.0];
pub const FIELD_PX: usize = 4;
pub const FIELD_W: usize = PICTURE_W * FIELD_PX;
pub const FIELD_H: usize = PICTURE_H * FIELD_PX;
/// Metres a picture unit.
pub const UNIT_M: f64 = KM_PER_PIXEL * PIXELS_PER_PICTURE_UNIT * 1000.0;
/// Metres of height a field byte stands for.
pub const BYTE_M: f64 = 28.0;
/// The lowest land byte.
pub const SHORE: f64 = 6.0;
/// The film's own city stands on ground flattened this far round it (units).
pub const CITY_FLAT_UNITS: f64 = 2.4;
const BAY_FIELD_UNITS: f64 = 38.0;
const BAY_BLEND: f64 = 3.5;
const FOOTHILLS: f64 = 1.9;

/// The Bay's rectangle on the picture grid at the authored fit: 1000 x 500 Bay pixels.
pub const BAY_RECT: [f64; 4] = [
    BAY_ORIGIN[0] / PIXELS_PER_PICTURE_UNIT,
    BAY_ORIGIN[1] / PIXELS_PER_PICTURE_UNIT,
    (BAY_ORIGIN[0] + 1000.0) / PIXELS_PER_PICTURE_UNIT,
    (BAY_ORIGIN[1] + 500.0) / PIXELS_PER_PICTURE_UNIT,
];

/// One province's land as the film paints it: open ground, woods, dry country, uplands (RGB), how much is forest, the
/// dry country's direction `[x, y]` and reach, and its share of standing water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProvinceLand {
    pub open: [f64; 3],
    pub wood: f64,
    pub woods: [f64; 3],
    pub drylands: [f64; 3],
    pub dry: [f64; 3],
    pub high: [f64; 3],
    pub marsh: f64,
}

const fn land(
    open: [f64; 3],
    wood: f64,
    woods: [f64; 3],
    drylands: [f64; 3],
    dry: [f64; 3],
    high: [f64; 3],
    marsh: f64,
) -> ProvinceLand {
    ProvinceLand { open, wood, woods, drylands, dry, high, marsh }
}

/// `PROVINCE_LAND`, by province key.
pub const PROVINCE_LAND: [(&str, ProvinceLand); 9] = [
    (
        "HighRock",
        land([92., 116., 62.], 0.45, [48., 76., 40.], [116., 112., 74.], [0., -1., 0.25], [104., 100., 78.], 0.),
    ),
    (
        "Hammerfell",
        land([140., 132., 88.], 0.12, [74., 92., 50.], [182., 158., 114.], [-0.3, 1., 0.9], [156., 120., 84.], 0.),
    ),
    (
        "Skyrim",
        land([110., 116., 96.], 0.5, [46., 66., 52.], [150., 150., 140.], [0., -1., 0.55], [128., 128., 122.], 0.),
    ),
    (
        "Morrowind",
        land([112., 98., 80.], 0.25, [74., 84., 56.], [92., 80., 70.], [-1., -0.4, 0.7], [86., 72., 64.], 0.04),
    ),
    (
        "Imperial",
        land([96., 132., 64.], 0.42, [40., 82., 40.], [128., 132., 78.], [-1., 0.2, 0.3], [96., 104., 70.], 0.02),
    ),
    ("BlackMarsh", land([70., 88., 50.], 0.6, [40., 60., 36.], [86., 90., 58.], [0., -1., 0.2], [74., 82., 56.], 0.2)),
    (
        "Elsweyr",
        land([150., 138., 88.], 0.25, [62., 96., 44.], [170., 128., 86.], [0., -1., 0.95], [160., 110., 76.], 0.),
    ),
    ("Valenwood", land([62., 104., 46.], 0.82, [30., 70., 30.], [92., 112., 58.], [0., 0., 0.], [70., 96., 54.], 0.03)),
    (
        "Sumurset",
        land([124., 150., 78.], 0.3, [58., 98., 52.], [186., 170., 112.], [1., 0., 0.35], [190., 188., 176.], 0.),
    ),
];

pub fn province_land(key: &str) -> Option<&'static ProvinceLand> {
    PROVINCE_LAND.iter().find(|(k, _)| *k == key).map(|(_, l)| l)
}

/// The authored geography the field reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Geography {
    /// `provinceRings()`: each province's key and its rings (picture units).
    pub provinces: Vec<(String, Vec<Vec<[f64; 2]>>)>,
    /// `MOUNTAIN_RANGES`: band width, gain and the spine's points.
    pub ranges: Vec<(f64, f64, Vec<[f64; 2]>)>,
    /// The Imperial Province's seat.
    pub imperial_city: [f64; 2],
}

// ── introMap.js: the noise and the authored Bay ──

/// `lcg`: the one LCG (pixelGround's constants).
pub fn lcg(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        s as f64 / 4294967296.0
    }
}

/// `makeNoise`: a seeded 256x256 value-noise lattice (stored as f32, as the JS's Float32Array), smoothstep-sampled
/// and wrapped.
pub struct Noise(Vec<f32>);

impl Noise {
    pub fn new(seed: u32) -> Noise {
        let mut rnd = lcg(seed);
        Noise((0..256 * 256).map(|_| rnd() as f32).collect())
    }

    fn at(&self, x: i64, y: i64) -> f64 {
        self.0[((y & 255) * 256 + (x & 255)) as usize] as f64
    }

    pub fn sample(&self, x: f64, y: f64) -> f64 {
        let (xi, yi) = (x.floor(), y.floor());
        let (xf, yf) = (x - xi, y - yi);
        let (u, v) = (xf * xf * (3.0 - 2.0 * xf), yf * yf * (3.0 - 2.0 * yf));
        let (xi, yi) = (xi as i64, yi as i64);
        let (a, b, c, d) = (self.at(xi, yi), self.at(xi + 1, yi), self.at(xi, yi + 1), self.at(xi + 1, yi + 1));
        a + (b - a) * u + (c + (d - c) * u - (a + (b - a) * u)) * v
    }
}

/// `octaveNoise` with the JS defaults' lacunarity 2 and gain 0.5: 0..1.
pub fn octave_noise(n: &Noise, x: f64, y: f64, oct: u32) -> f64 {
    let (mut sum, mut amp, mut norm, mut f) = (0.0, 1.0, 0.0, 1.0);
    for _ in 0..oct {
        sum += amp * n.sample(x * f, y * f);
        norm += amp;
        amp *= 0.5;
        f *= 2.0;
    }
    sum / norm
}

/// `ridged`: the fold that turns hills into ranges.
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

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let k = clamp01((v - a) / (b - a));
    k * k * (3.0 - 2.0 * k)
}

/// A stroke carving sea out of the Bay's landmass (normalised units).
enum Stroke {
    West { x: f64, wobble: f64, period: f64 },
    Capsule { x0: f64, y0: f64, x1: f64, y1: f64, r0: f64, r1: f64 },
    Disc { x: f64, y: f64, r: f64 },
}

/// `STROKES`, west to east: the Eltheric Ocean, the mouth, the throat, the head, Ilessan's and Tigonus's bites, Abibon.
// the Ilessan disc sits at y 0.318, an authored number, not 1/pi
#[allow(clippy::approx_constant)]
const STROKES: [Stroke; 7] = [
    Stroke::West { x: 0.15, wobble: 0.055, period: 2.3 },
    Stroke::Capsule { x0: 0.1, y0: 0.5, x1: 0.42, y1: 0.48, r0: 0.23, r1: 0.15 },
    Stroke::Capsule { x0: 0.42, y0: 0.48, x1: 0.7, y1: 0.44, r0: 0.15, r1: 0.088 },
    Stroke::Disc { x: 0.735, y: 0.432, r: 0.092 },
    Stroke::Disc { x: 0.33, y: 0.318, r: 0.078 },
    Stroke::Disc { x: 0.47, y: 0.648, r: 0.07 },
    Stroke::Capsule { x0: 0.17, y0: 0.7, x1: 0.3, y1: 0.665, r0: 0.055, r1: 0.038 },
];
/// `BALFIERA`: land put back after every cut.
pub const BALFIERA: [f64; 3] = [0.452, 0.47, 0.052];

/// `capsuleDist`: negative inside.
pub fn capsule_dist(px: f64, py: f64, [x0, y0, x1, y1, r0, r1]: [f64; 6]) -> f64 {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len2 = dx * dx + dy * dy;
    let len2 = if len2 == 0.0 { 1e-9 } else { len2 };
    let t = clamp01(((px - x0) * dx + (py - y0) * dy) / len2);
    (px - (x0 + dx * t)).hypot(py - (y0 + dy * t)) - (r0 + (r1 - r0) * t)
}

/// `seaDistance`: how far `(nx, ny)` is outside the water, normalised; negative at sea.
pub fn sea_distance(nx: f64, ny: f64) -> f64 {
    let mut d: f64 = 1.0;
    for s in &STROKES {
        let sd = match *s {
            Stroke::West { x, wobble, period } => nx - (x + wobble * (ny * std::f64::consts::PI * period).sin()),
            Stroke::Capsule { x0, y0, x1, y1, r0, r1 } => capsule_dist(nx, ny, [x0, y0, x1, y1, r0, r1]),
            Stroke::Disc { x, y, r } => (nx - x).hypot(ny - y) - r,
        };
        d = d.min(sd);
    }
    let bd = (nx - BALFIERA[0]).hypot(ny - BALFIERA[1]) - BALFIERA[2];
    if -bd > d {
        -bd
    } else {
        d
    }
}

// ── introTamriel.js: the field ──

/// `segmentDistance`.
pub fn segment_distance(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (vx, vz) = (bx - ax, bz - az);
    let len2 = vx * vx + vz * vz;
    let t = if len2 > 0.0 { (((px - ax) * vx + (pz - az) * vz) / len2).clamp(0.0, 1.0) } else { 0.0 };
    (px - (ax + vx * t)).hypot(pz - (az + vz * t))
}

/// `pictureToFilm`: a picture point in the film's metres, the Imperial City at the origin.
pub fn picture_to_film(g: &Geography, px: f64, py: f64) -> [f64; 2] {
    [(px - g.imperial_city[0]) * UNIT_M, (py - g.imperial_city[1]) * UNIT_M]
}

/// `fillRing`: even-odd scanline fill of a ring into `out` where it covers a texel's centre.
pub fn fill_ring(out: &mut [u8], w: usize, h: usize, ring: &[[f64; 2]], value: u8, px: f64) {
    let mut xs: Vec<f64> = Vec::new();
    for y in 0..h {
        let cy = (y as f64 + 0.5) / px;
        xs.clear();
        let mut j = ring.len().wrapping_sub(1);
        for (i, a) in ring.iter().enumerate() {
            let b = ring[j];
            if (a[1] > cy) != (b[1] > cy) {
                xs.push(a[0] + ((cy - a[1]) * (b[0] - a[0])) / (b[1] - a[1]));
            }
            j = i;
        }
        dfo_js::sort_by(&mut xs, |p, q| p - q);
        for pair in xs.chunks_exact(2) {
            let x0 = (pair[0] * px - 0.5).ceil().max(0.0);
            let x1 = (pair[1] * px - 0.5).floor().min(w as f64 - 1.0);
            let mut x = x0;
            while x <= x1 {
                out[y * w + x as usize] = value;
                x += 1.0;
            }
        }
    }
}

/// Two-pass chamfer distance (1 and sqrt 2, stored as f32) to the nearest seed texel, with that seed's index.
fn chamfer(seed: &[u8], w: usize, h: usize) -> (Vec<f32>, Vec<i32>) {
    let mut d: Vec<f32> = seed.iter().map(|&s| if s != 0 { 0.0 } else { 1e9 }).collect();
    let mut near: Vec<i32> = seed.iter().enumerate().map(|(i, &s)| if s != 0 { i as i32 } else { -1 }).collect();
    let r = std::f64::consts::SQRT_2;
    let relax = |d: &mut Vec<f32>, near: &mut Vec<i32>, i: usize, j: usize, c: f64| {
        let v = d[j] as f64 + c;
        if v < d[i] as f64 {
            d[i] = v as f32;
            near[i] = near[j];
        }
    };
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if x > 0 {
                relax(&mut d, &mut near, i, i - 1, 1.0);
            }
            if y > 0 {
                relax(&mut d, &mut near, i, i - w, 1.0);
                if x > 0 {
                    relax(&mut d, &mut near, i, i - w - 1, r);
                }
                if x < w - 1 {
                    relax(&mut d, &mut near, i, i - w + 1, r);
                }
            }
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            if x < w - 1 {
                relax(&mut d, &mut near, i, i + 1, 1.0);
            }
            if y < h - 1 {
                relax(&mut d, &mut near, i, i + w, 1.0);
                if x < w - 1 {
                    relax(&mut d, &mut near, i, i + w + 1, r);
                }
                if x > 0 {
                    relax(&mut d, &mut near, i, i + w - 1, r);
                }
            }
        }
    }
    (d, near)
}

/// A separable box blur of an RGB field over the `mask` texels, radius `r` (f32 storage, as the JS).
fn blur_rgb(rgb: &[f32], mask: &[u8], w: usize, h: usize, r: usize) -> Vec<f32> {
    let pass = |src: &[f32], dst: &mut [f32], horizontal: bool| {
        let (lines, n) = if horizontal { (h, w) } else { (w, h) };
        for a in 0..lines {
            let at = |b: usize| if horizontal { a * w + b } else { b * w + a };
            let mut sum = [0f64; 3];
            let mut cnt = 0i64;
            let add = |sum: &mut [f64; 3], cnt: &mut i64, i: usize, sign: f64| {
                if mask[i] != 0 {
                    for c in 0..3 {
                        sum[c] += sign * src[i * 3 + c] as f64;
                    }
                    *cnt += sign as i64;
                }
            };
            for b in 0..n.min(r) {
                add(&mut sum, &mut cnt, at(b), 1.0);
            }
            for b in 0..n {
                if b + r < n {
                    add(&mut sum, &mut cnt, at(b + r), 1.0);
                }
                if b > r {
                    add(&mut sum, &mut cnt, at(b - r - 1), -1.0);
                }
                let i = at(b);
                for c in 0..3 {
                    dst[i * 3 + c] = if cnt > 0 { (sum[c] / cnt as f64) as f32 } else { src[i * 3 + c] };
                }
            }
        }
    };
    let mut tmp = vec![0f32; rgb.len()];
    let mut out = vec![0f32; rgb.len()];
    pass(rgb, &mut tmp, true);
    pass(&tmp, &mut out, false);
    out
}

/// `buildTamrielField`'s answer.
#[derive(Debug, Clone, PartialEq)]
pub struct TamrielField {
    pub w: usize,
    pub h: usize,
    /// The albedo, the height in alpha (0 the sea, [`SHORE`] and up the land).
    pub rgba: Vec<u8>,
    /// 0..255 where two provinces meet.
    pub border: Vec<u8>,
    /// Each texel's province index + 1 (0 the sea).
    pub province: Vec<u8>,
}

/// JS `Math.round` for the byte writes: halves go up.
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// `buildTamrielField`: the continent at `w` x `h` texels (the film's is [`FIELD_W`] x [`FIELD_H`]).
pub fn build_tamriel_field(g: &Geography, w: usize, h: usize, seed: u32) -> TamrielField {
    let px = w as f64 / PICTURE_W as f64;
    let n = w * h;
    let mut id = vec![0u8; n];
    for (k, (_, rings)) in g.provinces.iter().enumerate() {
        for r in rings {
            fill_ring(&mut id, w, h, r, k as u8 + 1, px);
        }
    }
    let land: Vec<u8> = id.iter().map(|&v| (v != 0) as u8).collect();
    let sea: Vec<u8> = id.iter().map(|&v| (v == 0) as u8).collect();
    let (to_sea, _) = chamfer(&sea, w, h);
    let (to_land, to_land_near) = chamfer(&land, w, h);
    let coast_n = Noise::new(seed ^ 0x7a31);
    let hill_n = Noise::new(seed ^ 0x9e37);
    let range_n = Noise::new(seed ^ 0x51ed);
    let tint_n = Noise::new(seed ^ 0x2545);
    let mut sd = vec![0f32; n];
    let mut prov = vec![0u8; n];
    let [bx0, by0, bx1, by1] = BAY_RECT;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let (ux, uy) = ((x as f64 + 0.5) / px, (y as f64 + 0.5) / px);
            let mut s = if id[i] != 0 { to_sea[i] as f64 } else { -(to_land[i] as f64) } / px;
            prov[i] = if id[i] != 0 {
                id[i]
            } else if to_land_near[i] >= 0 {
                id[to_land_near[i] as usize]
            } else {
                0
            };
            if ux > bx0 && ux < bx1 && uy > by0 && uy < by1 {
                let edge = (ux - bx0).min(bx1 - ux).min(uy - by0).min(by1 - uy);
                let k = smooth(0.0, BAY_BLEND, edge);
                if k > 0.0 {
                    let bay = sea_distance((ux - bx0) / (bx1 - bx0), (uy - by0) / (by1 - by0)) * BAY_FIELD_UNITS;
                    s += (bay - s) * k;
                }
            }
            if s.abs() < 10.0 {
                let near = (-s.abs() * 0.55).exp();
                s += (octave_noise(&coast_n, ux * 0.09, uy * 0.09, 4) - 0.5) * 3.2 * near
                    + (octave_noise(&coast_n, ux * 0.42, uy * 0.42, 3) - 0.5) * 1.5 * near
                    + (octave_noise(&coast_n, ux * 1.6, uy * 1.6, 2) - 0.5) * 0.45 * near;
            }
            sd[i] = s as f32;
        }
    }

    // the ranges, each over its own box, eased out over the film's wider foothills
    let mut lift = vec![0f32; n];
    for (rw, gain, pts) in &g.ranges {
        let band = rw * FOOTHILLS;
        let (mut mx0, mut my0, mut mx1, mut my1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in pts {
            (mx0, my0, mx1, my1) = (mx0.min(p[0]), my0.min(p[1]), mx1.max(p[0]), my1.max(p[1]));
        }
        let x0 = ((mx0 - band) * px).floor().max(0.0) as i64;
        let x1 = ((mx1 + band) * px).ceil().min(w as f64 - 1.0) as i64;
        let y0 = ((my0 - band) * px).floor().max(0.0) as i64;
        let y1 = ((my1 + band) * px).ceil().min(h as f64 - 1.0) as i64;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (ux, uy) = ((x as f64 + 0.5) / px, (y as f64 + 0.5) / px);
                let d = pts
                    .windows(2)
                    .map(|s| segment_distance(ux, uy, s[0][0], s[0][1], s[1][0], s[1][1]))
                    .fold(f64::INFINITY, f64::min);
                if d < band {
                    let k = 1.0 - d / band;
                    let v = gain * k * k * (3.0 - 2.0 * k);
                    let i = y as usize * w + x as usize;
                    if v > lift[i] as f64 {
                        lift[i] = v as f32;
                    }
                }
            }
        }
    }

    // the ground's colour by province, run together at the borders
    let wood_n = Noise::new(seed ^ 0x3c6e);
    let dry_n = Noise::new(seed ^ 0x1f83);
    let marsh_n = Noise::new(seed ^ 0x6b21);
    let mut raw = vec![0f32; n * 3];
    let mut land_now = vec![0u8; n];
    let mut marsh = vec![0u8; n];
    let none = ProvinceLand {
        open: [0.; 3],
        wood: 0.,
        woods: [0.; 3],
        drylands: [0.; 3],
        dry: [0.; 3],
        high: [0.; 3],
        marsh: 0.,
    };
    let lands: Vec<&ProvinceLand> = g.provinces.iter().map(|(k, _)| province_land(k).unwrap_or(&none)).collect();
    let bounds: Vec<[f64; 4]> = g
        .provinces
        .iter()
        .map(|(_, rings)| {
            let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            for q in rings.iter().flatten() {
                (x0, y0, x1, y1) = (x0.min(q[0]), y0.min(q[1]), x1.max(q[0]), y1.max(q[1]));
            }
            let or1 = |v: f64| if v == 0.0 { 1.0 } else { v };
            [(x0 + x1) / 2.0, (y0 + y1) / 2.0, or1((x1 - x0) / 2.0), or1((y1 - y0) / 2.0)]
        })
        .collect();
    let pk = |p: u8| (p.max(1) - 1) as usize;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let (ux, uy) = ((x as f64 + 0.5) / px, (y as f64 + 0.5) / px);
            land_now[i] = (sd[i] > 0.0) as u8;
            let k = pk(prov[i]);
            let (l, [cx, cy, rx, ry]) = (lands[k], bounds[k]);
            let along = ((ux - cx) / rx) * l.dry[0] + ((uy - cy) / ry) * l.dry[1];
            let dry = l.dry[2] * smooth(-0.4, 0.8, along + (octave_noise(&dry_n, ux * 0.12, uy * 0.12, 3) - 0.5) * 1.2);
            let wood = smooth(0.08, 0.0, octave_noise(&wood_n, ux * 0.3, uy * 0.3, 4) - (1.0 - l.wood) * 0.9 - 0.08)
                * (1.0 - dry);
            if l.marsh > 0.0
                && sd[i] as f64 > 0.6
                && octave_noise(&marsh_n, ux * 1.4, uy * 1.4, 3) > 1.0 - l.marsh * 1.6
            {
                marsh[i] = 1;
            }
            for c in 0..3 {
                raw[i * 3 + c] =
                    (l.open[c] + (l.drylands[c] - l.open[c]) * dry + (l.woods[c] - l.open[c]) * wood) as f32;
            }
        }
    }
    let ground = blur_rgb(&raw, &land_now, w, h, js_round(px * 1.5).max(1.0) as usize);

    let mut rgba = vec![0u8; n * 4];
    let mut border = vec![0u8; n];
    let [icx, icy] = g.imperial_city;
    let byte = |v: f64| js_round(v).clamp(0.0, 255.0) as u8;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let (ux, uy) = ((x as f64 + 0.5) / px, (y as f64 + 0.5) / px);
            let s = sd[i] as f64;
            if s <= 0.0 || marsh[i] != 0 {
                let deep = if s > 0.0 { 0.0 } else { clamp01(-s / 4.0) };
                // the JS writes these floats into a Uint8Array, which truncates
                rgba[i * 4] = (18.0 + (1.0 - deep) * 34.0) as u8;
                rgba[i * 4 + 1] = (46.0 + (1.0 - deep) * 52.0) as u8;
                rgba[i * 4 + 2] = (70.0 + (1.0 - deep) * 44.0) as u8;
                rgba[i * 4 + 3] = 0;
                continue;
            }
            let inland = clamp01(s / 7.0);
            let up = lift[i] as f64;
            let hills = octave_noise(&hill_n, ux * 0.35, uy * 0.35, 4);
            let uplands = octave_noise(&hill_n, ux * 0.06 + 31.0, uy * 0.06 + 17.0, 3);
            let mut z = SHORE
                + 22.0 * inland.powf(0.7)
                + hills * 26.0 * (0.25 + 0.75 * inland)
                + smooth(0.5, 0.8, uplands) * 46.0 * inland;
            if up > 0.0 {
                z += up * (0.55 + 0.45 * ridged(&range_n, ux * 0.45, uy * 0.45, 4)) * 200.0 * clamp01(s / 2.0);
            }
            let dc = (ux - icx).hypot(uy - icy);
            z += (SHORE + 2.0 - z) * (1.0 - smooth(CITY_FLAT_UNITS * 0.6, CITY_FLAT_UNITS * 1.6, dc));
            let zb = js_round(z).clamp(SHORE, 255.0);
            let key = g.provinces[pk(prov[i])].0.as_str();
            let hi = lands[pk(prov[i])].high;
            let upl = smooth(44.0, 112.0, zb);
            let rock = smooth(110.0, 170.0, zb);
            let snow_line = match key {
                "Skyrim" => 128.0 - 60.0 * smooth(40.0, 18.0, uy),
                "HighRock" => 150.0,
                "Morrowind" => 236.0,
                _ => 176.0,
            };
            let snow = smooth(snow_line, snow_line + 30.0, zb + (tint_n.sample(ux * 3.0, uy * 3.0) - 0.5) * 30.0);
            let tint = (octave_noise(&tint_n, ux * 0.6, uy * 0.6, 3) - 0.5) * 0.18
                + (tint_n.sample(ux * 7.3, uy * 7.3) - 0.5) * 0.12;
            let mut col = [0f64; 3];
            for c in 0..3 {
                let gr = ground[i * 3 + c] as f64;
                let mut v = gr + (hi[c] - gr) * upl;
                v += ([118.0, 110.0, 100.0][c] - v) * rock;
                v += ([226.0, 230.0, 236.0][c] - v) * snow;
                col[c] = v;
            }
            let strand = 1.0 - smooth(0.05, 0.35, s);
            for (c, t) in [172.0, 158.0, 120.0].into_iter().enumerate() {
                col[c] += (t - col[c]) * strand * 0.7;
            }
            rgba[i * 4] = byte(col[0] * (1.0 + tint));
            rgba[i * 4 + 1] = byte(col[1] * (1.0 + tint));
            rgba[i * 4 + 2] = byte(col[2] * (1.0 + tint * 0.8));
            rgba[i * 4 + 3] = zb as u8;
        }
    }
    for y in 1..h.saturating_sub(1) {
        for x in 1..w - 1 {
            let i = y * w + x;
            if land_now[i] == 0 {
                continue;
            }
            let p = prov[i];
            if (land_now[i + 1] != 0 && prov[i + 1] != p) || (land_now[i + w] != 0 && prov[i + w] != p) {
                border[i] = 255;
                border[i + 1] = border[i + 1].max(120);
                border[i + w] = border[i + w].max(120);
            }
        }
    }
    for i in 0..n {
        if land_now[i] == 0 {
            prov[i] = 0;
        }
    }
    TamrielField { w, h, rgba, border, province: prov }
}

/// `fieldColourAt`: the albedo at a picture point (nearest texel).
pub fn field_colour_at(f: &TamrielField, ux: f64, uy: f64) -> [u8; 3] {
    let px = f.w as f64 / PICTURE_W as f64;
    let x = (ux * px).floor().clamp(0.0, f.w as f64 - 1.0) as usize;
    let y = (uy * px).floor().clamp(0.0, f.h as f64 - 1.0) as usize;
    let i = (y * f.w + x) * 4;
    [f.rgba[i], f.rgba[i + 1], f.rgba[i + 2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tamrielGeography.js`'s rings, ranges and Imperial seat, dumped from the JS (authored data, not ARENA2).
    const GEO: &str = r#"{"rings":[["HighRock",[[[60,52],[56,47],[50,42],[46,36],[49,31],[56,28],[66,26],[76,28],[84,25],[94,27],[104,24],[114,26],[118,24],[118,34],[116,46],[116,60],[108,61],[100,62],[94,62],[86,59],[74,58],[62,56]]]],["Hammerfell",[[[92,120],[80,118],[66,116],[54,112],[46,104],[42,92],[43,82],[46,74],[54,73],[66,71],[78,68],[90,66],[94,62],[100,62],[108,61],[116,60],[122,68],[128,78],[130,90],[126,102],[122,112],[108,116]]]],["Skyrim",[[[118,24],[128,21],[138,23],[150,19],[162,22],[174,18],[186,22],[198,20],[206,24],[208,36],[206,50],[204,64],[192,66],[178,68],[160,72],[142,76],[128,78],[122,68],[116,60],[116,46],[118,34]]]],["Morrowind",[[[206,24],[222,24],[226,34],[232,46],[240,56],[254,60],[268,56],[278,44],[284,30],[290,22],[298,30],[302,46],[299,62],[296,78],[292,92],[288,106],[270,106],[252,104],[236,104],[222,88],[212,76],[204,64],[206,50],[208,36]],[[236,36],[246,28],[262,30],[272,40],[266,50],[252,54],[240,48]]]],["Imperial",[[[128,78],[142,76],[160,72],[178,68],[192,66],[204,64],[212,76],[222,88],[236,104],[226,116],[214,128],[203,140],[196,142],[186,134],[172,130],[160,128],[150,128],[138,122],[122,112],[126,102],[130,90]]]],["BlackMarsh",[[[288,106],[284,120],[278,134],[268,148],[258,162],[246,174],[234,180],[222,176],[214,166],[212,160],[206,148],[203,140],[214,128],[226,116],[236,104],[252,104],[270,106]]]],["Elsweyr",[[[196,142],[190,152],[184,164],[176,172],[164,178],[150,178],[142,172],[144,158],[146,144],[150,128],[160,128],[172,130],[186,134]]]],["Valenwood",[[[142,172],[134,176],[122,180],[108,178],[96,172],[84,162],[80,148],[84,134],[92,120],[108,116],[122,112],[138,122],[150,128],[146,144],[144,158]]]],["Sumurset",[[[36,128],[48,124],[60,132],[62,148],[56,164],[44,172],[34,160],[30,142]],[[64,120],[72,116],[74,128],[66,132]]]]],"ranges":[[4,1,[[96,58],[108,54],[116,50]]],[4,0.95,[[90,74],[104,80],[116,90]]],[3,0.9,[[114,30],[116,44],[118,58]]],[3,0.7,[[124,34],[134,46]]],[4,1,[[150,36],[164,42],[176,40]]],[3.5,1,[[134,78],[160,74],[184,70],[200,66]]],[3,0.9,[[208,28],[210,44],[206,58]]],[3,0.9,[[206,68],[216,82],[226,96]]],[3,0.6,[[132,92],[140,104]]],[4,1,[[250,38],[256,42]]],[3,0.8,[[46,144],[50,150]]],[2.5,0.4,[[156,140],[170,146]]]],"imp":[171,99]}"#;

    fn geo() -> Geography {
        let v: serde_json::Value = serde_json::from_str(GEO).unwrap();
        let pt = |q: &serde_json::Value| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap()];
        let pts = |r: &serde_json::Value| r.as_array().unwrap().iter().map(pt).collect::<Vec<_>>();
        Geography {
            provinces: v["rings"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (p[0].as_str().unwrap().to_string(), p[1].as_array().unwrap().iter().map(pts).collect()))
                .collect(),
            ranges: v["ranges"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| (r[0].as_f64().unwrap(), r[1].as_f64().unwrap(), pts(&r[2])))
                .collect(),
            imperial_city: pt(&v["imp"]),
        }
    }

    fn fnv(a: &[u8]) -> u32 {
        a.iter().fold(0x811c9dc5u32, |h, &v| (h ^ v as u32).wrapping_mul(0x01000193))
    }

    #[test]
    fn noise_and_the_bay_match_the_js() {
        let n = Noise::new(INTRO_MAP_SEED);
        assert!((n.sample(3.7, 9.2) - 0.2021781479892727).abs() < 1e-12);
        assert!((octave_noise(&n, 1.3, 2.9, 4) - 0.25592188017985024).abs() < 1e-12);
        assert!((ridged(&n, 5.5, 0.25, 4) - 0.7681459146261815).abs() < 1e-12);
        assert!((sea_distance(0.3, 0.4) - -0.09130853167846711).abs() < 1e-12);
        assert!((sea_distance(0.452, 0.47) - 0.052).abs() < 1e-12, "Balfiera's middle is land");
    }

    /// The JS's `buildTamrielField({ w: 320, h: 200 })`, its three arrays FNV-1a hashed.
    #[test]
    fn the_field_matches_the_js_byte_for_byte() {
        let f = build_tamriel_field(&geo(), 320, 200, INTRO_MAP_SEED);
        assert_eq!((fnv(&f.rgba), fnv(&f.border), fnv(&f.province)), (3742528877, 3673446842, 1840423490));
    }
}
