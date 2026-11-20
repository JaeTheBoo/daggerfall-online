//! Port of src/world/tamriel/tamrielWaters.js: the rivers and lakes past the Bay (Cyrodiil), compiled once a trace and
//! a fit, and the law the other systems ask of them: the carve (the landforms' shaper hook), the paint (the tile
//! classifier's water corners), and the queries (a point's water, the nearest river, a run's crossings, the rivers'
//! pixels and rasters, what reaches a box).
//!
//! The JS keeps the compiled law in module state keyed by the live trace and fit; here the caller holds a [`Waters`]
//! made from the fit and the continent's bake ([`Continent`]: the ground with no Bay in it, groundWoods over an empty
//! WOODS.WLD). With no trace the JS has no law; the caller simply makes none.

// `!(x > k)` and the open range tests keep the JS's NaN answers.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

/// A grid cell's river segments and lakes.
type CellIds<'a> = (Option<&'a [(usize, usize)]>, Option<&'a [usize]>);

use std::collections::HashMap;

use crate::continent::{bay_edge_distance, round_u8, tamriel_large_map, Continent, BLEND_PX, SEAM_PX, SHORE_BYTE};
use crate::sampler::{
    perlin_noise, Kernel, BASE_HEIGHT_SCALE, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, NOISE_MAP_SCALE,
    SCALED_BEACH_ELEVATION, SCALED_OCEAN_ELEVATION,
};
use crate::tamriel_land::Fit;
use crate::HeightSource;

/// Metres a Bay pixel; metres a kernel unit.
const PIXEL_M: f64 = 819.2;
const UNIT_M: f64 = 1.25;
/// The Bay's own map height (WOODS.WLD's MAP_HEIGHT).
// BAY-OWN: the sample frame's y runs from the Bay's own map height
const MAP_HEIGHT: f64 = 500.0;

/// src/world/landforms.js LANDFORM_KNEE (SCALED_BEACH_ELEVATION + terrainTiles.js BEACH_JITTER) and LANDFORM_FLOOR.
const LANDFORM_KNEE: f64 = SCALED_BEACH_ELEVATION + 1.5;
pub const LANDFORM_FLOOR: f64 = LANDFORM_KNEE + 0.5;
/// landforms.js LANDFORM_DIALS.relief, LOW_TOP and CONTINENT_LIFT.
const RELIEF_FROM: f64 = 200.0;
const RELIEF_FULL: f64 = 900.0;
const RELIEF_GAIN: f64 = 0.9;
const LOW_TOP: f64 = 127.0 * BASE_HEIGHT_SCALE;
const CONTINENT_GAIN: f64 = 0.56;
const CONTINENT_TOP: f64 = 180.0 * BASE_HEIGHT_SCALE;

/// src/world/road/roadNetwork.js DIR: the roads' compass.
pub mod dir {
    pub const N: u8 = 128;
    pub const NE: u8 = 64;
    pub const E: u8 = 32;
    pub const SE: u8 = 16;
    pub const S: u8 = 8;
    pub const SW: u8 = 4;
    pub const W: u8 = 2;
    pub const NW: u8 = 1;
}

/// terrainTiles.js WATER: the tile classifier's water.
pub const WATER_TILE: u8 = 0;

/// A lake: its centre (picture units), half-axes (picture units) and long axis (a unit vector).
pub struct LakeSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub at: (f64, f64),
    pub r: (f64, f64),
    pub axis: (f64, f64),
}

/// A river, in the order they are laid (a tributary after its river): `from` a lake's outflow or a spring, `into`
/// "water" (the trace's) or a river's key, `width` metres at source and mouth, `pts` picture units source to mouth.
pub struct RiverSpec {
    pub key: &'static str,
    pub name: Option<&'static str>,
    pub from: Option<&'static str>,
    pub into: &'static str,
    pub width: (f64, f64),
    pub pts: &'static [(f64, f64)],
}

/// WATER_DIALS (metres).
mod dials {
    pub const INCISE: f64 = 2.5;
    pub const PER_WIDTH: f64 = 0.06;
    pub const VALLEY: f64 = 9.0;
    pub const VALLEY_MIN: f64 = 220.0;
    pub const VALLEY_MAX: f64 = 1500.0;
    pub const SWING: f64 = 3.5;
    pub const SWING_MAX: f64 = 600.0;
    pub const BEND_MAX: f64 = 900.0;
    pub const WAVE: f64 = 13.0;
    pub const WAVE_MIN: f64 = 380.0;
    pub const STEP: f64 = 1.0;
    pub const STEP_MIN: f64 = 30.0;
    pub const STEP_MAX: f64 = 120.0;
    pub const LAKE_INCISE: f64 = 2.0;
    pub const SHORE: f64 = 260.0;
    pub const PER_RADIUS: f64 = 0.12;
    pub const RING: usize = 72;
    pub const WANDER: f64 = 0.13;
    pub const SURVEY: f64 = 90.0;
    pub const JOIN_RUN: f64 = 1500.0;
    pub const MOUTH_REACH: f64 = 8.0;
}

/// waterAt's names reach (picture units).
const NAME_REACH: f64 = 9.0;
/// The segments an index entry stands for.
const RUN: usize = 8;

include!("tamriel_waters_data.rs");

fn smooth01(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}

fn signed(x: f64, y: f64) -> f64 {
    2.0 * perlin_noise(x, y) - 1.0
}

/// landforms.js reliefLift.
pub fn relief_lift(low: f64) -> f64 {
    let e = low.min(LOW_TOP) - LANDFORM_KNEE;
    if !(e > RELIEF_FROM) {
        return 0.0;
    }
    RELIEF_GAIN * e * smooth01((e - RELIEF_FROM) / (RELIEF_FULL - RELIEF_FROM))
}

/// landforms.js continentLift.
pub fn continent_lift(low: f64) -> f64 {
    let e = (if low < CONTINENT_TOP { low } else { CONTINENT_TOP }) - LOW_TOP;
    if e > 0.0 {
        CONTINENT_GAIN * e
    } else {
        0.0
    }
}

/// landforms.js cosPi: cos(pi * t), |t| <= 1, by its own series (no engine cosine).
pub fn cos_pi(t: f64) -> f64 {
    let mut a = t.abs();
    let mut sign = 1.0;
    if a > 0.5 {
        a = 1.0 - a;
        sign = -1.0;
    }
    let x = std::f64::consts::PI * a;
    let x2 = x * x;
    let mut p = 1.0;
    let mut k = 20.0;
    while k >= 2.0 {
        p = 1.0 - (x2 * p) / (k * (k - 1.0));
        k -= 2.0;
    }
    sign * p
}

/// landforms.js sinPi.
pub fn sin_pi(t: f64) -> f64 {
    let mut a = t.abs();
    if a > 0.5 {
        a = 1.0 - a;
    }
    let x = std::f64::consts::PI * a;
    let x2 = x * x;
    let mut p = 1.0;
    let mut k = 21.0;
    while k >= 3.0 {
        p = 1.0 - (x2 * p) / (k * (k - 1.0));
        k -= 2.0;
    }
    if t < 0.0 {
        -x * p
    } else {
        x * p
    }
}

/// groundWoods over a WOODS.WLD that is all zeros: the continent's ground with no Bay in it.
pub struct ContinentGround<'a>(pub &'a Continent);

impl ContinentGround<'_> {
    pub fn height_map_value(&self, x: i32, y: i32) -> u8 {
        let d = bay_edge_distance(x, y);
        if d <= SEAM_PX {
            return 0;
        }
        let t = ((d - SEAM_PX) as f64 / BLEND_PX as f64).min(1.0);
        let own = self.0.height_byte(x, y);
        let b = round_u8(own as f64 * t);
        if own > 0 {
            b.max(SHORE_BYTE)
        } else {
            b
        }
    }

    pub fn large_map_data(&self, x: i32, y: i32) -> [[u8; 5]; 5] {
        let d = bay_edge_distance(x, y);
        if d <= SEAM_PX {
            return [[0; 5]; 5];
        }
        let own = tamriel_large_map(self.0, x, y);
        if d >= SEAM_PX + BLEND_PX {
            return own;
        }
        let t = (d - SEAM_PX) as f64 / BLEND_PX as f64;
        own.map(|row| row.map(|v| round_u8(v as f64 * t)))
    }
}

impl HeightSource for ContinentGround<'_> {
    fn small_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        crate::continent::small_window_of(|x, y| self.height_map_value(x, y), x, y, dim)
    }

    fn large_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        crate::continent::large_window_of(|x, y| self.large_map_data(x, y), x, y, dim)
    }

    fn height(&self, x: i32, y: i32) -> u8 {
        self.height_map_value(x, y)
    }
}

/// A compiled lake (Bay pixels): its ring as x, y pairs, its level (kernel units), its shore's run and box.
pub struct Lake {
    pub key: &'static str,
    pub name: &'static str,
    pub at: (f64, f64),
    pub ring: Vec<f64>,
    pub level: f64,
    pub shore: f64,
    pub bbox: [f64; 4],
}

/// A compiled river: its dense line as x, y pairs (Bay pixels), its width (metres) and surface (kernel units) at each,
/// kept as the JS's Float32Arrays keep them.
pub struct River {
    pub key: &'static str,
    pub name: Option<&'static str>,
    pub into: &'static str,
    pub from: Option<&'static str>,
    pub pts: Vec<f64>,
    pub width: Vec<f32>,
    pub level: Vec<f32>,
    pub n: usize,
}

/// A Bay pixel a channel crosses: its river, its flow's compass, the widest of it there and its surface.
#[derive(Clone, Copy, Debug)]
pub struct PixelRiver {
    pub ri: usize,
    pub dir: u8,
    pub width: f64,
    pub level: f64,
}

/// The kind of water a point stands in.
#[derive(Clone, Debug, PartialEq)]
pub enum WaterKind {
    River,
    Lake,
    Sea,
}

/// waterAt's answer: `level` metres in the terrain's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct WaterHit {
    pub kind: WaterKind,
    pub key: Option<&'static str>,
    pub name: Option<&'static str>,
    pub level: f64,
}

/// riverAt's answer (metres).
#[derive(Clone, Debug, PartialEq)]
pub struct RiverNear {
    pub key: &'static str,
    pub name: Option<&'static str>,
    pub distance: f64,
    pub half: f64,
    pub valley: f64,
    pub level: f64,
}

/// riverCrossings' answer: `t` along the run, `width` metres, `level` metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Crossing {
    pub key: &'static str,
    pub name: Option<&'static str>,
    pub at: (f64, f64),
    pub t: f64,
    pub width: f64,
    pub level: f64,
}

/// riverPixel's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct RiverPixel {
    pub key: &'static str,
    pub name: Option<&'static str>,
    pub dir: u8,
    pub width: f64,
    pub level: f64,
}

struct NearOn {
    at: (f64, f64),
    level: f64,
}

struct Near<'r> {
    river: &'r River,
    d: f64,
    w: f64,
    level: f64,
}

fn valley_of(w: f64) -> f64 {
    dials::VALLEY_MAX.min(dials::VALLEY_MIN.max(dials::VALLEY * w))
}

fn reach_of(w: f64) -> f64 {
    w / 2.0 + valley_of(w)
}

const TAN_22: f64 = std::f64::consts::SQRT_2 - 1.0;

fn compass_of(dx: f64, dy: f64) -> u8 {
    let (ax, ay) = (dx.abs(), dy.abs());
    if ay <= TAN_22 * ax {
        return if dx >= 0.0 { dir::E } else { dir::W };
    }
    if ax <= TAN_22 * ay {
        return if dy < 0.0 { dir::N } else { dir::S };
    }
    match (dy < 0.0, dx > 0.0) {
        (true, true) => dir::NE,
        (true, false) => dir::NW,
        (false, true) => dir::SE,
        (false, false) => dir::SW,
    }
}

/// Catmull-Rom through `pts`, a point every `step` near enough.
fn spline(pts: &[(f64, f64)], step: f64) -> Vec<(f64, f64)> {
    let last = pts.len() as i64 - 1;
    let p = |i: i64| pts[i.clamp(0, last) as usize];
    let mut out = Vec::new();
    for i in 0..last {
        let ((x0, y0), (x1, y1), (x2, y2), (x3, y3)) = (p(i - 1), p(i), p(i + 1), p(i + 2));
        let n = 1f64.max((((x2 - x1) * (x2 - x1) + (y2 - y1) * (y2 - y1)).sqrt() / step).ceil()) as usize;
        for s in 0..n {
            let t = s as f64 / n as f64;
            let t2 = t * t;
            let t3 = t2 * t;
            out.push((
                0.5 * (2.0 * x1
                    + (-x0 + x2) * t
                    + (2.0 * x0 - 5.0 * x1 + 4.0 * x2 - x3) * t2
                    + (-x0 + 3.0 * x1 - 3.0 * x2 + x3) * t3),
                0.5 * (2.0 * y1
                    + (-y0 + y2) * t
                    + (2.0 * y0 - 5.0 * y1 + 4.0 * y2 - y3) * t2
                    + (-y0 + 3.0 * y1 - 3.0 * y2 + y3) * t3),
            ));
        }
    }
    out.push(pts[last as usize]);
    out
}

fn nearest_on(r: &River, x: f64, y: f64) -> NearOn {
    let mut best = f64::INFINITY;
    let (mut at, mut seg, mut frac) = ((r.pts[0], r.pts[1]), 0, 0.0);
    for i in 0..=r.n - 2 {
        let (ax, ay) = (r.pts[2 * i], r.pts[2 * i + 1]);
        let (vx, vy) = (r.pts[2 * i + 2] - ax, r.pts[2 * i + 3] - ay);
        let l2 = vx * vx + vy * vy;
        let t = if l2 > 0.0 { ((x - ax) * vx + (y - ay) * vy) / l2 } else { 0.0 }.clamp(0.0, 1.0);
        let (qx, qy) = (ax + vx * t - x, ay + vy * t - y);
        let d2 = qx * qx + qy * qy;
        if d2 < best {
            best = d2;
            at = (ax + vx * t, ay + vy * t);
            seg = i;
            frac = t;
        }
    }
    let (l0, l1) = (r.level[seg] as f64, r.level[seg + 1] as f64);
    NearOn { at, level: l0 + (l1 - l0) * frac }
}

/// How far (x, y) stands from a lake's shore, Bay pixels; negative inside its ring.
fn lake_distance(l: &Lake, x: f64, y: f64) -> f64 {
    let r = &l.ring;
    let n = r.len() / 2;
    let mut inside = false;
    let mut best = f64::INFINITY;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi, xj, yj) = (r[2 * i], r[2 * i + 1], r[2 * j], r[2 * j + 1]);
        if (yi > y) != (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi {
            inside = !inside;
        }
        let (vx, vy) = (xi - xj, yi - yj);
        let l2 = vx * vx + vy * vy;
        let t = if l2 > 0.0 { ((x - xj) * vx + (y - yj) * vy) / l2 } else { 0.0 }.clamp(0.0, 1.0);
        let (qx, qy) = (xj + vx * t - x, yj + vy * t - y);
        best = best.min(qx * qx + qy * qy);
        j = i;
    }
    if inside {
        -best.sqrt()
    } else {
        best.sqrt()
    }
}

/// The whole compiled law at one fit over one continent.
pub struct Waters<'a> {
    pub ground: ContinentGround<'a>,
    pub fit: Fit,
    pub rivers: Vec<River>,
    pub lakes: Vec<Lake>,
    /// Every Bay pixel a run of segments reaches: (river, first segment) per run, in the order laid.
    pub index: HashMap<(i32, i32), Vec<(usize, usize)>>,
    pub lake_index: HashMap<(i32, i32), Vec<usize>>,
    pub pixels: HashMap<(i32, i32), PixelRiver>,
}

/// The carve over one pixel past the Bay: the segments sorted into an 8 x 8 grid of cells.
pub struct Shaper<'w, 'a> {
    law: &'w Waters<'a>,
    px: i32,
    py: i32,
    span: f64,
    cells: Vec<Option<Vec<(usize, usize)>>>,
    lids: Option<&'w [usize]>,
}

impl Shaper<'_, '_> {
    /// The ground at world sample (gx, gy): `base` the land without the landforms, `hh` the landforms (kernel units).
    pub fn carve(&self, gx: f64, gy: f64, base: f64, hh: f64) -> f64 {
        const C: i32 = 8;
        let x = gx / self.span;
        let y = MAP_HEIGHT + 1.0 - gy / self.span;
        let ci = (((x - self.px as f64) * C as f64).floor() as i32).clamp(0, C - 1);
        let cj = (((y - self.py as f64) * C as f64).floor() as i32).clamp(0, C - 1);
        let ids = self.cells[(cj * C + ci) as usize].as_deref().filter(|v| !v.is_empty());
        self.law.carve_at(ids, self.lids, x, y, base, hh)
    }
}

impl<'a> Waters<'a> {
    /// compile: the lakes, the rivers (the meanders, the surface, the tributaries' joins), the index and the pixels.
    pub fn compile(fit: Fit, continent: &'a Continent) -> Waters<'a> {
        let ground = ContinentGround(continent);
        let mut terms: HashMap<(i32, i32), Kernel> = HashMap::new();
        let ppu = fit.ppu;
        let mut lakes = Vec::new();
        for spec in LAKES {
            let (cx, cy) = fit.picture_to_bay(spec.at.0, spec.at.1);
            let (ra, rb) = (spec.r.0 * ppu, spec.r.1 * ppu);
            let (ax, ay) = spec.axis;
            let n = dials::RING;
            let mut ring = vec![0.0; 2 * n];
            let mut level = f64::INFINITY;
            for i in 0..n {
                let t = (2 * i) as f64 / n as f64 - 1.0;
                let (c, s) = (cos_pi(t), sin_pi(t));
                let w = 1.0
                    + dials::WANDER
                        * (0.6 * signed(c * 1.7 + 11.3, s * 1.7 + 4.1) + 0.4 * signed(c * 4.1 + 7.9, s * 4.1 + 2.3));
                let (u, v) = (ra * c * w, rb * s * w);
                let (x, y) = (cx + u * ax - v * ay, cy + u * ay + v * ax);
                ring[2 * i] = x;
                ring[2 * i + 1] = y;
                let g = macro_at(&ground, &mut terms, x, y);
                if g < level {
                    level = g;
                }
            }
            let level = (LANDFORM_FLOOR + 1.0).max(level - dials::LAKE_INCISE / UNIT_M);
            let mut bbox = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
            for i in 0..n {
                bbox[0] = bbox[0].min(ring[2 * i]);
                bbox[2] = bbox[2].max(ring[2 * i]);
                bbox[1] = bbox[1].min(ring[2 * i + 1]);
                bbox[3] = bbox[3].max(ring[2 * i + 1]);
            }
            let shore = (dials::SHORE + dials::PER_RADIUS * ((ra + rb) / 2.0) * PIXEL_M) / PIXEL_M;
            lakes.push(Lake { key: spec.key, name: spec.name, at: (cx, cy), ring, level, shore, bbox });
        }
        let mut rivers: Vec<River> = Vec::new();
        for spec in CARVED_RIVERS {
            let mut ctl: Vec<(f64, f64)> = spec.pts.iter().map(|&(px, py)| fit.picture_to_bay(px, py)).collect();
            let (w0, w1) = spec.width;
            let step_px = dials::STEP_MAX.min(dials::STEP_MIN.max((dials::STEP * (w0 + w1)) / 2.0)) / PIXEL_M;
            let main = if spec.into != "water" { rivers.iter().position(|r| r.key == spec.into) } else { None };
            let last = ctl.len() - 1;
            if let Some(m) = main {
                ctl[last] = nearest_on(&rivers[m], ctl[last].0, ctl[last].1).at;
            } else {
                let ((lx, ly), (qx, qy)) = (ctl[last], ctl[last - 1]);
                let dl = ((lx - qx) * (lx - qx) + (ly - qy) * (ly - qy)).sqrt();
                let dl = if dl == 0.0 { 1.0 } else { dl };
                let (ux, uy) = ((lx - qx) / dl, (ly - qy) / dl);
                let mut t = 0.0;
                while t <= dials::MOUTH_REACH {
                    let (bx, by) = ((lx + ux * t).floor() as i32, (ly + uy * t).floor() as i32);
                    if ground.height_map_value(bx, by) == 0 {
                        if t > 0.0 {
                            ctl.push((lx + ux * (t + 0.5), ly + uy * (t + 0.5)));
                        }
                        break;
                    }
                    t += 0.25;
                }
            }
            let base = spline(&ctl, step_px);
            let n = base.len();
            let mut len = vec![0.0; n];
            for i in 1..n {
                let (dx, dy) = (base[i].0 - base[i - 1].0, base[i].1 - base[i - 1].1);
                len[i] = len[i - 1] + (dx * dx + dy * dy).sqrt();
            }
            let total = if len[n - 1] == 0.0 { 1.0 } else { len[n - 1] };
            let mut pts = vec![0.0; 2 * n];
            let mut width = vec![0f32; n];
            let mut level = vec![0f32; n];
            let rl = rivers.len() as f64;
            for i in 0..n {
                let f = len[i] / total;
                let w = w0 + (w1 - w0) * f.sqrt();
                let wave = dials::WAVE_MIN.max(dials::WAVE * w) / PIXEL_M;
                let swing = dials::SWING_MAX.min(dials::SWING * w) / PIXEL_M;
                let ends = smooth01(len[i] / wave) * smooth01((total - len[i]) / wave);
                let (a, b) = (base[i.saturating_sub(1)], base[(i + 1).min(n - 1)]);
                let (mut tx, mut ty) = (b.0 - a.0, b.1 - a.1);
                let tl = (tx * tx + ty * ty).sqrt();
                let tl = if tl == 0.0 { 1.0 } else { tl };
                tx /= tl;
                ty /= tl;
                let bend = (dials::BEND_MAX / PIXEL_M).min(2.0 * swing);
                let bw = wave * 3.0;
                let bend_ends = smooth01(len[i] / bw) * smooth01((total - len[i]) / bw);
                let m = swing
                    * ends
                    * (0.75 * signed(len[i] / wave + rl * 7.31, 3.7)
                        + 0.25 * signed(len[i] / (wave * 0.37) + 1.9, rl * 2.17 + 8.3))
                    + bend * bend_ends * signed(len[i] / bw + rl * 3.19, 41.3);
                pts[2 * i] = base[i].0 - ty * m;
                pts[2 * i + 1] = base[i].1 + tx * m;
                width[i] = w as f32;
            }
            let from = spec.from.and_then(|k| lakes.iter().find(|l| l.key == k));
            let every = 1i64.max(js_round(dials::SURVEY / (step_px * PIXEL_M)) as i64);
            let mut z = from.map_or(f64::INFINITY, |l| l.level);
            let mut last = 0usize;
            let ni = n as i64;
            let mut i: i64 = 0;
            while i < ni {
                let iu = i as usize;
                let g = macro_at(&ground, &mut terms, pts[2 * iu], pts[2 * iu + 1])
                    - (dials::INCISE + dials::PER_WIDTH * width[iu] as f64) / UNIT_M;
                if g < z {
                    z = g;
                }
                level[iu] = (if z > LANDFORM_FLOOR { z } else { LANDFORM_FLOOR }) as f32;
                for j in last + 1..iu {
                    let (ll, li) = (level[last] as f64, level[iu] as f64);
                    level[j] = (ll + (li - ll) * ((j - last) as f64 / (iu - last) as f64)) as f32;
                }
                last = iu;
                if i < ni - 1 && i + every > ni - 1 {
                    i = ni - 1 - every;
                }
                i += every;
            }
            if let Some(m) = main {
                let j = nearest_on(&rivers[m], pts[2 * n - 2], pts[2 * n - 1]).level;
                let run = dials::JOIN_RUN / PIXEL_M;
                for i in 0..n {
                    let mut v = level[i] as f64;
                    if v < j {
                        level[i] = j as f32;
                        v = level[i] as f64;
                    }
                    level[i] = (j + (v - j) * smooth01((total - len[i]) / run)) as f32;
                }
            }
            rivers.push(River {
                key: spec.key,
                name: spec.name,
                into: spec.into,
                from: spec.from,
                pts,
                width,
                level,
                n,
            });
        }
        fn add<T: PartialEq + Copy>(map: &mut HashMap<(i32, i32), Vec<T>>, x0: f64, y0: f64, x1: f64, y1: f64, id: T) {
            for y in y0.floor() as i32..=y1.floor() as i32 {
                for x in x0.floor() as i32..=x1.floor() as i32 {
                    let a = map.entry((x, y)).or_default();
                    if a.last() != Some(&id) {
                        a.push(id);
                    }
                }
            }
        }
        let mut index = HashMap::new();
        let mut lake_index = HashMap::new();
        for (ri, r) in rivers.iter().enumerate() {
            let mut i0 = 0;
            while i0 < r.n - 1 {
                let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
                let mut w = 0f64;
                for i in i0..=(r.n - 1).min(i0 + RUN) {
                    let (x, y) = (r.pts[2 * i], r.pts[2 * i + 1]);
                    b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
                    w = w.max(r.width[i] as f64);
                }
                let reach = reach_of(w) / PIXEL_M;
                add(&mut index, b[0] - reach, b[1] - reach, b[2] + reach, b[3] + reach, (ri, i0));
                i0 += RUN;
            }
        }
        for (li, l) in lakes.iter().enumerate() {
            let b = l.bbox;
            add(&mut lake_index, b[0] - l.shore, b[1] - l.shore, b[2] + l.shore, b[3] + l.shore, li);
        }
        let mut pixels: HashMap<(i32, i32), PixelRiver> = HashMap::new();
        for (ri, r) in rivers.iter().enumerate() {
            for i in 0..r.n {
                let (x, y) = (r.pts[2 * i], r.pts[2 * i + 1]);
                let k = (x.floor() as i32, y.floor() as i32);
                let (a, b) = (i.saturating_sub(1), (i + 1).min(r.n - 1));
                let d = compass_of(r.pts[2 * b] - r.pts[2 * a], r.pts[2 * b + 1] - r.pts[2 * a + 1]);
                let (wi, lv) = (r.width[i] as f64, r.level[i] as f64);
                if let Some(had) = pixels.get_mut(&k) {
                    if had.width >= wi {
                        if had.ri == ri && lv < had.level {
                            had.level = lv;
                        }
                        continue;
                    }
                }
                let level = match pixels.get(&k) {
                    Some(had) if had.ri == ri => had.level.min(lv),
                    _ => lv,
                };
                pixels.insert(k, PixelRiver { ri, dir: d, width: wi, level });
            }
        }
        Waters { ground, fit, rivers, lakes, index, lake_index, pixels }
    }

    fn nearest_river(&self, ids: &[(usize, usize)], x: f64, y: f64) -> Option<Near<'_>> {
        let mut best = None;
        let mut bd = f64::INFINITY;
        for &(ri, i0) in ids {
            let r = &self.rivers[ri];
            let i1 = (r.n - 2).min(i0 + RUN - 1);
            for i in i0..=i1 {
                let (ax, ay) = (r.pts[2 * i], r.pts[2 * i + 1]);
                let (vx, vy) = (r.pts[2 * i + 2] - ax, r.pts[2 * i + 3] - ay);
                let l2 = vx * vx + vy * vy;
                let t = if l2 > 0.0 { ((x - ax) * vx + (y - ay) * vy) / l2 } else { 0.0 }.clamp(0.0, 1.0);
                let (qx, qy) = (ax + vx * t - x, ay + vy * t - y);
                let d = (qx * qx + qy * qy).sqrt() * PIXEL_M;
                let (w0, w1) = (r.width[i] as f64, r.width[i + 1] as f64);
                let w = w0 + (w1 - w0) * t;
                if d > reach_of(w) {
                    continue;
                }
                // the nearest by its own channel's edge, so a narrow stream beside a broad river is not taken for it
                let e = d - w / 2.0;
                if e < bd {
                    bd = e;
                    let (l0, l1) = (r.level[i] as f64, r.level[i + 1] as f64);
                    best = Some(Near { river: r, d, w, level: l0 + (l1 - l0) * t });
                }
            }
        }
        best
    }

    fn carve_at(
        &self,
        rids: Option<&[(usize, usize)]>,
        lids: Option<&[usize]>,
        x: f64,
        y: f64,
        base: f64,
        hh: f64,
    ) -> f64 {
        let mut g = base + hh;
        if let Some(r) = rids.and_then(|ids| self.nearest_river(ids, x, y)) {
            let half = r.w / 2.0;
            let valley = valley_of(r.w);
            let e = r.d - half;
            let landk = base + hh * smooth01(e / (0.8 * valley));
            let z = r.level;
            let out = if landk > z {
                z + (landk - z) * smooth01(e / valley)
            } else if e < 0.0 {
                z
            } else {
                landk
            };
            if out < g {
                g = out;
            }
        }
        for &li in lids.unwrap_or(&[]) {
            let l = &self.lakes[li];
            let sd = lake_distance(l, x, y);
            let inside = sd < 0.0;
            let e = if inside { 0.0 } else { sd };
            if !inside && e > l.shore {
                continue;
            }
            let landk = base + hh * smooth01(e / (0.8 * l.shore));
            let out = if inside {
                l.level
            } else if landk > l.level {
                l.level + (landk - l.level) * smooth01(e / l.shore)
            } else {
                landk
            };
            if out < g {
                g = out;
            }
        }
        g
    }

    fn ids(&self, x: f64, y: f64) -> CellIds<'_> {
        let k = (x.floor() as i32, y.floor() as i32);
        (self.index.get(&k).map(|v| v.as_slice()), self.lake_index.get(&k).map(|v| v.as_slice()))
    }

    /// tamrielWatersShaper: the carve for pixel (px, py) past the Bay's seam (`span` its samples less one), or None
    /// where no river or lake reaches it.
    pub fn shaper(&self, px: i32, py: i32, span: f64) -> Option<Shaper<'_, 'a>> {
        let rids = self.index.get(&(px, py));
        let lids = self.lake_index.get(&(px, py)).map(|v| v.as_slice());
        if rids.is_none() && lids.is_none() {
            return None;
        }
        const C: usize = 8;
        let cell = 1.0 / C as f64;
        let mut cells = Vec::with_capacity(C * C);
        for j in 0..C {
            for i in 0..C {
                let cx = px as f64 + (i as f64 + 0.5) * cell;
                let cy = py as f64 + (j as f64 + 0.5) * cell;
                let rad = cell * std::f64::consts::FRAC_1_SQRT_2;
                cells.push(rids.map(|ids| {
                    ids.iter()
                        .copied()
                        .filter(|&(ri, s0)| {
                            let r = &self.rivers[ri];
                            (s0..=(r.n - 2).min(s0 + RUN - 1)).any(|s| {
                                let (ax, ay) = (r.pts[2 * s], r.pts[2 * s + 1]);
                                let (vx, vy) = (r.pts[2 * s + 2] - ax, r.pts[2 * s + 3] - ay);
                                let l2 = vx * vx + vy * vy;
                                let t =
                                    if l2 > 0.0 { ((cx - ax) * vx + (cy - ay) * vy) / l2 } else { 0.0 }.clamp(0.0, 1.0);
                                let (qx, qy) = (ax + vx * t - cx, ay + vy * t - cy);
                                let w = (r.width[s] as f64).max(r.width[s + 1] as f64);
                                (qx * qx + qy * qy).sqrt() <= reach_of(w) / PIXEL_M + rad
                            })
                        })
                        .collect()
                }));
            }
        }
        Some(Shaper { law: self, px, py, span, cells, lids })
    }

    fn wet_at(&self, rids: Option<&[(usize, usize)]>, lids: Option<&[usize]>, x: f64, y: f64) -> bool {
        if lids.unwrap_or(&[]).iter().any(|&li| lake_distance(&self.lakes[li], x, y) < 0.0) {
            return true;
        }
        rids.and_then(|ids| self.nearest_river(ids, x, y)).is_some_and(|r| r.d < r.w / 2.0)
    }

    /// paintTamrielWaters: the corners of pixel (px, py)'s tile data (`td_dim` a side, x east, y north) in a channel or
    /// a lake become water, except inside `rect` (xMin, xMax, yMin, yMax, exclusive) and on the road painter's `paths`
    /// (`td_dim - 1` tiles a side). Answers how many.
    pub fn paint(
        &self,
        tile_data: &mut [u8],
        px: i32,
        py: i32,
        rect: Option<(i32, i32, i32, i32)>,
        td_dim: usize,
        paths: Option<&[u8]>,
    ) -> usize {
        if bay_edge_distance(px, py) <= SEAM_PX + BLEND_PX {
            return 0;
        }
        let rids = self.index.get(&(px, py)).map(|v| v.as_slice());
        let lids = self.lake_index.get(&(px, py)).map(|v| v.as_slice());
        if rids.is_none() && lids.is_none() {
            return 0;
        }
        let span = td_dim as i32 - 1;
        let mut n = 0;
        for y in 0..td_dim as i32 {
            for x in 0..td_dim as i32 {
                if let Some((x0, x1, y0, y1)) = rect {
                    if x > x0 && x < x1 && y > y0 && y < y1 {
                        continue;
                    }
                }
                if paths.is_some_and(|p| on_path(p, x, y, span)) {
                    continue; // a road's or a track's own tiles keep their ground: the ford
                }
                let (bx, by) = (px as f64 + x as f64 / span as f64, py as f64 + 1.0 - y as f64 / span as f64);
                if !self.wet_at(rids, lids, bx, by) {
                    continue;
                }
                tile_data[y as usize * td_dim + x as usize] = WATER_TILE;
                n += 1;
            }
        }
        n
    }

    /// waterAt: the water a Bay point stands in past the Bay, or None on dry land and on the Bay.
    pub fn water_at(&self, x: f64, y: f64) -> Option<WaterHit> {
        if bay_edge_distance(x.floor() as i32, y.floor() as i32) <= SEAM_PX + BLEND_PX {
            return None;
        }
        let (rids, lids) = self.ids(x, y);
        for &li in lids.unwrap_or(&[]) {
            let l = &self.lakes[li];
            if lake_distance(l, x, y) < 0.0 {
                return Some(WaterHit {
                    kind: WaterKind::Lake,
                    key: Some(l.key),
                    name: Some(l.name),
                    level: l.level * UNIT_M,
                });
            }
        }
        if let Some(r) = rids.and_then(|ids| self.nearest_river(ids, x, y)) {
            if r.d < r.w / 2.0 {
                return Some(WaterHit {
                    kind: WaterKind::River,
                    key: Some(r.river.key),
                    name: r.river.name,
                    level: r.level * UNIT_M,
                });
            }
        }
        if self.ground.height_map_value(x.floor() as i32, y.floor() as i32) > 0 {
            return None; // the trace's water is the ground's byte 0
        }
        let mut name = None;
        let mut bd = NAME_REACH * self.fit.ppu;
        for &(n, at) in NAMED_WATERS {
            let (wx, wy) = self.fit.picture_to_bay(at.0, at.1);
            let d = ((wx - x) * (wx - x) + (wy - y) * (wy - y)).sqrt();
            if d < bd {
                bd = d;
                name = Some(n);
            }
        }
        Some(WaterHit { kind: WaterKind::Sea, key: None, name, level: SCALED_OCEAN_ELEVATION * UNIT_M })
    }

    /// riverAt: the nearest river within its valley's reach (metres).
    pub fn river_at(&self, x: f64, y: f64) -> Option<RiverNear> {
        let (rids, _) = self.ids(x, y);
        let r = self.nearest_river(rids?, x, y)?;
        Some(RiverNear {
            key: r.river.key,
            name: r.river.name,
            distance: r.d,
            half: r.w / 2.0,
            valley: valley_of(r.w),
            level: r.level * UNIT_M,
        })
    }

    /// riverCrossings: every river a straight run a..b crosses, in order along it.
    pub fn river_crossings(&self, ax: f64, ay: f64, bx: f64, by: f64) -> Vec<Crossing> {
        let mut out = Vec::new();
        for r in &self.rivers {
            for i in 0..r.n - 1 {
                let (cx, cy, dx, dy) = (r.pts[2 * i], r.pts[2 * i + 1], r.pts[2 * i + 2], r.pts[2 * i + 3]);
                let den = (bx - ax) * (dy - cy) - (by - ay) * (dx - cx);
                if den == 0.0 {
                    continue;
                }
                let t = ((cx - ax) * (dy - cy) - (cy - ay) * (dx - cx)) / den;
                let u = ((cx - ax) * (by - ay) - (cy - ay) * (bx - ax)) / den;
                // a run through a vertex crosses once: the segment's end is the next one's start
                if !(0.0..=1.0).contains(&t) || u < -1e-9 || u > 1.0 || (u >= 1.0 - 1e-9 && i < r.n - 2) {
                    continue;
                }
                let (w0, w1, l0, l1) =
                    (r.width[i] as f64, r.width[i + 1] as f64, r.level[i] as f64, r.level[i + 1] as f64);
                out.push(Crossing {
                    key: r.key,
                    name: r.name,
                    at: (ax + (bx - ax) * t, ay + (by - ay) * t),
                    t,
                    width: w0 + (w1 - w0) * u,
                    level: (l0 + (l1 - l0) * u) * UNIT_M,
                });
            }
        }
        out.sort_by(|p, q| p.t.total_cmp(&q.t)); // stable, as the JS sort
        out
    }

    /// riverPixel: the river whose channel crosses Bay pixel (px, py) (the wider where two meet).
    pub fn river_pixel(&self, px: i32, py: i32) -> Option<RiverPixel> {
        let p = self.pixels.get(&(px, py))?;
        let r = &self.rivers[p.ri];
        Some(RiverPixel { key: r.key, name: r.name, dir: p.dir, width: p.width, level: p.level * UNIT_M })
    }

    /// riverRaster: each pixel's compass and rounded width over a box, row-major.
    pub fn river_raster(&self, x0: i32, y0: i32, w: usize, h: usize) -> (Vec<u8>, Vec<u16>) {
        let (mut d, mut wd) = (vec![0u8; w * h], vec![0u16; w * h]);
        for (&(kx, ky), p) in &self.pixels {
            let (x, y) = (kx - x0, ky - y0);
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                continue;
            }
            let i = y as usize * w + x as usize;
            d[i] = p.dir;
            wd[i] = js_round(p.width) as u16;
        }
        (d, wd)
    }

    /// lakeRaster: 1 where a pixel's middle stands in a lake or within `margin` of its water, row-major.
    pub fn lake_raster(&self, x0: i32, y0: i32, w: usize, h: usize, margin: f64) -> Vec<u8> {
        let mut out = vec![0u8; w * h];
        for l in &self.lakes {
            let u0 = 0.max((l.bbox[0] - margin).floor() as i32 - x0);
            let u1 = (w as i32 - 1).min((l.bbox[2] + margin).floor() as i32 - x0);
            let v0 = 0.max((l.bbox[1] - margin).floor() as i32 - y0);
            let v1 = (h as i32 - 1).min((l.bbox[3] + margin).floor() as i32 - y0);
            for v in v0..=v1 {
                for u in u0..=u1 {
                    if lake_distance(l, (x0 + u) as f64 + 0.5, (y0 + v) as f64 + 0.5) < margin {
                        out[v as usize * w + u as usize] = 1;
                    }
                }
            }
        }
        out
    }

    /// watersIn: the rivers' and lakes' keys whose carve touches a box, in the order first met.
    pub fn waters_in(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> (Vec<&'static str>, Vec<&'static str>) {
        let (mut rivers, mut lakes) = (Vec::new(), Vec::new());
        for y in y0.floor() as i32..=y1.floor() as i32 {
            for x in x0.floor() as i32..=x1.floor() as i32 {
                for &(ri, _) in self.index.get(&(x, y)).map_or(&[][..], |v| v) {
                    let k = self.rivers[ri].key;
                    if !rivers.contains(&k) {
                        rivers.push(k);
                    }
                }
                for &li in self.lake_index.get(&(x, y)).map_or(&[][..], |v| v) {
                    let k = self.lakes[li].key;
                    if !lakes.contains(&k) {
                        lakes.push(k);
                    }
                }
            }
        }
        (rivers, lakes)
    }
}

/// Port of src/world/tamriel/watersInk.js: a river as the held map inks it (Bay points and metres of width, Float32).
pub struct InkRiver {
    pub key: &'static str,
    pub n: usize,
    pub pts: Vec<f32>,
    pub width: Vec<f32>,
}

/// watersInk.js WatersInk: the rivers and each lake's ring, packed for the map.
pub struct WatersInk {
    pub rivers: Vec<InkRiver>,
    pub lakes: Vec<Vec<f32>>,
}

/// watersInk.js packWatersInk (the store and its version are the caller's).
pub fn pack_waters_ink(law: Option<&Waters>) -> Option<WatersInk> {
    let law = law?;
    Some(WatersInk {
        rivers: law
            .rivers
            .iter()
            .map(|r| InkRiver {
                key: r.key,
                n: r.n,
                pts: r.pts.iter().map(|&v| v as f32).collect(),
                width: r.width.clone(),
            })
            .collect(),
        lakes: law.lakes.iter().map(|l| l.ring.iter().map(|&v| v as f32).collect()).collect(),
    })
}

fn on_path(paths: &[u8], x: i32, y: i32, span: i32) -> bool {
    for ty in y - 1..=y {
        for tx in x - 1..=x {
            if tx >= 0 && ty >= 0 && tx < span && ty < span && paths[(ty * span + tx) as usize] != 0 {
                return true;
            }
        }
    }
    false
}

/// JS Math.round.
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// The macro ground at a Bay point (kernel units): the kernel's two terms with the lift and its continuation.
fn macro_at(ground: &ContinentGround, terms: &mut HashMap<(i32, i32), Kernel>, bx: f64, by: f64) -> f64 {
    let span = (HEIGHTMAP_DIMENSION - 1) as f64;
    let (px, py) = (bx.floor() as i32, by.floor() as i32);
    let t = terms.entry((px, py)).or_insert_with(|| Kernel::new(ground, px, py));
    let x = (bx - px as f64) * span;
    let y = (py as f64 + 1.0 - by) * span; // sample space: x east, y north from the pixel's south edge
    let low = t.base(x, y) * BASE_HEIGHT_SCALE;
    let h = (low + t.noise(x, y) * NOISE_MAP_SCALE).clamp(SCALED_OCEAN_ELEVATION, MAX_TERRAIN_HEIGHT);
    h + relief_lift(low) + continent_lift(low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn series_match_the_engine() {
        for i in -20..=20 {
            let t = i as f64 / 20.0;
            assert!((cos_pi(t) - (std::f64::consts::PI * t).cos()).abs() < 1e-14);
            assert!((sin_pi(t) - (std::f64::consts::PI * t).sin()).abs() < 1e-14);
        }
    }

    #[test]
    fn compass_takes_the_nearest_of_eight() {
        assert_eq!(compass_of(1.0, 0.0), dir::E);
        assert_eq!(compass_of(0.0, -1.0), dir::N);
        assert_eq!(compass_of(-1.0, 1.0), dir::SW);
        assert_eq!(compass_of(1.0, -1.0), dir::NE);
    }

    #[test]
    fn lifts_meet_their_knees() {
        assert_eq!(relief_lift(100.0), 0.0);
        assert_eq!(continent_lift(LOW_TOP), 0.0);
        assert!((continent_lift(CONTINENT_TOP + 50.0) - CONTINENT_GAIN * (CONTINENT_TOP - LOW_TOP)).abs() < 1e-9);
    }
}
