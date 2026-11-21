//! src/world/eliteGates/egBandArt.js: each Elite band's own dress, painted in code into its own archive (`band_archive`) with the Hour's paint
//! box (`sd::pixel_kit`): the ground's records (floor, metal, root, arena, cobble, edge, molten, pillar) and the kit's
//! thirteen (shaft to chain). The same pixels every call. The Beats' tell records (egBeatWarnArt) are not here.

use crate::makers::js::{atan2, cos, hypot, round, sin, PI};
use crate::sd::look::SD_RAMP;
use crate::sd::pixel_kit::{
    bayer, bevel, image, noise, noise_field, palette_of, put, put_texel, quantize, ramp, rivet, rng, scale, step, Art,
    Img, Rgb,
};
use crate::sd::realm_art::{SD_ART_SIZE, SD_BRASS_EDGE_GLOW, SD_EDGE_GLOW, SD_ROOT_ART_H};

use super::atmos::eg_atmos_of;

/// EG_DRESS: the Hour's records each band paints under its own archive.
pub mod dress {
    pub const FLOOR: u32 = 0;
    pub const BRASS: u32 = 1;
    pub const ROOT: u32 = 2;
    pub const ARENA: u32 = 4;
    pub const COBBLE: u32 = 31;
    pub const EDGE: u32 = 32;
    pub const MOLTEN: u32 = 33;
    pub const PILLAR: u32 = 56;
}

/// EG_BAND_RECORDS: the dress records, then the kit's (src/world/eliteGates/egKit.js EG_KIT_RECORDS).
pub const EG_BAND_RECORDS: [u32; 21] = [0, 1, 2, 4, 31, 32, 33, 56, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 81];
/// EG_CUTOUT_RECORDS: the banner's and the fixture's pictures have holes.
pub const EG_CUTOUT_RECORDS: [u32; 2] = [64, 67];
pub const EG_MOLTEN_GLOW: f64 = 0.75;
pub const EG_MOLTEN_LUMA_MAX: f64 = 0.45;
pub const EG_SEAM_LUMA_MAX: f64 = 0.3;

type Ramp = [Rgb; 5];

/// EG_BAND_RAMPS: a band's ramps, dark to light.
#[derive(Clone, Copy, Debug)]
pub struct BandRamps {
    pub stone: Ramp,
    pub vein: Ramp,
    pub metal: Ramp,
    pub accent: Ramp,
    pub liquid: Ramp,
    pub cloth: Ramp,
    pub deep: Ramp,
    pub fix: Ramp,
    pub flame: Ramp,
    pub tile: Ramp,
    pub haze: Ramp,
}

const FIRE: Ramp = [[120, 30, 8], [180, 60, 14], [230, 96, 24], [255, 120, 30], [255, 176, 90]];
const SOUL: Ramp = [[40, 70, 86], [64, 112, 136], [90, 152, 180], [120, 200, 230], [176, 228, 244]];
const BONE: Ramp = [[92, 86, 74], [120, 112, 96], [150, 142, 122], [178, 170, 148], [204, 196, 174]];
const MOON: Ramp = [[160, 166, 176], [174, 180, 190], [187, 193, 202], [200, 206, 215], [214, 220, 228]];
const SILVER_GREY: Ramp = [[96, 102, 114], [120, 126, 138], [160, 166, 176], [187, 193, 202], [214, 220, 228]];
const IRON: Ramp = [[26, 26, 28], [44, 44, 48], [66, 66, 70], [92, 90, 92], [120, 116, 114]];
const SLAG: Ramp = [[22, 12, 9], [36, 20, 13], [54, 30, 18], [76, 42, 24], [100, 58, 32]];
/// The edge line's gold, the same in every band (the Galleries' metal).
const GOLD: Ramp = [[140, 98, 40], [172, 124, 52], [196, 146, 64], [228, 184, 100], [246, 206, 120]];

/// hazeOf: a band's fog colour at its middle step, a step under and over.
fn haze_of(band: i32) -> Ramp {
    let fog = eg_atmos_of(band).fog_color;
    [0.5, 0.75, 1.0, 1.3, 1.6].map(|k| fog.map(|c| round((c * 255.0 * k).min(255.0)) as u8))
}

/// EG_BAND_RAMPS[band], the band held to 0..3.
pub fn band_ramps(band: i32) -> BandRamps {
    let band = band.clamp(0, 3);
    let haze = haze_of(band);
    match band {
        0 => BandRamps {
            stone: [[150, 146, 138], [166, 162, 154], [182, 178, 169], [198, 194, 185], [214, 210, 200]],
            vein: [[52, 48, 46], [74, 70, 66], [98, 94, 88], [122, 118, 112], [140, 136, 130]],
            metal: GOLD,
            accent: [[36, 52, 96], [48, 68, 124], [62, 86, 150], [76, 104, 174], [92, 124, 196]],
            liquid: FIRE,
            cloth: [[20, 26, 52], [30, 40, 76], [42, 56, 102], [56, 74, 128], [72, 94, 152]],
            deep: [[30, 12, 10], [50, 20, 14], [74, 30, 20], [100, 44, 28], [128, 60, 38]],
            fix: SD_RAMP.bronze,
            flame: [[140, 48, 12], [206, 98, 24], [242, 154, 54], [255, 204, 108], [255, 234, 168]],
            tile: [[62, 68, 82], [84, 90, 106], [108, 114, 130], [134, 140, 154], [160, 166, 178]],
            haze,
        },
        1 => BandRamps {
            stone: [[44, 37, 56], [64, 55, 78], [86, 75, 102], [110, 98, 130], [134, 121, 158]],
            vein: [[14, 11, 18], [22, 18, 28], [30, 25, 38], [40, 34, 50], [50, 42, 62]],
            metal: BONE,
            accent: SOUL,
            liquid: SOUL,
            cloth: [[46, 44, 52], [66, 64, 72], [88, 86, 94], [112, 110, 118], [138, 136, 144]],
            deep: [[12, 9, 12], [20, 15, 19], [30, 23, 28], [42, 33, 38], [56, 45, 50]],
            fix: [[14, 14, 18], [26, 26, 32], [40, 40, 48], [58, 58, 68], [80, 80, 92]],
            flame: SOUL,
            tile: BONE,
            haze,
        },
        2 => BandRamps {
            stone: [[18, 18, 28], [30, 31, 44], [44, 46, 62], [62, 65, 84], [86, 90, 112]],
            vein: [[8, 8, 13], [12, 12, 19], [17, 17, 26], [23, 23, 34], [30, 30, 44]],
            metal: MOON,
            accent: SILVER_GREY,
            liquid: [[64, 68, 76], [104, 110, 120], [150, 156, 166], [196, 202, 212], [228, 232, 238]],
            cloth: [[10, 8, 14], [18, 15, 24], [28, 23, 36], [40, 33, 50], [54, 45, 66]],
            deep: [[3, 3, 6], [7, 8, 13], [12, 13, 20], [19, 21, 30], [28, 31, 44]],
            fix: SD_RAMP.silver,
            flame: [[110, 120, 148], [150, 160, 188], [190, 198, 222], [220, 226, 242], [242, 246, 255]],
            tile: SILVER_GREY,
            haze,
        },
        _ => BandRamps {
            stone: [[26, 22, 20], [38, 34, 31], [54, 48, 44], [72, 65, 58], [94, 85, 76]],
            vein: [[10, 9, 9], [14, 13, 12], [19, 17, 16], [24, 22, 20], [30, 27, 25]],
            metal: IRON,
            accent: FIRE,
            liquid: FIRE,
            cloth: [[44, 8, 8], [70, 14, 12], [98, 22, 16], [128, 32, 22], [160, 46, 30]],
            deep: SLAG,
            fix: IRON,
            flame: FIRE,
            tile: SLAG,
            haze,
        },
    }
}

/// egLuma: display luminance of an sRGB triple, 0..1.
pub fn eg_luma(c: Rgb) -> f64 {
    (0.2126 * c[0] as f64 + 0.7152 * c[1] as f64 + 0.0722 * c[2] as f64) / 255.0
}

/// egMoltenGlow: band `band`'s liquid's emission over its albedo.
pub fn eg_molten_glow(band: i32) -> f64 {
    let top = band_ramps(band).liquid.iter().map(|&c| eg_luma(c)).fold(f64::NEG_INFINITY, f64::max);
    EG_MOLTEN_GLOW.min((EG_MOLTEN_LUMA_MAX - 0.004) / top)
}

fn seed_of(band: i32, rec: u32) -> u32 {
    0xe6b0 + band as u32 * 0x101 + rec * 0x1f
}

/// V8's Math.hypot of two.
fn hyp(a: f64, b: f64) -> f64 {
    hypot(&[a, b])
}

fn black(w: usize, h: usize) -> Img {
    image(w, h)
}

/// The paint box's ramps flattened.
fn pal(r: &[&Ramp]) -> Vec<Rgb> {
    palette_of(&r.iter().map(|r| &r[..]).collect::<Vec<_>>())
}

/// step with the JS's number index.
fn st(r: &Ramp, i: impl Into<f64>) -> Rgb {
    step(r, i.into())
}

/// putTexel at integer coordinates.
fn pt(img: &mut Img, x: i64, y: i64, c: Rgb) {
    put(img, x as f64, y as f64, c);
}

fn flip_v(mut img: Img) -> Img {
    let (h, row) = (img.height, img.width * 4);
    for y in 0..h / 2 {
        let (a, b) = (y * row, (h - 1 - y) * row);
        for i in 0..row {
            img.colors.swap(a + i, b + i);
        }
    }
    img
}

/// A cell of a tiling cell field: its id, the nearest and second distances, its site and its own 0..1.
#[derive(Clone, Copy, Debug)]
struct Cell {
    d1: f64,
    d2: f64,
    sx: f64,
    sy: f64,
    t: f64,
}

/// cellField: n x m jittered sites over a W x H picture, (x, y) to the nearest's cell.
fn cell_field(seed: u32, n: i64, m: i64, w: f64, h: f64, jit: f64) -> impl Fn(f64, f64) -> Cell {
    let mut r = rng(seed);
    let (cw, ch) = (w / n as f64, h / m as f64);
    let mut site = Vec::new();
    for j in 0..m {
        for i in 0..n {
            let x = (i as f64 + 0.5 + (r() - 0.5) * jit) * cw;
            let y = (j as f64 + 0.5 + (r() - 0.5) * jit) * ch;
            site.push([x, y, r()]);
        }
    }
    move |x, y| {
        let (px, py) = (x + 0.5, y + 0.5);
        let (ci, cj) = ((px / cw).floor() as i64, (py / ch).floor() as i64);
        let mut out = Cell { d1: f64::INFINITY, d2: f64::INFINITY, sx: 0.0, sy: 0.0, t: 0.0 };
        for dj in -1..=1 {
            for di in -1..=1 {
                let (ii, jj) = (ci + di, cj + dj);
                let (wi, wj) = (ii.rem_euclid(n), jj.rem_euclid(m));
                let s = site[(wj * n + wi) as usize];
                let sx = s[0] + (ii - wi) as f64 * cw;
                let sy = s[1] + (jj - wj) as f64 * ch;
                let d = hyp(px - sx, py - sy);
                if d < out.d1 {
                    out.d2 = out.d1;
                    out.d1 = d;
                    out.sx = sx;
                    out.sy = sy;
                    out.t = s[2];
                } else if d < out.d2 {
                    out.d2 = d;
                }
            }
        }
        out
    }
}

/// A small hash of integers, 0..1.
fn hash(a: i64, b: i64, c: i64) -> f64 {
    let m = |v: i64, k: u32| (v as i32 as u32).wrapping_mul(k);
    let h = m(a, 0x27d4eb2d) ^ m(b, 0x165667b1) ^ m(c, 0x9e3779b1);
    let h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d);
    (h ^ (h >> 13)) as f64 / 4294967296.0
}

fn hash2(a: i64, b: i64) -> f64 {
    hash(a, b, 0)
}

/// Wrapped remainder (the JS's `((v % n) + n) % n` on numbers).
fn wrapf(v: f64, n: f64) -> f64 {
    ((v % n) + n) % n
}

fn wrap(v: i64, n: i64) -> i64 {
    v.rem_euclid(n)
}

fn rgb_at(img: &Img, i: usize) -> Rgb {
    [img.colors[i], img.colors[i + 1], img.colors[i + 2]]
}

/// capGlow: emission = albedo x k on the opaque texels `lit` answers, k the most that keeps the brightest at or under
/// `cap` display luminance (never past EG_MOLTEN_GLOW); every other texel dark.
fn cap_glow(albedo: &Img, emission: &mut Img, lit: impl Fn(usize, usize) -> bool, cap: f64) {
    let (w, h) = (albedo.width, albedo.height);
    let mut top: f64 = 0.0;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            if albedo.colors[i + 3] > 127 && lit(x, y) {
                top = top.max(eg_luma(rgb_at(albedo, i)));
            }
        }
    }
    let k = if top > 0.0 { EG_MOLTEN_GLOW.min((cap - 0.004) / top) } else { 0.0 };
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let on = albedo.colors[i + 3] > 127 && lit(x, y);
            put(emission, x as f64, y as f64, if on { scale(rgb_at(albedo, i), k) } else { [0, 0, 0] });
        }
    }
}

/// A key's character: its role and tone (None: the field).
type Key = fn(u8) -> Option<(u8, f32)>;

/// stamp: `rows` of characters each `k` texels square at (x0, y0) into `role` and `tone` (W x H, wrapping).
#[allow(clippy::too_many_arguments)]
fn stamp(role: &mut [u8], tone: &mut [f32], w: i64, h: i64, x0: i64, y0: i64, rows: &[&str], key: Key, k: i64) {
    for (j, row) in rows.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            let Some(v) = key(ch) else { continue };
            for a in 0..k {
                for b in 0..k {
                    let p = (wrap(y0 + j as i64 * k + a, h) * w + wrap(x0 + i as i64 * k + b, w)) as usize;
                    role[p] = v.0;
                    tone[p] = v.1;
                }
            }
        }
    }
}

/// carve: a figure texel lit where its up or left neighbour is the field, shaded where its down or right is; the field
/// darkened under a figure's lower right.
fn carve(role: &[u8], tone: &[f32], w: i64, h: i64, lift: f64) -> Vec<f32> {
    let at = |x: i64, y: i64| role[(wrap(y, h) * w + wrap(x, w)) as usize];
    let mut t2 = tone.to_vec();
    for y in 0..h {
        for x in 0..w {
            let p = (y * w + x) as usize;
            if role[p] > 0 {
                if at(x, y - 1) == 0 || at(x - 1, y) == 0 {
                    t2[p] = (t2[p] as f64 + lift) as f32;
                } else if at(x, y + 1) == 0 || at(x + 1, y) == 0 {
                    t2[p] = (t2[p] as f64 - lift) as f32;
                }
            } else if at(x - 1, y - 1) > 0 || at(x - 1, y) > 0 || at(x, y - 1) > 0 {
                t2[p] = (t2[p] as f64 - 0.3) as f32;
            }
        }
    }
    t2
}

/// Distance from (px, py) to the segment a-b.
fn seg_dist(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let l = dx * dx + dy * dy;
    let t = if l != 0.0 { (((px - ax) * dx + (py - ay) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
    hyp(px - ax - dx * t, py - ay - dy * t)
}

fn art(albedo: Img, emission: Img) -> Art {
    Art { albedo, emission }
}

const S: i64 = SD_ART_SIZE as i64;
const SF: f64 = SD_ART_SIZE as f64;

// ── THE GROUND ────────────────────────────────────────────────────────────────────────────────────────────────────

/// FLOOR: flags a metre square in running bond, bevelled, each band's own figure in them.
fn floor_art(band: i32) -> Art {
    let r_ = band_ramps(band);
    let r = &r_;
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let mut rn = rng(seed_of(band, 0));
    let tone = noise(seed_of(band, 0) + 1, 4);
    let fine = noise(seed_of(band, 0) + 2, 16);
    let wob = noise(seed_of(band, 0) + 3, 8);
    const F: i64 = 32;
    let j_ = if band == 2 { 1 } else { 2 };
    let shade: Vec<f64> = (0..8).map(|_| 0.3 + 0.35 * rn()).collect();
    let veins: Vec<(f64, f64, Option<f64>)> = (0..8)
        .map(|_| {
            let a = (if rn() < 0.5 { 0.25 } else { 0.75 }) * PI + (rn() - 0.5) * 0.7;
            let c = (rn() - 0.5) * 16.0;
            let b = if rn() < 0.75 { Some(rn() * 6.0) } else { None };
            (a, c, b)
        })
        .collect();
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let row = y / F;
            let xs = x + (row % 2) * (F / 2);
            let (fx, fy) = (wrap(xs, F), y % F);
            let k = row * 4 + wrap(xs, S) / F;
            if fx < j_ || fy < j_ {
                let c = if band == 2 {
                    st(&r.accent, 0)
                } else if band == 3 {
                    st(&r.vein, 1)
                } else if fx == 0 || fy == 0 {
                    st(&r.vein, if band == 0 { 2 } else { 0 })
                } else {
                    st(&r.stone, 0)
                };
                pt(&mut albedo, x, y, c);
                continue;
            }
            let ku = (k % 8) as usize;
            let mut t = shade[ku] + 0.16 * (tone(xf, yf) - 0.5) + 0.07 * (fine(xf, yf) - 0.5);
            if band == 1 && hash2(k, ((fy as f64 + 3.0 * wob(xf, yf)) / 3.0).floor() as i64) < 0.22 {
                t += if hash2(k, fy) < 0.5 { 0.18 } else { -0.16 };
            }
            if band == 2 {
                t = 0.04 + 0.38 * shade[ku] + 0.34 * (1.0 - (fx + fy) as f64 / (2 * F) as f64);
                if wrap(fx - fy + k * 7, 23) < 2 {
                    t += 0.22;
                }
            }
            if band == 3 && hash(x >> 1, y >> 1, k) < 0.05 {
                t -= 0.35;
            }
            let mut c = ramp(&r.stone, t, xf, yf);
            if band == 0 {
                if let (a, vc, Some(vb)) = veins[ku] {
                    let (ca, sa) = (cos(a), sin(a));
                    let (lx, ly) = ((fx - 16) as f64, (fy - 16) as f64);
                    let s = ly * ca - lx * sa;
                    let d = lx * ca + ly * sa - vc - 1.5 * sin(s * 0.12 + vb) - 0.8 * sin(s * 0.37 + a * 3.0);
                    if d.abs() < 0.6 {
                        c = st(&r.vein, 4);
                    } else if (d > 0.0 && d < 2.4 && bayer(xf, yf) < 0.5)
                        || (d < 0.0 && d > -3.5 && bayer(xf, yf) < 0.15)
                    {
                        // the cloud of grey about the vein
                        c = st(&r.stone, 0);
                    }
                }
            }
            pt(&mut albedo, x, y, c);
        }
    }
    for row in 0..2 {
        for c in 0..3 {
            let (light, dark) = if band == 2 { (3, 0) } else { (4, 1) };
            let (lc, dc) = (st(&r.stone, light), st(&r.stone, dark));
            bevel(&mut albedo, c * F - (row % 2) * (F / 2) + j_, row * F + j_, F - j_, F - j_, lc, dc);
        }
    }
    if band == 1 {
        for row in 0..2 {
            for c in 0..3 {
                let (cx, cy) = (c * F - (row % 2) * (F / 2), row * F);
                for dy in -3i64..=3 {
                    for dx in -3i64..=3 {
                        let d = dx.abs() + dy.abs();
                        if d <= 3 {
                            let col = if d == 3 {
                                st(&r.vein, 0)
                            } else {
                                st(
                                    &r.metal,
                                    if dx + dy < 0 {
                                        3
                                    } else if dx + dy > 0 {
                                        1
                                    } else {
                                        2
                                    },
                                )
                            };
                            pt(&mut albedo, cx + dx, cy + dy, col);
                        }
                    }
                }
            }
        }
    }
    if band == 2 {
        for _ in 0..5 {
            let mut x = rn() * SF;
            let mut y = rn() * SF;
            let mut a = rn() * PI * 2.0;
            let len = 9 + (rn() * 12.0).floor() as i64;
            for i in 0..len {
                put(&mut albedo, x, y, st(&r.accent, if i % 5 == 0 { 1 } else { 0 }));
                a += (rn() - 0.5) * 0.7;
                x += cos(a);
                y += sin(a);
                if i == 5 {
                    let (mut bx, mut by, ba) = (x, y, a + 1.1);
                    for _ in 0..5 {
                        bx += cos(ba);
                        by += sin(ba);
                        put(&mut albedo, bx, by, st(&r.accent, 0));
                    }
                }
            }
        }
    }
    if band == 3 {
        for row in 0..2 {
            let y0 = row * F;
            for x in 0..S {
                pt(&mut albedo, x, y0, st(&r.metal, 3));
                pt(&mut albedo, x, y0 + 1, st(&r.metal, 2));
                pt(&mut albedo, x, y0 + 2, st(&r.metal, 1));
                pt(&mut albedo, x, y0 + 3, st(&r.vein, 1));
            }
            let mut x = 4 + row * 8;
            while x < S {
                rivet(&mut albedo, x as f64, (y0 + 1) as f64, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 4));
                x += 16;
            }
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.accent]));
    art(albedo, emission)
}

/// BRASS: the band's metal, rubbed along its grain in bands 16 texels high; its own light on its rubbed rows.
fn metal_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let mut emission = black(64, 64);
    let grain = noise_field(seed_of(band, 1), 16, SF, SF, Some(2));
    let broad = noise(seed_of(band, 1) + 2, 4);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let ly = y % 16;
            let g = 0.55 * grain(xf, yf) + 0.45 * broad(xf, yf);
            let mut t = 0.2 + 0.5 * g;
            if band == 0 && (3..=12).contains(&ly) {
                let bx = x % 8;
                let ex = (bx as f64 - 2.0) / 2.6;
                let ey = (ly as f64 - 7.5) / 3.6;
                let e = ex * ex + ey * ey;
                t = if ly == 3 || ly == 12 {
                    0.08
                } else if e <= 1.0 {
                    0.78 - (0.3 * (ex + ey)) / 2.0
                } else if bx == 6 && (6..=9).contains(&ly) {
                    0.6 - 0.1 * (ly - 6) as f64
                } else {
                    0.1
                };
            }
            if band == 1 {
                let by = if ly < 8 { ly - 1 } else { ly - 8 };
                let bx = wrap(x + if ly < 8 { 0 } else { 16 } + (y / 16) * 7, 32);
                let knob = !(4..=27).contains(&bx);
                t = if bx == 0 || by < 0 {
                    0.0
                } else if !knob && (by == 0 || by == 6) {
                    0.05
                } else {
                    [0.9, 0.85, 0.7, 0.55, 0.45, 0.3, 0.12][by.min(6) as usize] + 0.1 * (g - 0.5)
                };
            }
            if band == 2 {
                let v = wrap(x + if ly < 8 { ly } else { 15 - ly }, 16);
                t = if v < 8 { 0.65 + 0.1 * g } else { 0.3 + 0.1 * g };
            }
            pt(&mut albedo, x, y, ramp(&r.metal, t, xf, yf));
        }
    }
    if band == 3 {
        let mut px = 0;
        while px < S {
            for y in 0..S {
                pt(&mut albedo, px, y, st(&r.vein, 1));
                pt(&mut albedo, px + 1, y, st(&r.metal, 1));
            }
            for ry in [4, 20, 36, S - 12] {
                rivet(&mut albedo, (px + 6) as f64, ry as f64, st(&r.metal, 3), st(&r.metal, 0), st(&r.metal, 4));
            }
            px += 32;
        }
    }
    for x in 0..S {
        for y in [0, 16, 32, 48] {
            pt(&mut albedo, x, y, st(&r.metal, 4));
            pt(&mut emission, x, y, scale(st(&r.metal, 4), SD_BRASS_EDGE_GLOW));
            pt(&mut albedo, x, y + 15, st(&r.metal, 0));
        }
    }
    quantize(&mut albedo, &pal(&[&r.metal, &r.vein]));
    art(albedo, emission)
}

/// Where a strata picture's layers start (rows) and its course height and step.
struct Layers {
    courses: i64,
    course: i64,
    step: i64,
    rubble: i64,
    deep: i64,
    haze: i64,
}

/// A skull five texels across.
const SKULL_S: [&str; 5] = [".BBB.", "BBBBB", "BhBhB", ".BBB.", ".B.B."];
/// A skull ten texels across: 'o' its outline, 'B' lit bone, 'b' shaded, 'h' holes, 'T' teeth.
const SKULL: [&str; 11] = [
    "..oooooo..",
    ".oBBBBBBo.",
    "oBBBBBBBbo",
    "oBBBBBBBbo",
    "oBhhBBhhbo",
    "oBhhBBhhbo",
    "oBBBBBBBbo",
    ".oBBhhBbo.",
    "..oBBBbo..",
    "..oTbTbo..",
    "...oooo...",
];

/// THE STRATA (root 2, found 68): the floor's slab, the courses, the rubble, the realm's own stone, into the haze.
fn strata_art(band: i32, rec: u32, l: Layers) -> Art {
    let r = &band_ramps(band);
    let (w, h) = (S, SD_ROOT_ART_H as i64);
    let (wf, hf) = (w as f64, h as f64);
    let mut albedo = image(w as usize, h as usize);
    let mut emission = image(w as usize, h as usize);
    let mut rn = rng(seed_of(band, rec));
    let tone = noise_field(seed_of(band, rec), 8, wf, hf, None);
    let wob = noise_field(seed_of(band, rec) + 3, 6, wf, hf, None);
    let beds = noise_field(seed_of(band, rec) + 5, 4, wf, hf, Some(16));
    let rubble = cell_field(seed_of(band, rec) + 7, 8, 3, wf, (l.deep - l.rubble) as f64, 0.7);
    let ch = l.course;
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f64, y as f64);
            let n = tone(xf, yf);
            let yy = yf + (wob(xf, yf) - 0.5) * 6.0;
            let c;
            if y < l.courses {
                c = if y == 0 {
                    st(&r.stone, 4)
                } else if y >= l.courses - 2 {
                    st(&r.vein, 1)
                } else {
                    ramp(&r.stone, 0.5 + 0.3 * n, xf, yf)
                };
            } else if yy < l.rubble as f64 {
                let cy = y - l.courses;
                let course = cy / ch;
                let bx = wrap(x + (course % 2) * 8 + course * 3, 16);
                let by = cy % ch;
                let depth = cy as f64 / (l.rubble - l.courses) as f64;
                c = if l.step != 0 && course % l.step == l.step - 1 && by >= ch - 2 {
                    if by == ch - 1 {
                        st(&r.vein, 0)
                    } else {
                        st(&r.stone, if band == 2 { 3 } else { 4 })
                    }
                } else if by == 0 || bx == 0 {
                    if band == 2 && by == 0 && hash2(x >> 2, course) < 0.5 {
                        st(&r.accent, 0)
                    } else {
                        st(&r.vein, if band == 0 { 2 } else { 1 })
                    }
                } else if band == 3 && course % 3 == 1 && by >= ch - 3 {
                    if by == ch - 3 {
                        st(&r.metal, 3)
                    } else {
                        st(&r.metal, 1)
                    }
                } else {
                    let base = if band == 2 {
                        0.55 - 0.35 * depth + 0.25 * (1.0 - bx as f64 / 16.0)
                    } else {
                        0.55 - 0.4 * depth
                    };
                    ramp(&r.stone, base + 0.2 * (n - 0.5) + if by == 1 { 0.18 } else { 0.0 }, xf, yf)
                };
            } else if yy < l.deep as f64 {
                let q = rubble(xf, (y - l.rubble) as f64);
                c = if q.d2 - q.d1 < 1.4 {
                    st(&r.vein, 0)
                } else {
                    let rp = if q.t < 0.3 && band != 2 { &r.deep } else { &r.stone };
                    let t = 0.12 + 0.35 * q.t - (0.25 * (xf + 0.5 - q.sx + ((y - l.rubble) as f64 + 0.5 - q.sy))) / 8.0;
                    ramp(rp, t, xf, yf)
                };
            } else {
                let d = (yy - l.deep as f64) / (h - l.deep) as f64;
                let mut cc = if band == 0 {
                    let b = beds(xf, yf) * 3.0 + yf / 9.0;
                    let mut cc = ramp(&r.deep, 0.15 + 0.55 * (b % 1.0) * (1.0 - d * 0.6) + 0.15 * (n - 0.5), xf, yf);
                    if wrapf(b * 3.0, 3.0) < 0.25 {
                        cc = st(&r.deep, 0);
                    }
                    cc
                } else if band == 1 {
                    ramp(&r.deep, 0.2 + 0.5 * n * (1.0 - d * 0.5), xf, yf)
                } else if band == 2 {
                    let v = wrap(x + round(6.0 * wob(xf, yf)) as i64, 11);
                    if v == 0 {
                        st(&r.accent, if d < 0.5 { 0 } else { 1 })
                    } else {
                        ramp(&r.deep, 0.15 + 0.55 * (1.0 - v as f64 / 11.0) * (1.0 - d * 0.7), xf, yf)
                    }
                } else {
                    let v = wrap(x + (y / 24) * 4, 8);
                    if v == 0 {
                        st(&r.vein, 1)
                    } else if v == 1 {
                        st(&r.stone, 3)
                    } else {
                        ramp(&r.stone, 0.15 + 0.35 * n - 0.25 * d, xf, yf)
                    }
                };
                if y >= l.haze {
                    let f = ((y - l.haze) as f64 / (h - l.haze - 4) as f64).min(1.0);
                    if bayer(xf, yf) < f * 0.92 {
                        cc = ramp(&r.haze, 0.2 + 0.5 * n, xf, yf);
                    }
                }
                c = cc;
            }
            pt(&mut albedo, x, y, c);
            pt(&mut emission, x, y, [0, 0, 0]);
        }
    }
    if band == 1 {
        for n in 0..22 {
            let x = rn() * wf;
            let y = l.deep as f64 + 3.0 + rn() * (l.haze - l.deep - 2) as f64;
            let len = 5 + (rn() * 6.0).floor() as i64;
            let a = (rn() - 0.5) * 1.2;
            let (ca, sa) = (cos(a), sin(a));
            if n % 5 == 4 {
                for (j, row) in SKULL_S.iter().enumerate() {
                    for (i, ch) in row.bytes().enumerate() {
                        if ch != b'.' {
                            let c =
                                if ch == b'h' { st(&r.deep, 0) } else { st(&r.metal, if i + j < 3 { 3 } else { 2 }) };
                            put(&mut albedo, x + i as f64, y + j as f64, c);
                        }
                    }
                }
                continue;
            }
            for i in 0..=len {
                let i = i as f64;
                put(&mut albedo, x + ca * i, y + sa * i, st(&r.metal, 2));
                put(&mut albedo, x + ca * i - sa, y + sa * i + ca, st(&r.metal, 0));
            }
            for e in [0.0, len as f64] {
                put(&mut albedo, x + ca * e + sa, y + sa * e - ca, st(&r.metal, 3));
                put(&mut albedo, x + ca * e - 2.0 * sa, y + sa * e + 2.0 * ca, st(&r.metal, 1));
            }
        }
        for _ in 0..6 {
            let mut x = rn() * wf;
            for y in l.rubble..h - 6 {
                put(&mut albedo, x, y as f64, st(&r.vein, 0));
                if y % 3 == 0 {
                    put(&mut albedo, x + 1.0, y as f64, st(&r.deep, 0));
                }
                x += (rn() - 0.5) * 1.6;
            }
        }
    }
    if band == 3 {
        for _ in 0..7 {
            let x = (rn() * wf).floor() as i64;
            let y0 = l.deep + (rn() * 10.0).floor() as i64;
            let len = 10 + (rn() * 24.0).floor() as i64;
            for y in y0..h.min(y0 + len) {
                pt(&mut albedo, x, y, st(&r.deep, if y - y0 < 3 { 3 } else { 2 }));
                if y - y0 < len - 4 {
                    pt(&mut albedo, x + 1, y, st(&r.deep, 1));
                }
            }
        }
    }
    if band == 0 {
        for _ in 0..3 {
            let x0 = (rn() * wf).floor() as i64;
            let y0 = l.courses + ch * (1 + (rn() * 2.0).floor() as i64);
            for i in 0..6 {
                pt(&mut albedo, x0 + i, y0, st(&r.metal, 1));
            }
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.accent, &r.deep, &r.haze]));
    art(albedo, emission)
}

/// ROOT: the ground's undersides.
fn root_art(band: i32) -> Art {
    let l = Layers { courses: 6, course: 11, step: 0, rubble: 50, deep: 70, haze: 100 };
    strata_art(band, dress::ROOT, l)
}

/// ARENA: one court plate a tile, its seams at its left and top; the quietest record.
fn arena_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let mut emission = black(64, 64);
    let tone = noise(seed_of(band, 4) + 1, 4);
    let fine = noise(seed_of(band, 4) + 2, 16);
    let wob = noise(seed_of(band, 4) + 3, 8);
    let quiet = if band == 0 { 0.12 } else { 0.22 };
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let mut c;
            if x < 3 || y < 3 {
                let e = x.min(y);
                c = match band {
                    1 => {
                        if e == 1 {
                            st(&r.accent, 2)
                        } else {
                            st(&r.vein, 0)
                        }
                    }
                    2 => {
                        if e == 0 {
                            st(&r.accent, 0)
                        } else {
                            st(&r.vein, 1)
                        }
                    }
                    3 => match e {
                        0 => st(&r.vein, 1),
                        1 => st(&r.metal, 2),
                        _ => st(&r.metal, 1),
                    },
                    _ => {
                        if e == 0 {
                            st(&r.vein, 3)
                        } else {
                            st(&r.stone, 0)
                        }
                    }
                };
            } else {
                let mut t = quiet + 0.28 * tone(xf, yf) + 0.06 * (fine(xf, yf) - 0.5);
                if band == 2 {
                    t = 0.2 + 0.25 * tone(xf, yf) + 0.25 * (1.0 - (xf + yf) / (2.0 * SF));
                }
                c = ramp(&r.stone, t, xf, yf);
                if band == 0 && ((xf - yf) * 0.7 + 10.0 * (wob(xf, yf) - 0.5) - 8.0).abs() < 0.6 {
                    c = st(&r.stone, 3);
                }
                if band == 1 && (yf + 3.0 * wob(xf, yf)).floor() as i64 % 7 == 0 && hash2(x >> 3, y) < 0.4 {
                    c = st(&r.stone, 2);
                }
            }
            pt(&mut albedo, x, y, c);
        }
    }
    let light = st(&r.stone, if band == 0 { 2 } else { 3 });
    let dark = if band == 0 { st(&r.stone, 0) } else { st(&r.vein, 2) };
    bevel(&mut albedo, 3, 3, S - 3, S - 3, light, dark);
    if band == 3 {
        rivet(&mut albedo, 1.0, 1.0, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 4));
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.accent]));
    if band == 1 {
        cap_glow(&albedo, &mut emission, |x, y| (x < 3 || y < 3) && x.min(y) == 1, EG_SEAM_LUMA_MAX);
    }
    art(albedo, emission)
}

/// COBBLE: the walkways' small tesserae set in their grout, each lit from the top-left.
fn walk_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    if band == 0 {
        for y in 0..S {
            for x in 0..S {
                let j = y / 8;
                let i = wrap(x + (j % 2) * 4, S) / 8;
                let lx = wrap(x + (j % 2) * 4, 8);
                let ly = y % 8;
                if lx == 0 || ly == 0 {
                    pt(&mut albedo, x, y, st(&r.vein, 1));
                    continue;
                }
                let h = hash(i, j, 31);
                let rp = if h < 0.16 {
                    &r.stone
                } else if h < 0.24 {
                    &r.accent
                } else {
                    &r.tile
                };
                let base = if h < 0.16 {
                    2
                } else if h < 0.24 {
                    1
                } else {
                    1 + (hash2(j, i) * 3.0).floor() as i64
                };
                let adj = if lx == 1 || ly == 1 {
                    1
                } else if lx == 7 || ly == 7 {
                    -1
                } else {
                    0
                };
                pt(&mut albedo, x, y, st(rp, (base + adj) as f64));
            }
        }
    } else {
        let n = if band == 2 { 7 } else { 8 };
        let cf = cell_field(seed_of(band, 31), n, n, SF, SF, 0.8);
        for y in 0..S {
            for x in 0..S {
                let (xf, yf) = (x as f64, y as f64);
                let q = cf(xf, yf);
                let cell = SF / 8.0;
                if q.d2 - q.d1 < if band == 2 { 1.1 } else { 1.5 } {
                    pt(&mut albedo, x, y, st(&r.vein, 0));
                    continue;
                }
                let lit = 0.25 + 0.4 * q.t - (0.4 * (xf + 0.5 - q.sx + (yf + 0.5 - q.sy))) / cell;
                let rp = match band {
                    1 if q.t > 0.72 => &r.tile,
                    3 if q.t > 0.68 => &r.tile,
                    _ => &r.stone,
                };
                let mut c = ramp(rp, if band == 2 { lit - 0.1 } else { lit }, xf, yf);
                if band == 2 && q.t > 0.62 && q.d2 - q.d1 < 1.9 && xf + 0.5 - q.sx + (yf + 0.5 - q.sy) < -2.0 {
                    c = st(&r.accent, 0);
                }
                pt(&mut albedo, x, y, c);
            }
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.accent, &r.tile]));
    art(albedo, emission)
}

/// EDGE: the edge line's gold, the same in every band, alight at the ambient rung.
fn edge_art() -> Art {
    let mut albedo = image(8, 8);
    let mut emission = image(8, 8);
    for y in 0..8 {
        for x in 0..8 {
            let c = st(&GOLD, if y < 2 { 4 } else { 3 });
            pt(&mut albedo, x, y, c);
            pt(&mut emission, x, y, scale(c, SD_EDGE_GLOW));
        }
    }
    art(albedo, emission)
}

/// MOLTEN: the band's liquid light in slow cells, its brightest held under EG_MOLTEN_LUMA_MAX.
fn molten_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(32, 32);
    let mut emission = image(32, 32);
    let cells = noise_field(seed_of(band, 33), 4, 32.0, 32.0, None);
    let crust = noise_field(seed_of(band, 33) + 7, 8, 32.0, 32.0, None);
    for y in 0..32 {
        for x in 0..32 {
            let (xf, yf) = (x as f64, y as f64);
            let v = 0.55 * cells(xf, yf) + 0.45 * crust(xf, yf);
            let c = if v < 0.32 { st(&r.liquid, 0) } else { ramp(&r.liquid, (v - 0.25) * 1.4, xf, yf) };
            pt(&mut albedo, x, y, c);
        }
    }
    quantize(&mut albedo, &pal(&[&r.liquid]));
    let k = eg_molten_glow(band);
    for y in 0..32 {
        for x in 0..32 {
            let c = rgb_at(&albedo, ((y * 32 + x) * 4) as usize);
            pt(&mut emission, x, y, scale(c, k));
        }
    }
    art(albedo, emission)
}

/// PILLAR: the academy's wall, worn with v up: a string course over four courses of ashlar.
fn pillar_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let mut rn = rng(seed_of(band, 56));
    let tone = noise(seed_of(band, 56) + 1, 4);
    let fine = noise(seed_of(band, 56) + 2, 16);
    const W: i64 = 32;
    const H: i64 = 14;
    const J: i64 = 2;
    const TOP: i64 = 8;
    let shade: Vec<f64> = (0..16).map(|_| 0.2 + 0.32 * rn()).collect();
    for y in TOP..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let cy = y - TOP;
            let row = cy / H;
            let xs = x + (row % 2) * (W / 2);
            let (bx, by) = (wrap(xs, W), cy % H);
            let k = row * 2 + wrap(xs, S) / W;
            if bx < J || by < J {
                let c = if band == 2 && (bx == 0 || by == 0) {
                    st(&r.accent, 0)
                } else {
                    st(&r.vein, if band == 0 { 2 } else { 1 })
                };
                pt(&mut albedo, x, y, c);
                continue;
            }
            let ku = (k % 16) as usize;
            let mut t = shade[ku] + 0.16 * (tone(xf, yf) - 0.5) + 0.06 * (fine(xf, yf) - 0.5);
            if band == 0 && (bx < J + 3 || by < J + 3 || bx > W - 4 || by > H - 4) {
                t += 0.22;
            }
            if band == 1 && hash2(k, by >> 1) < 0.25 {
                t += 0.15;
            }
            if band == 2 {
                t = 0.15 + 0.45 * shade[ku] + 0.3 * (1.0 - bx as f64 / W as f64);
            }
            if band == 3 && hash(x >> 1, y >> 1, k) < 0.06 {
                t -= 0.3;
            }
            pt(&mut albedo, x, y, ramp(&r.stone, t, xf, yf));
        }
    }
    for row in 0..4 {
        for c in 0..3 {
            let lc = st(&r.stone, if band == 2 { 3 } else { 4 });
            let dc = st(&r.stone, if band == 2 { 0 } else { 1 });
            bevel(&mut albedo, c * W - (row % 2) * (W / 2) + J, TOP + row * H + J, W - J, H - J, lc, dc);
        }
    }
    for x in 0..S {
        let mut col = vec![st(&r.stone, 4), st(&r.stone, 3)];
        match band {
            0 => col.extend([st(&r.metal, 4), st(&r.metal, 2), st(&r.metal, 1), st(&r.metal, 0)]),
            1 => {
                let b = x % 6;
                col.extend((0..4).map(|i| {
                    if b < 4 {
                        st(&r.metal, [4, 3, 2, 0][i])
                    } else {
                        st(&r.vein, if i == 0 { 2 } else { 0 })
                    }
                }));
            }
            2 => col.extend([st(&r.metal, 2), st(&r.stone, 4), st(&r.stone, 2), st(&r.stone, 1)]),
            _ => col.extend([st(&r.metal, 3), st(&r.metal, 2), st(&r.metal, 1), st(&r.metal, 0)]),
        }
        col.extend([st(&r.vein, 2), st(&r.vein, 0)]);
        for y in 0..TOP {
            pt(&mut albedo, x, y, col[y as usize]);
        }
    }
    if band == 3 {
        let mut x = 4;
        while x < S {
            rivet(&mut albedo, x as f64, 3.0, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 4));
            x += 16;
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.accent]));
    art(flip_v(albedo), emission)
}

// ── THE KIT ───────────────────────────────────────────────────────────────────────────────────────────────────────

/// SHAFT (60): a column's shaft, worn round it and up it.
fn shaft_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let tone = noise(seed_of(band, 60), 4);
    let fine = noise_field(seed_of(band, 60) + 1, 16, SF, SF, Some(4));
    let wear = noise(seed_of(band, 60) + 2, 8);
    let rem = noise_field(seed_of(band, 60) + 3, 8, SF, SF, Some(2));
    const FLUTE: [f64; 8] = [4.0, 0.0, 0.0, 1.0, 2.0, 2.0, 3.0, 3.0];
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let mut c;
            if band == 0 {
                let f = x % 8;
                c = if f == 0 {
                    if wear(xf, yf) > 0.38 {
                        st(&r.metal, if wear(xf, yf) > 0.7 { 3 } else { 2 })
                    } else {
                        st(&r.stone, 4)
                    }
                } else if f == 1 {
                    st(&r.vein, 4)
                } else {
                    ramp(&r.stone, FLUTE[f as usize] / 4.0 + 0.12 * (tone(xf, yf) - 0.5), xf, yf)
                };
                if y % 32 == 31 {
                    c = st(&r.vein, 3);
                } else if y % 32 == 0 && f != 0 {
                    c = st(&r.stone, 4);
                }
            } else if band == 1 {
                let u = wrap(x + y, S);
                let t = wrap(x - y, S);
                let b = u / 8;
                let w = u % 8;
                let tt = wrap(t + b * 11, 32);
                let knob = !(4..=28).contains(&tt);
                let cord = wrap(t + b * 5, 16) < 2;
                c = if tt == 0 {
                    st(&r.vein, 0)
                } else if cord && w > 0 && w < 7 {
                    st(&r.vein, 2)
                } else if w == 0 || (w == 7 && !knob) {
                    st(&r.stone, 0)
                } else {
                    let i = [4, 4, 3, 3, 2, 2, 1, 0][w as usize] - if knob { 0 } else { 1 }
                        + if fine(xf, yf) > 0.7 { 1 } else { 0 };
                    st(&r.metal, i)
                };
            } else if band == 2 {
                let f = x / 16;
                let lx = x % 16;
                let base = [0.55, 0.35, 0.15, 0.4][f as usize];
                let streak = wrap(round(yf + 5.0 * sin(lx as f64 * 0.45 + f as f64 * 2.0)) as i64, 12) == 0;
                let mut t = base
                    + if (3..=5).contains(&lx) { 0.3 } else { 0.0 }
                    + if streak { 0.18 } else { 0.0 }
                    + 0.08 * (fine(xf, yf) - 0.5);
                if rem(xf, yf) + 0.25 * (fine(xf, yf) - 0.5) > 0.7 {
                    t = -1.0;
                }
                c = if lx == 0 {
                    st(&r.metal, 1)
                } else if lx == 15 {
                    st(&r.vein, 0)
                } else if t < 0.0 {
                    ramp(&r.accent, 0.1 + 0.3 * fine(xf, yf), xf, yf)
                } else {
                    ramp(&r.stone, t, xf, yf)
                };
            } else {
                let lx = x % 32;
                let by = y % 32;
                c = match lx {
                    0 => st(&r.stone, 4),
                    1 => st(&r.stone, 3),
                    31 => st(&r.vein, 1),
                    _ => {
                        let pit = if hash2(x >> 1, y >> 1) < 0.05 { 0.3 } else { 0.0 };
                        ramp(&r.stone, 0.25 + 0.3 * tone(xf, yf) + 0.12 * (fine(xf, yf) - 0.5) - pit, xf, yf)
                    }
                };
                if (12..=17).contains(&by) {
                    c = st(
                        &r.metal,
                        match by {
                            12 => 3,
                            17 => 0,
                            13 => 2,
                            _ => 1,
                        },
                    );
                }
            }
            pt(&mut albedo, x, y, c);
        }
    }
    if band == 3 {
        let mut x = 8;
        while x < S {
            for y in [14.0, 46.0] {
                rivet(&mut albedo, x as f64, y, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 4));
            }
            x += 16;
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.accent]));
    art(flip_v(albedo), emission)
}

/// MOULDING (61): the cornice's and the capitals' profile, across v from its top.
fn moulding_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let tone = noise(seed_of(band, 61), 8);
    let torn = noise_field(seed_of(band, 61) + 1, 8, SF, SF, Some(1));
    let fine = noise(seed_of(band, 61) + 2, 16);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let c;
            let lx = x % 16;
            let ly = y - 4;
            if y < 4 {
                c = [st(&r.stone, 4), st(&r.stone, 3), st(&r.stone, 3), st(&r.vein, if band == 0 { 2 } else { 0 })]
                    [y as usize];
            } else if y < 22 {
                c = if band == 0 {
                    let (lxf, lyf) = (lx as f64, ly as f64);
                    let ex = (lxf - 8.0) / 4.4;
                    let ey = (lyf - 8.0) / 6.6;
                    let e = ex * ex + ey * ey;
                    let sx = (lxf - 8.0) / 6.2;
                    let sy = (lyf - 7.2) / 8.4;
                    let s = sx * sx + sy * sy;
                    let ax = if lx < 8 { lx } else { lx - 16 } as f64;
                    let dw = if ly < 9 { 0.5 } else { (15 - ly) as f64 * 0.55 };
                    if e <= 1.0 {
                        ramp(&r.stone, 0.85 - (0.4 * (ex + ey + 0.5)) / 2.0, xf, yf)
                    } else if s <= 1.0 {
                        if e < 1.3 {
                            st(&r.vein, 3)
                        } else {
                            st(&r.stone, if sx < 0.0 { 3 } else { 1 })
                        }
                    } else if (ax + 0.5).abs() <= dw && ly < 15 {
                        st(&r.stone, if ax < 0.0 { 4 } else { 2 })
                    } else {
                        st(&r.vein, 4)
                    }
                } else if band == 1 {
                    ramp(&r.stone, 0.1 + 0.15 * tone(xf, yf), xf, yf)
                } else if band == 2 {
                    let (dx, dy) = (lx - 8, ly - 9);
                    let d = dx.abs() as f64 / 8.0 + dy.abs() as f64 / 9.0;
                    if d > 1.02 {
                        st(&r.stone, 0)
                    } else if d > 0.9 || dx == 0 || dy == 0 {
                        st(&r.metal, if dx < 0 && dy < 0 { 2 } else { 0 })
                    } else {
                        st(
                            &r.stone,
                            if dx < 0 {
                                if dy < 0 {
                                    4
                                } else {
                                    2
                                }
                            } else if dy < 0 {
                                3
                            } else {
                                1
                            },
                        )
                    }
                } else if (5..=10).contains(&lx) {
                    st(
                        &r.metal,
                        match lx {
                            5 => 3,
                            10 => 0,
                            6 | 7 => 2,
                            _ => 1,
                        },
                    )
                } else {
                    ramp(&r.stone, 0.2 + 0.35 * tone(xf, yf) + 0.1 * (fine(xf, yf) - 0.5), xf, yf)
                };
            } else if y < 28 {
                let by = (y - 22) as usize;
                c = match band {
                    0 => st(&r.metal, [4, 3, 2, 2, 1, 0][by]),
                    1 => {
                        let b = x % 6;
                        if b < 4 {
                            st(&r.metal, [3, 4, 3, 2, 1, 0][by] - if b == 3 { 1 } else { 0 })
                        } else if by > 0 && by < 5 {
                            st(&r.vein, 1)
                        } else {
                            st(&r.metal, 1)
                        }
                    }
                    2 => [
                        st(&r.metal, 4),
                        st(&r.metal, 1),
                        st(&r.stone, 3),
                        st(&r.stone, 2),
                        st(&r.stone, 1),
                        st(&r.vein, 0),
                    ][by],
                    _ => st(&r.metal, [3, 2, 2, 1, 1, 0][by]),
                };
            } else {
                let edge = 50 + round(6.0 * torn(xf, yf)) as i64;
                c = if y < edge {
                    if y == 28 {
                        st(&r.vein, if band == 0 { 3 } else { 1 })
                    } else {
                        ramp(&r.stone, 0.12 + (0.6 * (y - 28) as f64) / 22.0 + 0.1 * (tone(xf, yf) - 0.5), xf, yf)
                    }
                } else if y == edge {
                    st(&r.stone, if band == 2 { 2 } else { 3 })
                } else {
                    let rp = if band == 0 { &r.vein } else { &r.stone };
                    let base = if band == 0 { 0.55 } else { 0.15 };
                    ramp(rp, base + 0.35 * fine(xf, yf) - (0.2 * (y - edge) as f64) / 12.0, xf, yf)
                };
            }
            pt(&mut albedo, x, y, c);
        }
    }
    if band == 1 {
        for k in 0..4 {
            for (j, row) in SKULL.iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    let c = match ch {
                        b'.' => continue,
                        b'o' | b'h' => st(&r.vein, 0),
                        b'T' => st(&r.vein, 1),
                        b'b' => st(&r.metal, 1),
                        _ => st(&r.metal, if j < 3 && i < 5 { 4 } else { 3 }),
                    };
                    pt(&mut albedo, k * 16 + 3 + i as i64, 7 + j as i64, c);
                }
            }
        }
    }
    if band == 3 {
        let mut x = 7;
        while x < S {
            rivet(&mut albedo, (x + 1) as f64, 8.0, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 4));
            rivet(&mut albedo, (x + 1) as f64, 17.0, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 4));
            x += 16;
        }
        let mut x = 4;
        while x < S {
            rivet(&mut albedo, x as f64, 24.0, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 3));
            x += 8;
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal]));
    art(albedo, emission)
}

/// VOUSSOIR (62): an arch's blocks, u along the arc and v out from the intrados.
fn voussoir_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let tone = noise(seed_of(band, 62), 4);
    let fine = noise(seed_of(band, 62) + 1, 16);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let ring = y >> 5;
            let ly = y & 31;
            let xs = x + ring * 8;
            let blk = wrap(xs, S) / 16 + ring * 4;
            let lx = wrap(xs, 16);
            let mut c;
            if lx < 2 || ly < 2 {
                c = if band == 2 && (lx == 0 || ly == 0) {
                    st(&r.accent, 0)
                } else {
                    st(&r.vein, if band == 0 { 2 } else { 1 })
                };
            } else {
                let rp = if band == 0 && blk % 2 != 0 { &r.tile } else { &r.stone };
                let mut t = 0.35 + 0.25 * hash2(blk, 62) + 0.15 * (tone(xf, yf) - 0.5) + 0.05 * (fine(xf, yf) - 0.5);
                if band == 2 {
                    t = 0.15 + 0.35 * hash2(blk, 62) + 0.3 * (1.0 - lx as f64 / 16.0);
                }
                if band == 3 && hash2(x >> 1, y >> 1) < 0.05 {
                    t -= 0.3;
                }
                c = if lx == 2 || ly == 2 {
                    st(rp, if band == 2 { 3 } else { 4 })
                } else if lx == 15 || ly == 31 {
                    st(rp, if band == 2 { 0 } else { 1 })
                } else {
                    ramp(rp, t, xf, yf)
                };
                if band == 1 && ring == 0 && (2..=4).contains(&ly) {
                    c = st(
                        &r.metal,
                        match ly {
                            2 => 3,
                            3 => 2,
                            _ => 0,
                        },
                    );
                }
                if band == 3 && (6..=10).contains(&lx) && blk % 2 == 0 {
                    c = st(
                        &r.metal,
                        match lx {
                            6 => 3,
                            10 => 0,
                            7 => 2,
                            _ => 1,
                        },
                    );
                }
            }
            pt(&mut albedo, x, y, c);
        }
    }
    if band == 3 {
        for ring in 0..2 {
            for b in [0, 2] {
                for ry in [9, 24] {
                    let (x, y) = ((b * 16 - ring * 8 + 8) as f64, (ring * 32 + ry) as f64);
                    rivet(&mut albedo, x, y, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 4));
                }
            }
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.accent, &r.tile]));
    art(albedo, emission)
}

const MAGE: [&str; 24] = [
    ".........w..",
    "........www.",
    ".........w..",
    ".....hh..s..",
    "....hhhh.s..",
    "...hhhhhds..",
    "...hhhhdds..",
    "...hhhhh.s..",
    "..rrrrrrrs..",
    "..rrrrrrrq..",
    "..rrrrrr.s..",
    "..rrfrrr.s..",
    "..rrfrrr.s..",
    ".rrrfrrr.s..",
    ".rrrfrrrrs..",
    ".rrfrrfrrs..",
    ".rrfrrfrrs..",
    "rrrfrrfrrs..",
    "rrfrrrfrrs..",
    "rrfrrrrfrs..",
    "rrrrrrrrrs..",
    "gggggggggs..",
    ".dd...dd.s..",
    ".........s..",
];
const DREMORA: [&str; 24] = [
    "..^.........",
    ".^^^........",
    "..s.k....k..",
    "..s.kk..kk..",
    "..s..hhhh...",
    "..s.dhhhh...",
    "..s.dhhhh...",
    "..s..hhh....",
    "..q.aaaaaa..",
    "..saaaaaaaa.",
    ".ooo.aaaaaa.",
    "ooooo.aaaaa.",
    "ooxoo.aaaaa.",
    "ooooo.aaaaa.",
    ".ooo.aaaaaa.",
    "..s.aaaaaaa.",
    "..s.llllll..",
    "..s.llllll..",
    "..s.llllll..",
    "..s.ll..ll..",
    "..s.ll..ll..",
    "..s.ll..ll..",
    "..sbbb..bbb.",
    "..s.........",
];

fn mage_key(c: u8) -> Option<(u8, f32)> {
    Some(match c {
        b'w' => (2, 0.9),
        b's' => (2, 0.5),
        b'q' => (1, 0.8),
        b'h' => (1, 0.6),
        b'r' => (1, 0.55),
        b'f' => (3, 0.2),
        b'd' => (3, 0.1),
        b'g' => (2, 0.55),
        _ => return None,
    })
}

fn skull_key(c: u8) -> Option<(u8, f32)> {
    Some(match c {
        b'o' => (3, 0.0),
        b'B' => (4, 0.75),
        b'b' => (4, 0.45),
        b'h' => (3, 0.0),
        b'T' => (3, 0.1),
        _ => return None,
    })
}

fn dremora_key(c: u8) -> Option<(u8, f32)> {
    Some(match c {
        b'^' => (2, 0.85),
        b's' => (2, 0.45),
        b'k' => (1, 0.95),
        b'h' => (2, 0.62),
        b'd' => (3, 0.05),
        b'q' => (1, 0.8),
        b'a' => (2, 0.5),
        b'o' => (2, 0.55),
        b'x' => (2, 0.95),
        b'l' => (2, 0.32),
        b'b' => (1, 0.55),
        _ => return None,
    })
}

/// RELIEF (63): a frieze panel, its figures carved proud of a sunk field and lit from the top-left.
fn relief_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let tone = noise(seed_of(band, 63), 4);
    let paint = noise(seed_of(band, 63) + 1, 8);
    let fine = noise(seed_of(band, 63) + 2, 16);
    let n = (S * S) as usize;
    let (mut role, mut tn) = (vec![0u8; n], vec![0f32; n]);
    if band == 0 {
        stamp(&mut role, &mut tn, S, S, 3, 7, &MAGE, mage_key, 2);
        stamp(&mut role, &mut tn, S, S, 35, 7, &MAGE, mage_key, 2);
    } else if band == 1 {
        for row in 0..3 {
            for i in 0..4 {
                stamp(&mut role, &mut tn, S, S, i * 16 + 3 + (row % 2) * 8, 6 + row * 18, &SKULL, skull_key, 1);
            }
        }
        for row in 0..3 {
            for i in 0..4 {
                let y0 = 18 + row * 18;
                let x0 = i * 16 + if row % 2 != 0 { 0 } else { 8 };
                for k in -1..15 {
                    for t in 0..2 {
                        let p = (wrap(y0 + t, S) * S + wrap(x0 + k, S)) as usize;
                        role[p] = 4;
                        tn[p] = if !(1..=12).contains(&k) {
                            0.8
                        } else if t != 0 {
                            0.35
                        } else {
                            0.6
                        };
                    }
                }
            }
        }
    } else if band == 2 {
        for x in 0..S {
            for sgn in [1i64, -1] {
                let yc = 32.0 + sgn as f64 * 15.0 * sin((2.0 * PI * x as f64) / SF);
                let ycr = round(yc) as i64;
                for dy in -1..=1 {
                    let p = (wrap(ycr + dy, S) * S + x) as usize;
                    role[p] = 2;
                    tn[p] = if dy < 0 {
                        0.8
                    } else if dy > 0 {
                        0.3
                    } else {
                        0.55
                    };
                }
                if x % 5 == if sgn > 0 { 0 } else { 2 } {
                    let side = if x % 10 < 5 { -1 } else { 1 };
                    for k in 2..=5 {
                        for w in 0..if k < 4 { 2 } else { 1 } {
                            let p = (wrap(ycr + side * k, S) * S + wrap(x + w + if k > 4 { 1 } else { 0 }, S)) as usize;
                            role[p] = 2;
                            tn[p] = if k < 4 { 0.65 } else { 0.85 };
                        }
                    }
                }
            }
        }
        for (sx, sy, sr) in [(0i64, 9i64, 3i64), (32, 55, 3), (8, 52, 2), (40, 12, 2), (56, 50, 2), (24, 14, 2)] {
            for dy in -sr..=sr {
                for dx in -sr..=sr {
                    if dx.abs() * dy.abs() != 0 && dx.abs() + dy.abs() > 1 {
                        continue;
                    }
                    let p = (wrap(sy + dy, S) * S + wrap(sx + dx, S)) as usize;
                    role[p] = 2;
                    tn[p] = if dx == 0 && dy == 0 { 0.95 } else { 0.6 };
                }
            }
        }
        for cx in [16i64, 48] {
            for y in 22..43 {
                for x in cx - 9..=cx + 9 {
                    let a = hyp((x - cx) as f64, (y - 32) as f64);
                    let b = hyp((x - cx) as f64 - 3.5, y as f64 - 29.5);
                    if a <= 6.5 && b > 5.2 {
                        let p = (y * S + x) as usize;
                        role[p] = 2;
                        tn[p] = (0.55 + (0.3 * (cx - x) as f64) / 7.0) as f32;
                    }
                }
            }
        }
    } else {
        stamp(&mut role, &mut tn, S, S, 4, 7, &DREMORA, dremora_key, 2);
        stamp(&mut role, &mut tn, S, S, 36, 7, &DREMORA, dremora_key, 2);
    }
    let t2 = carve(&role, &tn, S, S, 0.22);
    let v2 = if band == 0 { 2 } else { 0 };
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let c = if y < 4 {
                [st(&r.stone, 4), st(&r.stone, 3), st(&r.stone, 2), st(&r.vein, v2)][y as usize]
            } else if y >= 60 {
                [st(&r.stone, 3), st(&r.stone, 2), st(&r.stone, 1), st(&r.vein, v2)][(y - 60) as usize]
            } else {
                let p = (y * S + x) as usize;
                let (ro, t) = (role[p], t2[p] as f64);
                match ro {
                    1 => ramp(&r.stone, if band == 2 { t * 0.8 } else { t + 0.08 * (fine(xf, yf) - 0.5) }, xf, yf),
                    2 => ramp(&r.metal, if band == 2 { t - 0.1 } else { t }, xf, yf),
                    3 => st(
                        &r.vein,
                        if band == 0 {
                            if t > 0.15 {
                                3
                            } else {
                                2
                            }
                        } else {
                            0
                        },
                    ),
                    4 => ramp(&r.metal, t, xf, yf),
                    _ => {
                        let shadow = t < 0.0;
                        let pv = paint(xf, yf);
                        if band == 0 && pv > 0.38 {
                            st(&r.cloth, if shadow { 0 } else { 1 + if pv > 0.6 { 1 } else { 0 } })
                        } else if band == 3 && pv > 0.28 {
                            st(&r.cloth, if shadow { 0 } else { 1 + if pv > 0.62 { 1 } else { 0 } })
                        } else if band == 1 {
                            st(&r.vein, if shadow { 0 } else { 1 })
                        } else {
                            let rp = if band == 0 { &r.vein } else { &r.stone };
                            let sh = if shadow { -0.3 } else { 0.0 };
                            ramp(rp, (if band == 0 { 0.7 } else { 0.15 }) + 0.2 * tone(xf, yf) + sh, xf, yf)
                        }
                    }
                }
            };
            pt(&mut albedo, x, y, c);
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.cloth]));
    art(albedo, emission)
}

/// sigilAt: a banner sigil's role at (dx, dy) from its centre (0 none, 1 body, 2 lit face, 3 outline).
fn sigil_at(band: i32, dx: f64, dy: f64) -> i32 {
    let r = hyp(dx, dy);
    let a = atan2(dy, dx);
    if band == 0 {
        if (15.0..18.0).contains(&r) {
            return if !(15.8..17.3).contains(&r) {
                3
            } else if dx + dy < 0.0 {
                2
            } else {
                1
            };
        }
        let f = ((a / (PI * 2.0)) * 8.0 + 8.5) % 1.0;
        let rr = 6.0 + 7.0 * (1.0 - (f * 2.0 - 1.0).abs());
        if r <= 2.2 {
            return 3;
        }
        if r <= rr {
            return if (f - 0.5).abs() < 0.08 {
                3
            } else if f < 0.5 {
                2
            } else {
                1
            };
        }
        return if r <= rr + 1.0 { 3 } else { 0 };
    }
    if band == 1 {
        let d = dx.abs() / 9.0 + dy.abs() / 16.0;
        if d <= 1.0 {
            return if d > 0.88 || dx == 0.0 || dy.abs() < 0.6 {
                3
            } else if dx < 0.0 {
                2
            } else {
                1
            };
        }
        return if (18.0..19.5).contains(&r) { 1 } else { 0 };
    }
    if band == 2 {
        let a1 = hyp(dx, dy);
        let b1 = hyp(dx - 6.0, dy + 4.0);
        if a1 <= 15.0 && b1 > 12.0 {
            return if a1 > 14.0 || b1 < 13.0 {
                3
            } else if dx < -4.0 {
                2
            } else {
                1
            };
        }
        return if (dx - 9.0).abs() + (dy + 1.0).abs() <= 2.0 { 2 } else { 0 };
    }
    if (10.5..13.5).contains(&r) && !(dx.abs() < 2.6 && dy < 0.0) {
        return if !(11.2..12.9).contains(&r) { 3 } else { 2 };
    }
    let mut d: f64 = 99.0;
    for s in [-1.0, 1.0] {
        for i in 0..=16 {
            let t = i as f64 / 16.0;
            let bx = s * ((1.0 - t).powi(2) * 6.0 + 2.0 * (1.0 - t) * t * 18.0 + t * t * 11.0);
            let by = (1.0 - t).powi(2) * -10.0 + 2.0 * (1.0 - t) * t * -13.0 + t * t * -26.0;
            d = d.min(hyp(dx - bx, dy - by) - (2.6 - 2.1 * t));
        }
        d = d.min(seg_dist(dx, dy, s * 12.5, 3.0, s * 19.5, 10.0) - (1.6 - 0.12 * dx.abs()));
    }
    d = d
        .min(seg_dist(dx, dy, 0.0, -18.0, 0.0, 14.0) - 1.8)
        .min(if dy > 14.0 && dy < 22.0 { dx.abs() - (1.8 * (22.0 - dy)) / 8.0 } else { 99.0 })
        .min(seg_dist(dx, dy, -6.0, -13.0, 6.0, -13.0) - 1.1);
    if d < 0.0 {
        1
    } else if d < 0.9 {
        3
    } else {
        0
    }
}

/// BANNER (64): the whole cloth once, its foot torn away into holes (a cutout).
fn banner_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let (w, h) = (64i64, 128i64);
    let (wf, hf) = (w as f64, h as f64);
    let mut albedo = image(64, 128);
    let mut emission = image(64, 128);
    let mut rn = rng(seed_of(band, 64));
    let fray = noise_field(seed_of(band, 64), 16, wf, hf, Some(2));
    let tone = noise_field(seed_of(band, 64) + 1, 4, wf, hf, None);
    let rag = noise_field(seed_of(band, 64) + 2, 8, wf, hf, Some(1));
    let count = match band {
        1 => 14,
        0 => 4,
        3 => 6,
        _ => 2,
    };
    let holes: Vec<[f64; 3]> = (0..count)
        .map(|_| {
            let x = rn() * wf;
            let y = (if band == 1 { 66.0 } else { 78.0 }) + rn() * if band == 1 { 44.0 } else { 28.0 };
            let hr = 1.0 + rn() * if band == 1 { 1.6 } else { 2.4 };
            [x, y, hr]
        })
        .collect();
    let rents: &[(f64, f64)] = match band {
        1 => &[(14.0, 80.0), (37.0, 96.0), (52.0, 86.0)],
        3 => &[(46.0, 100.0)],
        _ => &[],
    };
    let foot = |x: f64| match band {
        0 => 127.0 - 20.0 * (1.0 - (x - 31.5).abs() / 32.0) + 3.0 * (rag(x, 0.0) - 0.5),
        1 => 96.0 + 26.0 * rag(x, 0.0) + 4.0 * sin(x * 1.7),
        2 => 124.0 - (16.0 * (wrapf(x + 8.0, 16.0) - 8.0).abs()) / 8.0 + 2.0 * (rag(x, 0.0) - 0.5),
        _ => 102.0 + 18.0 * rag(x, 0.0) + 3.0 * sin(x * 2.3),
    };
    let torn = |x: f64, y: f64| {
        if y >= foot(x) {
            return true;
        }
        if y > 92.0
            && (x < ((2.0 * (y - 92.0)) / 18.0) * (0.5 + rag(x, y))
                || wf - 1.0 - x < ((2.0 * (y - 92.0)) / 18.0) * (0.5 + rag(wf - x, y)))
        {
            return true;
        }
        if holes.iter().any(|&[hx, hy, hr]| hyp(x - hx, (y - hy) * 0.8) < hr) {
            return true;
        }
        rents.iter().any(|&(rx, ry)| (x - rx - (y - ry) * 0.15).abs() < 1.0 && y > ry)
    };
    let mut hole = vec![false; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            hole[(y * w + x) as usize] = torn(x as f64, y as f64);
        }
    }
    let gone = |x: i64, y: i64| x < 0 || x >= w || y >= h || hole[(y * w + x) as usize];
    let fold = |x: f64| 0.5 + 0.2 * sin((2.0 * PI * x) / 16.0 + 0.6) + 0.08 * sin((2.0 * PI * x) / 7.0);
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f64, y as f64);
            if gone(x, y) {
                put_texel(&mut albedo, xf, yf, st(&r.cloth, 0), 0);
                pt(&mut emission, x, y, [0, 0, 0]);
                continue;
            }
            let edge = gone(x, y + 1) || gone(x - 1, y) || gone(x + 1, y) || gone(x, y + 2);
            let rp = if band == 3 && !(14..=49).contains(&x) { &r.stone } else { &r.cloth };
            let t = fold(xf) - 0.1 * (yf / hf) + 0.1 * (tone(xf, yf) - 0.5) + 0.06 * (fray(xf, yf) - 0.5);
            let mut c = ramp(rp, t, xf, yf);
            if y < 6 {
                c = if y == 0 || y == 5 { st(rp, 0) } else { st(rp, if y < 3 { 2 } else { 1 }) };
            }
            if band == 0 && matches!(x, 3 | 4 | 59 | 60) && y >= 6 {
                c = st(&r.metal, if x == 3 || x == 59 { 2 } else { 0 });
            }
            if band == 2 && (x == 3 || x == 60) && y >= 6 {
                c = st(&r.metal, 0);
            }
            if band == 3 && (x == 14 || x == 49) && y >= 6 {
                c = st(&r.metal, 2);
            }
            if band == 1 && (8..=10).contains(&y) {
                c = st(&r.cloth, if y == 9 { 3 } else { 1 });
            }
            let s = if (12..=66).contains(&y) { sigil_at(band, xf - 31.5, yf - 40.0) } else { 0 };
            if s != 0 {
                c = match band {
                    0 => st(
                        &r.metal,
                        match s {
                            3 => 0,
                            2 => 3,
                            _ => 2,
                        },
                    ),
                    1 => {
                        if s == 3 {
                            st(&r.vein, 1)
                        } else {
                            st(&r.accent, if s == 2 { 2 } else { 1 })
                        }
                    }
                    2 => st(
                        &r.metal,
                        match s {
                            3 => 0,
                            2 => 4,
                            _ => 2,
                        },
                    ),
                    _ => match s {
                        3 => st(&r.metal, 1),
                        2 => st(&r.metal, 2),
                        _ => st(&r.vein, 0),
                    },
                };
            }
            if edge && s == 0 {
                c = if band == 3 { st(&r.deep, 0) } else { st(rp, 0) };
            }
            pt(&mut albedo, x, y, c);
            pt(&mut emission, x, y, [0, 0, 0]);
        }
    }
    for x in [8.0, 24.0, 40.0, 56.0] {
        rivet(&mut albedo, x, 2.0, st(&r.fix, 4), st(&r.fix, 0), st(&r.fix, 4));
    }
    quantize(&mut albedo, &pal(&[&r.cloth, &r.stone, &r.vein, &r.metal, &r.accent, &r.deep, &r.fix]));
    art(albedo, emission)
}

/// COFFER (65): a soffit's coffers, a metre square, two each way.
fn coffer_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let tone = noise(seed_of(band, 65), 4);
    let fine = noise(seed_of(band, 65) + 1, 16);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let (lx, ly) = (x % 32, y % 32);
            let e = lx.min(ly).min(31 - lx).min(31 - ly);
            let mut c;
            if e < 3 {
                c = if band == 3 {
                    st(
                        &r.metal,
                        match e {
                            0 => 3,
                            1 => 2,
                            _ => 0,
                        },
                    )
                } else if e == 0 {
                    st(&r.stone, 4)
                } else if e == 1 {
                    ramp(&r.stone, 0.6 + 0.2 * tone(xf, yf), xf, yf)
                } else {
                    st(&r.stone, 1)
                };
            } else if e < 9 {
                let lit = if lx <= ly { lx < 31 - ly } else { ly >= 31 - lx };
                let stp = if e < 6 { 0 } else { 1 };
                c = st(&r.stone, (if lit { 3 } else { 1 }) - stp);
                if e == 5 || e == 8 {
                    c = st(&r.vein, if band == 0 { 3 } else { 1 });
                }
            } else {
                let (dx, dy) = (lx as f64 - 15.5, ly as f64 - 15.5);
                let rr = hyp(dx, dy);
                let a = atan2(dy, dx);
                c = if band == 0 {
                    st(&r.cloth, 1 + if fine(xf, yf) > 0.6 { 1 } else { 0 })
                } else {
                    ramp(if band == 2 { &r.stone } else { &r.vein }, 0.3 + 0.4 * tone(xf, yf), xf, yf)
                };
                if band == 0 && rr < 2.2 + 3.0 * cos(4.0 * a).abs() {
                    c = st(
                        &r.metal,
                        if rr < 1.6 {
                            4
                        } else if dx + dy < 0.0 {
                            3
                        } else {
                            1
                        },
                    );
                }
                if band == 2 && dx.abs().sqrt() + dy.abs().sqrt() < 2.5 {
                    c = st(
                        &r.metal,
                        if rr < 1.0 {
                            4
                        } else if dx + dy < 0.0 {
                            3
                        } else {
                            0
                        },
                    );
                }
                if band == 3 && rr < 4.0 {
                    c = if rr < 1.5 {
                        st(&r.metal, 4)
                    } else {
                        st(
                            &r.metal,
                            if rr < 2.8 {
                                if dx + dy < 0.0 {
                                    3
                                } else {
                                    1
                                }
                            } else {
                                0
                            },
                        )
                    };
                }
            }
            pt(&mut albedo, x, y, c);
        }
    }
    if band == 1 {
        for i in 0..4i64 {
            for (j, row) in SKULL.iter().enumerate() {
                for (k, ch) in row.bytes().enumerate() {
                    let c = match ch {
                        b'.' => continue,
                        b'o' | b'h' => st(&r.vein, 0),
                        b'T' => st(&r.vein, 1),
                        b'b' => st(&r.metal, 1),
                        _ => st(&r.metal, 3),
                    };
                    pt(&mut albedo, (i % 2) * 32 + 11 + k as i64, (i >> 1) * 32 + 10 + j as i64, c);
                }
            }
        }
    }
    if band == 3 {
        for (x, y) in [(0.0, 0.0), (32.0, 0.0), (0.0, 32.0), (32.0, 32.0)] {
            rivet(&mut albedo, x + 1.0, y + 1.0, st(&r.metal, 4), st(&r.metal, 0), st(&r.metal, 4));
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.cloth]));
    art(albedo, emission)
}

/// STATUE (66): the figures' weathered stone, worn round the figure and up it.
fn statue_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let tone = noise(seed_of(band, 66), 4);
    let streak = noise_field(seed_of(band, 66) + 1, 32, SF, SF, Some(2));
    let paint = noise(seed_of(band, 66) + 2, 8);
    let fine = noise(seed_of(band, 66) + 3, 16);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let mut c;
            if band <= 1 {
                let p = if band == 0 { 16.0 } else { 21.333 };
                let sway = 2.2 * sin((2.0 * PI * yf) / SF + xf * 0.05);
                let ph = (2.0 * PI * (xf + sway)) / p;
                let slope = cos(ph) + 0.4 * cos(2.0 * ph + 1.0);
                let depth = sin(ph) + 0.2 * sin(2.0 * ph + 1.0);
                let mut t = 0.45 + 0.28 * slope + 0.1 * (tone(xf, yf) - 0.5) - if band == 1 { 0.12 } else { 0.0 };
                if streak(xf, yf) > 0.74 {
                    t -= 0.18;
                }
                c = ramp(&r.stone, t, xf, yf);
                if band == 0 && depth < -0.9 && paint(xf, yf) > 0.6 {
                    c = st(&r.accent, if paint(xf, yf) > 0.75 { 1 } else { 0 });
                }
                if band == 0 && streak(xf, yf) > 0.86 {
                    c = st(&r.vein, 4);
                }
                if band == 1 && fine(xf, yf) > 0.78 && depth > 0.2 {
                    c = st(&r.metal, if fine(xf, yf) > 0.86 { 1 } else { 0 });
                }
            } else if band == 2 {
                let j = y / 6;
                let lx = wrap(x + (j % 2) * 4, 8);
                let ly = y % 6;
                let d = ((lx as f64 - 3.5) / 4.0).powi(2) + (ly as f64 / 6.5).powi(2);
                c = if d > 0.86 {
                    st(&r.vein, 1)
                } else if d > 0.6 && lx < 4 {
                    st(&r.accent, if ly < 3 { 1 } else { 0 })
                } else {
                    let t = 0.55 - 0.4 * d + if lx == 4 { 0.15 } else { 0.0 } + 0.1 * (tone(xf, yf) - 0.5);
                    ramp(&r.stone, t, xf, yf)
                };
            } else {
                let j = y / 6;
                let lx = wrap(x + (j % 2) * 4, 8);
                let ly = y % 6;
                c = if ly == 5 {
                    st(&r.vein, 1)
                } else if lx == 0 {
                    st(&r.vein, 2)
                } else if ly == 0 {
                    st(&r.stone, 4)
                } else if lx == 7 {
                    st(&r.stone, 1)
                } else {
                    let t = 0.35 + 0.3 * tone(xf, yf) - 0.08 * ly as f64 + 0.1 * (fine(xf, yf) - 0.5);
                    ramp(&r.stone, t, xf, yf)
                };
                if ly == 2 && (lx == 1 || lx == 6) && j % 2 == 0 {
                    c = st(&r.metal, 3);
                }
            }
            pt(&mut albedo, x, y, c);
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.accent]));
    art(flip_v(albedo), emission)
}

/// FIXTURE (67): a lamp's fixture and its light: four cells of flame (lit, cut out), its body, its grille (cut out).
fn fixture_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let mut emission = black(64, 64);
    let lick = noise_field(seed_of(band, 67), 16, SF, SF, Some(8));
    let grain = noise_field(seed_of(band, 67) + 1, 16, SF, SF, Some(2));
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let c: Rgb;
            if y < 32 {
                let cell = x >> 4;
                let lx = (x & 15) as f64 + 0.5;
                let ly = yf + 0.5;
                let ph = cell as f64 * 1.7;
                let mut lit: Option<Rgb> = None;
                if band == 0 || band == 3 {
                    let base = if band == 3 { 27.0 } else { 29.0 };
                    let lo = if band == 3 { 2.0 } else { 4.0 };
                    let cx = 8.0 + 1.6 * sin(ly * 0.28 + ph) * (1.0 - ly / 32.0);
                    let h = (ly - lo) / (base - lo);
                    let wd = if band == 3 { 6.2 } else { 5.2 };
                    let w = if h < 0.0 {
                        0.0
                    } else if h < 1.0 {
                        wd * h.powf(0.7)
                    } else {
                        wd * (1.0 - ((ly - base) / 3.2).powi(2)).max(0.0).sqrt()
                    };
                    let d = (lx - cx).abs() / (w * (0.75 + 0.45 * lick(xf, yf))).max(0.01);
                    if d < 1.0 {
                        let i = if d < 0.35 && h > 0.35 {
                            4
                        } else if d < 0.65 && h > 0.2 {
                            3
                        } else if h > 0.55 {
                            2
                        } else {
                            1
                        };
                        lit = Some(st(&r.flame, i));
                    } else if band == 3 && hash(x, y, 67) < 0.025 && ly < 20.0 {
                        lit = Some(st(&r.flame, 3));
                    }
                } else if band == 1 {
                    let d = (lx - 8.0).abs() / 5.0 + (ly - 17.0).abs() / 12.0;
                    if d <= 1.0 {
                        let i = if d > 0.85 {
                            1
                        } else if lx < 8.0 {
                            if ly < 17.0 {
                                4
                            } else {
                                3
                            }
                        } else if ly < 17.0 {
                            2
                        } else {
                            1
                        };
                        lit = Some(st(&r.flame, i));
                    }
                } else {
                    let d = hyp(lx - 8.0, ly - 18.0) / 6.5;
                    let hl = hyp(lx - 6.2, ly - 16.0);
                    if d <= 1.0 {
                        let i = if d > 0.9 {
                            1
                        } else if hl < 2.4 {
                            4
                        } else if d < 0.6 {
                            3
                        } else {
                            2
                        };
                        lit = Some(st(&r.flame, i));
                    } else if (7.0..=9.0).contains(&lx) && (9.0..12.0).contains(&ly) {
                        lit = Some(st(&r.fix, 3));
                    }
                }
                let Some(l) = lit else {
                    put_texel(&mut albedo, xf, yf, st(&r.fix, 0), 0);
                    continue;
                };
                c = l;
            } else if y < 48 {
                let by = y - 32;
                let g = grain(xf, yf);
                c = match band {
                    0 => match by {
                        0 => st(&r.metal, 2),
                        1 => st(&r.fix, 4),
                        6..=9 => {
                            if x % 6 < 4 {
                                st(
                                    &r.metal,
                                    match by {
                                        6 => 3,
                                        9 => 0,
                                        _ => 1,
                                    },
                                )
                            } else {
                                st(&r.fix, 0)
                            }
                        }
                        15 => st(&r.fix, 0),
                        _ => ramp(&r.fix, 0.35 + 0.4 * g, xf, yf),
                    },
                    1 => match by {
                        0 => st(&r.fix, 4),
                        6..=8 => st(
                            &r.metal,
                            match by {
                                6 => 3,
                                7 => 2,
                                _ => 0,
                            },
                        ),
                        15 => st(&r.fix, 0),
                        _ => ramp(&r.fix, 0.25 + 0.4 * g, xf, yf),
                    },
                    2 => match by {
                        0 => st(&r.fix, 4),
                        15 => st(&r.fix, 0),
                        _ => st(&r.fix, (4 - x % 4) as f64),
                    },
                    _ => {
                        if by == 0 {
                            st(&r.fix, 3)
                        } else if by == 15 || x % 32 == 0 {
                            st(&r.vein, 1)
                        } else {
                            ramp(&r.fix, 0.2 + 0.45 * g, xf, yf)
                        }
                    }
                };
            } else {
                let gy = y - 48;
                let bw = match band {
                    3 => 4,
                    2 => 2,
                    _ => 3,
                };
                let lx = x % 8;
                if !(2..=13).contains(&gy) {
                    c = st(
                        &r.fix,
                        match gy {
                            0 | 14 => 4,
                            15 => 0,
                            _ => 2,
                        },
                    );
                } else if lx < bw {
                    c = st(
                        &r.fix,
                        if lx == 0 {
                            4
                        } else if lx == bw - 1 {
                            0
                        } else {
                            2
                        },
                    );
                } else if band == 2 && (lx as f64 - 4.5 - (gy as f64 - 7.5) * 0.4).abs() < 0.6 {
                    c = st(&r.fix, 3);
                } else {
                    put_texel(&mut albedo, xf, yf, st(&r.fix, 0), 0);
                    continue;
                }
            }
            pt(&mut albedo, x, y, c);
        }
    }
    if band == 3 {
        let mut x = 6;
        while x < S {
            rivet(&mut albedo, x as f64, 40.0, st(&r.fix, 4), st(&r.fix, 0), st(&r.fix, 4));
            x += 16;
        }
        let mut x = 2;
        while x < S {
            rivet(&mut albedo, x as f64, 49.0, st(&r.fix, 4), st(&r.fix, 0), st(&r.fix, 3));
            x += 16;
        }
    }
    quantize(&mut albedo, &pal(&[&r.fix, &r.flame, &r.metal, &r.vein]));
    let flame = r.flame;
    let lit = |x: usize, y: usize| {
        let i = (y * 64 + x) * 4;
        y < 32 && albedo.colors[i + 3] > 127 && flame.contains(&rgb_at(&albedo, i))
    };
    cap_glow(&albedo, &mut emission, lit, EG_MOLTEN_LUMA_MAX);
    art(albedo, emission)
}

/// FOUND (68): the foundations' strata top to tip.
fn found_art(band: i32) -> Art {
    strata_art(band, 68, Layers { courses: 6, course: 8, step: 2, rubble: 46, deep: 64, haze: 100 })
}

/// WRECK (69): the far wings' stone: two storeys of two bays a repeat, a window dark in each.
fn wreck_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let emission = black(64, 64);
    let tone = noise(seed_of(band, 69), 4);
    let fine = noise(seed_of(band, 69) + 1, 16);
    let (hw, top, bot) = [(5.0, 9, 22), (5.0, 7, 22), (3.0, 5, 25), (6.0, 13, 22)][band.clamp(0, 3) as usize];
    let lo = [0.04, 0.12, 0.3, 0.14][band.clamp(0, 3) as usize];
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let (ly, lx) = (y % 32, x % 32);
            let dx = (lx - 16).abs() as f64 + 0.5;
            let c = if ly < 3 {
                if band == 3 {
                    st(
                        &r.metal,
                        match ly {
                            0 => 2,
                            1 => 1,
                            _ => 0,
                        },
                    )
                } else {
                    [st(&r.stone, 2), st(&r.stone, 1), st(&r.vein, 1)][ly as usize]
                }
            } else if lx < 3 {
                [st(&r.stone, 2), st(&r.stone, 1), st(&r.vein, 1)][lx as usize]
            } else {
                let (lyf, topf) = (ly as f64, top as f64);
                let mut in_win = false;
                if ly <= bot && dx <= hw {
                    in_win = if band == 0 {
                        lyf >= topf + hw || hyp(dx, lyf - (topf + hw)) <= hw
                    } else if band == 1 || band == 2 {
                        lyf >= topf + hw * 1.6 || hyp(dx + hw, lyf - (topf + hw * 1.6)) <= hw * 2.0
                    } else {
                        ly >= top
                    };
                }
                if in_win {
                    st(&r.vein, 0)
                } else if ly <= bot + 1 && dx <= hw + 1.0 && ly >= top - 1 {
                    st(
                        &r.stone,
                        if ly == bot + 1 {
                            2
                        } else if band == 2 {
                            4
                        } else {
                            1
                        },
                    )
                } else if ly % 4 == 3 {
                    if band == 0 {
                        st(&r.stone, 0)
                    } else {
                        st(&r.vein, 2)
                    }
                } else {
                    ramp(&r.stone, lo + 0.26 * tone(xf, yf) + 0.1 * (fine(xf, yf) - 0.5), xf, yf)
                }
            };
            pt(&mut albedo, x, y, c);
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal]));
    art(flip_v(albedo), emission)
}

/// CRYSTAL (70): worn round a crystal and along it, in long facets.
fn crystal_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(64, 64);
    let mut emission = black(64, 64);
    let mut rn = rng(seed_of(band, 70));
    let tone = noise(seed_of(band, 70), 4);
    let milk = noise_field(seed_of(band, 70) + 1, 8, SF, SF, Some(2));
    let mut cuts = vec![0i64];
    while *cuts.last().unwrap() < S {
        let last = *cuts.last().unwrap();
        cuts.push(last + if band == 3 { 16 } else { 9 + (rn() * 9.0).floor() as i64 });
    }
    *cuts.last_mut().unwrap() = S;
    let facet = |x: i64| {
        let mut k = 0;
        while cuts[k + 1] <= x {
            k += 1;
        }
        k
    };
    let base: Vec<f64> = cuts.iter().map(|_| rn()).collect();
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let k = facet(x);
            let lx = x - cuts[k];
            let w = (cuts[k + 1] - cuts[k]) as f64;
            let lxf = lx as f64;
            let c = match band {
                0 => {
                    if lx == 0 {
                        st(&r.stone, 4)
                    } else if lx == 1 {
                        st(&r.stone, 2)
                    } else if wrapf(yf + lxf * 0.7 + k as f64 * 13.0, 17.0) < 1.6 && milk(xf, yf) > 0.4 {
                        st(&r.stone, 3)
                    } else if hash(x, y, 70) < 0.008 {
                        st(&r.stone, 4)
                    } else {
                        let t = 0.5 + 0.4 * base[k] - (0.45 * lxf) / w + 0.15 * (milk(xf, yf) - 0.5);
                        ramp(&r.tile, t, xf, yf)
                    }
                }
                1 => {
                    if lx == 0 {
                        st(&r.accent, 4)
                    } else {
                        let rib = if (lxf - w * 0.35).abs() < 1.2 { 0.25 } else { 0.0 };
                        let t = 0.3 + 0.45 * base[k] - (0.25 * lxf) / w + rib + 0.1 * (tone(xf, yf) - 0.5);
                        ramp(&r.accent, t, xf, yf)
                    }
                }
                2 => {
                    if lx == 0 {
                        st(&r.metal, if base[k] > 0.5 { 1 } else { 0 })
                    } else {
                        let vein = wrap(round(yf + 4.0 * sin(lxf * 0.5 + k as f64)) as i64, 13) == 0;
                        let t = 0.1 + 0.45 * base[k] - (0.25 * lxf) / w + if vein { 0.2 } else { 0.0 };
                        ramp(&r.stone, t, xf, yf)
                    }
                }
                _ => {
                    if lx <= 1 {
                        st(&r.liquid, if lx == 0 { 3 } else { 1 + if hash2(y >> 2, k as i64) < 0.3 { 1 } else { 0 } })
                    } else if lx == 2 || lxf == w - 1.0 {
                        st(&r.vein, 1)
                    } else {
                        ramp(&r.stone, 0.2 + 0.35 * tone(xf, yf) + 0.2 * base[k] - (0.15 * lxf) / w, xf, yf)
                    }
                }
            };
            pt(&mut albedo, x, y, c);
        }
    }
    quantize(&mut albedo, &pal(&[&r.stone, &r.vein, &r.metal, &r.accent, &r.liquid, &r.tile]));
    let albedo = flip_v(albedo);
    if band == 1 {
        cap_glow(&albedo, &mut emission, |_, _| true, EG_MOLTEN_LUMA_MAX);
    } else if band == 3 {
        cap_glow(&albedo, &mut emission, |x, _| x as i64 - cuts[facet(x as i64)] <= 1, EG_MOLTEN_LUMA_MAX);
    }
    art(albedo, emission)
}

/// INLAY (71): the courts' mosaics and the rims' borders: tesserae in the band's accent above, its metal below.
fn inlay_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let (w, h) = (64i64, 128i64);
    let mut albedo = image(64, 128);
    let mut emission = image(64, 128);
    for y in 0..h {
        for x in 0..w {
            let j = y / 8;
            let lx = wrap(x + (j % 2) * 4, 8);
            let i = wrap(x + (j % 2) * 4, w) / 8;
            let ly = y % 8;
            let metal = y >= 64;
            if lx == 0 || ly == 0 {
                let c = if band == 3 && !metal {
                    st(&r.liquid, if hash(i, j, 71) < 0.5 { 1 } else { 2 })
                } else {
                    st(&r.vein, if band == 0 { 2 } else { 1 })
                };
                pt(&mut albedo, x, y, c);
                continue;
            }
            let rp = if metal {
                &r.metal
            } else if band == 3 {
                &r.deep
            } else {
                &r.accent
            };
            let lo = if metal {
                if band == 2 {
                    0
                } else {
                    1
                }
            } else if band == 3 {
                1
            } else {
                0
            };
            let hv = hash(i, j, 7171);
            let base = lo + (hv * if band == 2 { 2.0 } else { 3.0 }).floor() as i64;
            let adj = if lx == 1 || ly == 1 {
                1
            } else if lx == 7 || ly == 7 {
                -1
            } else {
                0
            };
            pt(&mut albedo, x, y, st(rp, (base + adj) as f64));
        }
    }
    quantize(&mut albedo, &pal(&[&r.metal, &r.accent, &r.deep, &r.vein, &r.liquid]));
    if band == 3 {
        let lit = |x: usize, y: usize| {
            let j = (y / 8) as i64;
            y < 64 && (wrap(x as i64 + (j % 2) * 4, 8) == 0 || y.is_multiple_of(8))
        };
        cap_glow(&albedo, &mut emission, lit, EG_SEAM_LUMA_MAX);
    }
    art(albedo, emission)
}

/// CHAIN (81): the band's chains' links in the Hour's own bands.
fn chain_art(band: i32) -> Art {
    let r = &band_ramps(band);
    let mut albedo = image(32, 32);
    let mut emission = image(32, 32);
    let tone = noise_field(seed_of(band, 81), 4, 32.0, 32.0, None);
    for y in 0..32 {
        for x in 0..32 {
            let (xf, yf) = (x as f64, y as f64);
            let t = tone(xf, yf);
            let c = match y / 8 {
                0 => ramp(&r.fix, 0.25 + 0.3 * t, xf, yf),
                2 => ramp(&r.fix, 0.45 + 0.3 * t, xf, yf),
                3 => ramp(&r.fix, 0.05 + 0.2 * t, xf, yf),
                _ => ramp(&r.fix, 0.15 + 0.2 * t, xf, yf),
            };
            pt(&mut albedo, x, y, c);
            pt(&mut emission, x, y, [0, 0, 0]);
        }
    }
    for x in 0..32 {
        pt(&mut albedo, x, 0, st(&r.fix, 4));
        pt(&mut albedo, x, 16, if band == 0 { st(&r.metal, 2) } else { st(&r.fix, 4) });
        pt(&mut albedo, x, 7, st(&r.fix, 0));
        pt(&mut albedo, x, 23, st(&r.fix, 0));
    }
    quantize(&mut albedo, &pal(&[&r.fix, &r.metal]));
    art(albedo, emission)
}

/// egBandArtOf: band `band`'s picture for record `rec` (the band held to 0..3); None for a record the band does not
/// paint.
pub fn eg_band_art_of(band: i32, rec: u32) -> Option<Art> {
    let band = band.clamp(0, 3);
    Some(match rec {
        dress::FLOOR => floor_art(band),
        dress::BRASS => metal_art(band),
        dress::ROOT => root_art(band),
        dress::ARENA => arena_art(band),
        dress::COBBLE => walk_art(band),
        dress::EDGE => edge_art(),
        dress::MOLTEN => molten_art(band),
        dress::PILLAR => pillar_art(band),
        60 => shaft_art(band),
        61 => moulding_art(band),
        62 => voussoir_art(band),
        63 => relief_art(band),
        64 => banner_art(band),
        65 => coffer_art(band),
        66 => statue_art(band),
        67 => fixture_art(band),
        68 => found_art(band),
        69 => wreck_art(band),
        70 => crystal_art(band),
        71 => inlay_art(band),
        81 => chain_art(band),
        _ => return None,
    })
}

/// egBandArt: every picture band `band` wears, by record (EG_BAND_RECORDS' order). The banner's and the fixture's
/// (EG_CUTOUT_RECORDS) keep their holes.
pub fn eg_band_art(band: i32) -> Vec<(u32, Art)> {
    EG_BAND_RECORDS.iter().filter_map(|&rec| eg_band_art_of(band, rec).map(|a| (rec, a))).collect()
}
