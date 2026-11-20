//! sdHallArt.js: what the hall's stones, lecterns and lights wear (the realm's records 5 to 20), painted in code.
#![allow(clippy::needless_range_loop)] // the loops mirror the JS index for index

use super::look::SD_RAMP;
use super::pixel_kit::{bayer, blend_rgb, image, noise_field, palette_of, quantize, ramp, rng, scale, step, Img, Rgb};
use super::sky_art::{glyph, SD_HOUR_NUMERALS};
use crate::makers::js::{atan2, cos, round, sin, PI};
use crate::mesh::js_hypot;

pub const SD_HALL_ATLAS_RECORD: u32 = 5;
pub const SD_HALL_BAND_RECORD: u32 = 6;
pub const SD_HALL_GOLD_DIM_RECORD: u32 = 7;
pub const SD_HALL_EMBER_DIM_RECORD: u32 = 8;
/// .. 15: the gem at a count of 0 to 6.
pub const SD_HALL_GEM_RECORD: u32 = 9;
pub const SD_HALL_BRIDGE_RECORD: u32 = 16;
pub const SD_HALL_FLASH_RECORD: u32 = 17;

/// SD_HALL_GLOW_RECORD.
pub struct GlowRecords {
    pub brass: u32,
    pub mantella: u32,
    pub fray: u32,
}
pub const SD_HALL_GLOW_RECORD: GlowRecords = GlowRecords { brass: 18, mantella: 19, fray: 20 };

/// SD_GLOW_COLORS (sRGB).
pub struct GlowColors {
    pub brass: Rgb,
    pub mantella: Rgb,
    pub fray: Rgb,
}
pub const SD_GLOW_COLORS: GlowColors =
    GlowColors { brass: [255, 214, 130], mantella: [150, 255, 200], fray: [255, 96, 40] };
pub const SD_FLASH_COLOR: Rgb = [214, 255, 228];

/// An atlas cell: [x, y, w, h], texels, y up.
pub type Cell = [f64; 4];

/// SD_HALL_ATLAS.
pub struct HallAtlas {
    pub size: f64,
    pub stone: Cell,
    pub plinth: Cell,
    pub emblem: [Cell; 6],
    pub banner: [Cell; 6],
    pub ledger: [Cell; 6],
    pub dial: Cell,
    pub handle: Cell,
    pub bronze: Cell,
}

const fn emblem(k: usize) -> Cell {
    [64.0 + 64.0 * (k % 3) as f64, 64.0 * (k / 3) as f64, 64.0, 64.0]
}

pub const SD_HALL_ATLAS: HallAtlas = HallAtlas {
    size: 256.0,
    stone: [0.0, 0.0, 64.0, 128.0],
    plinth: [0.0, 128.0, 64.0, 16.0],
    emblem: [emblem(0), emblem(1), emblem(2), emblem(3), emblem(4), emblem(5)],
    banner: [
        [0.0, 144.0, 32.0, 80.0],
        [32.0, 144.0, 32.0, 80.0],
        [64.0, 144.0, 32.0, 80.0],
        [96.0, 144.0, 32.0, 80.0],
        [128.0, 144.0, 32.0, 80.0],
        [160.0, 144.0, 32.0, 80.0],
    ],
    ledger: [
        [0.0, 226.0, 40.0, 28.0],
        [40.0, 226.0, 40.0, 28.0],
        [80.0, 226.0, 40.0, 28.0],
        [120.0, 226.0, 40.0, 28.0],
        [160.0, 226.0, 40.0, 28.0],
        [200.0, 226.0, 40.0, 28.0],
    ],
    dial: [192.0, 128.0, 64.0, 64.0],
    handle: [192.0, 192.0, 16.0, 32.0],
    bronze: [208.0, 192.0, 16.0, 16.0],
};

/// atlasUv: where (s, t) of a cell falls in the atlas, texel centres first to last.
pub fn atlas_uv(cell: Cell, s: f64, t: f64) -> [f64; 2] {
    [
        (cell[0] + 0.5 + s * (cell[2] - 1.0)) / SD_HALL_ATLAS.size,
        (cell[1] + 0.5 + t * (cell[3] - 1.0)) / SD_HALL_ATLAS.size,
    ]
}

/// SD_BANNER_RAMPS: the kingdoms' cloth.
pub const SD_BANNER_RAMPS: [[Rgb; 5]; 6] = [
    [[34, 12, 12], [56, 20, 18], [82, 30, 26], [110, 44, 36], [138, 62, 50]],
    [[40, 26, 14], [64, 42, 22], [92, 62, 32], [120, 84, 46], [148, 108, 64]],
    [[14, 30, 28], [22, 46, 42], [34, 64, 58], [48, 84, 76], [66, 106, 96]],
    [[24, 24, 22], [40, 38, 34], [58, 55, 50], [80, 76, 68], [104, 98, 88]],
    [[26, 14, 24], [42, 24, 40], [60, 36, 56], [80, 50, 74], [104, 68, 96]],
    [[14, 10, 10], [24, 18, 16], [36, 26, 22], [50, 36, 30], [66, 48, 40]],
];
/// SD_GEM_RAMP: the soul-gem's crystal.
pub const SD_GEM_RAMP: [Rgb; 5] = [[16, 34, 26], [30, 70, 50], [60, 130, 92], [100, 200, 140], [150, 255, 200]];

/// gemGlow: the gem's own light at a count of `n` (0..6).
pub fn gem_glow(n: f64) -> f64 {
    (3.0 + 2.0 * n.clamp(0.0, 6.0)) / 15.0
}

pub const SD_RELIEF_EDGE_GLOW: f64 = 0.04;

fn hypot(a: f64, b: f64) -> f64 {
    js_hypot(&[a, b])
}

/// segDist: distance from (px, py) to the segment a-b.
fn seg_dist(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let l2 = if l2 == 0.0 { 1.0 } else { l2 };
    let t = (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0);
    hypot(px - ax - t * dx, py - ay - t * dy)
}

/// inTri: whether (u, v) lies in the triangle a, b, c.
fn in_tri(u: f64, v: f64, a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let s = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (p[0] - r[0]) * (q[1] - r[1]) - (q[0] - r[0]) * (p[1] - r[1]);
    let (d1, d2, d3) = (s([u, v], a, b), s([u, v], b, c), s([u, v], c, a));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

/// A sign's mask over (u, v): 1 where the sign is, 0.5 for its darker inner marks, 0 elsewhere.
pub type Sign = fn(f64, f64) -> f64;

fn lion(u: f64, v: f64) -> f64 {
    let (r, a) = (hypot(u, v), atan2(u, v));
    if hypot(u - 0.17, v - 0.1) < 0.06 || hypot(u + 0.17, v - 0.1) < 0.06 {
        return 0.5;
    }
    if in_tri(u, v, [-0.08, -0.04], [0.08, -0.04], [0.0, -0.16]) {
        return 0.5;
    }
    if r < 0.4 {
        return 1.0;
    }
    if r > 0.46 && r < 0.66 + 0.07 * cos(a * 10.0) {
        1.0
    } else {
        0.0
    }
}

fn sun(u: f64, v: f64) -> f64 {
    let r = hypot(u, v);
    if r < 0.3 {
        return 1.0;
    }
    let sector = ((atan2(u, v) / (PI * 2.0)) * 12.0 + 12.0) % 1.0;
    let half = 0.42 * ((0.8 - r) / 0.44).max(0.0);
    if r > 0.36 && r < 0.8 && (sector - 0.5).abs() < half {
        1.0
    } else {
        0.0
    }
}

fn ship(u: f64, v: f64) -> f64 {
    if v > -0.45 && v < -0.2 && u.abs() < 0.45 + (v + 0.45) * 0.8 {
        return 1.0;
    }
    if u.abs() < 0.035 && (-0.2..0.62).contains(&v) {
        return 1.0;
    }
    if in_tri(u, v, [0.07, 0.56], [0.07, -0.12], [0.52, -0.12]) {
        return 1.0;
    }
    if in_tri(u, v, [-0.06, 0.5], [-0.06, -0.12], [-0.38, -0.12]) {
        return 0.5;
    }
    if (v - (-0.58 + 0.03 * sin(u * 14.0))).abs() < 0.025 && u.abs() < 0.7 {
        1.0
    } else {
        0.0
    }
}

fn tusk(u: f64, v: f64) -> f64 {
    let (cx, cy, rr) = (0.55, -0.6, 1.0);
    let (d, a) = (hypot(u - cx, v - cy), atan2(v - cy, u - cx));
    let (a0, a1) = (PI * 0.98, PI * 0.5);
    let t = (a0 - a) / (a0 - a1);
    if !(0.0..=1.0).contains(&t) {
        return 0.0;
    }
    let w = 0.2 * libm::pow(1.0 - t, 0.8);
    if (d - rr).abs() >= w {
        return 0.0;
    }
    if t < 0.18 && (d - rr).abs() < w * 0.35 {
        0.5
    } else {
        1.0
    }
}

fn crown(u: f64, v: f64) -> f64 {
    if v > -0.38 && v < -0.12 && u.abs() < 0.58 {
        return if (v + 0.25).abs() < 0.035 { 0.5 } else { 1.0 };
    }
    let xs = [-0.44, -0.22, 0.0, 0.22, 0.44];
    let hs = [0.28, 0.4, 0.56, 0.4, 0.28];
    for k in 0..5 {
        if in_tri(u, v, [xs[k] - 0.09, -0.12], [xs[k] + 0.09, -0.12], [xs[k], -0.12 + hs[k]]) {
            return 1.0;
        }
    }
    0.0
}

fn dragon(u: f64, v: f64) -> f64 {
    let tube = |pts: &[[f64; 2]], w0: f64, w1: f64| {
        for k in 0..pts.len() - 1 {
            let t = k as f64 / (pts.len() - 1) as f64;
            if seg_dist(u, v, pts[k][0], pts[k][1], pts[k + 1][0], pts[k + 1][1]) < w0 + (w1 - w0) * t {
                return true;
            }
        }
        false
    };
    if hypot(u - 0.36, v - 0.33) < 0.035 {
        return 0.5;
    }
    if ((u - 0.0) / 0.24) * ((u - 0.0) / 0.24) + ((v + 0.12) / 0.14) * ((v + 0.12) / 0.14) < 1.0 {
        return 1.0;
    }
    if tube(&[[0.12, -0.06], [0.24, 0.1], [0.3, 0.26]], 0.08, 0.06) {
        return 1.0;
    }
    if in_tri(u, v, [0.24, 0.22], [0.27, 0.42], [0.58, 0.3]) || in_tri(u, v, [0.28, 0.4], [0.35, 0.4], [0.25, 0.56]) {
        return 1.0;
    }
    if tube(&[[-0.2, -0.16], [-0.38, -0.3], [-0.5, -0.46], [-0.66, -0.5]], 0.07, 0.015) {
        return 1.0;
    }
    if in_tri(u, v, [-0.72, -0.5], [-0.62, -0.42], [-0.6, -0.58]) {
        return 1.0;
    }
    if tube(&[[-0.08, -0.24], [-0.1, -0.38]], 0.035, 0.03) || tube(&[[0.1, -0.24], [0.12, -0.38]], 0.035, 0.03) {
        return 1.0;
    }
    let wing = in_tri(u, v, [-0.12, -0.04], [0.1, -0.02], [-0.18, 0.66])
        || in_tri(u, v, [-0.12, -0.04], [-0.18, 0.66], [-0.6, 0.42]);
    if wing {
        return if seg_dist(u, v, -0.18, 0.66, 0.1, -0.02) < 0.035 || seg_dist(u, v, -0.18, 0.66, -0.6, 0.42) < 0.035 {
            1.0
        } else {
            0.5
        };
    }
    0.0
}

/// SD_SIGNS: the lion, the sun, the ship, the tusk, the crown of bone, the dragon.
pub const SD_SIGNS: [Sign; 6] = [lion, sun, ship, tusk, crown, dragon];

/// SD_PIPS: a die's pips for 1 to 6, in (u, v).
pub const SD_PIPS: [&[[f64; 2]]; 6] = [
    &[[0.0, 0.0]],
    &[[-0.4, -0.4], [0.4, 0.4]],
    &[[-0.4, -0.4], [0.0, 0.0], [0.4, 0.4]],
    &[[-0.4, -0.4], [0.4, -0.4], [-0.4, 0.4], [0.4, 0.4]],
    &[[-0.4, -0.4], [0.4, -0.4], [0.0, 0.0], [-0.4, 0.4], [0.4, 0.4]],
    &[[-0.4, -0.45], [0.4, -0.45], [-0.4, 0.0], [0.4, 0.0], [-0.4, 0.45], [0.4, 0.45]],
];

/// cellOf: a painter clipped to one cell of `img`, in the cell's own texels (y up).
struct CellPaint<'a> {
    img: &'a mut Img,
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
}

impl<'a> CellPaint<'a> {
    fn new(img: &'a mut Img, cell: Cell) -> Self {
        Self { img, x0: cell[0] as i64, y0: cell[1] as i64, w: cell[2] as i64, h: cell[3] as i64 }
    }

    fn put(&mut self, x: i64, y: i64, rgb: Rgb) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let i = (((self.y0 + y) * self.img.width as i64 + self.x0 + x) * 4) as usize;
        self.img.colors[i..i + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    }
}

const B: [Rgb; 5] = SD_RAMP.basalt;
const BR: [Rgb; 6] = SD_RAMP.brass;
const BZ: [Rgb; 5] = SD_RAMP.bronze;
const VG: [Rgb; 5] = SD_RAMP.verdigris;
const PA: [Rgb; 5] = SD_RAMP.pale;

fn st(r: &[Rgb], i: i64) -> Rgb {
    step(r, i as f64)
}

fn rp(r: &[Rgb], t: f64, x: i64, y: i64) -> Rgb {
    ramp(r, t, x as f64, y as f64)
}

/// paintStone: the shafts' dressed basalt.
fn paint_stone(c: &mut CellPaint, seed: u32) {
    let mut r = rng(seed);
    let (w, h) = (c.w as f64, c.h as f64);
    let tone = noise_field(seed + 1, 4, w, h, None);
    let fine = noise_field(seed + 2, 16, w, h, None);
    let (cc, l) = (14i64, 32i64);
    let shade: Vec<f64> = (0..24).map(|_| 0.3 + 0.28 * r()).collect();
    for y in 0..c.h {
        for x in 0..c.w {
            let row = y / cc;
            let xs = x + (row % 2) * (l / 2);
            let (bx, by) = (xs % l, y % cc);
            if bx == 0 || by == 0 {
                c.put(x, y, st(&B, 0));
                continue;
            }
            let t = shade[((row * 3 + xs / l) % 24) as usize]
                + 0.14 * (tone(x as f64, y as f64) - 0.5)
                + 0.06 * (fine(x as f64, y as f64) - 0.5);
            let mut col = rp(&B, t, x, y);
            if by == cc - 1 || bx == 1 {
                col = st(&B, 3);
            } else if by == 1 || bx == l - 1 {
                col = st(&B, 1);
            }
            c.put(x, y, col);
        }
    }
    for _ in 0..6 {
        let x = (r() * w).floor() as i64;
        let y = (r() * h).floor() as i64;
        c.put(x, y, st(&B, 0));
        c.put(x + 1, y, st(&B, 0));
        c.put(x + 1, y - 1, st(&B, 1));
    }
}

/// paintPlinth: the plinth's two steps.
fn paint_plinth(c: &mut CellPaint) {
    for y in 0..c.h {
        for x in 0..c.w {
            let band = y % 8;
            let col = if band == 7 {
                st(&B, 3)
            } else if band == 0 || x % 16 == 0 {
                st(&B, 0)
            } else {
                rp(&B, 0.18 + 0.12 * (band as f64 / 7.0), x, y)
            };
            c.put(x, y, col);
        }
    }
}

/// paintEmblem: an Ending's heraldry in relief, its rubbed edge into `e`'s emission.
fn paint_emblem(c: &mut CellPaint, e: &mut CellPaint, i: usize) {
    let sign = SD_SIGNS[i];
    let bone = i == 4;
    let ink: &[Rgb] = if bone { &PA } else { &BR };
    let (w, h) = (c.w, c.h);
    let m = |x: i64, y: i64| {
        if x < 4 || y < 4 || x >= w - 4 || y >= h - 4 {
            0.0
        } else {
            sign((((x as f64 + 0.5) / w as f64) * 2.0 - 1.0) / 0.8, (((y as f64 + 0.5) / h as f64) * 2.0 - 1.0) / 0.8)
        }
    };
    let tone = noise_field(0x5d6a + i as u32, 8, w as f64, h as f64, None);
    for y in 0..h {
        for x in 0..w {
            let edge = x.min(y).min(w - 1 - x).min(h - 1 - y);
            if edge < 3 {
                let col = if edge == 0 {
                    st(&BR, 0)
                } else if (x < w / 2 && edge == 1) || y > h - 3 {
                    st(&BR, 4)
                } else {
                    st(&BR, 2)
                };
                c.put(x, y, col);
                continue;
            }
            if edge == 3 {
                c.put(x, y, st(&B, 0));
                continue;
            }
            let k = m(x, y);
            if k >= 1.0 {
                let lit = m(x - 1, y + 1) < 1.0;
                let shade = m(x + 1, y - 1) < 1.0;
                let col = if lit {
                    st(ink, 4)
                } else if shade {
                    st(ink, 1)
                } else {
                    rp(ink, if bone { 0.62 } else { 0.5 }, x, y)
                };
                c.put(x, y, col);
                if lit && !bone {
                    e.put(x, y, scale(st(&BR, 5), SD_RELIEF_EDGE_GLOW));
                }
            } else if k > 0.0 {
                let col = if bone {
                    st(&PA, 0)
                } else if (x + y) % 3 == 0 {
                    st(&VG, 1)
                } else {
                    st(&BR, 1)
                };
                c.put(x, y, col);
            } else {
                let col = if m(x - 1, y + 1) >= 1.0 || m(x - 2, y + 2) >= 1.0 {
                    st(&B, 0)
                } else {
                    rp(&B, 0.22 + 0.16 * tone(x as f64, y as f64), x, y)
                };
                c.put(x, y, col);
            }
        }
    }
}

/// paintBanner: a kingdom's banner.
fn paint_banner(c: &mut CellPaint, k: usize) {
    let f: &[Rgb] = &SD_BANNER_RAMPS[k];
    let thread: &[Rgb] = if k == 4 { &PA } else { &BR };
    let sign = SD_SIGNS[k];
    let (w, h) = (c.w, c.h);
    let m = |x: i64, y: i64| {
        let u = (x as f64 + 0.5 - w as f64 / 2.0) / 14.0;
        let v = (y as f64 + 0.5 - 50.0) / 14.0;
        if u.abs() > 1.0 || v.abs() > 1.0 {
            0.0
        } else {
            sign(u / 0.86, v / 0.86)
        }
    };
    for y in 0..h {
        for x in 0..w {
            let fold = 0.45 + 0.22 * sin(((x as f64 + 0.5) / 8.0) * PI * 2.0);
            let mut col = rp(f, fold, x, y);
            if x < 2 || x >= w - 2 || y >= h - 3 {
                col = if x == 0 || x == w - 1 || y == h - 1 { st(f, 0) } else { st(thread, 2) };
            } else if (14..18).contains(&y) {
                col = if y == 14 { st(f, 0) } else { st(thread, 2) };
            }
            let s = m(x, y);
            if s >= 1.0 {
                col = if m(x - 1, y + 1) < 1.0 { st(thread, 4) } else { st(thread, 3) };
            } else if s > 0.0 {
                col = st(thread, 1);
            } else if m(x + 1, y) >= 1.0 || m(x - 1, y) >= 1.0 || m(x, y + 1) >= 1.0 || m(x, y - 1) >= 1.0 {
                col = st(f, 0);
            }
            c.put(x, y, col);
        }
    }
}

/// paintLedger: a lectern's open bronze ledger, numbered in pips.
fn paint_ledger(c: &mut CellPaint, k: usize) {
    let (w, h) = (c.w, c.h);
    let mid = w / 2;
    for y in 0..h {
        for x in 0..w {
            let col = if x < 2 || x >= w - 2 || y < 2 || y >= h - 2 {
                if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                    st(&BZ, 0)
                } else {
                    st(&BZ, 1)
                }
            } else if x == mid - 1 || x == mid {
                st(&BZ, 0)
            } else {
                let mut col = rp(&BZ, if x < mid { 0.82 } else { 0.78 }, x, y);
                if y == h - 3 {
                    col = st(&BZ, 4);
                }
                if x > mid + 1 && x < w - 4 && y > 4 && y < h - 5 && y % 3 == 0 && (x * 7 + y * 3) % 11 > 1 {
                    col = st(&BZ, 1);
                }
                col
            };
            c.put(x, y, col);
        }
    }
    let (cx, cy) = ((mid - 1) as f64 / 2.0 + 0.5, h as f64 / 2.0);
    for &[px, py] in SD_PIPS[k] {
        let x0 = round(cx + px * 11.0 - 1.5) as i64;
        let y0 = round(cy + py * 13.0 - 1.5) as i64;
        for dy in 0..3 {
            for dx in 0..3 {
                c.put(x0 + dx, y0 + dy, if dx == 0 || dy == 2 { st(&BR, 5) } else { st(&BR, 3) });
            }
        }
        for d in 0..3 {
            c.put(x0 + 3, y0 + d - 1, st(&BZ, 0));
            c.put(x0 + d + 1, y0 - 1, st(&BZ, 0));
        }
    }
}

/// paintDial: a stone's dial face.
fn paint_dial(c: &mut CellPaint) {
    for y in 0..c.h {
        for x in 0..c.w {
            let u = ((x as f64 + 0.5) / c.w as f64) * 2.0 - 1.0;
            let v = ((y as f64 + 0.5) / c.h as f64) * 2.0 - 1.0;
            let r = hypot(u, v);
            let hour = ((atan2(u, v) / (PI * 2.0)) * 12.0 + 12.0) % 12.0;
            let off = (hour - round(hour)).abs() * (PI / 6.0) * r;
            let quarter = round(hour) % 3.0 == 0.0;
            let mut col = rp(&B, 0.12 + 0.12 * (1.0 - r), x, y);
            if r > (if quarter { 0.5 } else { 0.6 }) && r < 0.84 && off < (if quarter { 0.06 } else { 0.042 }) {
                col = if off < 0.02 { st(&BR, 4) } else { st(&BR, 2) };
            } else if r > 0.28 && r < 0.32 {
                col = st(&BR, 1);
            }
            c.put(x, y, col);
        }
    }
}

/// paintHandle: a handle's cast lever face, its chevron pointing to +u.
fn paint_handle(c: &mut CellPaint) {
    let w = c.w;
    let chev = |x: i64, y: i64| {
        let d = (y as f64 - 15.5).abs() * 0.55;
        let xr = (w - 1 - x) as f64;
        xr - 4.0 >= d && xr - 4.0 < d + 3.2
    };
    for y in 0..c.h {
        for x in 0..c.w {
            let mut col = if x == 0 || y == 0 {
                st(&BR, 4)
            } else if x == c.w - 1 || y == c.h - 1 {
                st(&BR, 0)
            } else {
                rp(&BR, 0.35, x, y)
            };
            if chev(x, y) {
                col = if !chev(x - 1, y + 1) {
                    st(&BR, 5)
                } else if !chev(x + 1, y - 1) {
                    st(&BR, 1)
                } else {
                    st(&BR, 3)
                };
            }
            c.put(x, y, col);
        }
    }
    for y in [3, c.h - 4] {
        c.put(7, y, st(&BR, 4));
        c.put(8, y, st(&BR, 5));
        c.put(8, y - 1, st(&BR, 0));
        c.put(9, y - 1, st(&BR, 0));
    }
}

/// paintBronze: dark bronze, bevelled.
fn paint_bronze(c: &mut CellPaint) {
    for y in 0..c.h {
        for x in 0..c.w {
            let col = if x == 0 || y == c.h - 1 {
                st(&BZ, 3)
            } else if x == c.w - 1 || y == 0 {
                st(&BZ, 0)
            } else {
                rp(&BZ, 0.28, x, y)
            };
            c.put(x, y, col);
        }
    }
}

/// A picture the hall wears: its colour and its own light.
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    pub albedo: Img,
    pub emission: Img,
}

/// hallAtlasArt: the hall's atlas, every cell painted, then quantized to its ramps.
pub fn hall_atlas_art() -> Art {
    let s = SD_HALL_ATLAS.size as usize;
    let a = &SD_HALL_ATLAS;
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    for i in 0..s * s {
        albedo.colors[i * 4 + 3] = 255;
        emission.colors[i * 4 + 3] = 255;
    }
    paint_stone(&mut CellPaint::new(&mut albedo, a.stone), 0x5d60);
    paint_plinth(&mut CellPaint::new(&mut albedo, a.plinth));
    for i in 0..6 {
        paint_emblem(&mut CellPaint::new(&mut albedo, a.emblem[i]), &mut CellPaint::new(&mut emission, a.emblem[i]), i);
    }
    for k in 0..6 {
        paint_banner(&mut CellPaint::new(&mut albedo, a.banner[k]), k);
    }
    for k in 0..6 {
        paint_ledger(&mut CellPaint::new(&mut albedo, a.ledger[k]), k);
    }
    paint_dial(&mut CellPaint::new(&mut albedo, a.dial));
    paint_handle(&mut CellPaint::new(&mut albedo, a.handle));
    paint_bronze(&mut CellPaint::new(&mut albedo, a.bronze));
    let mut ramps: Vec<&[Rgb]> = vec![&B, &BR, &BZ, &VG, &PA];
    ramps.extend(SD_BANNER_RAMPS.iter().map(|r| &r[..]));
    quantize(&mut albedo, &palette_of(&ramps));
    Art { albedo, emission }
}

/// lightArt: an S-square light, its colour as albedo and `k` of it its own light.
fn light_art(s: usize, color: Rgb, k: f64) -> Art {
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    for i in 0..s * s {
        for c in 0..4 {
            albedo.colors[i * 4 + c] = if c < 3 { color[c] } else { 255 };
            emission.colors[i * 4 + c] = if c < 3 { round(color[c] as f64 * k) as u8 } else { 255 };
        }
    }
    Art { albedo, emission }
}

/// hallGlowArt: a light the hall gives.
pub fn hall_glow_art(color: Rgb) -> Art {
    light_art(16, color, 1.0)
}

/// hallBandArt: the Concord's band, the Mantella's green dithered into gold.
pub fn hall_band_art() -> Art {
    let (w, h) = (16usize, 64usize);
    let (mut albedo, mut emission) = (image(w, h), image(w, h));
    for y in 0..h {
        for x in 0..w {
            let c = if (y as f64 + 0.5) / h as f64 > bayer(x as f64, y as f64) {
                SD_GLOW_COLORS.brass
            } else {
                SD_GLOW_COLORS.mantella
            };
            let i = (y * w + x) * 4;
            albedo.colors[i..i + 3].copy_from_slice(&c);
            emission.colors[i..i + 3].copy_from_slice(&c);
            albedo.colors[i + 3] = 255;
            emission.colors[i + 3] = 255;
        }
    }
    Art { albedo, emission }
}

/// hallGemArt: the soul-gem at a count of `n`.
pub fn hall_gem_art(n: f64) -> Art {
    let s = 16usize;
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    let k = gem_glow(n);
    for y in 0..s {
        for x in 0..s {
            let facet = ((x + y) / 4 % 3) as f64;
            let edge = if x < 2 || y > s - 3 { 0.25 } else { 0.0 };
            let t = (0.35 + 0.2 * facet + edge) * (0.55 + 0.45 * k);
            let c = ramp(&SD_GEM_RAMP, t, x as f64, y as f64);
            let i = (y * s + x) * 4;
            for j in 0..3 {
                albedo.colors[i + j] = c[j];
                let lit = if t > 0.6 { 1.0 } else { 0.0 };
                emission.colors[i + j] = round(SD_GEM_RAMP[4][j] as f64 * k * (0.7 + 0.3 * lit)) as u8;
            }
            albedo.colors[i + 3] = 255;
            emission.colors[i + 3] = 255;
        }
    }
    quantize(&mut albedo, &SD_GEM_RAMP);
    Art { albedo, emission }
}

/// hallBridgeArt: the bridge's twelve plates of hard light, each engraved with its hour.
pub fn hall_bridge_art() -> Art {
    let (w, h) = (64usize, 192usize);
    let (mut albedo, mut emission) = (image(w, h), image(w, h));
    let engraved = scale(SD_GLOW_COLORS.mantella, 0.45);
    let mut put = |x: usize, y: usize, c: Rgb, k: f64| {
        let i = (y * w + x) * 4;
        for j in 0..3 {
            albedo.colors[i + j] = c[j];
            emission.colors[i + j] = round(c[j] as f64 * k) as u8;
        }
        albedo.colors[i + 3] = 255;
        emission.colors[i + 3] = 255;
    };
    for j in 0..12 {
        let s = SD_HOUR_NUMERALS[(12 - j) % 12];
        let y0 = j * 16;
        for y in 0..16 {
            for x in 0..w {
                let edge = x == 0 || x == w - 1 || y == 0 || y == 15;
                put(x, y0 + y, if edge { SD_GLOW_COLORS.brass } else { SD_GLOW_COLORS.mantella }, 1.0);
            }
        }
        let mut cells = Vec::new();
        let mut cx = 0i64;
        for ch in s.chars() {
            let g = glyph(ch);
            for gx in 0..g.w {
                for gy in 0..7 {
                    if (g.rows[gy] >> (g.w - 1 - gx)) & 1 == 1 {
                        cells.push((cx + gx, gy as i64));
                    }
                }
            }
            cx += g.w + 1;
        }
        let wn = cx - 1;
        let ox = (w as i64 - wn * 2).div_euclid(2);
        for (gx, gy) in cells {
            for dx in 0..2 {
                for dy in 0..2 {
                    put((ox + gx * 2 + dx) as usize, (y0 as i64 + 1 + (6 - gy) * 2 + dy) as usize, engraved, 0.6);
                }
            }
        }
    }
    Art { albedo, emission }
}

/// hallArt: every picture the hall wears, by record (5 to 20, each once).
pub fn hall_art() -> Vec<(u32, Art)> {
    let mut out = vec![(SD_HALL_ATLAS_RECORD, hall_atlas_art()), (SD_HALL_BAND_RECORD, hall_band_art())];
    out.push((SD_HALL_GOLD_DIM_RECORD, light_art(16, blend_rgb([0, 0, 0], SD_GLOW_COLORS.brass, 0.6), 0.45)));
    out.push((SD_HALL_EMBER_DIM_RECORD, light_art(16, blend_rgb([0, 0, 0], SD_GLOW_COLORS.fray, 0.55), 0.4)));
    for n in 0..=6 {
        out.push((SD_HALL_GEM_RECORD + n, hall_gem_art(n as f64)));
    }
    out.push((SD_HALL_BRIDGE_RECORD, hall_bridge_art()));
    out.push((SD_HALL_FLASH_RECORD, light_art(16, SD_FLASH_COLOR, 1.0)));
    let g = &SD_HALL_GLOW_RECORD;
    let c = &SD_GLOW_COLORS;
    for (rec, col) in [(g.brass, c.brass), (g.mantella, c.mantella), (g.fray, c.fray)] {
        out.push((rec, hall_glow_art(col)));
    }
    out
}
