//! The Deep Waters distance bake from the player's own WOODS.WLD (src/world/deepWater/deepWatersBake.js). The global
//! half ([`build_global`]) is each Bay pixel's class, each mixed pixel's coarse candidates and their flood from the
//! map's border. The per-pixel half ([`DeepWatersBake`]) is built on first ask and kept: the fine mask, the
//! all-fine-water cells and the two octile distance planes. Every deciding sample is the streamed terrain's own.
//!
//! Departures: a location's blend takes DFU's rect (no town outline), src/world/terrain/townMeet.js is not read, and the frame is the
//! Bay's only (the Eltheric's is [`super::ether_bake`]; the continent's is [`super::tamriel_bake`]).

use std::cell::RefCell;
use std::collections::HashMap;

use crate::location::{blend_location_terrain, calc_avg_max_height, LocationRect};
use crate::sampler::{
    cubic, generate_samples, Kernel, BASE_HEIGHT_SCALE, EXTRA_NOISE_SCALE, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT,
    NOISE_MAP_SCALE, SCALED_OCEAN_ELEVATION,
};
use crate::seafloor::{clamp01, dw_water_threshold, f32r, js_round, round_to_int};
use crate::HeightSource;

pub const BAKE_SUB: usize = 8;
pub const BAKE_SUB_FINE: usize = 64;
pub const BAKE_DISTANCE_SCALE_METERS: f64 = 16.0;
/// One coarse cell's side in metres: the pixel's 819.2 over 8.
pub const BAKE_CELL_METERS: f64 = 819.2 / BAKE_SUB as f64;
pub const BAKE_DISTANCE_CAP: u8 = 255;
/// The sampler's extra ground noise at its most: two noises of at most 0.5, times 10.
pub const EXTRA_NOISE_MAX: f64 = EXTRA_NOISE_SCALE * 0.5 * 0.5;

pub const PIXEL_LAND: u8 = 0;
pub const PIXEL_SEA: u8 = 1;
pub const PIXEL_MIXED: u8 = 2;

// BAY-OWN: the bake's frame is WOODS.WLD's own 1000 x 500 grid (IsValidMapPixel)
pub const MAP_W: i32 = 1000;
pub const MAP_H: i32 = 500;

const HDIM: usize = HEIGHTMAP_DIMENSION;
const SPAN: f64 = (HDIM - 1) as f64;
const DIV: f64 = SPAN / 3.0;
// A sample is settled without its Perlin term when that term cannot move it across the threshold; the margin is far
// wider than any rounding in between.
const MARGIN: f64 = 1e-4;
/// How far a distance plane sees: 255 x 16 m is under 41 cells, and a cell 5 pixels out is at least 41 cells away.
const WINDOW_PIXELS: i32 = 5;

fn t_scaled() -> f64 {
    dw_water_threshold() * MAX_TERRAIN_HEIGHT
}

/// The cubic's four weights at `f`.
fn cubic_weights(f: f64) -> [f64; 4] {
    let f2 = f * f;
    let f3 = f2 * f;
    [-f3 + 2.0 * f2 - f, f3 - 2.0 * f2 + 1.0, -f3 + f2 + f, f3 - f2]
}

/// The tables the quick test shares: each row's base weights, its large-map cell's weights, and its cell.
struct Weights {
    yw: Vec<[f64; 4]>,
    yu: Vec<[f64; 4]>,
    cell_of: Vec<usize>,
}

fn weights() -> &'static Weights {
    static W: std::sync::OnceLock<Weights> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        let mut w = Weights { yw: Vec::new(), yu: Vec::new(), cell_of: Vec::new() };
        for v in 0..HDIM {
            let i = (v as f64 / (SPAN / 3.0)).floor();
            w.cell_of.push(i as usize);
            w.yw.push(cubic_weights(v as f64 / SPAN));
            w.yu.push(cubic_weights((v as f64 - i * (SPAN / 3.0)) / (SPAN / 3.0)));
        }
        w
    })
}

// The cubic's bound: w0 and w3 are never positive (together at most f(1-f) <= 1/4, each at most 4/27 deep), so with
// inputs known only to lie in [lo, hi] the value is at most max(hi1, hi2) + min(4/27 (a + b), max(a, b) / 4).
fn cubic_hi(lo0: f64, hi1: f64, hi2: f64, lo3: f64) -> f64 {
    let m = if hi1 > hi2 { hi1 } else { hi2 };
    let a = if m - lo0 > 0.0 { m - lo0 } else { 0.0 };
    let b = if m - lo3 > 0.0 { m - lo3 } else { 0.0 };
    let s = (4.0 / 27.0) * (a + b);
    let q = 0.25 * if a > b { a } else { b };
    m + if s < q { s } else { q }
}
fn cubic_lo(hi0: f64, lo1: f64, lo2: f64, hi3: f64) -> f64 {
    let m = if lo1 < lo2 { lo1 } else { lo2 };
    let a = if hi0 - m > 0.0 { hi0 - m } else { 0.0 };
    let b = if hi3 - m > 0.0 { hi3 - m } else { 0.0 };
    let s = (4.0 / 27.0) * (a + b);
    let q = 0.25 * if a > b { a } else { b };
    m - if s < q { s } else { q }
}

/// The small window about a pixel (`shm[r + c * 4]`) and its large window (`lhm[y * 9 + x]`), as the sampler reads.
fn windows(woods: &impl HeightSource, px: i32, py: i32) -> (Vec<u8>, Vec<u8>) {
    (woods.small_window(px - 2, py - 2, 4), woods.large_window(px - 1, py, 3))
}

/// pixelHeightBounds: the pixel's height range, provably, in scaled units (extra noise and the ocean clamp in).
pub fn pixel_height_bounds(woods: &impl HeightSource, px: i32, py: i32) -> (f64, f64) {
    let (shm, lhm) = windows(woods, px, py);
    let mut row_lo = [0.0; 4];
    let mut row_hi = [0.0; 4];
    for k in 0..4 {
        let c = 3 - k;
        let v = |r: usize| shm[r + c * 4] as f64;
        row_lo[k] = cubic_lo(v(0), v(1), v(2), v(3));
        row_hi[k] = cubic_hi(v(0), v(1), v(2), v(3));
    }
    let b_lo = cubic_lo(row_hi[0], row_lo[1], row_lo[2], row_hi[3]) * BASE_HEIGHT_SCALE;
    let b_hi = cubic_hi(row_lo[0], row_hi[1], row_hi[2], row_lo[3]) * BASE_HEIGHT_SCALE;
    let mut l_lo = [0.0; 28];
    let mut l_hi = [0.0; 28];
    for r in 0..7 {
        for ix in 0..4 {
            let b = r * 9 + ix;
            let v = |k: usize| lhm[b + k] as f64;
            l_lo[r * 4 + ix] = cubic_lo(v(0), v(1), v(2), v(3));
            l_hi[r * 4 + ix] = cubic_hi(v(0), v(1), v(2), v(3));
        }
    }
    let (mut n_lo, mut n_hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for iy in 0..4 {
        for ix in 0..4 {
            let a = iy * 4 + ix;
            let lo = cubic_lo(l_hi[a], l_lo[a + 4], l_lo[a + 8], l_hi[a + 12]) * NOISE_MAP_SCALE;
            let hi = cubic_hi(l_lo[a], l_hi[a + 4], l_hi[a + 8], l_lo[a + 12]) * NOISE_MAP_SCALE;
            if lo < n_lo {
                n_lo = lo;
            }
            if hi > n_hi {
                n_hi = hi;
            }
        }
    }
    let mut lo = b_lo + n_lo;
    let mut hi = b_hi + n_hi + EXTRA_NOISE_MAX;
    // the sampler's clamp
    if lo < SCALED_OCEAN_ELEVATION {
        lo = SCALED_OCEAN_ELEVATION;
    }
    if hi < SCALED_OCEAN_ELEVATION {
        hi = SCALED_OCEAN_ELEVATION;
    }
    (lo, hi)
}

/// classifyPixel: LAND when no sample can be water, SEA when every sample must be, MIXED otherwise.
pub fn classify_pixel(woods: &impl HeightSource, px: i32, py: i32) -> u8 {
    let (lo, hi) = pixel_height_bounds(woods, px, py);
    if lo > t_scaled() + MARGIN {
        PIXEL_LAND
    } else if hi < t_scaled() - MARGIN {
        PIXEL_SEA
    } else {
        PIXEL_MIXED
    }
}

/// settleRange: 0 when every height is land already, 1 when even the noise cannot lift the highest out of the sea,
/// -1 when a sample has to say.
pub fn settle_range(lo: f64, hi: f64) -> i8 {
    if lo > t_scaled() + MARGIN {
        0
    } else if hi + EXTRA_NOISE_MAX < t_scaled() - MARGIN {
        1
    } else {
        -1
    }
}

/// pixelWaterSampler: a pixel's water test over its heightmap samples (x east, y north, 0..128). `quick` answers
/// 1 / 0 from the first two terms or -1; `exact` pays for the ground noise.
pub enum WaterSampler {
    /// A location's pixel: sampled whole and blended, as the streamed build is.
    Whole(Vec<f32>),
    Split(Box<Split>),
    /// Each vertex's answer already known, `x * 129 + y` (the Imperial City's span read off its law).
    Grid(Vec<bool>),
}

pub struct Split {
    kernel: Kernel,
    base_x: Vec<f64>,
    noise_x: Vec<f64>,
    region: [i8; 16],
}

impl WaterSampler {
    pub fn new(woods: &impl HeightSource, px: i32, py: i32, rect: Option<&LocationRect>) -> WaterSampler {
        if let Some(rect) = rect {
            let mut s = generate_samples(woods, px, py);
            let (avg, _) = calc_avg_max_height(&s);
            blend_location_terrain(&mut s, avg, rect);
            return WaterSampler::Whole(s);
        }
        let (shm, lhm) = windows(woods, px, py);
        let mut base_x = vec![0.0; 4 * HDIM];
        let mut noise_x = vec![0.0; 7 * HDIM];
        for x in 0..HDIM {
            let sfracx = x as f64 / SPAN;
            for k in 0..4 {
                let c = 3 - k;
                base_x[k * HDIM + x] = cubic(
                    shm[c * 4] as f64,
                    shm[1 + c * 4] as f64,
                    shm[2 + c * 4] as f64,
                    shm[3 + c * 4] as f64,
                    sfracx,
                );
            }
            let ix = (x as f64 / DIV).floor();
            let fracx = (x as f64 - ix * DIV) / DIV;
            let ix = ix as usize;
            for r in 0..7 {
                let b = r * 9 + ix;
                noise_x[r * HDIM + x] =
                    cubic(lhm[b] as f64, lhm[b + 1] as f64, lhm[b + 2] as f64, lhm[b + 3] as f64, fracx);
            }
        }
        // Each large-map cell's region settled whole when its bound allows.
        let mut region = [0i8; 16];
        let (mut lo4, mut hi4) = ([0.0; 4], [0.0; 4]);
        let min_max = |arr: &[f64], x0: usize, x1: usize| {
            let (mut mn, mut mx) = (f64::INFINITY, f64::NEG_INFINITY);
            for &v in &arr[x0..=x1] {
                if v < mn {
                    mn = v;
                }
                if v > mx {
                    mx = v;
                }
            }
            (mn, mx)
        };
        for rx in 0..4 {
            let (x0, x1) = if rx == 3 {
                (HDIM - 1, HDIM - 1)
            } else {
                ((rx as f64 * DIV).ceil() as usize, ((rx + 1) as f64 * DIV).ceil() as usize - 1)
            };
            for k in 0..4 {
                (lo4[k], hi4[k]) = min_max(&base_x[k * HDIM..(k + 1) * HDIM], x0, x1);
            }
            let b_lo = cubic_lo(hi4[0], lo4[1], lo4[2], hi4[3]) * BASE_HEIGHT_SCALE;
            let b_hi = cubic_hi(lo4[0], hi4[1], hi4[2], lo4[3]) * BASE_HEIGHT_SCALE;
            for ry in 0..4 {
                for j in 0..4 {
                    (lo4[j], hi4[j]) = min_max(&noise_x[(ry + j) * HDIM..(ry + j + 1) * HDIM], x0, x1);
                }
                let n_lo = cubic_lo(hi4[0], lo4[1], lo4[2], hi4[3]) * NOISE_MAP_SCALE;
                let n_hi = cubic_hi(lo4[0], hi4[1], hi4[2], lo4[3]) * NOISE_MAP_SCALE;
                region[ry * 4 + rx] = settle_range(b_lo + n_lo, b_hi + n_hi);
            }
        }
        WaterSampler::Split(Box::new(Split { kernel: Kernel::new(woods, px, py), base_x, noise_x, region }))
    }

    /// 1 water, 0 land, -1 when only the ground noise can say.
    pub fn quick(&self, x: usize, y: usize) -> i8 {
        let s = match self {
            WaterSampler::Whole(s) => return (s[x * HDIM + y] as f64 <= dw_water_threshold()) as i8,
            WaterSampler::Grid(g) => return g[x * HDIM + y] as i8,
            WaterSampler::Split(s) => s,
        };
        let w = weights();
        let iy = w.cell_of[y];
        let settled = s.region[iy * 4 + w.cell_of[x]];
        if settled >= 0 {
            return settled;
        }
        let (yw, yu, r) = (&w.yw[y], &w.yu[y], iy * HDIM + x);
        let (bx, nx) = (&s.base_x, &s.noise_x);
        let base = yw[0] * bx[x] + yw[1] * bx[HDIM + x] + yw[2] * bx[2 * HDIM + x] + yw[3] * bx[3 * HDIM + x];
        let noise = yu[0] * nx[r] + yu[1] * nx[r + HDIM] + yu[2] * nx[r + 2 * HDIM] + yu[3] * nx[r + 3 * HDIM];
        let h = base * BASE_HEIGHT_SCALE + noise * NOISE_MAP_SCALE;
        // the noise only raises, and the clamp lifts to the sea
        if h > t_scaled() + MARGIN {
            0
        } else if h < t_scaled() - EXTRA_NOISE_MAX - MARGIN {
            1
        } else {
            -1
        }
    }

    /// The sample itself, as the streamed kernel makes it. Its clamp up to the ocean's height lands under the
    /// threshold, so it never moves a sample across it.
    pub fn exact(&self, x: usize, y: usize) -> bool {
        match self {
            WaterSampler::Whole(s) => s[x * HDIM + y] as f64 <= dw_water_threshold(),
            WaterSampler::Split(s) => f32r(s.kernel.sample(x as i32, y as i32)) <= dw_water_threshold(),
            WaterSampler::Grid(g) => g[x * HDIM + y],
        }
    }

    pub fn water(&self, x: usize, y: usize) -> bool {
        let q = self.quick(x, y);
        if q < 0 {
            self.exact(x, y)
        } else {
            q == 1
        }
    }
}

/// fineCellWater: fine cell (fx, fy), fy from the north edge, reads samples x in [2fx, 2fx+2] and y in
/// [126-2fy, 128-2fy]: water when any is.
pub fn fine_cell_water(s: &WaterSampler, fx: usize, fy: usize) -> bool {
    let (x0, y0) = (2 * fx, HDIM - 3 - 2 * fy);
    let mut open = 0u32;
    for a in 0..3 {
        for b in 0..3 {
            let q = s.quick(x0 + a, y0 + b);
            if q == 1 {
                return true;
            }
            if q < 0 {
                open |= 1 << (a * 3 + b);
            }
        }
    }
    (0..9).any(|k| (open >> k) & 1 == 1 && s.exact(x0 + k / 3, y0 + k % 3))
}

/// coarseCandidateBits: 8 bytes, byte = row from the north, bit = column from the west; set when more than 32 of the
/// cell's 64 fine-cell centre samples are water.
pub fn coarse_candidate_bits(s: &WaterSampler) -> [u8; 8] {
    let mut out = [0u8; 8];
    let mut open = Vec::with_capacity(64);
    for (cy, row) in out.iter_mut().enumerate() {
        for cx in 0..BAKE_SUB {
            let (mut wet, mut dry) = (0, 0);
            open.clear();
            for fy in 0..8 {
                for fx in 0..8 {
                    let x = 2 * (cx * 8 + fx) + 1;
                    let y = HDIM - 2 - 2 * (cy * 8 + fy);
                    match s.quick(x, y) {
                        1 => wet += 1,
                        0 => dry += 1,
                        _ => open.push((x, y)),
                    }
                }
            }
            for &(x, y) in &open {
                if wet > 32 || dry >= 32 {
                    break;
                }
                if s.exact(x, y) {
                    wet += 1;
                } else {
                    dry += 1;
                }
            }
            if wet > 32 {
                *row |= 1 << cx;
            }
        }
    }
    out
}

/// fineMaskBits: 512 bytes, 64 rows of 8 from the north, bit = fx & 7.
pub fn fine_mask_bits(s: &WaterSampler) -> Vec<u8> {
    let mut out = vec![0u8; BAKE_SUB_FINE * BAKE_SUB_FINE / 8];
    for fy in 0..BAKE_SUB_FINE {
        for fx in 0..BAKE_SUB_FINE {
            if fine_cell_water(s, fx, fy) {
                out[fy * 8 + (fx >> 3)] |= 1 << (fx & 7);
            }
        }
    }
    out
}

/// fullWaterBits: the coarse cells whose 64 fine cells are all water.
pub fn full_water_bits(fine: &[u8]) -> [u8; 8] {
    let mut out = [0u8; 8];
    for cy in 0..BAKE_SUB {
        for cx in 0..BAKE_SUB {
            if (0..8).all(|fy| fine[(cy * 8 + fy) * 8 + cx] == 0xff) {
                out[cy] |= 1 << cx;
            }
        }
    }
    out
}

/// floodInside: grow `reached` through `cand`, 8-connected, inside one pixel.
fn flood_inside(reached: &mut [u8], cand: &[u8; 8]) {
    let mut grew = true;
    while grew {
        grew = false;
        for r in 0..8 {
            let m = reached[r] | if r > 0 { reached[r - 1] } else { 0 } | if r < 7 { reached[r + 1] } else { 0 };
            let d = (m | (m << 1) | (m >> 1)) & cand[r];
            if (d | reached[r]) != reached[r] {
                reached[r] |= d;
                grew = true;
            }
        }
    }
}

const ALL8: [u8; 8] = [0xff; 8];
const NONE8: [u8; 8] = [0; 8];

/// buildGlobal's record. `state` per pixel: 0 no sea cell, 1 all 64, 2 some (their bits at the pixel's slot of
/// `partial_index` in `partial_bits`, 8 bytes each). `classes`: the bound's LAND, SEA, MIXED.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobalBake {
    pub state: Vec<u8>,
    pub partial_index: Vec<i32>,
    pub partial_bits: Vec<u8>,
    pub classes: Vec<u8>,
    /// land, sea, mixed, partial.
    pub stats: [usize; 4],
}

/// buildGlobal: the world's sea mask over the Bay. `rect_at` is SetLocationTiles' rect of a pixel with a location.
pub fn build_global(woods: &impl HeightSource, rect_at: &dyn Fn(i32, i32) -> Option<LocationRect>) -> GlobalBake {
    flood(
        MAP_W as usize,
        MAP_H as usize,
        |px, py| classify_pixel(woods, px, py),
        |px, py| coarse_candidate_bits(&WaterSampler::new(woods, px, py, rect_at(px, py).as_ref())),
    )
}

/// floodSteps over a frame of `fw x fh` pixels: the 8-connected flood of the candidates from the frame's border.
pub fn flood(
    fw: usize,
    fh: usize,
    classify: impl FnMut(i32, i32) -> u8,
    candidates: impl FnMut(i32, i32) -> [u8; 8],
) -> GlobalBake {
    flood_seeded(fw, fh, classify, candidates, None)
}

/// floodSteps with `seedAt`: the pixels `seed` names (frame-local) start with every candidate cell reached, and the
/// border seeds nothing. With `None` it is [`flood`].
pub fn flood_seeded(
    fw: usize,
    fh: usize,
    mut classify: impl FnMut(i32, i32) -> u8,
    mut candidates: impl FnMut(i32, i32) -> [u8; 8],
    mut seed: Option<&mut dyn FnMut(i32, i32) -> bool>,
) -> GlobalBake {
    let n = fw * fh;
    let mut classes = vec![0u8; n];
    for py in 0..fh {
        for px in 0..fw {
            classes[py * fw + px] = classify(px as i32, py as i32);
        }
    }
    let mut cand_index = vec![-1i32; n];
    let mut mixed = 0usize;
    for i in 0..n {
        if classes[i] == PIXEL_MIXED {
            cand_index[i] = mixed as i32;
            mixed += 1;
        }
    }
    let mut cand_bits = vec![0u8; mixed * 8];
    for i in 0..n {
        if classes[i] == PIXEL_MIXED {
            let k = cand_index[i] as usize * 8;
            cand_bits[k..k + 8].copy_from_slice(&candidates((i % fw) as i32, (i / fw) as i32));
        }
    }
    let cand = |i: usize| -> [u8; 8] {
        match classes[i] {
            PIXEL_SEA => ALL8,
            PIXEL_LAND => NONE8,
            _ => {
                let k = cand_index[i] as usize * 8;
                cand_bits[k..k + 8].try_into().unwrap()
            }
        }
    };
    let is_none = |i: usize| classes[i] == PIXEL_LAND;
    let mut reached = vec![0u8; n * 8];
    let mut queued = vec![false; n];
    let mut queue = std::collections::VecDeque::with_capacity(1024);
    let push_around = |px: usize, py: usize, queued: &mut Vec<bool>, queue: &mut std::collections::VecDeque<usize>| {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let (x, y) = (px as i32 + dx, py as i32 + dy);
                if x < 0
                    || y < 0
                    || x >= fw as i32
                    || y >= fh as i32
                    || classes[y as usize * fw + x as usize] == PIXEL_LAND
                {
                    continue;
                }
                let j = y as usize * fw + x as usize;
                if !queued[j] {
                    queued[j] = true;
                    queue.push_back(j);
                }
            }
        }
    };
    // Seeds: the candidates on the map's edge, each flooded through its own pixel at once, or the pixels `seed` names.
    for py in 0..fh {
        for px in 0..fw {
            let seeded = seed.as_mut().is_some_and(|s| s(px as i32, py as i32));
            if !seeded && (seed.is_some() || (px != 0 && py != 0 && px != fw - 1 && py != fh - 1)) {
                continue;
            }
            let i = py * fw + px;
            if is_none(i) {
                continue;
            }
            let c = cand(i);
            let r = &mut reached[i * 8..i * 8 + 8];
            if seeded {
                r.copy_from_slice(&c);
                push_around(px, py, &mut queued, &mut queue);
                continue;
            }
            for row in 0..8 {
                let mut edge = 0u8;
                if px == 0 {
                    edge |= 1;
                }
                if px == fw - 1 {
                    edge |= 0x80;
                }
                if py == 0 && row == 0 {
                    edge |= 0xff;
                }
                if py == fh - 1 && row == 7 {
                    edge |= 0xff;
                }
                r[row] |= edge & c[row];
            }
            flood_inside(r, &c);
            if r.iter().any(|&b| b != 0) {
                push_around(px, py, &mut queued, &mut queue);
            }
        }
    }
    while let Some(i) = queue.pop_front() {
        queued[i] = false;
        if is_none(i) {
            continue;
        }
        let c = cand(i);
        let (px, py) = (i % fw, i / fw);
        let nb = |dx: i32, dy: i32| -> Option<[u8; 8]> {
            let (x, y) = (px as i32 + dx, py as i32 + dy);
            if x < 0 || y < 0 || x >= fw as i32 || y >= fh as i32 {
                None
            } else {
                let j = (y as usize * fw + x as usize) * 8;
                Some(reached[j..j + 8].try_into().unwrap())
            }
        };
        let (w, e, nn, s) = (nb(-1, 0), nb(1, 0), nb(0, -1), nb(0, 1));
        let (nw, ne, sw, se) = (nb(-1, -1), nb(1, -1), nb(-1, 1), nb(1, 1));
        let mut inc = [0u8; 8];
        for row in 0..8 {
            if let Some(w) = w {
                let m = ((w[row] >> 7) & 1)
                    | if row > 0 { (w[row - 1] >> 7) & 1 } else { 0 }
                    | if row < 7 { (w[row + 1] >> 7) & 1 } else { 0 };
                if m != 0 {
                    inc[row] |= 1;
                }
            }
            if let Some(e) = e {
                let m =
                    (e[row] & 1) | if row > 0 { e[row - 1] & 1 } else { 0 } | if row < 7 { e[row + 1] & 1 } else { 0 };
                if m != 0 {
                    inc[row] |= 0x80;
                }
            }
        }
        if let Some(nn) = nn {
            let m = nn[7];
            inc[0] |= m | (m << 1) | (m >> 1);
        }
        if let Some(s) = s {
            let m = s[0];
            inc[7] |= m | (m << 1) | (m >> 1);
        }
        if nw.is_some_and(|b| b[7] & 0x80 != 0) {
            inc[0] |= 1;
        }
        if ne.is_some_and(|b| b[7] & 1 != 0) {
            inc[0] |= 0x80;
        }
        if sw.is_some_and(|b| b[0] & 0x80 != 0) {
            inc[7] |= 1;
        }
        if se.is_some_and(|b| b[0] & 1 != 0) {
            inc[7] |= 0x80;
        }
        let r = &mut reached[i * 8..i * 8 + 8];
        let mut changed = false;
        for row in 0..8 {
            let add = inc[row] & c[row] & !r[row];
            if add != 0 {
                r[row] |= add;
                changed = true;
            }
        }
        // the flood inside a pixel only ever starts from a new cell
        if !changed {
            continue;
        }
        flood_inside(r, &c);
        push_around(px, py, &mut queued, &mut queue);
    }
    let mut state = vec![0u8; n];
    let mut partial = Vec::new();
    for i in 0..n {
        let r = &reached[i * 8..i * 8 + 8];
        let any = r.iter().fold(0, |a, &b| a | b);
        let all = r.iter().fold(0xff, |a, &b| a & b);
        if any == 0 {
            continue;
        }
        if all == 0xff {
            state[i] = 1;
            continue;
        }
        state[i] = 2;
        partial.push(i as i32);
    }
    let mut partial_bits = vec![0u8; partial.len() * 8];
    for (k, &i) in partial.iter().enumerate() {
        partial_bits[k * 8..k * 8 + 8].copy_from_slice(&reached[i as usize * 8..i as usize * 8 + 8]);
    }
    let sea = classes.iter().filter(|&&c| c == PIXEL_SEA).count();
    let land = classes.iter().filter(|&&c| c == PIXEL_LAND).count();
    let np = partial.len();
    GlobalBake { state, partial_index: partial, partial_bits, classes, stats: [land, sea, mixed, np] }
}

/// isValidMapPixel.
pub fn is_valid_map_pixel(px: i32, py: i32) -> bool {
    // BAY-OWN: IsValidMapPixel is the Bay's own grid
    px >= 0 && py >= 0 && px < MAP_W && py < MAP_H
}

/// BakedSouthFraction: the float parameter rounded first.
pub fn baked_south_fraction(frac_z: f64) -> f64 {
    f32r(1.0 - clamp01(f32r(frac_z)))
}

/// distanceBytes: octile distance bytes for the 8 x 8 cells of (px, py), row-major from the north-west, over a window
/// of pixels. `mask_bits` answers a pixel's 8 bytes, None off the map (neither sea nor a seed).
pub fn distance_bytes(px: i32, py: i32, mask_bits: impl Fn(i32, i32) -> Option<[u8; 8]>) -> [u8; 64] {
    let r = WINDOW_PIXELS;
    let side = (2 * r as usize + 1) * BAKE_SUB;
    let mut d = vec![0f64; side * side];
    for wy in 0..2 * r + 1 {
        for wx in 0..2 * r + 1 {
            let bits = mask_bits(px - r + wx, py - r + wy);
            for row in 0..8 {
                for c in 0..8 {
                    let k = (wy as usize * 8 + row) * side + wx as usize * 8 + c;
                    d[k] = match bits {
                        Some(b) if (b[row] >> c) & 1 == 0 => 0.0,
                        _ => f64::INFINITY,
                    };
                }
            }
        }
    }
    let s2 = std::f64::consts::SQRT_2;
    for y in 0..side {
        for x in 0..side {
            let k = y * side + x;
            let mut v = d[k];
            if v == 0.0 {
                continue;
            }
            if x > 0 && d[k - 1] + 1.0 < v {
                v = d[k - 1] + 1.0;
            }
            if y > 0 {
                if d[k - side] + 1.0 < v {
                    v = d[k - side] + 1.0;
                }
                if x > 0 && d[k - side - 1] + s2 < v {
                    v = d[k - side - 1] + s2;
                }
                if x < side - 1 && d[k - side + 1] + s2 < v {
                    v = d[k - side + 1] + s2;
                }
            }
            d[k] = v;
        }
    }
    for y in (0..side).rev() {
        for x in (0..side).rev() {
            let k = y * side + x;
            let mut v = d[k];
            if v == 0.0 {
                continue;
            }
            if x < side - 1 && d[k + 1] + 1.0 < v {
                v = d[k + 1] + 1.0;
            }
            if y < side - 1 {
                if d[k + side] + 1.0 < v {
                    v = d[k + side] + 1.0;
                }
                if x < side - 1 && d[k + side + 1] + s2 < v {
                    v = d[k + side + 1] + s2;
                }
                if x > 0 && d[k + side - 1] + s2 < v {
                    v = d[k + side - 1] + s2;
                }
            }
            d[k] = v;
        }
    }
    let mut out = [0u8; 64];
    let o = r as usize * BAKE_SUB;
    for row in 0..8 {
        for c in 0..8 {
            let v = d[(o + row) * side + o + c];
            out[row * 8 + c] = if v == 0.0 {
                0
            } else if v == f64::INFINITY {
                BAKE_DISTANCE_CAP
            } else {
                (BAKE_DISTANCE_CAP as f64).min(js_round(v * BAKE_CELL_METERS / BAKE_DISTANCE_SCALE_METERS)) as u8
            };
        }
    }
    out
}

fn clamp_cell(v: f64, hi: usize) -> usize {
    if v < 0.0 {
        0
    } else if v > hi as f64 {
        hi
    } else {
        v as usize
    }
}

#[derive(Clone, Copy)]
enum Plane {
    Dist,
    Edge,
}

/// DeepWatersBake: the global record and the woods, the per-pixel planes made on first ask and kept.
pub struct DeepWatersBake<'a, G: HeightSource> {
    woods: &'a G,
    global: GlobalBake,
    rect_at: Box<dyn Fn(i32, i32) -> Option<LocationRect> + 'a>,
    partial: HashMap<usize, [u8; 8]>,
    fine: RefCell<HashMap<usize, Vec<u8>>>,
    full: RefCell<HashMap<usize, [u8; 8]>>,
    dist: RefCell<HashMap<usize, [u8; 64]>>,
    edge: RefCell<HashMap<usize, [u8; 64]>>,
}

const WIDTH_CELLS: usize = MAP_W as usize * BAKE_SUB;
const HEIGHT_CELLS: usize = MAP_H as usize * BAKE_SUB;
const WIDTH_CELLS_FINE: usize = MAP_W as usize * BAKE_SUB_FINE;
const HEIGHT_CELLS_FINE: usize = MAP_H as usize * BAKE_SUB_FINE;

impl<'a, G: HeightSource> DeepWatersBake<'a, G> {
    pub fn new(woods: &'a G, global: GlobalBake, rect_at: Box<dyn Fn(i32, i32) -> Option<LocationRect> + 'a>) -> Self {
        let partial = global
            .partial_index
            .iter()
            .enumerate()
            .map(|(k, &i)| (i as usize, global.partial_bits[k * 8..k * 8 + 8].try_into().unwrap()))
            .collect();
        DeepWatersBake {
            woods,
            global,
            rect_at,
            partial,
            fine: RefCell::default(),
            full: RefCell::default(),
            dist: RefCell::default(),
            edge: RefCell::default(),
        }
    }

    pub fn global(&self) -> &GlobalBake {
        &self.global
    }

    fn index(px: i32, py: i32) -> usize {
        (py * MAP_W + px) as usize
    }

    /// The sea bits of a pixel, None off the map.
    pub fn sea_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        if !is_valid_map_pixel(px, py) {
            return None;
        }
        let i = Self::index(px, py);
        Some(match self.global.state[i] {
            1 => ALL8,
            2 => self.partial[&i],
            _ => NONE8,
        })
    }

    /// Runs `f` over a pixel's fine mask (512 bytes), building it on first ask.
    pub fn with_fine<R>(&self, px: i32, py: i32, f: impl FnOnce(&[u8]) -> R) -> R {
        let i = Self::index(px, py);
        // Off the map the JS's classes[i] is undefined and it samples, as a mixed pixel.
        match self.global.classes.get(i).copied() {
            Some(PIXEL_SEA) => return f(&[0xff; 512]),
            Some(PIXEL_LAND) => return f(&[0; 512]),
            _ => {}
        }
        if let Some(b) = self.fine.borrow().get(&i) {
            return f(b);
        }
        let b = fine_mask_bits(&WaterSampler::new(self.woods, px, py, (self.rect_at)(px, py).as_ref()));
        let r = f(&b);
        self.fine.borrow_mut().insert(i, b);
        r
    }

    /// The fine mask of a pixel, a copy.
    pub fn fine_bits(&self, px: i32, py: i32) -> Vec<u8> {
        self.with_fine(px, py, |f| f.to_vec())
    }

    /// The all-fine-water bits of a pixel, None off the map.
    pub fn full_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        if !is_valid_map_pixel(px, py) {
            return None;
        }
        let i = Self::index(px, py);
        if let Some(b) = self.full.borrow().get(&i) {
            return Some(*b);
        }
        let b = match self.global.classes[i] {
            PIXEL_SEA => ALL8,
            PIXEL_LAND => NONE8,
            _ => self.with_fine(px, py, full_water_bits),
        };
        self.full.borrow_mut().insert(i, b);
        Some(b)
    }

    fn plane(&self, plane: Plane, px: i32, py: i32) -> [u8; 64] {
        let cache = match plane {
            Plane::Dist => &self.dist,
            Plane::Edge => &self.edge,
        };
        let i = Self::index(px, py);
        if let Some(b) = cache.borrow().get(&i) {
            return *b;
        }
        let b = match plane {
            Plane::Dist => distance_bytes(px, py, |x, y| self.sea_bits(x, y)),
            Plane::Edge => distance_bytes(px, py, |x, y| self.full_bits(x, y)),
        };
        cache.borrow_mut().insert(i, b);
        b
    }

    /// The distance plane's 64 bytes of a pixel.
    pub fn dist_bytes(&self, px: i32, py: i32) -> [u8; 64] {
        self.plane(Plane::Dist, px, py)
    }
    /// The edge plane's 64 bytes of a pixel.
    pub fn edge_bytes(&self, px: i32, py: i32) -> [u8; 64] {
        self.plane(Plane::Edge, px, py)
    }

    /// Forget the per-pixel planes of pixels farther than `radius` (Chebyshev) from (px, py).
    pub fn evict_outside(&self, px: i32, py: i32, radius: i32) {
        let far = |i: &usize| {
            let (x, y) = ((*i as i32) % MAP_W, (*i as i32) / MAP_W);
            (x - px).abs().max((y - py).abs()) > radius
        };
        self.fine.borrow_mut().retain(|i, _| !far(i));
        self.full.borrow_mut().retain(|i, _| !far(i));
        self.dist.borrow_mut().retain(|i, _| !far(i));
        self.edge.borrow_mut().retain(|i, _| !far(i));
    }

    fn byte(&self, plane: Plane, x: usize, y: usize) -> u8 {
        self.plane(plane, (x >> 3) as i32, (y >> 3) as i32)[(y & 7) * 8 + (x & 7)]
    }

    fn cells(px: i32, py: i32, frac_x: f64, frac_z: f64, sub: f64) -> (f64, f64) {
        let num = f32r(f32r(f32r(px as f64 * sub) + f32r(clamp01(f32r(frac_x)) * sub)) - 0.5);
        let num2 = f32r(f32r(f32r(py as f64 * sub) + f32r(baked_south_fraction(frac_z) * sub)) - 0.5);
        (num, num2)
    }

    /// BilinearSampleMeters, float by float.
    fn bilinear(&self, plane: Plane, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        let (num, num2) = Self::cells(px, py, frac_x, frac_z, BAKE_SUB as f64);
        let num3 = clamp_cell(num.floor(), WIDTH_CELLS - 1);
        let num4 = clamp_cell(num2.floor(), HEIGHT_CELLS - 1);
        let num5 = (num3 + 1).min(WIDTH_CELLS - 1);
        let num6 = (num4 + 1).min(HEIGHT_CELLS - 1);
        let num7 = clamp01(f32r(num - num3 as f64));
        let num8 = clamp01(f32r(num2 - num4 as f64));
        let s = BAKE_DISTANCE_SCALE_METERS;
        let num9 = f32r(self.byte(plane, num3, num4) as f64 * s);
        let num10 = f32r(self.byte(plane, num5, num4) as f64 * s);
        let num11 = f32r(self.byte(plane, num3, num6) as f64 * s);
        let num12 = f32r(self.byte(plane, num5, num6) as f64 * s);
        let num13 = f32r(num9 + f32r(f32r(num10 - num9) * num7));
        let num14 = f32r(num11 + f32r(f32r(num12 - num11) * num7));
        f32r(num13 + f32r(f32r(num14 - num13) * num8))
    }

    /// SampleDistanceMeters.
    pub fn sample_distance_meters(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        self.bilinear(Plane::Dist, px, py, frac_x, frac_z)
    }
    /// SampleEdgeDistanceMeters; SampleLocalEdgeDistanceMeters reads the same plane.
    pub fn sample_edge_distance_meters(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        self.bilinear(Plane::Edge, px, py, frac_x, frac_z)
    }

    /// IsWaterAt: GetNearestCell's water-mask bit.
    pub fn is_water_at(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> bool {
        let (num, num2) = Self::cells(px, py, frac_x, frac_z, BAKE_SUB as f64);
        let x = clamp_cell(round_to_int(num), WIDTH_CELLS - 1);
        let y = clamp_cell(round_to_int(num2), HEIGHT_CELLS - 1);
        self.sea_bits((x >> 3) as i32, (y >> 3) as i32).is_some_and(|b| (b[y & 7] >> (x & 7)) & 1 == 1)
    }

    /// IsCarvedWater: the fine mask's nearest cell.
    pub fn is_carved_water(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> bool {
        let (num, num2) = Self::cells(px, py, frac_x, frac_z, BAKE_SUB_FINE as f64);
        let fx = clamp_cell(round_to_int(num), WIDTH_CELLS_FINE - 1);
        let fy = clamp_cell(round_to_int(num2), HEIGHT_CELLS_FINE - 1);
        let (r, c) = (fy & 63, fx & 63);
        self.with_fine((fx >> 6) as i32, (fy >> 6) as i32, |f| (f[r * 8 + (c >> 3)] >> (c & 7)) & 1 == 1)
    }

    /// MapPixelHasFineWaterCells.
    pub fn map_pixel_has_fine_water_cells(&self, px: i32, py: i32) -> bool {
        is_valid_map_pixel(px, py) && self.with_fine(px, py, |f| f.iter().any(|&b| b != 0))
    }

    /// MapPixelHasWaterCells.
    pub fn map_pixel_has_water_cells(&self, px: i32, py: i32) -> bool {
        self.sea_bits(px, py).is_some_and(|b| b.iter().any(|&r| r != 0))
    }

    /// MapPixelHasLandCells.
    pub fn map_pixel_has_land_cells(&self, px: i32, py: i32) -> bool {
        self.sea_bits(px, py).is_some_and(|b| b.iter().any(|&r| r != 0xff))
    }

    /// MapPixelOrCardinalNeighborHasWaterCells.
    pub fn map_pixel_or_cardinal_neighbor_has_water_cells(&self, px: i32, py: i32) -> bool {
        [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .any(|&(dx, dy)| self.map_pixel_has_water_cells(px + dx, py + dy))
    }
}
