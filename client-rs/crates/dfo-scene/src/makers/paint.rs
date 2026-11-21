//! The capitals' painted pictures (`src/world/capitalModels.js` capitalArt and its kit, `src/world/imperialArt.js`,
//! `src/world/capitalTreeArt.js`, `src/world/urban/urbanArt.js` urbanPictures): every texel a seeded law, so the native client paints the
//! same stone as the JS, byte for byte.

use std::collections::BTreeMap;

use super::js::{atan2, cos, hypot, round, sin, PI};

/// src/world/capitalShapes.js CAPITAL_ARCHIVE: the capitals' pictures' archive.
pub const CAPITAL_ARCHIVE: u32 = 38400;
/// src/world/urban/urbanRecords.js URBAN_ARCHIVE: the towns' own cut stone.
pub const URBAN_ARCHIVE: u32 = 38500;
/// CAPITAL_ART_SIZE: a picture's side, texels.
const S: i32 = 64;

/// src/world/capitalShapes.js CAPITAL_ART: the capitals' pictures by record.
pub mod art {
    pub const MARBLE: u32 = 0;
    pub const GOLD: u32 = 1;
    pub const WALL_STONE: u32 = 2;
    pub const ROOF: u32 = 3;
    pub const BRIDGE_STONE: u32 = 4;
    pub const DARK: u32 = 5;
    pub const ROCK: u32 = 6;
    pub const BLUE_SLATE: u32 = 7;
    pub const TIMBER: u32 = 8;
    pub const NORD_STONE: u32 = 9;
    pub const OCHRE: u32 = 10;
    pub const BRONZE: u32 = 11;
    pub const CLOTH: u32 = 12;
    pub const BARK: u32 = 14;
    pub const LEAVES: u32 = 15;
    pub const SANDSTONE: u32 = 16;
    pub const TERRACOTTA: u32 = 17;
    pub const MOSS_STONE: u32 = 18;
    pub const HIDE: u32 = 19;
    pub const CANE: u32 = 20;
    pub const FACADE_OCHRE: u32 = 21;
    pub const FACADE_BRICK: u32 = 22;
    pub const FACADE_WHITE: u32 = 23;
    pub const FACADE_STONE: u32 = 24;
    pub const FACADE_TIMBER: u32 = 25;
    pub const GROUND_SHOP: u32 = 26;
    pub const GROUND_ARCADE: u32 = 27;
    pub const WATER: u32 = 28;
    pub const GRAHT_BARK: u32 = 40;
    pub const GRAHT_LEAVES: u32 = 41;
    pub const GRAHT_SPRAY: u32 = 42;
    pub const MH_BARK: u32 = 43;
    pub const MH_LEAVES: u32 = 44;
    pub const MH_SPRAY: u32 = 45;
    pub const PLANTER_BED: u32 = 46;
}

/// CAPITAL_CUT_RECORDS: the pictures a tree hangs as flats, cut by their alpha.
pub const CAPITAL_CUT_RECORDS: [u32; 2] = [art::GRAHT_SPRAY, art::MH_SPRAY];

/// A painted picture, rows top-down as the JS paints it (`{ width, height, data }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    /// src/formats/color32Order.js toColor32: the rows turned bottom-up, as every picture reaches the GL.
    pub fn bottom_up(&self) -> Vec<u8> {
        let row = self.width as usize * 4;
        self.rgba.chunks_exact(row).rev().flatten().copied().collect()
    }
}

type Rgb = [u8; 3];
type Ramp = Vec<Rgb>;
/// A tone law's answer: a value in [0, 1] and the ramp it paints from.
type Tone = (f64, usize);

/// mulberry32 (src/world/capitalModels.js rng): numbers in [0, 1).
pub fn rng(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

/// src/world/capitalTreeArt.js lcg.
fn lcg(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1103515245).wrapping_add(12345);
        s as f64 / 4294967296.0
    }
}

/// Smooth value noise over an `n` x `n` lattice tiling the picture's side (its lattice kept in 32-bit floats).
pub fn noise(seed: u32, n: i32) -> impl Fn(f64, f64) -> f64 {
    let mut r = rng(seed);
    let lat: Vec<f64> = (0..n * n).map(|_| r() as f32 as f64).collect();
    let at = move |i: i32, j: i32| lat[((j % n + n) % n * n + (i % n + n) % n) as usize];
    let sm = |t: f64| t * t * (3.0 - 2.0 * t);
    move |x, y| {
        let (fx, fy) = ((x / S as f64) * n as f64, (y / S as f64) * n as f64);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (sm(fx - i), sm(fy - j));
        let (i, j) = (i as i32, j as i32);
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty
    }
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let k = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| round(a[i] as f64 + (b[i] as f64 - a[i] as f64) * k) as u8)
}

/// A material's ramp: `n` shades through its stops, dark to light.
pub fn ramp(stops: &[Rgb], n: usize) -> Ramp {
    (0..n)
        .map(|i| {
            let t = (i as f64 / (n - 1) as f64) * (stops.len() - 1) as f64;
            let k = (stops.len() - 2).min(t.floor() as usize);
            mix(stops[k], stops[k + 1], t - k as f64)
        })
        .collect()
}

fn ramp28(stops: &[Rgb]) -> Ramp {
    ramp(stops, 28)
}

const BAYER: [f64; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];

/// A texel's own grain in [0, 1).
pub fn grain01(seed: u32, x: i32, y: i32) -> f64 {
    let mut h = (seed ^ 0x9e3779b9).wrapping_mul(0x85ebca6b)
        ^ (x as u32).wrapping_add(1).wrapping_mul(0xc2b2ae35)
        ^ (y as u32).wrapping_add(1).wrapping_mul(0x27d4eb2f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a2d39);
    h ^= h >> 15;
    h as f64 / 4294967296.0
}

/// painted: `tone(x, y)` dithered onto its ramp's shades with the texel's grain; `w` x `h` texels, opaque.
pub fn painted(ramps: &[Ramp], seed: u32, grain: f64, w: i32, h: i32, tone: impl Fn(i32, i32) -> Tone) -> Picture {
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (t, k) = tone(x, y);
            let shades = &ramps[k];
            let d = (BAYER[((y & 3) * 4 + (x & 3)) as usize] + 0.5) / 16.0 - 0.5;
            let g = (grain01(seed, x, y) - 0.5) * 2.0 * grain;
            let top = (shades.len() - 1) as f64;
            let i = ((t + g) * top + 0.5 + d).floor().max(0.0).min(top) as usize;
            let at = ((y * w + x) * 4) as usize;
            rgba[at..at + 3].copy_from_slice(&shades[i]);
            rgba[at + 3] = 255;
        }
    }
    Picture { width: w as u32, height: h as u32, rgba }
}

/// painted with one ramp, a 64-texel square.
fn painted1(ramp: Ramp, seed: u32, grain: f64, tone: impl Fn(i32, i32) -> f64) -> Picture {
    painted(&[ramp], seed, grain, S, S, |x, y| (tone(x, y), 0))
}

/// Lengths in [lo, hi] summing to `total` exactly, the last folded into the one before where it falls short.
fn lengths(r: &mut impl FnMut() -> f64, lo: i32, hi: i32, total: i32) -> Vec<i32> {
    let mut out = Vec::new();
    let mut sum = 0;
    while sum < total {
        let n = lo + (r() * (hi - lo + 1) as f64).floor() as i32;
        out.push(n);
        sum += n;
    }
    *out.last_mut().unwrap() -= sum - total;
    if out.len() > 1 && *out.last().unwrap() < lo {
        let last = out.pop().unwrap();
        *out.last_mut().unwrap() += last;
    }
    out
}

/// masonry's options: courses `rows` [lo, hi] high, stones `stones` [lo, hi] wide.
#[derive(Clone, Copy)]
pub struct Courses {
    pub rows: [i32; 2],
    pub stones: [i32; 2],
    pub joint: i32,
    pub mottle: f64,
    pub chips: f64,
}

impl Default for Courses {
    fn default() -> Self {
        Courses { rows: [10, 16], stones: [16, 28], joint: 1, mottle: 0.18, chips: 0.025 }
    }
}

fn courses(rows: [i32; 2], stones: [i32; 2], mottle: f64, chips: f64) -> Courses {
    Courses { rows, stones, mottle, chips, ..Courses::default() }
}

struct Stone {
    x0: i32,
    w: i32,
    base: f64,
}
struct Course {
    y0: i32,
    h: i32,
    shift: i32,
    list: Vec<Stone>,
}

/// A texel's place in its stone (masonry's `at`).
pub struct StoneAt {
    pub dy: i32,
    pub h: i32,
    pub dx: i32,
    pub w: i32,
    pub base: f64,
}

/// MASONRY laid stone by stone, tiling both ways.
pub struct Masonry {
    seed: u32,
    o: Courses,
    courses: Vec<Course>,
    mot: Box<dyn Fn(f64, f64) -> f64>,
}

impl Masonry {
    pub fn new(seed: u32, o: Courses) -> Self {
        let mut r = rng(seed);
        let mot = Box::new(noise(seed.wrapping_add(7), 8));
        let mut courses = Vec::new();
        let mut y0 = 0;
        for h in lengths(&mut r, o.rows[0], o.rows[1], S) {
            let mut x0 = 0;
            let list = lengths(&mut r, o.stones[0], o.stones[1], S)
                .into_iter()
                .map(|w| {
                    let st = Stone { x0, w, base: 0.38 + r() * 0.34 };
                    x0 += w;
                    st
                })
                .collect();
            courses.push(Course { y0, h, shift: (r() * S as f64).floor() as i32, list });
            y0 += h;
        }
        Masonry { seed, o, courses, mot }
    }

    pub fn at(&self, x: i32, y: i32) -> StoneAt {
        let c = self.courses.iter().find(|q| y >= q.y0 && y < q.y0 + q.h).expect("a course");
        let xs = (x + c.shift) % S;
        let st = c.list.iter().find(|q| xs >= q.x0 && xs < q.x0 + q.w).expect("a stone");
        StoneAt { dy: y - c.y0, h: c.h, dx: xs - st.x0, w: st.w, base: st.base }
    }

    pub fn tone(&self, x: i32, y: i32) -> f64 {
        let StoneAt { dy, h, dx, w, base } = self.at(x, y);
        let (joint, m) = (self.o.joint, (self.mot)(x as f64, y as f64));
        if dy < joint || dx < joint {
            return 0.06 + m * 0.08;
        }
        let mut t = base + (m - 0.5) * 2.0 * self.o.mottle;
        if dy == joint {
            t += 0.24;
        }
        if dx == joint {
            t += 0.12;
        }
        if dy == h - 1 {
            t -= 0.2;
        }
        if dx == w - 1 {
            t -= 0.14;
        }
        if grain01(self.seed.wrapping_add(3), x, y) < self.o.chips {
            t -= 0.28;
        }
        t
    }
}

/// SHINGLES: rows `h` texels high, tiles `w` [lo, hi] wide staggered row to row.
fn shingles(seed: u32, h: i32, w: [i32; 2]) -> impl Fn(i32, i32) -> f64 {
    let mut r = rng(seed);
    let rows: Vec<(i32, Vec<Stone>)> = (0..S / h)
        .map(|_| {
            let shift = (r() * S as f64).floor() as i32;
            let mut x0 = 0;
            let tiles = lengths(&mut r, w[0], w[1], S)
                .into_iter()
                .map(|tw| {
                    let t = Stone { x0, w: tw, base: 0.4 + r() * 0.3 };
                    x0 += tw;
                    t
                })
                .collect();
            (shift, tiles)
        })
        .collect();
    let mot = noise(seed.wrapping_add(5), 8);
    move |x, y| {
        let (shift, tiles) = &rows[(y / h) as usize];
        let (dy, xs) = (y % h, (x + shift) % S);
        let t = tiles.iter().find(|q| xs >= q.x0 && xs < q.x0 + q.w).expect("a tile");
        let dx = xs - t.x0;
        if dy == 0 || dx == 0 {
            return 0.05;
        }
        let mut v = t.base + (mot(x as f64, y as f64) - 0.5) * 0.2;
        if dy == 1 {
            v += 0.2;
        }
        if dy >= h - 2 {
            v -= 0.16;
        }
        if dx == t.w - 1 {
            v -= 0.1;
        }
        v
    }
}

/// The cyclic distance between two texels' columns or rows, and its signed twin.
fn wrap(d: f64) -> f64 {
    let a = d.abs() % S as f64;
    a.min(S as f64 - a)
}
fn toward(d: f64) -> f64 {
    let s = S as f64;
    (((d + s / 2.0) % s) + s) % s - s / 2.0
}

/// A texel's nearest seeded point (`cells`): its distance, the gap to the second nearest, the point.
struct Cell {
    d: f64,
    edge: f64,
    p: [f64; 3],
}

fn cells(seed: u32, n: usize) -> impl Fn(i32, i32) -> Cell {
    let mut r = rng(seed);
    let pts: Vec<[f64; 3]> = (0..n)
        .map(|_| {
            let (a, b) = (r() * S as f64, r() * S as f64);
            [a, b, r()]
        })
        .collect();
    move |x, y| {
        let (mut a, mut b, mut k) = (f64::INFINITY, f64::INFINITY, 0);
        for (i, p) in pts.iter().enumerate() {
            let d = hypot(&[wrap(x as f64 + 0.5 - p[0]), wrap(y as f64 + 0.5 - p[1])]);
            if d < a {
                b = a;
                a = d;
                k = i;
            } else if d < b {
                b = d;
            }
        }
        Cell { d: a, edge: b - a, p: pts[k] }
    }
}

const fn c(r: u8, g: u8, b: u8) -> Rgb {
    [r, g, b]
}

/// capitalArt: every capital picture by record (CAPITAL_ARCHIVE), the Imperial City's walls and the trees' with them.
pub fn capital_art() -> BTreeMap<u32, Picture> {
    let mut out = BTreeMap::new();
    fn stone(out: &mut BTreeMap<u32, Picture>, record: u32, seed: u32, stops: &[Rgb], o: Courses) {
        let m = Masonry::new(seed, o);
        out.insert(record, painted1(ramp28(stops), seed, 0.06, |x, y| m.tone(x, y)));
    }
    let (veins, cloud) = (noise(0x5a11, 6), noise(0x5a12, 3));
    out.insert(
        art::MARBLE,
        painted1(
            ramp28(&[c(164, 160, 152), c(204, 200, 190), c(232, 228, 218), c(248, 246, 238)]),
            0x5a13,
            0.07,
            |x, y| {
                let (x, y) = (x as f64, y as f64);
                let v = (veins(x, y) - 0.5).abs();
                0.62 + (cloud(x, y) - 0.5) * 0.4
                    - if v < 0.02 {
                        0.42
                    } else if v < 0.05 {
                        0.18
                    } else {
                        0.0
                    }
            },
        ),
    );
    let burnish = noise(0x6a1d, 4);
    out.insert(
        art::GOLD,
        painted1(ramp28(&[c(96, 62, 18), c(160, 112, 36), c(222, 178, 72), c(252, 230, 146)]), 0x6a1e, 0.1, |x, y| {
            0.5 + (burnish(x as f64, y as f64) - 0.5) * 0.7 + sin((y as f64 * PI * 12.0) / S as f64) * 0.12
        }),
    );
    stone(
        &mut out,
        art::WALL_STONE,
        0x3a11,
        &[c(70, 64, 54), c(118, 110, 96), c(176, 168, 150), c(212, 204, 188)],
        courses([11, 16], [18, 30], 0.14, 0.025),
    );
    let sh = shingles(0x7001, 8, [9, 14]);
    out.insert(
        art::ROOF,
        painted1(ramp28(&[c(26, 30, 36), c(58, 66, 78), c(92, 102, 114), c(134, 144, 154)]), 0x7002, 0.06, sh),
    );
    stone(
        &mut out,
        art::BRIDGE_STONE,
        0x3b22,
        &[c(48, 44, 38), c(104, 98, 88), c(150, 142, 128), c(192, 184, 168)],
        courses([14, 21], [24, 38], 0.18, 0.025),
    );
    let murk = noise(0x5d01, 8);
    out.insert(
        art::DARK,
        painted1(ramp(&[c(10, 9, 8), c(22, 20, 18), c(36, 33, 30)], 4), 0x5d02, 0.25, |x, y| {
            0.35 + murk(x as f64, y as f64) * 0.3
        }),
    );
    let (lumps, fine, seam) = (noise(0x7a01, 5), noise(0x7a02, 16), noise(0x7a03, 4));
    out.insert(
        art::ROCK,
        painted1(ramp28(&[c(44, 40, 36), c(98, 92, 82), c(146, 138, 124), c(190, 182, 166)]), 0x7a04, 0.08, |x, y| {
            let (fx, fy) = (x as f64, y as f64);
            if (seam(fx, fy) - 0.5).abs() < 0.022 {
                0.04
            } else {
                0.45 + (lumps(fx, fy) - lumps(((x + 2) % 64) as f64, ((y + 2) % 64) as f64)) * 2.2
                    + (fine(fx, fy) - 0.5) * 0.3
            }
        }),
    );
    let sh = shingles(0x7b01, 8, [8, 12]);
    out.insert(
        art::BLUE_SLATE,
        painted1(ramp28(&[c(18, 28, 50), c(42, 68, 112), c(74, 106, 152), c(120, 152, 192)]), 0x7b02, 0.06, sh),
    );
    let grain_t = noise(0x7c01, 4);
    let mut r7 = rng(0x7c02);
    let planks: Vec<(i32, i32, [i32; 2], f64)> = {
        let mut y0 = 0;
        lengths(&mut r7, 7, 10, S)
            .into_iter()
            .map(|h| {
                let ends = [(r7() * 64.0).floor() as i32, (r7() * 64.0).floor() as i32];
                let p = (y0, h, ends, 0.38 + r7() * 0.26);
                y0 += h;
                p
            })
            .collect()
    };
    let knots: Vec<[f64; 2]> = (0..4)
        .map(|_| {
            let a = r7() * 64.0;
            [a, r7() * 64.0]
        })
        .collect();
    out.insert(
        art::TIMBER,
        painted1(ramp28(&[c(38, 24, 14), c(84, 56, 34), c(128, 92, 58), c(170, 128, 84)]), 0x7c03, 0.06, |x, y| {
            let &(y0, h, ends, base) = planks.iter().find(|q| y >= q.0 && y < q.0 + q.1).expect("a plank");
            let dy = y - y0;
            if dy == 0 || ends.contains(&x) {
                return 0.04;
            }
            let knot = knots.iter().any(|k| hypot(&[wrap(x as f64 - k[0]) * 0.6, wrap(y as f64 - k[1]) * 1.4]) < 1.8);
            base + (grain_t(x as f64, (y * 4) as f64) - 0.5) * 0.5 + if dy == 1 { 0.16 } else { 0.0 }
                - if dy == h - 1 { 0.14 } else { 0.0 }
                - if knot { 0.3 } else { 0.0 }
        }),
    );
    stone(
        &mut out,
        art::NORD_STONE,
        0x3c33,
        &[c(36, 36, 34), c(78, 78, 74), c(118, 118, 114), c(156, 156, 150)],
        courses([9, 14], [14, 26], 0.2, 0.04),
    );
    stone(
        &mut out,
        art::OCHRE,
        0x3d44,
        &[c(90, 62, 34), c(156, 114, 66), c(200, 154, 96), c(234, 196, 138)],
        courses([11, 15], [20, 30], 0.18, 0.025),
    );
    let (patina, pit) = (noise(0x7d01, 6), noise(0x7d02, 16));
    out.insert(
        art::BRONZE,
        painted(
            &[
                ramp(&[c(46, 30, 16), c(102, 66, 34), c(146, 98, 52)], 18),
                ramp(&[c(40, 72, 58), c(84, 132, 108), c(136, 182, 156)], 14),
            ],
            0x7d03,
            0.1,
            S,
            S,
            |x, y| {
                let (fx, fy) = (x as f64, y as f64);
                (0.5 + (pit(fx, fy) - 0.5) * 0.7, usize::from(patina(fx * 2.0, fy) > 0.64))
            },
        ),
    );
    let fold = noise(0x7d11, 4);
    out.insert(
        art::CLOTH,
        painted(
            &[
                ramp(&[c(104, 28, 20), c(168, 50, 38), c(212, 84, 64)], 18),
                ramp(&[c(146, 112, 44), c(196, 160, 80), c(228, 200, 124)], 18),
            ],
            0x7d12,
            0.06,
            S,
            S,
            |x, y| {
                let odd = if (x + y) & 1 != 0 { 0.03 } else { -0.03 };
                (0.5 + odd + (fold(x as f64, y as f64) - 0.5) * 0.5, ((x / 16) % 2) as usize)
            },
        ),
    );
    let furrow = noise(0x7f01, 4);
    out.insert(
        art::BARK,
        painted1(ramp28(&[c(22, 15, 9), c(56, 40, 26), c(94, 70, 46), c(134, 104, 72)]), 0x7f04, 0.07, |x, y| {
            let f = furrow((x * 3) as f64, y as f64);
            if f < 0.3 {
                0.1
            } else {
                0.2 + f * 0.6 + if f > 0.72 { 0.1 } else { 0.0 }
            }
        }),
    );
    let leafy = cells(0x7f02, 30);
    out.insert(
        art::LEAVES,
        painted1(
            ramp28(&[c(16, 38, 14), c(38, 76, 24), c(76, 120, 40), c(126, 164, 66), c(176, 200, 104)]),
            0x7f03,
            0.06,
            |x, y| {
                let q = leafy(x, y);
                if q.d > 5.2 {
                    0.06
                } else {
                    0.42 + q.p[2] * 0.22
                        + ((toward(q.p[0] - x as f64 - 0.5) + toward(q.p[1] - y as f64 - 0.5)) / 10.0) * 0.2
                }
            },
        ),
    );
    stone(
        &mut out,
        art::SANDSTONE,
        0x3e55,
        &[c(118, 88, 54), c(180, 146, 100), c(214, 180, 128), c(240, 214, 166)],
        courses([9, 13], [16, 26], 0.14, 0.025),
    );
    let glaze = noise(0x8001, 6);
    let mut r8 = rng(0x8002);
    let tile_shift: Vec<i32> = (0..8).map(|_| (r8() * 8.0).floor() as i32).collect();
    out.insert(
        art::TERRACOTTA,
        painted1(ramp28(&[c(78, 30, 14), c(150, 66, 32), c(200, 104, 56), c(234, 150, 96)]), 0x8003, 0.06, |x, y| {
            let (row, dy) = (y / 8, y % 8);
            let dx = (x + tile_shift[row as usize]) % 8;
            0.28 + 0.5 * sin((PI * (dx as f64 + 0.5)) / 8.0) - if dy < 2 { 0.26 } else { 0.0 }
                + (glaze(x as f64, y as f64) - 0.5) * 0.2
        }),
    );
    let moss = noise(0x8101, 8);
    let moss_stone = Masonry::new(0x3f66, courses([12, 16], [20, 30], 0.2, 0.025));
    out.insert(
        art::MOSS_STONE,
        painted(
            &[
                ramp28(&[c(30, 36, 28), c(70, 80, 64), c(102, 114, 92), c(140, 150, 124)]),
                ramp(&[c(18, 44, 14), c(40, 86, 26), c(78, 128, 44)], 16),
            ],
            0x3f67,
            0.06,
            S,
            S,
            |x, y| {
                let m = moss(x as f64, y as f64);
                if m > 0.58 && moss_stone.at(x, y).dy >= 1 {
                    (0.35 + m * 0.6, 1)
                } else {
                    (moss_stone.tone(x, y), 0)
                }
            },
        ),
    );
    let (tan, crease) = (noise(0x8201, 10), noise(0x8202, 6));
    out.insert(
        art::HIDE,
        painted1(ramp28(&[c(70, 48, 28), c(130, 96, 60), c(176, 138, 92), c(210, 176, 128)]), 0x8203, 0.06, |x, y| {
            if (x % 16 == 0 && y % 3 != 0) || (y % 32 == 0 && x % 3 != 0) {
                0.06
            } else {
                let (fx, fy) = (x as f64, y as f64);
                0.45 + (tan(fx, fy) - 0.5) * 0.5 - if (crease(fx, fy) - 0.5).abs() < 0.03 { 0.18 } else { 0.0 }
            }
        }),
    );
    let stalk = noise(0x8301, 16);
    out.insert(
        art::CANE,
        painted1(ramp28(&[c(24, 48, 18), c(70, 110, 42), c(128, 168, 78), c(192, 206, 128)]), 0x8302, 0.05, |x, y| {
            let (s, k) = (x % 8, x / 8);
            let node = (y + k * 7) % 16;
            if s == 0 {
                return 0.22;
            }
            let n = match node {
                0 => 0.18,
                1 => -0.16,
                _ => 0.0,
            };
            0.62 - (s - 3).abs() as f64 * 0.05 + n + (stalk(x as f64, y as f64) - 0.5) * 0.16
        }),
    );
    let (swell, glint) = (noise(0x8401, 4), noise(0x8402, 16));
    out.insert(
        art::WATER,
        painted1(
            ramp28(&[c(14, 40, 52), c(30, 72, 88), c(56, 108, 122), c(104, 156, 166), c(168, 204, 208)]),
            0x8403,
            0.07,
            |x, y| {
                let (fx, fy) = (x as f64, y as f64);
                0.36 + (swell(fx, fy) - 0.5) * 0.5 + if glint(fx, fy) > 0.7 { 0.28 } else { 0.0 }
            },
        ),
    );
    imperial_art(&mut out, |r, s, g, w, h, t| painted(r, s, g, w, h, t));
    capital_tree_art(&mut out);
    out
}

// ---------------------------------------------------------------- src/world/imperialArt.js

/// FACADE_WINDOW: the window's rect [x0, y0, x1, y1], its mullion's column and its transom's row.
const WINDOW: [i32; 4] = [16, 30, 48, 86];
const MULLION: i32 = 31;
const TRANSOM: i32 = 50;

/// A picture painter: [`painted`], or a reader of the ramps alone (`imperial_windows`).
pub(crate) type Painter = fn(&[Ramp], u32, f64, i32, i32, &dyn Fn(i32, i32) -> Tone) -> Picture;

pub(crate) fn imperial_art(out: &mut BTreeMap<u32, Picture>, paint: Painter) {
    let [wx0, wy0, wx1, wy1] = WINDOW;
    let glass = ramp(&[c(26, 32, 44), c(52, 62, 80), c(86, 100, 120), c(130, 146, 164)], 12);
    let inside = ramp(&[c(40, 34, 28), c(66, 58, 48), c(94, 84, 70), c(122, 110, 94)], 12);
    let frame = ramp(&[c(34, 22, 12), c(70, 48, 28), c(112, 80, 50)], 10);
    let stone = ramp28(&[c(78, 74, 66), c(128, 122, 110), c(172, 166, 152), c(208, 202, 188)]);
    let timber = ramp(&[c(52, 38, 24), c(84, 62, 40), c(114, 86, 56), c(144, 110, 74)], 14);
    let pane = |x: i32, y: i32| -> Option<Tone> {
        if x < wx0 || x >= wx1 || y < wy0 || y >= wy1 {
            return None;
        }
        let edge = x < wx0 + 2 || x >= wx1 - 2 || y < wy0 + 2 || y >= wy1 - 2;
        if edge || x == MULLION || x == MULLION + 1 || y == TRANSOM {
            return Some((0.35 + if x == wx0 || y == wy0 { 0.3 } else { 0.0 }, 2));
        }
        let glint = x - wx0 + (y - wy0) < 12 && (x + y) % 5 == 0;
        Some((
            if glint {
                0.9
            } else {
                0.5 + ((y - wy0) as f64 / (wy1 - wy0) as f64) * -0.15 + if (x + y * 3) % 7 == 0 { 0.12 } else { 0.0 }
            },
            1,
        ))
    };
    let surround = |x: i32, y: i32| -> Option<Tone> {
        let k = 3;
        if x >= wx0 - 3 && x < wx1 + 3 && y >= wy1 && y < wy1 + 4 {
            return Some((
                if y == wy1 {
                    0.92
                } else if y == wy1 + 3 {
                    0.2
                } else {
                    0.62
                },
                k,
            ));
        }
        if x >= wx0 - 2 && x < wx1 + 2 && y >= wy0 - 4 && y < wy0 {
            return Some((
                if y == wy0 - 4 {
                    0.85
                } else if y == wy0 - 1 {
                    0.18
                } else {
                    0.55
                },
                k,
            ));
        }
        if y >= wy1 + 4 && y < wy1 + 6 && x >= wx0 - 2 && x < wx1 + 2 {
            return Some((0.1, 0));
        }
        None
    };
    let plaster_of = |seed: u32| {
        let (a, b) = (noise(seed, 8), noise(seed + 1, 16));
        move |x: i32, y: i32| {
            if y >= 122 {
                match y {
                    122 => 0.86,
                    127 => 0.18,
                    _ => 0.6,
                }
            } else {
                let (fx, fy) = (x as f64, (y & 63) as f64);
                0.42 + (a(fx, fy) * 0.6 + b(fx, fy) * 0.4 - 0.5) * 0.5
            }
        }
    };
    let (ochre, lime) = (plaster_of(0x9101), plaster_of(0x9301));
    let shut = ramp(&[c(22, 44, 32), c(46, 84, 62), c(84, 124, 94), c(120, 156, 120)], 14);
    let (w, h) = (64, 128);
    out.insert(
        art::FACADE_OCHRE,
        paint(
            &[
                ramp28(&[c(110, 76, 40), c(160, 116, 64), c(192, 150, 94), c(216, 182, 130)]),
                glass.clone(),
                frame.clone(),
                stone.clone(),
                shut,
            ],
            0x9102,
            0.07,
            w,
            h,
            &|x, y| {
                if let Some(t) = pane(x, y).or_else(|| surround(x, y)) {
                    return t;
                }
                if y >= wy0 && y < wy1 && ((x >= wx0 - 10 && x < wx0 - 1) || (x >= wx1 + 1 && x < wx1 + 10)) {
                    let v = if (y - wy0) % 5 == 0 {
                        0.2
                    } else if x == wx0 - 10 || x == wx1 + 1 {
                        0.75
                    } else {
                        0.5
                    };
                    return (v, 4);
                }
                (ochre(x, y), 0)
            },
        ),
    );
    let fire = noise(0x9201, 16);
    out.insert(
        art::FACADE_BRICK,
        paint(
            &[
                ramp28(&[c(62, 26, 16), c(120, 52, 34), c(164, 82, 56), c(200, 124, 90)]),
                glass.clone(),
                frame.clone(),
                stone.clone(),
            ],
            0x9202,
            0.06,
            w,
            h,
            &|x, y| {
                if let Some(t) = pane(x, y).or_else(|| surround(x, y)) {
                    return t;
                }
                let (course, dy) = (y >> 2, y & 3);
                let xs = (x + if course & 1 != 0 { 4 } else { 0 }) % 64;
                let (brick, dx) = (xs / 8 + course * 9, xs % 8);
                if dy == 3 || dx == 7 {
                    return (0.6, 3);
                }
                let hash = (brick as u64).wrapping_mul(2654435761) as u32;
                let base = 0.3 + ((hash % 1000) as f64 / 1000.0) * 0.4;
                (base + (fire(x as f64, (y & 63) as f64) - 0.5) * 0.25 + if dy == 0 { 0.12 } else { 0.0 }, 0)
            },
        ),
    );
    let (kx, ky, kr) = (32.0, (wy0 + 14) as f64, 16.0);
    out.insert(
        art::FACADE_WHITE,
        paint(
            &[
                ramp28(&[c(124, 120, 110), c(160, 156, 146), c(184, 180, 170), c(204, 200, 190)]),
                glass.clone(),
                frame.clone(),
                stone.clone(),
            ],
            0x9302,
            0.05,
            w,
            h,
            &|x, y| {
                let d = hypot(&[x as f64 + 0.5 - kx, y as f64 + 0.5 - ky]);
                if (y as f64) < ky && x >= wx0 && x < wx1 {
                    if d < kr - 2.0 {
                        return (0.5 + if x == MULLION || x == MULLION + 1 { 0.15 } else { 0.0 }, 1);
                    }
                    if d < kr {
                        return (0.5, 2);
                    }
                    if d < kr + 3.0 {
                        let v = if (x as f64 + 0.5 - kx).abs() < 3.0 { 0.9 } else { 0.66 - (d - kr) * 0.08 };
                        return (v, 3);
                    }
                }
                let p = if y as f64 >= ky { pane(x, y) } else { None };
                if let Some(t) = p.or_else(|| if y >= wy1 { surround(x, y) } else { None }) {
                    return t;
                }
                (lime(x, y), 0)
            },
        ),
    );
    let ashlar = Masonry::new(0x9401, courses([14, 18], [20, 32], 0.12, 0.015));
    out.insert(
        art::FACADE_STONE,
        paint(&[stone.clone(), glass.clone(), frame.clone(), stone.clone()], 0x9402, 0.05, w, h, &|x, y| {
            if let Some(t) = pane(x, y).or_else(|| surround(x, y)) {
                return t;
            }
            if x >= wx0 - 4 && x < wx1 + 4 && y >= wy0 - 9 && y < wy0 - 4 {
                return (if y == wy0 - 9 { 0.9 } else { 0.66 }, 0);
            }
            (ashlar.tone(x, y & 63), 0)
        }),
    );
    let daub = noise(0x9501, 8);
    out.insert(
        art::FACADE_TIMBER,
        paint(
            &[
                ramp28(&[c(128, 114, 90), c(164, 150, 122), c(190, 178, 150), c(210, 200, 176)]),
                glass.clone(),
                frame.clone(),
                timber.clone(),
            ],
            0x9502,
            0.06,
            w,
            h,
            &|x, y| {
                if let Some(t) = pane(x, y) {
                    return t;
                }
                let beam = |lit: bool| (if lit { 0.8 } else { 0.55 + (daub((x * 3) as f64, y as f64) - 0.5) * 0.3 }, 3);
                if x < 4 {
                    return beam(x == 0);
                }
                if !(5..122).contains(&y) {
                    return beam(y == 0 || y == 122);
                }
                if y >= wy1 && y < wy1 + 4 {
                    return beam(y == wy1);
                }
                if y >= wy1 + 4 {
                    let t = (y - (wy1 + 4)) as f64 / (122 - (wy1 + 4)) as f64;
                    let (xa, xb) = (4.0 + t * 60.0, 64.0 - t * 60.0);
                    if (x as f64 - xa).abs() < 2.2 || (x as f64 - xb).abs() < 2.2 {
                        return beam(false);
                    }
                }
                if (x >= wx0 - 3 && x < wx0) || (x >= wx1 && x < wx1 + 3) {
                    return beam(false);
                }
                (0.4 + (daub(x as f64, (y & 63) as f64) - 0.5) * 0.35, 0)
            },
        ),
    );
    out.insert(
        art::GROUND_SHOP,
        paint(&[stone.clone(), glass.clone(), frame.clone(), timber.clone()], 0x9601, 0.06, w, h, &|x, y| {
            if !(3..61).contains(&x) {
                return (ashlar.tone(x, y & 63) + if x == 2 || x == 61 { -0.2 } else { 0.0 }, 0);
            }
            if y < 8 {
                return (ashlar.tone(x, y), 0);
            }
            if y < 24 {
                let v = if y == 8 {
                    0.8
                } else if y == 23 {
                    0.15
                } else {
                    0.5 + if (x >> 2) & 1 != 0 { 0.06 } else { 0.0 }
                };
                return (v, 2);
            }
            if y < 92 {
                if !(6..58).contains(&x) || y < 27 || x == 32 || x == 33 {
                    return (0.4 + if x == 3 || y == 24 { 0.3 } else { 0.0 }, 2);
                }
                if y == 50 || y == 70 {
                    return (0.3, 2);
                }
                let ware = ((y > 38 && y < 50) || (y > 58 && y < 70)) && (x * 5 + (y / 6) * 3) % 9 < 4;
                return if ware {
                    (0.62 + ((x + y) % 3) as f64 * 0.08, 2)
                } else {
                    (0.36 + (y - 27) as f64 / 260.0, 1)
                };
            }
            if y == 92 {
                return (0.85, 2);
            }
            (0.42 + if (x - 3) % 11 == 0 || y == 126 { -0.25 } else { 0.0 }, 3)
        }),
    );
    let (ax, ay, ar) = (32.0, 60.0, 22.0);
    out.insert(
        art::GROUND_ARCADE,
        paint(&[stone.clone(), inside, frame, stone], 0x9701, 0.05, w, h, &|x, y| {
            let (fx, fy) = (x as f64, y as f64);
            let d = hypot(&[fx + 0.5 - ax, fy + 0.5 - ay]);
            let within = fx >= ax - ar && fx < ax + ar && (fy >= ay || d < ar);
            if within {
                return (0.55 + if y > 118 { 0.12 } else { 0.0 } + ((fy - ay) / 500.0).max(0.0), 1);
            }
            if fy < ay && d < ar + 4.0 {
                let a = atan2(ay - fy - 0.5, fx + 0.5 - ax);
                let k = (a / (PI / 10.0)).floor() as i64;
                let v = if (a - PI / 2.0).abs() < 0.12 {
                    0.92
                } else {
                    0.5 + if k & 1 != 0 { 0.12 } else { 0.0 } + if d > ar + 3.0 { -0.25 } else { 0.0 }
                };
                return (v, 0);
            }
            if fy >= ay - 2.0 && fy < ay + 2.0 && (fx < ax - ar || fx >= ax + ar) {
                return (if fy == ay - 2.0 { 0.9 } else { 0.6 }, 0);
            }
            (ashlar.tone(x, y & 63) + 0.04, 0)
        }),
    );
}

// ---------------------------------------------------------------- src/world/capitalTreeArt.js

const GRAHT_BARK: [Rgb; 6] =
    [c(28, 22, 18), c(52, 43, 35), c(80, 68, 55), c(108, 95, 78), c(140, 128, 106), c(168, 158, 134)];
const GRAHT_MOSS: [Rgb; 4] = [c(32, 46, 22), c(56, 76, 32), c(88, 108, 46), c(116, 134, 62)];
const GRAHT_LEAVES: [Rgb; 6] =
    [c(20, 38, 16), c(34, 64, 24), c(54, 92, 34), c(78, 118, 44), c(108, 146, 58), c(150, 176, 80)];
const TWIG: [Rgb; 3] = [c(46, 34, 24), c(74, 56, 38), c(104, 82, 58)];
const MH_BARK: [Rgb; 5] = [c(66, 60, 52), c(106, 98, 86), c(146, 136, 118), c(180, 172, 154), c(206, 200, 184)];
const MH_LICHEN: [Rgb; 3] = [c(88, 98, 78), c(124, 134, 106), c(158, 166, 134)];
const MH_LEAVES: [Rgb; 6] =
    [c(20, 42, 18), c(38, 74, 24), c(70, 112, 34), c(112, 150, 52), c(160, 186, 84), c(200, 212, 124)];
/// LIANA_U0: where the Graht-Oak's spray card's liana strip starts (u); SPRAY_MARGIN: a cut picture's clear rim.
pub const LIANA_U0: f64 = 0.75;
const SPRAY_MARGIN: i32 = 2;

fn wrap_n(d: f64, n: f64) -> f64 {
    let a = ((d % n) + n) % n;
    a.min(n - a)
}
fn signed_n(d: f64, n: f64) -> f64 {
    (((d + n / 2.0) % n) + n) % n - n / 2.0
}

/// leafRaster: leaves and twigs stamped into a tone (32-bit, as the JS's Float32Array) and a kind (-1 empty).
struct LeafRaster<'a> {
    w: i32,
    h: i32,
    wrap_x: i32,
    wrap_all: bool,
    clip: Option<Box<dyn Fn(i32, i32) -> bool + 'a>>,
    tone: Vec<f32>,
    kind: Vec<i8>,
}

impl<'a> LeafRaster<'a> {
    fn new(w: i32, h: i32, wrap_x: i32, wrap_all: bool, clip: Option<Box<dyn Fn(i32, i32) -> bool + 'a>>) -> Self {
        LeafRaster { w, h, wrap_x, wrap_all, clip, tone: vec![0.0; (w * h) as usize], kind: vec![-1; (w * h) as usize] }
    }

    fn put(&mut self, x: f64, y: f64, t: f64, k: i8) {
        let (mut x, mut y) = (round(x) as i64, round(y) as i64);
        let (w, h) = (self.w as i64, self.h as i64);
        if self.wrap_all {
            x = ((x % w) + w) % w;
            y = ((y % h) + h) % h;
        } else if x >= self.wrap_x as i64 {
            y = ((y % h) + h) % h;
        }
        if x < 0 || x >= w || y < 0 || y >= h || self.clip.as_ref().is_some_and(|c| !c(x as i32, y as i32)) {
            return;
        }
        self.tone[(y * w + x) as usize] = t as f32;
        self.kind[(y * w + x) as usize] = k;
    }

    fn leaf(&mut self, cx: f64, cy: f64, a: f64, len: f64, wid: f64, base: f64) {
        let (ca, sa) = (cos(a), sin(a));
        let r = len.max(wid).ceil() as i32 + 1;
        for oy in -r..=r {
            for ox in -r..=r {
                let (ox, oy) = (ox as f64, oy as f64);
                let v = ox * ca + oy * sa;
                let u = -ox * sa + oy * ca;
                let along = v / len;
                let half =
                    wid * (1.0 - along * along).max(0.0).sqrt() * if along > 0.0 { 1.0 - along * 0.35 } else { 1.0 };
                if along.abs() > 1.0 || u.abs() > half {
                    continue;
                }
                let up_left = -(ox + oy) / (r as f64 * 1.4);
                let mut t = base + up_left * 0.16 + along * 0.08;
                if u.abs() < 0.5 && along > -0.75 && along < 0.65 {
                    t -= 0.12;
                }
                if u.abs() > half - 0.7 {
                    t -= 0.08;
                }
                self.put(cx + ox, cy + oy, t.clamp(0.05, 0.98), 0);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn twig(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut a: f64,
        len: i32,
        bend: f64,
        rnd: &mut impl FnMut() -> f64,
        inside: &dyn Fn(f64, f64) -> bool,
    ) -> Vec<[f64; 3]> {
        let mut pts = Vec::new();
        for s in 0..len {
            x += cos(a);
            y += sin(a);
            a += bend + (rnd() - 0.5) * 0.08;
            pts.push([x, y, a]);
            let t = 0.3 + rnd() * 0.4;
            if !inside(x, y) {
                continue;
            }
            self.put(x, y, t, 1);
            if (s as f64) < len as f64 * 0.3 {
                self.put(x + 1.0, y, 0.2, 1);
            }
        }
        pts
    }
}

fn capital_tree_art(out: &mut BTreeMap<u32, Picture>) {
    out.insert(art::GRAHT_BARK, graht_bark());
    out.insert(art::GRAHT_LEAVES, canopy(&GRAHT_LEAVES, 0x9a11, 150, [3.2, 5.2], [1.5, 2.3], 0.62));
    out.insert(art::GRAHT_SPRAY, graht_spray());
    out.insert(art::MH_BARK, mournhold_bark());
    out.insert(art::MH_LEAVES, canopy(&MH_LEAVES, 0x9b11, 92, [4.4, 6.6], [2.1, 3.0], 0.5));
    out.insert(art::MH_SPRAY, mournhold_spray());
    out.insert(art::PLANTER_BED, planter_bed());
}

struct Fissure {
    x: f64,
    amp: f64,
    m: f64,
    ph: f64,
    w: f64,
}
struct Crack {
    y: f64,
    reach: f64,
    left: bool,
}

fn graht_bark() -> Picture {
    let mut r = rng(0x9a01);
    let (streak, damp, lump) = (noise(0x9a02, 16), noise(0x9a03, 8), noise(0x9a04, 8));
    let s = S as f64;
    let fissures: Vec<Fissure> = (0..6)
        .map(|k| {
            let x = (k as f64 + 0.2 + r() * 0.6) * (s / 6.0);
            let amp = 1.2 + r() * 2.2;
            let m = 1.0 + (r() * 2.0).floor();
            let ph = r() * 6.283;
            Fissure { x, amp, m, ph, w: 0.7 + r() * 0.7 }
        })
        .collect();
    let at = |k: usize, y: f64| {
        let f = &fissures[k];
        f.x + f.amp * sin((y / s) * 6.283 * f.m + f.ph)
    };
    let cracks: Vec<Vec<Crack>> = fissures
        .iter()
        .map(|_| {
            let n = 2 + (r() * 3.0).floor() as usize;
            (0..n)
                .map(|_| {
                    let y = (r() * s).floor();
                    let reach = 0.35 + r() * 0.5;
                    Crack { y, reach, left: r() < 0.5 }
                })
                .collect()
        })
        .collect();
    let shade: Vec<Vec<f64>> = fissures.iter().map(|_| (0..6).map(|_| r() * 0.2 - 0.1).collect()).collect();
    painted(&[ramp28(&GRAHT_BARK), ramp(&GRAHT_MOSS, 14)], 0x9a05, 0.045, S, S, |x, y| {
        let (fx, fy) = (x as f64, y as f64);
        let (mut k, mut best) = (0, f64::INFINITY);
        for i in 0..fissures.len() {
            let d = wrap_n(fx + 0.5 - at(i, fy), s);
            if d < best {
                best = d;
                k = i;
            }
        }
        let side = signed_n(fx + 0.5 - at(k, fy), s);
        let f = &fissures[k];
        let n = fissures.len();
        let plate = if side > 0.0 { k } else { (k + n - 1) % n };
        let next = (plate + 1) % n;
        let width = wrap_n(at(next, fy) - at(plate, fy), s);
        let width = if width == 0.0 { 1.0 } else { width };
        let across = wrap_n(fx + 0.5 - at(plate, fy), s) / width;
        let (dm, lm) = (damp(fx, fy), lump(fx, fy));
        if best < f.w {
            return if dm > 0.7 { (0.12 + dm * 0.3, 1) } else { (0.04 + lm * 0.08, 0) };
        }
        let rows = &cracks[plate];
        let block = rows.iter().filter(|c| c.y <= fy).count() % shade[plate].len();
        let reaches = |c: &Crack| if c.left { across < c.reach } else { across > 1.0 - c.reach };
        if rows.iter().any(|c| wrap_n(fy - c.y, s) < 0.6 && reaches(c)) {
            return (0.13 + lm * 0.06, 0);
        }
        let mut t = 0.5 + shade[plate][block] + (streak(fx * 3.0, fy) - 0.5) * 0.24 + (lm - 0.5) * 0.2;
        if side > 0.0 && side < f.w + 1.6 {
            t += 0.15;
        }
        if side < 0.0 && -side < f.w + 1.4 {
            t -= 0.13;
        }
        if rows.iter().any(|c| wrap_n(fy - c.y - 1.0, s) < 0.6 && reaches(c)) {
            t += 0.12;
        }
        if dm > 0.78 && best < f.w + 1.6 {
            return (0.3 + dm * 0.4, 1);
        }
        (t, 0)
    })
}

fn canopy(stops: &[Rgb], seed: u32, n: usize, len: [f64; 2], wid: [f64; 2], spread: f64) -> Picture {
    let mut rr = LeafRaster::new(S, S, S, true, None);
    let mut rnd = lcg(seed);
    let (depth, clump) = (noise(seed + 1, 4), noise(seed + 2, 8));
    // [x, y, a, l, w, k]
    let mut leaves: Vec<[f64; 6]> = (0..n)
        .map(|_| {
            let x = rnd() * S as f64;
            let y = rnd() * S as f64;
            let a = rnd() * 6.283;
            let l = len[0] + rnd() * (len[1] - len[0]);
            let w = wid[0] + rnd() * (wid[1] - wid[0]);
            [x, y, a, l, w, rnd()]
        })
        .collect();
    for l in &mut leaves {
        l[5] = 0.6 * l[5] + 0.4 * clump(l[0].floor(), l[1].floor());
    }
    dfo_js::sort_by(&mut leaves, |p, q| p[5] - q[5]);
    for l in &leaves {
        rr.leaf(l[0], l[1], l[2], l[3], l[4], 0.22 + l[5] * spread);
    }
    painted(&[ramp28(stops)], seed + 3, 0.05, S, S, |x, y| {
        let i = (y * S + x) as usize;
        (if rr.kind[i] < 0 { 0.06 + depth(x as f64, y as f64) * 0.18 } else { rr.tone[i] as f64 }, 0)
    })
}

fn mournhold_bark() -> Picture {
    let mut r = rng(0x9b01);
    let (streak, patch, tone) = (noise(0x9b02, 16), noise(0x9b03, 8), noise(0x9b04, 4));
    let dashes: Vec<[i32; 3]> = (0..30)
        .map(|_| {
            let x = (r() * S as f64).floor() as i32;
            let y = (r() * S as f64).floor() as i32;
            [x, y, 2 + (r() * 4.0).floor() as i32]
        })
        .collect();
    painted(&[ramp28(&MH_BARK), ramp(&MH_LICHEN, 12)], 0x9b05, 0.06, S, S, |x, y| {
        for d in &dashes {
            let dx = ((x - d[0]) % S + S) % S;
            if y == d[1] && dx < d[2] {
                return (0.16, 0);
            }
            if y == (d[1] + 1) % S && dx < d[2] {
                return (0.66, 0);
            }
        }
        let (fx, fy) = (x as f64, y as f64);
        if patch(fx, fy) > 0.72 {
            return (0.25 + tone(fx, fy) * 0.6, 1);
        }
        (0.5 + (streak(fx * 4.0, fy) - 0.5) * 0.26 + (tone(fx, fy) - 0.5) * 0.3, 0)
    })
}

fn planter_bed() -> Picture {
    let mut r = rng(0x9c01);
    let (loam, fine) = (noise(0x9c02, 8), noise(0x9c03, 32));
    let rye = [c(60, 70, 30), c(104, 112, 50), c(150, 150, 78), c(190, 180, 112)];
    let soil = [c(24, 18, 12), c(46, 34, 24), c(72, 56, 38), c(100, 80, 56)];
    let flowers = [
        [c(66, 30, 82), c(116, 62, 140), c(168, 112, 192)],
        [c(132, 98, 18), c(196, 162, 40), c(236, 214, 98)],
        [c(134, 52, 74), c(196, 104, 132), c(236, 168, 188)],
    ];
    let mut over: std::collections::HashMap<i32, Tone> = std::collections::HashMap::new();
    let mut put = |x: i32, y: i32, t: f64, k: usize| {
        over.insert(((y % S) + S) % S * S + ((x % S) + S) % S, (t, k));
    };
    for _ in 0..22 {
        let x0 = (r() * S as f64).floor() as i32;
        let y0 = (r() * S as f64).floor() as i32;
        let blades = 3 + (r() * 3.0).floor() as i32;
        for b in 0..blades {
            let lean = (b as f64 - (blades - 1) as f64 / 2.0) * 0.55 + (r() - 0.5) * 0.3;
            let len = 3 + (r() * 3.0).floor() as i32;
            for s in 0..len {
                put(round(x0 as f64 + lean * s as f64) as i32, y0 - s, 0.3 + (s as f64 / len as f64) * 0.6, 1);
            }
        }
    }
    for i in 0..26 {
        let x0 = (r() * S as f64).floor() as i32;
        let y0 = (r() * S as f64).floor() as i32;
        let k = 2 + (i % 3);
        put(x0, y0 + 1, 0.12, 1);
        put(x0, y0 + 2, 0.2, 1);
        for (dx, dy, t) in [(0, 0, 0.95), (-1, 0, 0.5), (1, 0, 0.6), (0, -1, 0.7), (0, 1, 0.35)] {
            put(x0 + dx, y0 + dy, t, k);
        }
    }
    let mut ramps = vec![ramp(&soil, 16), ramp(&rye, 12)];
    ramps.extend(flowers.iter().map(|f| ramp(f, 8)));
    painted(&ramps, 0x9c04, 0.06, S, S, |x, y| {
        if let Some(&o) = over.get(&(y * S + x)) {
            return o;
        }
        let f = fine(x as f64, y as f64);
        (if f > 0.8 { 0.62 + f * 0.3 } else { 0.22 + loam(x as f64, y as f64) * 0.46 + (f - 0.5) * 0.24 }, 0)
    })
}

/// cutPicture: a raster painted on its leaves' and twigs' ramps, its empty texels clear.
fn cut_picture(rr: &LeafRaster, w: i32, h: i32, stops: &[Rgb], seed: u32) -> Picture {
    let mut img = painted(&[ramp28(stops), ramp(&TWIG, 10)], seed, 0.04, w, h, |x, y| {
        let i = (y * w + x) as usize;
        if rr.kind[i] < 0 {
            (0.5, 0)
        } else {
            (rr.tone[i] as f64, rr.kind[i] as usize)
        }
    });
    for (i, &k) in rr.kind.iter().enumerate() {
        img.rgba[i * 4 + 3] = if k < 0 { 0 } else { 255 };
    }
    img
}

struct Spray {
    fx: f64,
    fy: f64,
    twigs: i32,
    fan: f64,
    len: [f64; 2],
    leaf: [f64; 4],
    clump: i32,
    bx: [f64; 4],
}

fn spray_leaves(rr: &mut LeafRaster, rnd: &mut impl FnMut() -> f64, o: &Spray) {
    let [x0, y0, x1, y1] = o.bx;
    let inside = move |x: f64, y: f64| x > x0 && x < x1 && y > y0 && y < y1;
    let leaf = o.leaf;
    for k in 0..o.twigs {
        let a = -PI / 2.0 + (k as f64 / (o.twigs - 1) as f64 - 0.5) * o.fan + (rnd() - 0.5) * 0.18;
        let tx = o.fx + (rnd() - 0.5) * 6.0;
        let len = (o.len[0] + rnd() * (o.len[1] - o.len[0])).floor() as i32;
        let bend = (rnd() - 0.5) * 0.025;
        let pts = rr.twig(tx, o.fy, a, len, bend, rnd, &inside);
        let n = pts.len();
        for (i, &[x, y, ta]) in pts.iter().enumerate() {
            if !inside(x, y) {
                continue;
            }
            let side = if (i / 3) % 2 != 0 { 1.0 } else { -1.0 };
            if i > 4 && i % 3 == 0 {
                let (lx, ly) = (x + cos(ta + side * 1.2) * leaf[0] * 0.8, y + sin(ta + side * 1.2) * leaf[0] * 0.8);
                let l = leaf[0] + rnd() * leaf[1];
                let w = leaf[2] + rnd() * leaf[3];
                rr.leaf(lx, ly, ta + side * 0.8, l, w, 0.28 + rnd() * 0.42);
            }
            if i == n - 1 || (i as f64 > n as f64 * 0.6 && i % 5 == 0) {
                for _ in 0..o.clump {
                    let ca = rnd() * 6.283;
                    let d = 1.0 + rnd() * leaf[0] * 1.3;
                    let (cx, cy) = (x + cos(ca) * d, y + sin(ca) * d);
                    if inside(cx, cy) {
                        let l = leaf[0] + rnd() * leaf[1];
                        let w = leaf[2] + rnd() * leaf[3];
                        rr.leaf(cx, cy, ca, l, w, 0.34 + rnd() * 0.5);
                    }
                }
            }
        }
    }
}

fn graht_spray() -> Picture {
    let (w, h) = (128, 128);
    let x1 = round(w as f64 * LIANA_U0) as i32;
    let mut rnd = lcg(0x9a21);
    let clip = move |x: i32, y: i32| x >= x1 || (x >= SPRAY_MARGIN && x < x1 - SPRAY_MARGIN && y >= SPRAY_MARGIN);
    let mut rr = LeafRaster::new(w, h, x1, false, Some(Box::new(clip)));
    let o = Spray {
        fx: x1 as f64 / 2.0,
        fy: (h - 2) as f64,
        twigs: 12,
        fan: 2.4,
        len: [44.0, 92.0],
        leaf: [4.2, 2.2, 1.9, 0.9],
        clump: 7,
        bx: [6.0, 6.0, (x1 - 7) as f64, h as f64],
    };
    spray_leaves(&mut rr, &mut rnd, &o);
    let lx = x1 as f64 + (w - x1) as f64 / 2.0;
    let stem = |y: f64| lx + 3.0 * sin((y / h as f64) * 4.0 * PI);
    for y in 0..h {
        let y = y as f64;
        rr.put(stem(y), y, 0.45, 1);
        rr.put(stem(y) + 1.0, y, 0.25, 1);
    }
    let mut y = 4;
    while y < h + 4 {
        let side = if (y / 11) % 2 != 0 { 1.0 } else { -1.0 };
        let a = if side > 0.0 { 0.6 } else { PI - 0.6 };
        let fy = y as f64;
        rr.leaf(stem(fy) + side * 5.0, fy + 2.0, a, (5 + y % 3) as f64, 2.3, 0.34 + (y % 5) as f64 * 0.08);
        y += 11;
    }
    cut_picture(&rr, w, h, &GRAHT_LEAVES, 0x9a28)
}

fn mournhold_spray() -> Picture {
    let (w, h) = (64, 64);
    let mut rnd = lcg(0x9b21);
    let clip = move |x: i32, y: i32| x >= SPRAY_MARGIN && x < w - SPRAY_MARGIN && y >= SPRAY_MARGIN;
    let mut rr = LeafRaster::new(w, h, w, false, Some(Box::new(clip)));
    let o = Spray {
        fx: w as f64 / 2.0,
        fy: (h - 2) as f64,
        twigs: 8,
        fan: 2.2,
        len: [22.0, 44.0],
        leaf: [4.6, 1.8, 2.4, 0.8],
        clump: 4,
        bx: [4.0, 4.0, (w - 5) as f64, h as f64],
    };
    spray_leaves(&mut rr, &mut rnd, &o);
    cut_picture(&rr, w, h, &MH_LEAVES, 0x9b28)
}

// ---------------------------------------------------------------- src/world/urban/urbanArt.js

/// URBAN_KINDS: a style's four pictures at `style * 8 + kind`.
pub mod urban_kind {
    pub const SETTS: u32 = 0;
    pub const FLAGS: u32 = 1;
    pub const COBBLES: u32 = 2;
    pub const WALL: u32 = 3;
}
/// URBAN_ART: the shared pictures by record.
pub mod urban_art {
    pub const BRICK: u32 = 200;
    pub const HALF_TIMBER: u32 = 201;
    pub const ASHLAR: u32 = 202;
    pub const OCHRE_ASHLAR: u32 = 203;
    pub const WHITE_ASHLAR: u32 = 204;
    pub const SAND_BRICK: u32 = 205;
    pub const LOG_ENDS: u32 = 206;
}

#[derive(Clone, Copy, PartialEq)]
enum WallKind {
    Rubble,
    Brick,
    Adobe,
    Ashlar,
    Stakes,
}

/// URBAN_STYLES in their key order: the stone ramp's stops, the wall's law and its ramp's stops.
const URBAN_STYLES: [(&str, [Rgb; 4], WallKind, [Rgb; 4]); 8] = [
    (
        "granite",
        [c(40, 44, 50), c(86, 92, 100), c(130, 136, 142), c(176, 180, 184)],
        WallKind::Rubble,
        [c(34, 34, 32), c(76, 76, 72), c(116, 116, 110), c(156, 154, 146)],
    ),
    (
        "breton",
        [c(52, 46, 40), c(100, 90, 78), c(146, 134, 116), c(188, 176, 156)],
        WallKind::Brick,
        [c(62, 26, 18), c(118, 52, 34), c(158, 82, 56), c(196, 124, 92)],
    ),
    (
        "sandstone",
        [c(110, 82, 50), c(168, 134, 92), c(206, 172, 124), c(236, 210, 164)],
        WallKind::Adobe,
        [c(120, 92, 60), c(176, 144, 104), c(212, 182, 138), c(236, 214, 176)],
    ),
    (
        "redstone",
        [c(104, 58, 34), c(160, 100, 64), c(200, 140, 96), c(228, 182, 136)],
        WallKind::Adobe,
        [c(118, 70, 44), c(170, 116, 80), c(206, 156, 112), c(230, 196, 152)],
    ),
    (
        "limestone",
        [c(118, 116, 108), c(176, 174, 164), c(214, 212, 202), c(242, 240, 232)],
        WallKind::Ashlar,
        [c(150, 146, 136), c(196, 192, 180), c(226, 222, 210), c(246, 244, 236)],
    ),
    (
        "ochre",
        [c(84, 64, 42), c(140, 112, 76), c(186, 154, 110), c(222, 194, 150)],
        WallKind::Adobe,
        [c(110, 76, 40), c(164, 120, 70), c(204, 160, 104), c(232, 198, 146)],
    ),
    (
        "imperial",
        [c(64, 64, 66), c(108, 106, 104), c(148, 144, 138), c(184, 180, 172)],
        WallKind::Brick,
        [c(66, 28, 20), c(124, 56, 38), c(166, 88, 60), c(204, 132, 98)],
    ),
    (
        "planks",
        [c(40, 26, 16), c(86, 58, 36), c(130, 94, 60), c(172, 132, 88)],
        WallKind::Stakes,
        [c(30, 22, 14), c(70, 52, 34), c(112, 86, 58), c(150, 120, 84)],
    ),
];

fn plaster(seed: u32) -> impl Fn(i32, i32) -> f64 {
    let (mot, fine, crack) = (noise(seed, 4), noise(seed + 1, 16), noise(seed + 2, 6));
    move |x, y| {
        let (x, y) = (x as f64, y as f64);
        0.55 + (mot(x, y) - 0.5) * 0.45 + (fine(x, y) - 0.5) * 0.25
            - if (crack(x, y) - 0.5).abs() < 0.012 { 0.3 } else { 0.0 }
    }
}

fn stakes(seed: u32) -> impl Fn(i32, i32) -> f64 {
    let mut r = rng(seed);
    let grain_t = noise(seed + 3, 4);
    let w = 16;
    let base: Vec<f64> = (0..S / w).map(|_| 0.36 + r() * 0.3).collect();
    move |x, y| {
        let (k, dx) = (x / w, x % w);
        if dx == 0 {
            return 0.05;
        }
        base[k as usize] + if dx == 1 { 0.18 } else { 0.0 } - if dx == w - 1 { 0.16 } else { 0.0 }
            + (grain_t((x * 3) as f64, y as f64) - 0.5) * 0.4
            - if y % 32 == 31 { 0.2 } else { 0.0 }
    }
}

fn cobbles(seed: u32) -> impl Fn(i32, i32) -> f64 {
    let cl = cells(seed, 44);
    move |x, y| {
        let q = cl(x, y);
        if q.edge < 1.1 {
            return 0.05;
        }
        let dx = toward(q.p[0] - x as f64 - 0.5);
        let dy = toward(q.p[1] - y as f64 - 0.5);
        0.34 + q.p[2] * 0.34 + ((dx + dy) * 0.045).clamp(-0.2, 0.2) - if q.edge < 2.2 { 0.12 } else { 0.0 }
    }
}

fn half_timber(seed: u32) -> impl Fn(i32, i32) -> Tone {
    let pl = plaster(seed);
    let grain_t = noise(seed + 5, 4);
    let (t, p) = (5, 32);
    let frame = move |x: i32, y: i32| -> (i32, i32) {
        let (px, py) = (x % p, y % p);
        let odd = (x / p + y / p) % 2;
        if px < t {
            return (0, px);
        }
        if py < t {
            return (1, py);
        }
        let d = (px - t - (py - t)) as f64;
        if odd == 0 && d.abs() < 2.5 {
            return (2, round(d + 2.0) as i32);
        }
        (-1, 0)
    };
    move |x, y| {
        let (f, k) = frame(x, y);
        if f >= 0 {
            let edge = if k == 0 {
                0.16
            } else if k >= t - 1 {
                -0.16
            } else {
                0.0
            };
            return (0.46 + (grain_t(x as f64, (y * 3) as f64) - 0.5) * 0.36 + edge, 1);
        }
        let shade = frame((x + S - 1) % S, y).0 >= 0 || frame(x, (y + S - 1) % S).0 >= 0;
        (pl(x, y) - if shade { 0.16 } else { 0.0 }, 0)
    }
}

fn log_ends(seed: u32) -> impl Fn(i32, i32) -> f64 {
    let cl = cells(seed, 26);
    move |x, y| {
        let q = cl(x, y);
        if q.edge < 1.2 {
            return 0.04;
        }
        let d = hypot(&[toward(q.p[0] - x as f64 - 0.5), toward(q.p[1] - y as f64 - 0.5)]);
        0.5 + q.p[2] * 0.2 - if d.floor() % 2.0 != 0.0 { 0.08 } else { 0.0 } - if q.edge < 2.4 { 0.18 } else { 0.0 }
    }
}

/// urbanPictures: every town style's setts, flags, cobbles and wall, and the shared walls (URBAN_ARCHIVE).
pub fn urban_pictures() -> BTreeMap<u32, Picture> {
    let mut out = BTreeMap::new();
    for (k, &(key, stone_stops, wall, wall_stops)) in URBAN_STYLES.iter().enumerate() {
        let base = 0x9100 + k as u32 * 16;
        let (stone, wall_ramp) = (ramp28(&stone_stops), ramp28(&wall_stops));
        let rec = |kind: u32| k as u32 * 8 + kind;
        if key == "planks" {
            let mut r7 = rng(base);
            let grain_t = noise(base + 1, 4);
            let rows: Vec<(i32, i32, i32, f64)> = (0..S / 8)
                .map(|i| {
                    let end = (r7() * S as f64).floor() as i32;
                    (i * 8, 8, end, 0.36 + r7() * 0.3)
                })
                .collect();
            let plank = |x: i32, y: i32| {
                let (y0, h, end, b) = rows[(y / 8) as usize];
                let dy = y - y0;
                if dy == 0 || x == end {
                    return 0.04;
                }
                b + (grain_t(x as f64, (y * 4) as f64) - 0.5) * 0.45 + if dy == 1 { 0.15 } else { 0.0 }
                    - if dy == h - 1 { 0.14 } else { 0.0 }
            };
            out.insert(rec(urban_kind::SETTS), painted1(stone.clone(), base, 0.06, plank));
            out.insert(rec(urban_kind::FLAGS), painted1(stone.clone(), base, 0.06, plank));
            out.insert(rec(urban_kind::COBBLES), painted1(stone.clone(), base, 0.06, cobbles(base + 2)));
        } else {
            let setts = Masonry::new(base, courses([7, 9], [8, 12], 0.16, 0.02));
            out.insert(rec(urban_kind::SETTS), painted1(stone.clone(), base, 0.06, |x, y| setts.tone(x, y)));
            let flags = Masonry::new(base + 1, courses([14, 21], [18, 30], 0.12, 0.02));
            out.insert(rec(urban_kind::FLAGS), painted1(stone.clone(), base, 0.06, |x, y| flags.tone(x, y)));
            out.insert(rec(urban_kind::COBBLES), painted1(stone.clone(), base, 0.06, cobbles(base + 2)));
        }
        let law: Box<dyn Fn(i32, i32) -> f64> = match wall {
            WallKind::Brick => {
                let m = Masonry::new(base + 3, courses([5, 6], [10, 14], 0.16, 0.02));
                Box::new(move |x, y| m.tone(x, y))
            }
            WallKind::Rubble => {
                let m = Masonry::new(base + 3, courses([8, 13], [10, 20], 0.26, 0.05));
                Box::new(move |x, y| m.tone(x, y))
            }
            WallKind::Ashlar => {
                let m = Masonry::new(base + 3, courses([14, 18], [22, 32], 0.08, 0.01));
                Box::new(move |x, y| m.tone(x, y))
            }
            WallKind::Stakes => Box::new(stakes(base + 3)),
            WallKind::Adobe => Box::new(plaster(base + 3)),
        };
        out.insert(rec(urban_kind::WALL), painted1(wall_ramp, base + 3, 0.06, law));
    }
    let mut masonry_wall = |record: u32, seed: u32, o: Courses, stops: [Rgb; 4]| {
        let m = Masonry::new(seed, o);
        out.insert(record, painted1(ramp28(&stops), seed, 0.06, |x, y| m.tone(x, y)));
    };
    masonry_wall(
        urban_art::BRICK,
        0x9a01,
        courses([5, 6], [10, 14], 0.16, 0.02),
        [c(62, 26, 18), c(118, 52, 34), c(160, 84, 58), c(198, 128, 96)],
    );
    masonry_wall(
        urban_art::ASHLAR,
        0x9a03,
        courses([14, 18], [22, 32], 0.08, 0.01),
        [c(58, 58, 56), c(112, 110, 104), c(160, 156, 148), c(200, 196, 186)],
    );
    masonry_wall(
        urban_art::OCHRE_ASHLAR,
        0x9a04,
        courses([14, 18], [22, 32], 0.08, 0.01),
        [c(100, 70, 40), c(156, 116, 70), c(200, 156, 104), c(230, 196, 144)],
    );
    masonry_wall(
        urban_art::WHITE_ASHLAR,
        0x9a05,
        courses([14, 18], [22, 32], 0.07, 0.01),
        [c(140, 138, 130), c(192, 190, 180), c(224, 222, 212), c(246, 244, 236)],
    );
    masonry_wall(
        urban_art::SAND_BRICK,
        0x9a06,
        courses([5, 7], [11, 15], 0.14, 0.02),
        [c(118, 88, 54), c(176, 140, 96), c(210, 176, 126), c(236, 210, 164)],
    );
    let ht = half_timber(0x9a02);
    out.insert(
        urban_art::HALF_TIMBER,
        painted(
            &[
                ramp28(&[c(112, 100, 82), c(146, 134, 114), c(168, 156, 134), c(184, 174, 152)]),
                ramp28(&[c(58, 42, 28), c(86, 64, 42), c(112, 86, 58), c(134, 106, 74)]),
            ],
            0x9a02,
            0.06,
            S,
            S,
            ht,
        ),
    );
    out.insert(
        urban_art::LOG_ENDS,
        painted1(
            ramp28(&[c(48, 30, 16), c(110, 76, 44), c(168, 126, 80), c(210, 172, 120)]),
            0x9a07,
            0.06,
            log_ends(0x9a07),
        ),
    );
    out
}
