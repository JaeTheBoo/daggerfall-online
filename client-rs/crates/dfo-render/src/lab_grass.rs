//! The grass field (`src/render/labGrass.js`): which records of a ground set grow grass, the blades a world cell
//! grows (seeded by the cell, so a patch of ground always grows the same blades), the sixteen-byte pack a blade
//! crosses to the GPU in, the field of cells kept round the eye ([`GrassField`]), and the pass that draws it
//! ([`LabGrassPass`], `shaders/lab_grass.wgsl`): the smooth blade, the pixel tuft and the meadow's cards.
//!
//! The pass is the JS's shipped program (GAME_GRASS_VS/FS: the lab's text under the pixel, fog, light and meadow
//! edits) as one WGSL program; its departures are listed in the shader's header. It is not wired into
//! [`crate::Renderer`] yet: the app makes it, feeds the field and draws it after the world's opaque passes.

use crate::camera::Mat4;
use crate::grass_art::{
    build_meadow_mips, card_measures, default_tuft_mips, meadow_art_ground, meadow_card_corners, meadow_card_indices,
    smoothstep, GrassArt, SheetLevel, MEADOW_BLADES_PER_TUFT, MEADOW_CARDS, MEADOW_CARDS_FAR, MEADOW_NEAR_AT,
    MEADOW_NEAR_BAND, MEADOW_SLOPE_FLOOR, MEADOW_SLOTS, PX_BLADES_PER_TUFT, PX_RAMP_STEPS, PX_TINT_BANDS, PX_VARIANTS,
};
use std::collections::HashMap;

// ── The numbers ────────────────────────────────────────────────────────────────────────────────────────────────

/// The tuft's tones as ratios of the tile's mean (root, tip, top), per channel.
pub const GRASS_PALETTE: [[f64; 3]; 3] = [[0.852, 0.844, 0.953], [1.135, 1.166, 1.089], [1.241, 1.275, 1.231]];
/// The sward's shade: the ambient a blade's root takes, rising to 1 at its tip.
pub const GRASS_SWARD: f64 = 0.9;
/// Where up the blade its sun is read (m).
pub const GRASS_SUN_LIFT: f64 = 0.2;
/// Where the colour gives way to the ground's mean: from this share of the range to the next.
pub const GRASS_FAR_BLEND: [f64; 2] = [0.12, 0.6];
/// The four tones (root, middle, tip, highlight) as ratios of the ground's mean, Enhanced Lighting's lane.
pub const GRASS_TONES: [[f64; 3]; 4] = [[0.92, 0.92, 0.97], [1.18, 1.24, 1.08], [1.38, 1.50, 1.14], [1.56, 1.70, 1.25]];
/// The same four for the classic lane, which lights in display space with no curve and no eye.
pub const GRASS_TONES_CLASSIC: [[f64; 3]; 4] =
    [[0.93, 0.93, 0.98], [1.06, 1.10, 1.01], [1.24, 1.33, 1.05], [1.45, 1.57, 1.16]];
/// The ground's slope rides the height lane, five bits an axis over +/- this.
pub const GRASS_SLOPE_SPAN: f64 = 0.75;
/// The slope's steps either side of level.
pub const GRASS_SLOPE_STEPS: i32 = 15;
/// The height's share of its lane: the high six bits.
pub const GRASS_HEIGHT_BITS: u32 = 6;
/// The lanterns the pass can be handed (Enhanced Lighting's cap).
pub const GRASS_MAX_LIGHTS: usize = 48;
/// The lanterns one cell walks: those whose reach meets its box, nearest first.
pub const GRASS_CELL_LIGHTS: usize = 8;
/// A world cell's side (m); each cell is seeded by its coordinates.
pub const GRASS_CELL: f64 = 30.0;
/// A packed blade's bytes: u16 x4, u8 x4, u8 x4.
pub const GRASS_PACK_BYTES: usize = 16;
/// The lean's half-range and the width's floor and span, the placer's draws.
pub const LEAN_SPAN: f64 = 0.5;
pub const WIDTH_MIN: f64 = 0.052;
pub const WIDTH_SPAN: f64 = 0.055;
/// Candidates a rim cell places a frame.
pub const GRASS_SLICE: usize = 1500;
/// Inside this share of the range a cell is placed whole (the shader's fade start).
pub const GRASS_WHOLE_AT: f64 = 0.55;
/// The share of the range a rim cell must stand placed by.
pub const GRASS_DUE_AT: f64 = 0.9;
/// A calm field looks again when the eye has gone this share of a cell.
pub const GRASS_CALM_CELLS: f64 = 0.25;
/// The field's catch-up time a frame (ms), and its share of a longer frame.
pub const GRASS_FRAME_MS: f64 = 3.0;
pub const GRASS_FRAME_SHARE: f64 = GRASS_FRAME_MS * 60.0 / 1000.0;
/// The longest frame that share is taken of (ms).
pub const GRASS_FRAME_GAP_MS: f64 = 50.0;
/// Candidates between two reads of the field's clock.
pub const GRASS_STEP: usize = 250;
/// The far blade (one quad) takes over past this share of the range.
pub const GRASS_FAR_AT: f64 = 0.5;
pub const GRASS_FAR_SEGMENTS: usize = 1;
/// The most texels a tile's mean reads.
pub const GRASS_MEAN_SAMPLES: usize = 65536;
/// How often a calm field looks again (src/systems/frameRates.js RATE_HZ.grassLook).
pub const GRASS_LOOK_HZ: f64 = 4.0;
/// The road records no grass grows on.
pub const ROAD_RECORDS: [usize; 3] = [46, 47, 55];
/// The olive a root takes where no ground colour is handed.
pub const GROUND_FALLBACK: [f32; 3] = [0.10, 0.145, 0.065];

/// LAB_GRASS: the field's density (a count over `density_span`), blade height setting, draw range, window span and
/// seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabGrass {
    pub density: f64,
    pub height: f64,
    pub range: f64,
    pub span: f64,
    pub density_span: f64,
    pub seed: u32,
}

pub const LAB_GRASS: LabGrass =
    LabGrass { density: 1_200_000.0, height: 38.0, range: 300.0, span: 315.0, density_span: 210.0, seed: 0x2f6e2b1 };

/// LAB_DIM: the weather's dim of the field, by the weather word.
pub fn lab_dim(weather: &str) -> f64 {
    match weather {
        "cloudy" => 0.90,
        "overcast" => 0.72,
        "fog" => 0.66,
        "rain" => 0.60,
        "thunder" => 0.46,
        "snow" => 0.80,
        "sandstorm" => 0.55,
        "ashfall" => 0.58,
        _ => 1.00,
    }
}

/// labWindSlider: the sky's row wind to the lab's 0..200 slider.
pub fn lab_wind_slider(w: [f64; 2]) -> f64 {
    (w[0].hypot(w[1]) * 6500.0).min(200.0)
}

pub fn height_floor(height: f64) -> f64 {
    0.22 * (height / 34.0)
}
pub fn height_span(height: f64) -> f64 {
    0.42 * (height / 34.0)
}

/// grassPerCell: the blades a cell holds, from the density over the span it was measured over.
pub fn grass_per_cell(density: f64, span: f64, cell: f64) -> usize {
    ((density * (cell * cell) / ((span * 2.0) * (span * 2.0))).round() as usize).max(1)
}

/// cellKey: a cell's key, injective for |cz| < 32768.
pub fn cell_key(cx: i64, cz: i64) -> i64 {
    cx * 65536 + cz
}

// ── Enhanced Lighting's curve (src/render/enhancedLighting.js), for grassLit and the lane's colours ───────────────────────

pub const EL_EXPOSURE: f64 = 1.4;
const EL_WHITE: f64 = 4.0;

pub fn el_decode(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
pub fn el_encode(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}
pub fn el_attenuation(d: f64, range: f64) -> f64 {
    if range.is_nan() || range <= 0.0 || d >= range {
        return 0.0;
    }
    let x2 = (d / range) * (d / range);
    let win = (1.0 - x2 * x2) * (1.0 - x2 * x2);
    2.0 / (1.0 + 16.0 * x2) * win
}
fn el_tonemap(x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 {
        return 0.0;
    }
    x * (1.0 + x / (EL_WHITE * EL_WHITE)) / (1.0 + x)
}
pub fn el_tonemap_rgb(c: [f64; 3]) -> [f64; 3] {
    let c = c.map(|v| v.max(0.0));
    let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let k = if l > 0.0 { el_tonemap(l) / l } else { 0.0 };
    c.map(|v| {
        let t = el_tonemap(v);
        v * k + (t - v * k) * t.clamp(0.0, 1.0)
    })
}

/// A lantern for [`grass_lit`]: where, its reach, its display colour.
#[derive(Clone, Copy, Debug)]
pub struct GrassPoint {
    pub at: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
}

/// grassLit's light: the frame's terms as display colours.
#[derive(Clone, Debug, Default)]
pub struct GrassLight {
    pub sun_dir: [f64; 3],
    pub amb: [f64; 3],
    pub sun_col: [f64; 3],
    pub sun_scale: f64,
    pub moon_dir: Option<[f64; 3]>,
    pub moon_col: Option<[f64; 3]>,
    pub moon_scale: f64,
    pub normal: Option<[f64; 3]>,
    pub root: Option<[f64; 3]>,
    pub points: Vec<GrassPoint>,
}

/// grassLit: a blade's colour `t` up it over `ground`, lit as the fragment stage lights it (unshadowed), on the lane
/// (`adapt` the eye) or the classic light; `tones` other tones than the lane's own.
pub fn grass_lit(
    ground: [f64; 3],
    t: f64,
    light: &GrassLight,
    lane: bool,
    adapt: f64,
    tones: Option<&[[f64; 3]; 4]>,
) -> [f64; 3] {
    let tn = tones.unwrap_or(if lane { &GRASS_TONES } else { &GRASS_TONES_CLASSIC });
    let tone = |k: usize| [0, 1, 2].map(|i| ground[i] * tn[k][i]);
    let (root, mid, tip) = (tone(0), tone(1), tone(2));
    let mix = |a: [f64; 3], b: [f64; 3], k: f64| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k);
    let c = mix(mix(root, mid, smoothstep(0.0, 0.55, t)), tip, smoothstep(0.5, 1.0, t));
    let n = light.normal.unwrap_or([0.0, 1.0, 0.0]);
    let lam_of = |d: [f64; 3]| {
        let l = d[0].hypot(d[1]).hypot(d[2]);
        let l = if l == 0.0 { 1.0 } else { l };
        ((n[0] * d[0] + n[1] * d[1] + n[2] * d[2]) / l).max(0.0)
    };
    let lam = lam_of(light.sun_dir);
    let moon_lam = light.moon_dir.map_or(0.0, lam_of);
    let dec = |v: f64| if lane { el_decode(v) } else { v };
    let amb = GRASS_SWARD + (1.0 - GRASS_SWARD) * t;
    let at = light.root.unwrap_or([0.0; 3]);
    let mut pt = [0.0; 3];
    for p in &light.points {
        let l = [0, 1, 2].map(|i| p.at[i] - at[i]);
        let d = l[0].hypot(l[1]).hypot(l[2]);
        if d >= p.range {
            continue;
        }
        let a = if lane { el_attenuation(d, p.range) } else { (1.0 - d / p.range).powi(2) };
        let k = a * ((n[0] * l[0] + n[1] * l[1] + n[2] * l[2]) / d.max(1e-4)).max(0.0);
        for (v, c) in pt.iter_mut().zip(p.color) {
            *v += k * dec(c);
        }
    }
    let moon_col = light.moon_col.unwrap_or([1.0; 3]);
    let lit = [0, 1, 2].map(|i| {
        dec(c[i])
            * (dec(light.amb[i]) * amb
                + dec(light.sun_col[i]) * light.sun_scale * lam
                + dec(moon_col[i]) * light.moon_scale * moon_lam
                + pt[i])
    });
    if lane {
        el_tonemap_rgb(lit.map(|v| v * EL_EXPOSURE * adapt)).map(el_encode)
    } else {
        lit
    }
}

// ── The ground's records ─────────────────────────────────────────────────────────────────────────────────────

/// A colour32 tile: RGBA, GetColor32's row order.
#[derive(Clone, Copy, Debug)]
pub struct Tile<'a> {
    pub width: usize,
    pub height: usize,
    pub colors: &'a [u8],
}

/// grassMeanStep: the step a mean of `n` texels reads at (odd past the cap).
pub fn grass_mean_step(n: usize) -> usize {
    n.div_ceil(GRASS_MEAN_SAMPLES).max(1) | 1
}

fn mean_rgb(l: &Tile) -> [f64; 3] {
    let n = l.width * l.height;
    let step = grass_mean_step(n);
    let (mut s, mut m) = ([0.0f64; 3], 0.0);
    let mut k = 0;
    while k < n {
        for (c, v) in s.iter_mut().enumerate() {
            *v += l.colors[k * 4 + c] as f64;
        }
        m += 1.0;
        k += step;
    }
    s.map(|v| v / m)
}

/// tileMeanColour: the colour a blade's root takes off its tile, 0..1 (the olive for an empty tile).
pub fn tile_mean_colour(l: &Tile) -> [f64; 3] {
    if l.width * l.height == 0 {
        return GROUND_FALLBACK.map(|v| v as f64);
    }
    mean_rgb(l).map(|v| v / 255.0)
}

fn nearest_base(means: &[[f64; 3]; 4], px: &[u8]) -> (usize, f64) {
    let (r, g, b) = (px[0] as f64, px[1] as f64, px[2] as f64);
    let (mut best, mut bd) = (0, f64::INFINITY);
    for (i, m) in means.iter().enumerate() {
        let d = (r - m[0]).powi(2) + (g - m[1]).powi(2) + (b - m[2]).powi(2);
        if d < bd {
            (bd, best) = (d, i);
        }
    }
    (best, bd)
}

fn base_means(layers: &[Tile]) -> [[f64; 3]; 4] {
    [0, 1, 2, 3].map(|i| mean_rgb(&layers[i]))
}

fn share_near(l: &Tile, means: &[[f64; 3]; 4], ok: impl Fn(usize) -> bool) -> f64 {
    let n = l.width * l.height;
    let g = l.colors[..n * 4]
        .chunks_exact(4)
        .filter(|px| {
            let (best, bd) = nearest_base(means, px);
            ok(best) && bd < 42.0 * 42.0
        })
        .count();
    g as f64 / n as f64
}

/// grassRecordsOf: the records more than half of whose texels sit nearest a green base (none in winter), roads out.
pub fn grass_records_of(layers: &[Tile]) -> Vec<usize> {
    if layers.len() < 4 {
        return Vec::new();
    }
    let means = base_means(layers);
    let is_grass = |m: &[f64; 3]| m[1] >= m[0] && m[1] > m[2] * 1.1 && !(m[2] > m[0] * 1.25 && m[2] > m[1] * 1.1);
    let grass_base = means.map(|m| is_grass(&m));
    if !grass_base.iter().any(|&g| g) {
        return Vec::new();
    }
    (0..layers.len())
        .filter(|r| !ROAD_RECORDS.contains(r) && share_near(&layers[*r], &means, |b| grass_base[b]) > 0.5)
        .collect()
}

/// floorRecordsOf: the dirt and the grass by their place, and every other record more than half of it nearest them.
pub fn floor_records_of(layers: &[Tile]) -> Vec<usize> {
    if layers.len() < 4 {
        return Vec::new();
    }
    let means = base_means(layers);
    let mut out = vec![1, 2];
    out.extend(
        (4..layers.len())
            .filter(|r| !ROAD_RECORDS.contains(r) && share_near(&layers[*r], &means, |b| b == 1 || b == 2) > 0.5),
    );
    out
}

// ── The blade's numbers ──────────────────────────────────────────────────────────────────────────────────────

fn fract(v: f64) -> f64 {
    v - v.floor()
}

/// grassHash: the prelude's hash in doubles.
pub fn grass_hash(x: f64, z: f64) -> f64 {
    let (mut px, mut pz) = (fract(x * 123.34), fract(z * 456.21));
    let d = px * (px + 45.32) + pz * (pz + 45.32);
    px += d;
    pz += d;
    fract(px * pz)
}

/// grassVnoise: the prelude's value noise in doubles.
pub fn grass_vnoise(x: f64, z: f64) -> f64 {
    let (ix, iz) = (x.floor(), z.floor());
    let (mut fx, mut fz) = (x - ix, z - iz);
    fx = fx * fx * (3.0 - 2.0 * fx);
    fz = fz * fz * (3.0 - 2.0 * fz);
    let (a, b) = (grass_hash(ix, iz), grass_hash(ix + 1.0, iz));
    let (c, d) = (grass_hash(ix, iz + 1.0), grass_hash(ix + 1.0, iz + 1.0));
    (a + (b - a) * fx) + ((c + (d - c) * fx) - (a + (b - a) * fx)) * fz
}

/// grassClump: the patch at a field position, two octaves (~18 m and ~59 m), off the lattice corner.
pub fn grass_clump(x: f64, z: f64) -> f64 {
    grass_vnoise(x * 0.055 + 0.317, z * 0.055 + 0.713) * 0.66
        + grass_vnoise(x * 0.017 + 0.531, z * 0.017 + 0.279) * 0.34
}

/// bakedTint: the blade's random tint pulled 0.55 of the way to its patch.
pub fn baked_tint(rnd: f64, x: f64, z: f64) -> f64 {
    (rnd + (grass_clump(x, z) - rnd) * 0.55).clamp(0.0, 1.0)
}

/// grassCellSeed: one cell's seed from its coordinates.
pub fn grass_cell_seed(cx: i64, cz: i64, seed: u32) -> u32 {
    let mut h = seed ^ 0x9e37_79b9;
    h = (h ^ (cx as i32 as u32).wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35);
    h = (h ^ (cz as i32 as u32).wrapping_mul(0x27d4_eb2f)).wrapping_mul(0x1656_67b1);
    h ^= h >> 15;
    if h == 0 {
        1
    } else {
        h
    }
}

/// packHeightSlope: the height lane's u16 - the height's six bits over the ground normal's x and z, five bits
/// each, dithered by the blade's index and stored XOR 15 so a zero word is level.
pub fn pack_height_slope(hn: f64, nx: f64, nz: f64, i: usize) -> u16 {
    let top = ((1u32 << GRASS_HEIGHT_BITS) - 1) as f64;
    let h = (hn * top).round().clamp(0.0, top) as u32;
    let (nx, nz) = if nx.is_finite() && nz.is_finite() { (nx, nz) } else { (0.0, 0.0) };
    let l = nx.hypot(nz);
    let k = if l > GRASS_SLOPE_SPAN { GRASS_SLOPE_SPAN / l } else { 1.0 };
    let steps = GRASS_SLOPE_STEPS as f64;
    let q = |v: f64, r: f64| {
        (steps + v * k * steps / GRASS_SLOPE_SPAN + r).round().clamp(0.0, 2.0 * steps) as u32 ^ GRASS_SLOPE_STEPS as u32
    };
    let dx = (0.5 + i as f64 * 0.7548776662466927) % 1.0 - 0.5;
    let dz = (0.5 + i as f64 * 0.5698402909980532) % 1.0 - 0.5;
    ((h << 10) | (q(nx, dx) << 5) | q(nz, dz)) as u16
}

/// unpackHeightSlope: (height over its span, normal x, normal z), the vertex stage's arithmetic.
pub fn unpack_height_slope(w: u16) -> (f64, f64, f64) {
    let top = ((1u32 << GRASS_HEIGHT_BITS) - 1) as f64;
    let step = GRASS_SLOPE_SPAN / GRASS_SLOPE_STEPS as f64;
    let s = GRASS_SLOPE_STEPS;
    let ax = |v: u16| ((v as i32 & 31) ^ s) - s;
    ((w >> 10) as f64 / top, ax(w >> 5) as f64 * step, ax(w) as f64 * step)
}

/// discSlotCount: the most cells a disc of `radius` can hold whatever the eye's place in its cell (swept).
pub fn disc_slot_count(radius: f64, cell: f64, steps: usize) -> usize {
    let r2 = radius * radius;
    let axes: Vec<Vec<f64>> = (0..steps)
        .map(|i| {
            let o = i as f64 / steps as f64 * cell;
            let mut d = vec![0.0];
            let mut k = 1.0;
            while k * cell - o <= radius {
                d.push(k * cell - o);
                k += 1.0;
            }
            let mut j = 0.0;
            while o + j * cell <= radius {
                d.push(o + j * cell);
                j += 1.0;
            }
            dfo_js::sort_by(&mut d, |p, q| p - q);
            d
        })
        .collect();
    let mut max = 0;
    for dx in &axes {
        for dz in &axes {
            let (mut n, mut hi) = (0usize, dz.len() as isize - 1);
            for u in dx {
                let t = r2 - u * u;
                if t < 0.0 {
                    break;
                }
                while hi >= 0 && dz[hi as usize] * dz[hi as usize] > t {
                    hi -= 1;
                }
                n += (hi + 1) as usize;
            }
            max = max.max(n);
        }
    }
    max
}

/// pieceIndex: the streamed map pixel holding a point, by arithmetic off a reference piece (`(px, py, tx, tz)`:
/// the pixel and its translation's x and z). `size` TERRAIN_SIZE.
pub fn piece_index(pieces: &[(i64, i64, f64, f64)], size: f64) -> impl Fn(f64, f64) -> Option<usize> + '_ {
    let by_key: HashMap<i64, usize> = pieces.iter().enumerate().map(|(i, p)| (cell_key(p.0, p.1), i)).collect();
    move |x, z| {
        let r = pieces.first()?;
        let px = r.0 + ((x - r.2) / size).floor() as i64;
        let py = r.1 - ((z - r.3) / size).floor() as i64;
        by_key.get(&cell_key(px, py)).copied()
    }
}

// ── A cell's blades (beginGrassCell / stepGrassCell) ─────────────────────────────────────────────────────────

/// A cell being placed, and its blades in floats (the JS's Float32Arrays): `inst` x, z, height, phase; `inst2` lean
/// x, lean z, tint, width; the root's height, the ground's colour and the ground normal's x and z under it.
#[derive(Clone, Debug)]
pub struct GrassCell {
    pub cx: i64,
    pub cz: i64,
    pub cell: f64,
    pub origin_x: f64,
    pub origin_z: f64,
    pub per_cell: usize,
    s: u32,
    /// The next candidate.
    pub i: usize,
    /// The blades that stood so far.
    pub count: usize,
    pub inst: Vec<f32>,
    pub inst2: Vec<f32>,
    pub root_y: Vec<f32>,
    pub ground: Vec<f32>,
    pub slope: Vec<f32>,
}

/// The world's answer of a colour or a normal at a point (None: the fallback).
pub type AtFn<'a> = &'a mut dyn FnMut(f64, f64) -> Option<[f64; 3]>;

/// What the world answers a cell: the ground's height under a candidate (None: no blade stands there), its colour,
/// its normal.
pub struct GrassAsk<'a> {
    pub keep: &'a mut dyn FnMut(f64, f64) -> Option<f64>,
    pub ground: Option<AtFn<'a>>,
    pub slope: Option<AtFn<'a>>,
    pub height: f64,
}

impl GrassCell {
    /// beginGrassCell: a cell's state before its first candidate; `reuse` a spent cell's arrays, zeroed.
    pub fn begin(
        cx: i64,
        cz: i64,
        per_cell: usize,
        seed: u32,
        cell: f64,
        origin: [f64; 2],
        reuse: Option<GrassCell>,
    ) -> GrassCell {
        let fresh = |n: usize| vec![0.0f32; n];
        let (inst, inst2, root_y, ground, slope) = match reuse {
            Some(mut r) if r.per_cell == per_cell => {
                for v in [&mut r.inst, &mut r.inst2, &mut r.root_y, &mut r.ground, &mut r.slope] {
                    v.fill(0.0);
                }
                (r.inst, r.inst2, r.root_y, r.ground, r.slope)
            }
            _ => (fresh(per_cell * 4), fresh(per_cell * 4), fresh(per_cell), fresh(per_cell * 3), fresh(per_cell * 2)),
        };
        GrassCell {
            cx,
            cz,
            cell,
            origin_x: origin[0],
            origin_z: origin[1],
            per_cell,
            s: grass_cell_seed(cx, cz, seed),
            i: 0,
            count: 0,
            inst,
            inst2,
            root_y,
            ground,
            slope,
        }
    }

    /// stepGrassCell: `budget` more candidates; true once the last is placed. The pad past `count` is zero height.
    // 6.283 is the lab's own literal for the turn, not TAU: the draws must be its numbers.
    #[allow(clippy::approx_constant)]
    pub fn step(&mut self, budget: usize, ask: &mut GrassAsk) -> bool {
        let mut s = self.s;
        let mut rnd = || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            s as f64 / 4294967296.0
        };
        let (ox, oz) = (self.cx as f64 * self.cell, self.cz as f64 * self.cell);
        let mut n = self.count;
        let end = self.per_cell.min(self.i + budget);
        for _ in self.i..end {
            let px = rnd() * self.cell;
            let pz = rnd() * self.cell;
            let a = rnd() * 6.283;
            let rr = rnd() * rnd() * 0.55;
            let fx = ox + px + a.cos() * rr;
            let fz = oz + pz + a.sin() * rr;
            let (x, z) = (fx + self.origin_x, fz + self.origin_z);
            let h = (0.22 + rnd() * 0.42) * (ask.height / 34.0);
            let phase = rnd() * 6.283;
            let lx = (rnd() - 0.5) * 0.5;
            let lz = (rnd() - 0.5) * 0.5;
            let t_rnd = rnd();
            let w = 0.052 + rnd() * 0.055;
            let Some(y) = (ask.keep)(x, z) else { continue };
            let tint = baked_tint(t_rnd, fx, fz);
            self.inst[n * 4..n * 4 + 4].copy_from_slice(&[x as f32, z as f32, h as f32, phase as f32]);
            self.inst2[n * 4..n * 4 + 4].copy_from_slice(&[lx as f32, lz as f32, tint as f32, w as f32]);
            self.root_y[n] = y as f32;
            let gc = ask.ground.as_mut().and_then(|g| g(x, z));
            let gc = gc.map_or(GROUND_FALLBACK, |c| c.map(|v| v as f32));
            self.ground[n * 3..n * 3 + 3].copy_from_slice(&gc);
            let gn = ask.slope.as_mut().and_then(|f| f(x, z));
            self.slope[n * 2] = gn.map_or(0.0, |g| g[0] as f32);
            self.slope[n * 2 + 1] = gn.map_or(0.0, |g| g[2] as f32);
            n += 1;
        }
        self.s = s;
        self.i = end;
        self.count = n;
        end >= self.per_cell
    }

    /// placeLabGrassCell: a cell placed whole.
    #[allow(clippy::too_many_arguments)]
    pub fn place(
        cx: i64,
        cz: i64,
        per_cell: usize,
        seed: u32,
        cell: f64,
        origin: [f64; 2],
        reuse: Option<GrassCell>,
        ask: &mut GrassAsk,
    ) -> GrassCell {
        let mut c = GrassCell::begin(cx, cz, per_cell, seed, cell, origin, reuse);
        c.step(per_cell, ask);
        c
    }
}

// ── The pack (writeSlot's pure half) ─────────────────────────────────────────────────────────────────────────

/// A cell packed for its slot: its culling box, the frame its lanes decode against (origin x, origin z, height
/// base, height span) and the xz span, the meadow cards' measures, and the three lanes.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotPack {
    pub count: usize,
    pub bbox: Option<[f64; 6]>,
    pub frame: [f64; 4],
    pub span: f32,
    pub card_h: f64,
    pub card_rise: f64,
    pub card_tilt: f64,
    pub a: Vec<u16>,
    pub b: Vec<u8>,
    pub c: Vec<u8>,
}

/// writeSlot's pack: the blades that stood, in sixteen bytes each, against the cell's own bounds. `height` the
/// field's height setting; `art_top` the meadow's tallest card over a blade's height.
pub fn pack_slot(placed: &GrassCell, height: f64, art_top: f64) -> SlotPack {
    let n = placed.count.min(placed.per_cell);
    let (mut x0, mut z0, mut y0) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let (mut x1, mut z1, mut y1) = (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for i in 0..n {
        let (x, z, h) = (placed.inst[i * 4] as f64, placed.inst[i * 4 + 1] as f64, placed.inst[i * 4 + 2] as f64);
        let y = placed.root_y[i] as f64;
        (x0, x1, z0, z1) = (x0.min(x), x1.max(x), z0.min(z), z1.max(z));
        y0 = y0.min(y);
        y1 = y1.max(y + h);
    }
    let some = n > 0;
    let x_span = if some { (x1 - x0).max(z1 - z0).max(1e-3) } else { 1.0 };
    let (ox, oz, y_base) = if some { (x0, z0, y0) } else { (0.0, 0.0, 0.0) };
    let y_span = if some { (y1 - y0).max(1e-3) } else { 1.0 };
    let (h_floor, h_span) = (height_floor(height), height_span(height).max(1e-6));
    let u16v = |v: f64| (v * 65535.0).round().clamp(0.0, 65535.0) as u16;
    let u8v = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    let tufts = n.div_ceil(MEADOW_BLADES_PER_TUFT);
    let h_top = ((1u32 << GRASS_HEIGHT_BITS) - 1) as f64;
    let (mut card_h, mut card_top, mut card_tilt) = (0.0f64, f64::NEG_INFINITY, 0.0f64);
    let (mut a, mut b, mut c) = (vec![0u16; n * 4], vec![0u8; n * 4], vec![0u8; n * 4]);
    for i in 0..n {
        let x = placed.inst[i * 4] as f64;
        let z = placed.inst[i * 4 + 1] as f64;
        let h = placed.inst[i * 4 + 2] as f64;
        let ph = placed.inst[i * 4 + 3] as f64;
        let ry = placed.root_y[i] as f64;
        a[i * 4] = u16v((x - ox) / x_span);
        a[i * 4 + 1] = u16v((z - oz) / x_span);
        a[i * 4 + 2] = u16v((ry - y_base) / y_span);
        let (sx, sz) = (placed.slope[i * 2] as f64, placed.slope[i * 2 + 1] as f64);
        a[i * 4 + 3] = pack_height_slope((h - h_floor) / h_span, sx, sz, i);
        if i < tufts {
            let hd = h_floor + (a[i * 4 + 3] >> 10) as f64 / h_top * h_span;
            card_h = card_h.max(hd);
            card_top = card_top.max(ry + hd * art_top);
            let (_, gx, gz) = unpack_height_slope(a[i * 4 + 3]);
            let tilt = gx.hypot(gz) / (1.0 - gx * gx - gz * gz).max(0.0).sqrt().max(MEADOW_SLOPE_FLOOR);
            card_tilt = card_tilt.max(tilt);
        }
        let p2 = &placed.inst2[i * 4..i * 4 + 4];
        b[i * 4] = u8v((p2[0] as f64 + LEAN_SPAN / 2.0) / LEAN_SPAN);
        b[i * 4 + 1] = u8v((p2[1] as f64 + LEAN_SPAN / 2.0) / LEAN_SPAN);
        b[i * 4 + 2] = u8v(p2[2] as f64);
        b[i * 4 + 3] = u8v((p2[3] as f64 - WIDTH_MIN) / WIDTH_SPAN);
        for k in 0..3 {
            c[i * 4 + k] = u8v(placed.ground[i * 3 + k] as f64);
        }
        c[i * 4 + 3] = u8v(ph / std::f64::consts::TAU);
    }
    SlotPack {
        count: n,
        bbox: some.then_some([x0, y0, z0, x1, y1, z1]),
        frame: [ox, oz, y_base, y_span],
        span: x_span as f32,
        card_h,
        card_rise: if some { (card_top - y1).max(0.0) } else { 0.0 },
        card_tilt,
        a,
        b,
        c,
    }
}

// ── The field (createGrassField) ─────────────────────────────────────────────────────────────────────────────

/// What the field asks of the pass that holds its slots.
pub trait GrassSlots {
    /// Size `slots` slots of `per_cell` blades for a field of `cell` cells at `height`.
    fn alloc_slots(&mut self, per_cell: usize, slots: usize, cell: f64, height: f64);
    /// A placed cell into `slot`.
    fn write_slot(&mut self, slot: usize, placed: &GrassCell);
    /// A slot draws nothing from here.
    fn clear_slot(&mut self, slot: usize);
    /// The floating origin moved by `offset`: every standing slot's frame and box with it.
    fn shift_slots(&mut self, offset: [f64; 3]);
}

/// The field's settings (createGrassField's options).
#[derive(Clone, Copy, Debug)]
pub struct FieldOptions {
    pub span: f64,
    pub density: f64,
    pub height: f64,
    pub seed: u32,
    pub cell: f64,
    pub range: f64,
    pub per_frame: usize,
    /// A test seam: the slot count in place of the disc's.
    pub slots: usize,
    pub frame_ms: f64,
}

impl Default for FieldOptions {
    fn default() -> Self {
        FieldOptions {
            span: LAB_GRASS.span,
            density: LAB_GRASS.density,
            height: LAB_GRASS.height,
            seed: LAB_GRASS.seed,
            cell: GRASS_CELL,
            range: LAB_GRASS.range,
            per_frame: 2,
            slots: 0,
            frame_ms: GRASS_FRAME_MS,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Held {
    slot: usize,
    cx: i64,
    cz: i64,
    /// Insertion order: the JS Map's iteration order.
    seq: u64,
}

#[derive(Clone, Copy, Debug)]
struct Want {
    d: f64,
    cx: i64,
    cz: i64,
    key: i64,
    back: u8,
}

struct Pending {
    w: Want,
    st: GrassCell,
}

/// The field: which cells stand round the eye, each in its own slot, placed nearest first within a frame's
/// budget, the rim a slice at a time paced to the eye's approach.
pub struct GrassField {
    pub per_cell: usize,
    pub slots: usize,
    o: FieldOptions,
    live: HashMap<i64, Held>,
    seq: u64,
    free: Vec<usize>,
    gx: f64,
    gz: f64,
    pending: Option<Pending>,
    last: [f64; 3],
    calm: Option<(f64, f64, usize)>,
    look_owed: f64,
    whole_spare: Option<GrassCell>,
    rim_spare: Option<GrassCell>,
    clock: Box<dyn FnMut() -> f64>,
}

impl GrassField {
    /// createGrassField: sizes the pass's slots for the field. `clock` the field's milliseconds.
    pub fn new(slots_owner: &mut dyn GrassSlots, o: FieldOptions, clock: Box<dyn FnMut() -> f64>) -> GrassField {
        let per_cell = grass_per_cell(o.density, LAB_GRASS.density_span, GRASS_CELL);
        let slots = if o.slots > 0 { o.slots } else { disc_slot_count(o.span, o.cell, 240) };
        slots_owner.alloc_slots(per_cell, slots, o.cell, o.height);
        GrassField {
            per_cell,
            slots,
            o,
            live: HashMap::new(),
            seq: 0,
            free: (0..slots).collect(),
            gx: 0.0,
            gz: 0.0,
            pending: None,
            last: [f64::NAN; 3],
            calm: None,
            look_owed: f64::NEG_INFINITY,
            whole_spare: None,
            rim_spare: None,
            clock,
        }
    }

    /// The cells standing.
    pub fn live(&self) -> usize {
        self.live.len()
    }

    /// The rim cell in progress, (cx, cz, candidates placed).
    pub fn pending(&self) -> Option<(i64, i64, usize)> {
        self.pending.as_ref().map(|p| (p.w.cx, p.w.cz, p.st.i))
    }

    fn near_sq(&self, cx: i64, cz: i64, ex: f64, ez: f64) -> f64 {
        let c = self.o.cell;
        let dx = (cx as f64 * c + self.gx - ex).max(0.0).max(ex - ((cx + 1) as f64 * c + self.gx));
        let dz = (cz as f64 * c + self.gz - ez).max(0.0).max(ez - ((cz + 1) as f64 * c + self.gz));
        dx * dx + dz * dz
    }

    fn ordered(&self) -> Vec<(i64, Held)> {
        let mut v: Vec<(i64, Held)> = self.live.iter().map(|(k, h)| (*k, *h)).collect();
        v.sort_by_key(|(_, h)| h.seq);
        v
    }

    fn drop_cell(&mut self, key: i64, r: &mut dyn GrassSlots) {
        if let Some(h) = self.live.remove(&key) {
            r.clear_slot(h.slot);
            self.free.push(h.slot);
        }
    }

    /// shiftOrigin: the floating origin moved by `offset`; the field's grid and every slot move with it.
    pub fn shift_origin(&mut self, offset: [f64; 3], r: &mut dyn GrassSlots) {
        self.gx += offset[0];
        self.gz += offset[2];
        self.last[0] += offset[0];
        self.last[1] += offset[2];
        r.shift_slots(offset);
        self.calm = None;
        self.pending = None;
    }

    /// invalidate: the cells under a scene rect are placed again from the world as it stands now.
    pub fn invalidate(&mut self, x0: f64, z0: f64, x1: f64, z1: f64, r: &mut dyn GrassSlots) {
        let c = self.o.cell;
        let (cx0, cx1) = (((x0 - self.gx) / c).floor() as i64, ((x1 - self.gx) / c).floor() as i64);
        let (cz0, cz1) = (((z0 - self.gz) / c).floor() as i64, ((z1 - self.gz) / c).floor() as i64);
        if self.pending.as_ref().is_some_and(|p| p.w.cx >= cx0 && p.w.cx <= cx1 && p.w.cz >= cz0 && p.w.cz <= cz1) {
            self.pending = None;
        }
        for cz in cz0..=cz1 {
            for cx in cx0..=cx1 {
                self.drop_cell(cell_key(cx, cz), r);
            }
        }
    }

    fn look_due(&mut self, t: f64) -> bool {
        let period = 1000.0 / GRASS_LOOK_HZ;
        if t < self.look_owed - 1.0 {
            return false;
        }
        self.look_owed = if t - self.look_owed >= period { t + period } else { self.look_owed + period };
        true
    }

    /// slotFor: a free slot, or the farthest standing cell's when it is farther than `d`; `take` frees it.
    fn slot_for(&mut self, d: f64, take: bool, ex: f64, ez: f64, r: &mut dyn GrassSlots) -> Option<usize> {
        if let Some(&s) = self.free.last() {
            if take {
                self.free.pop();
            }
            return Some(s);
        }
        let (mut far, mut far_d) = (None, d);
        for (k, h) in self.ordered() {
            let hd = self.near_sq(h.cx, h.cz, ex, ez);
            if hd > far_d {
                (far_d, far) = (hd, Some((k, h)));
            }
        }
        let (k, h) = far?;
        if take {
            r.clear_slot(h.slot);
            self.live.remove(&k);
        }
        Some(h.slot)
    }

    fn write(&mut self, w: Want, slot: usize, placed: &GrassCell, r: &mut dyn GrassSlots) {
        r.write_slot(slot, placed);
        self.seq += 1;
        self.live.insert(w.key, Held { slot, cx: w.cx, cz: w.cz, seq: self.seq });
    }

    /// update: frees what fell out of reach and places what is missing within the frame's budget. Returns the
    /// cells missing when it began (a cell half placed counts).
    pub fn update(&mut self, ex: f64, ez: f64, ask: &mut GrassAsk, r: &mut dyn GrassSlots) -> usize {
        let cell = self.o.cell;
        if let Some((cx_, cz_, size)) = self.calm {
            let t = (self.clock)();
            if self.live.len() == size
                && (ex - cx_).abs() + (ez - cz_).abs() < cell * GRASS_CALM_CELLS
                && !self.look_due(t)
            {
                return 0;
            }
        }
        self.calm = None;
        ask.height = self.o.height;
        let (span, range) = (self.o.span, self.o.range);
        let (keep_r2, fill_r2) = (span * span, range * range);
        let k = (range / cell).ceil() as i64 + 1;
        let ecx = ((ex - self.gx) / cell).floor() as i64;
        let ecz = ((ez - self.gz) / cell).floor() as i64;
        for (key, h) in self.ordered() {
            if self.near_sq(h.cx, h.cz, ex, ez) > keep_r2 {
                self.drop_cell(key, r);
            }
        }
        if self.pending.as_ref().is_some_and(|p| self.near_sq(p.w.cx, p.w.cz, ex, ez) > fill_r2) {
            self.pending = None;
        }
        let (ux, uz) = (
            if self.last[0].is_finite() { ex - self.last[0] } else { 0.0 },
            if self.last[1].is_finite() { ez - self.last[1] } else { 0.0 },
        );
        let step = ux.hypot(uz);
        (self.last[0], self.last[1]) = (ex, ez);
        let (whole_r, due_r) = (range * GRASS_WHOLE_AT, range * GRASS_DUE_AT);
        let (whole_r2, due_r2) = (whole_r * whole_r, due_r * due_r);
        if self.pending.as_ref().is_some_and(|p| self.near_sq(p.w.cx, p.w.cz, ex, ez) <= whole_r2) {
            self.pending = None;
        }
        let (gx, gz) = (self.gx, self.gz);
        let behind = |cx: i64, cz: i64, d2: f64| -> u8 {
            let nx = ex.max(cx as f64 * cell + gx).min((cx + 1) as f64 * cell + gx) - ex;
            let nz = ez.max(cz as f64 * cell + gz).min((cz + 1) as f64 * cell + gz) - ez;
            (d2 > whole_r2 && nx * ux + nz * uz < 0.0) as u8
        };
        let due_in = |d2: f64, back: u8| {
            let d = d2.sqrt();
            if d <= due_r {
                0.0
            } else if back != 0 {
                f64::INFINITY
            } else {
                (d - due_r) / step
            }
        };
        let pending_key = self.pending.as_ref().map(|p| p.w.key);
        let mut want = Vec::new();
        for cz in ecz - k..=ecz + k {
            for cx in ecx - k..=ecx + k {
                let d = self.near_sq(cx, cz, ex, ez);
                if d > fill_r2 {
                    continue;
                }
                let key = cell_key(cx, cz);
                if !self.live.contains_key(&key) && Some(key) != pending_key {
                    want.push(Want { d, cx, cz, key, back: behind(cx, cz, d) });
                }
            }
        }
        dfo_js::sort_by(&mut want, |a, b| {
            let k = f64::from(a.back) - f64::from(b.back);
            if k != 0.0 && !k.is_nan() {
                k
            } else {
                a.d - b.d
            }
        });
        let missing = want.len() + self.pending.is_some() as usize;
        let t0 = (self.clock)();
        let gap = if self.last[2].is_finite() { (t0 - self.last[2]).min(GRASS_FRAME_GAP_MS) } else { 0.0 };
        self.last[2] = t0;
        let budget_ms = self.o.frame_ms.max(gap * GRASS_FRAME_SHARE);
        let per_frame = self.o.per_frame;
        let (mut budget, mut whole_ms) = (per_frame, 0.0);
        let (per_cell, seed) = (self.per_cell, self.o.seed);
        for item in want.iter().copied() {
            if item.d > whole_r2 || budget == 0 {
                break;
            }
            if budget < per_frame && (self.clock)() - t0 + whole_ms > budget_ms {
                break;
            }
            let Some(slot) = self.slot_for(item.d, true, ex, ez, r) else { return missing };
            let s = (self.clock)();
            let reuse = self.whole_spare.take();
            let placed = GrassCell::place(item.cx, item.cz, per_cell, seed, cell, [gx, gz], reuse, ask);
            budget -= 1;
            self.write(item, slot, &placed, r);
            self.whole_spare = Some(placed);
            whole_ms = (self.clock)() - s;
        }
        let late: Vec<Want> = want.iter().copied().filter(|w| w.d > whole_r2 && w.d <= due_r2 && w.back == 0).collect();
        let mut rim: Vec<Want> =
            want.iter().copied().filter(|w| w.d > due_r2 || (w.d > whole_r2 && w.back != 0)).collect();
        let (mut owed, mut need, mut now) = (0.0f64, 0.0f64, !late.is_empty());
        let mut owe = |d2: f64, back: u8, n: f64| {
            owed += n;
            let due = due_in(d2, back);
            if due == 0.0 {
                now = true;
            } else {
                need = need.max(owed / due.ceil());
            }
        };
        let pc = per_cell as f64;
        if let Some(p) = &self.pending {
            let pd = self.near_sq(p.w.cx, p.w.cz, ex, ez);
            owe(pd, behind(p.w.cx, p.w.cz, pd), (per_cell - p.st.i) as f64);
        }
        for w in &rim {
            owe(w.d, w.back, pc);
        }
        let mut head = 0;
        let mut o = self.pending.as_ref().map_or(0.0, |p| (per_cell - p.st.i) as f64);
        while head < rim.len() && o < need {
            head += 1;
            o += pc;
        }
        rim.splice(head..head, late);
        let mut cur = self.pending.take();
        let (mut ri, mut done, mut first, mut paced) = (0, 0.0f64, budget == per_frame, 0.0);
        while budget > 0 {
            if !first && done >= need && !(now && (self.clock)() - t0 - paced < budget_ms) {
                break;
            }
            let mut c = match cur.take() {
                Some(c) => c,
                None => {
                    if ri >= rim.len() || self.slot_for(rim[ri].d, false, ex, ez, r).is_none() {
                        break;
                    }
                    let w = rim[ri];
                    ri += 1;
                    let st = GrassCell::begin(w.cx, w.cz, per_cell, seed, cell, [gx, gz], self.rim_spare.take());
                    Pending { w, st }
                }
            };
            let i0 = c.st.i;
            let timed = now && !first && done < need;
            let s = if timed { (self.clock)() } else { 0.0 };
            let n = if first {
                GRASS_SLICE
            } else if now {
                GRASS_STEP
            } else {
                GRASS_STEP.min((need - done).ceil() as usize)
            };
            let finished = c.st.step(n, ask);
            first = false;
            done += (c.st.i - i0) as f64;
            if timed {
                paced += (self.clock)() - s;
            }
            if !finished {
                cur = Some(c);
                continue;
            }
            let d = self.near_sq(c.w.cx, c.w.cz, ex, ez);
            let Some(slot) = self.slot_for(d, true, ex, ez, r) else {
                self.rim_spare = Some(c.st);
                break;
            };
            budget -= 1;
            self.write(c.w, slot, &c.st, r);
            self.rim_spare = Some(c.st);
        }
        self.pending = cur;
        if missing == 0 && self.pending.is_none() {
            self.calm = Some((ex, ez, self.live.len()));
        }
        missing
    }
}

// ── Geometry ─────────────────────────────────────────────────────────────────────────────────────────────────

/// labBladeCorners: the blade's stacked quads, two floats a corner.
pub fn lab_blade_corners(segments: usize) -> Vec<f32> {
    let mut c = Vec::with_capacity(segments * 12);
    for seg in 0..segments {
        let (a, b) = (seg as f32 / segments as f32, (seg + 1) as f32 / segments as f32);
        c.extend_from_slice(&[0.0, a, 1.0, a, 1.0, b, 0.0, a, 1.0, b, 0.0, b]);
    }
    c
}

/// provokeFirst: each triangle turned to begin on the corner it ended on, so the corner the vertex stage computes
/// the flat values on (`vertex_index % 3 == 2`) is the provoking one under wgpu's first-vertex convention.
pub fn provoke_first(indices: &[u16]) -> Vec<u16> {
    indices.chunks_exact(3).flat_map(|t| [t[2], t[0], t[1]]).collect()
}

/// frustumPlanes: the six (unnormalized) planes of a column-major view-projection (Gribb/Hartmann).
pub fn frustum_planes(m: &Mat4) -> [f32; 24] {
    let mut out = [0.0; 24];
    for i in 0..3 {
        let o = i * 8;
        for k in 0..4 {
            out[o + k] = m[3 + k * 4] + m[i + k * 4];
            out[o + 4 + k] = m[3 + k * 4] - m[i + k * 4];
        }
    }
    out
}

/// aabbOutside: is the box [x0, y0, z0, x1, y1, z1] wholly behind one plane?
pub fn aabb_outside(planes: &[f32; 24], b: &[f64; 6]) -> bool {
    planes.chunks_exact(4).any(|p| {
        let (a, bb, c, d) = (p[0] as f64, p[1] as f64, p[2] as f64, p[3] as f64);
        let px = if a >= 0.0 { b[3] } else { b[0] };
        let py = if bb >= 0.0 { b[4] } else { b[1] };
        let pz = if c >= 0.0 { b[5] } else { b[2] };
        a * px + bb * py + c * pz + d < 0.0
    })
}

// ── The pass ─────────────────────────────────────────────────────────────────────────────────────────────────

/// The grass style row's word: the lab's smooth blade, the pixel tuft, or the meadow's cards (any other word).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrassStyle {
    Smooth,
    Pixel,
    Meadow,
}

impl GrassStyle {
    pub fn of(word: &str) -> GrassStyle {
        match word {
            "smooth" => GrassStyle::Smooth,
            "pixel" => GrassStyle::Pixel,
            _ => GrassStyle::Meadow,
        }
    }
}

/// The frame's fog as the terrain takes it (renderer.setFog's state).
#[derive(Clone, Copy, Debug)]
pub struct GrassFog {
    /// 0 none, 1 linear, 2 exp, 3 exp2.
    pub mode: u32,
    pub density: f32,
    pub range: [f32; 2],
    pub color: [f32; 3],
    pub cam_pos: [f32; 3],
}

/// One frame's draw of the field: the view, the light (display colours), the wind and the style.
#[derive(Clone, Debug)]
pub struct GrassFrame {
    /// proj * view in wgpu's depth range.
    pub vp: Mat4,
    pub eye: [f32; 3],
    pub time: f32,
    pub range: f32,
    pub style: GrassStyle,
    pub sun_dir: [f32; 3],
    pub sun_col: [f32; 3],
    pub sun_scale: f32,
    pub amb: [f32; 3],
    pub dim: f32,
    pub moon_dir: [f32; 3],
    pub moon_col: [f32; 3],
    pub moon_scale: f32,
    /// The sky's wind, and whether the field sways with the trees.
    pub wind_v: [f32; 2],
    pub sway: bool,
    /// Enhanced Lighting's lane: its exposure times the eye's adaptation; None the classic lane.
    pub lane: Option<f32>,
    pub fog: Option<GrassFog>,
    /// The player's light: position and reach, and its display colour.
    pub indirect: Option<([f32; 4], [f32; 3])>,
    /// The frame's lanterns: position and reach, and display colour (at most GRASS_MAX_LIGHTS are read).
    pub points: Vec<([f32; 4], [f32; 3])>,
    /// The colour target's height in pixels, so the fade's ordered dither counts rows from the bottom as GL does
    /// (0: from the top).
    pub target_height: f32,
}

impl Default for GrassFrame {
    fn default() -> Self {
        GrassFrame {
            vp: crate::scene::IDENTITY,
            eye: [0.0; 3],
            time: 0.0,
            range: LAB_GRASS.range as f32,
            style: GrassStyle::Meadow,
            sun_dir: [0.0, 1.0, 0.0],
            sun_col: [1.0; 3],
            sun_scale: 1.0,
            amb: [0.5; 3],
            dim: 1.0,
            moon_dir: [0.0, 1.0, 0.0],
            moon_col: [1.0; 3],
            moon_scale: 0.0,
            wind_v: [0.0; 2],
            sway: true,
            lane: None,
            fog: None,
            indirect: None,
            points: Vec::new(),
            target_height: 0.0,
        }
    }
}

/// What the last draw submitted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GrassDrawn {
    pub slots: usize,
    pub blades: usize,
    pub kept: usize,
    pub far_slots: usize,
    pub card_slots: usize,
    pub cards_far_slots: usize,
}

const FRAME_FLOATS: usize = 16 + 4 * 19 + 4 * GRASS_MAX_LIGHTS * 2 + ART_FLOATS;
/// The art set's uniforms at the frame's end: its pick's mode, then MEADOW_SLOTS variants (scale, stiff, sway), boxes
/// (u0, u1, v0, v1) and ladder steps (variant, poor share, lush share).
const ART_FLOATS: usize = 4 + 4 * MEADOW_SLOTS * 3;

/// The art set's uniforms (ART_FLOATS): the vertex stage's per-variant ladders, read by index.
fn art_uniforms(art: &GrassArt) -> Vec<f32> {
    let mut u = Vec::with_capacity(ART_FLOATS);
    let ladder = art.ladder.as_deref().unwrap_or(&[]);
    let last = ladder.last().map_or(0.0, |l| l.0 as f32);
    u.extend([art.ladder.is_some() as u32 as f32, ladder.len().saturating_sub(1) as f32, last, 0.0]);
    for k in 0..MEADOW_SLOTS {
        u.extend(art.variants.get(k).map_or([0.0; 4], |v| [v.scale as f32, v.stiff as f32, v.sway as f32, 0.0]));
    }
    for k in 0..MEADOW_SLOTS {
        u.extend(art.boxes.get(k).map_or([0.0; 4], |b| [b.u0, b.u1, b.v0, b.v1].map(|v| v as f32)));
    }
    for k in 0..MEADOW_SLOTS {
        u.extend(ladder.get(k).map_or([0.0; 4], |l| [l.0 as f32, l.1 as f32, l.2 as f32, 0.0]));
    }
    u
}
const SLOT_STRIDE: u64 = 256;

#[derive(Clone, Copy)]
enum Geo {
    Near,
    Far,
    Cards,
    CardsFar,
}

struct Corners {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    count: u32,
}

#[derive(Clone, Copy)]
struct DrawCall {
    slot: usize,
    geo: Geo,
    budget: u32,
}

/// src/render/labGrass.js LabGrassRenderer: the field's slots on the GPU and its draw. Make it once, size it through
/// [`GrassSlots`] (a [`GrassField`] does), [`LabGrassPass::set`] each frame, then [`LabGrassPass::draw`] inside
/// the world's colour pass (after the opaque world, depth on).
pub struct LabGrassPass {
    blended: wgpu::RenderPipeline,
    opaque: wgpu::RenderPipeline,
    frame_buf: wgpu::Buffer,
    frame_bg: wgpu::BindGroup,
    slot_layout: wgpu::BindGroupLayout,
    slot_buf: Option<wgpu::Buffer>,
    slot_bg: Option<wgpu::BindGroup>,
    px_sheet: wgpu::BindGroup,
    meadow_sheet: wgpu::BindGroup,
    geos: [Corners; 4],
    lanes: Option<[wgpu::Buffer; 3]>,
    pending_writes: Vec<(usize, SlotPack)>,
    pub per_cell: usize,
    pub slots: usize,
    height: f64,
    slot_box: Vec<Option<[f64; 6]>>,
    slot_count: Vec<usize>,
    slot_frame: Vec<f64>,
    slot_span: Vec<f32>,
    slot_card_h: Vec<f64>,
    slot_card_rise: Vec<f64>,
    slot_card_tilt: Vec<f64>,
    art_top: f64,
    art_reach: f64,
    art_wind_reach: f64,
    px_variants: f32,
    tones: [[f64; 3]; 4],
    tones_classic: [[f64; 3]; 4],
    art_ground: [f64; 3],
    art_ground_classic: [f64; 3],
    art_green: [f64; 3],
    art_hue: f32,
    art: Vec<f32>,
    calls: Vec<DrawCall>,
    style: GrassStyle,
    pub drawn: GrassDrawn,
}

fn sheet_texture(device: &wgpu::Device, queue: &wgpu::Queue, mips: &[SheetLevel]) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("grass sheet"),
        size: wgpu::Extent3d { width: mips[0].width as u32, height: mips[0].height as u32, depth_or_array_layers: 1 },
        mip_level_count: mips.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (i, m) in mips.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: i as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &m.data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(m.width as u32 * 4),
                rows_per_image: Some(m.height as u32),
            },
            wgpu::Extent3d { width: m.width as u32, height: m.height as u32, depth_or_array_layers: 1 },
        );
    }
    tex.create_view(&Default::default())
}

fn corners(device: &wgpu::Device, verts: &[f32], indices: &[u16]) -> Corners {
    use crate::renderer::buffer;
    let mut idx = provoke_first(indices);
    if idx.len() % 2 == 1 {
        idx.push(0); // wgpu's copy alignment; never drawn (`count` is the list's own)
    }
    Corners {
        vbuf: buffer(device, bytemuck::cast_slice(verts), wgpu::BufferUsages::VERTEX),
        ibuf: buffer(device, bytemuck::cast_slice(&idx), wgpu::BufferUsages::INDEX),
        count: indices.len() as u32,
    }
}

/// A blade's corners as the cards' layout (x, y, the card's turn 0).
fn blade_geo(device: &wgpu::Device, segments: usize) -> Corners {
    let c = lab_blade_corners(segments);
    let verts: Vec<f32> = c.chunks_exact(2).flat_map(|p| [p[0], p[1], 0.0]).collect();
    let list: Vec<u16> = (0..(c.len() / 2) as u16).collect();
    corners(device, &verts, &list)
}

impl LabGrassPass {
    /// The pass for colour targets of `format` (depth: the renderer's DEPTH_FORMAT).
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> LabGrassPass {
        LabGrassPass::with_art(device, queue, format, &GrassArt::meadow())
    }

    /// The pass wearing `art` in its sprite style (the jungle floor's second field wears its own set).
    pub fn with_art(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        art: &GrassArt,
    ) -> LabGrassPass {
        use crate::renderer::{pipeline, PipeDesc};
        let vf = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let frame_layout = crate::renderer::uniform_layout(device, vf);
        let slot_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("grass slot"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(64),
                },
                count: None,
            }],
        });
        let sheet_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("grass sheet"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("lab grass"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/lab_grass.wgsl").into()),
        });
        let (corner, pa, pb, pc) = (
            wgpu::vertex_attr_array![0 => Float32x2, 3 => Float32],
            wgpu::vertex_attr_array![1 => Unorm16x4],
            wgpu::vertex_attr_array![2 => Unorm8x4],
            wgpu::vertex_attr_array![4 => Unorm8x4],
        );
        let inst = |attributes, array_stride| wgpu::VertexBufferLayout {
            array_stride,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes,
        };
        let buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: 12,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &corner,
            }),
            Some(inst(&pa, 8)),
            Some(inst(&pb, 4)),
            Some(inst(&pc, 4)),
        ];
        let layouts = [&frame_layout, &slot_layout, &sheet_layout];
        let pipe = |label, blend| {
            pipeline(
                device,
                format,
                PipeDesc {
                    label,
                    module: &module,
                    layouts: &layouts,
                    buffers: &buffers,
                    cull: None, // a blade is one quad seen from both sides
                    depth_write: true,
                    depth_compare: wgpu::CompareFunction::Less,
                    blend,
                },
            )
        };
        let blended = pipe("lab grass (smooth)", Some(wgpu::BlendState::ALPHA_BLENDING));
        let opaque = pipe("lab grass (sprites)", None);
        let (frame_buf, frame_bg) = crate::renderer::uniform_group(device, &frame_layout, &vec![0u8; FRAME_FLOATS * 4]);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("grass sheet"),
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let sheet = |mips: &[SheetLevel]| {
            let view = sheet_texture(device, queue, mips);
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("grass sheet"),
                layout: &sheet_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
                ],
            })
        };
        let px_mips = default_tuft_mips();
        let px_sheet = sheet(&px_mips);
        let meadow_sheet = sheet(&build_meadow_mips(art.atlas.clone()));
        let geos = [
            blade_geo(device, 5),
            blade_geo(device, GRASS_FAR_SEGMENTS),
            corners(device, &meadow_card_corners(MEADOW_CARDS, MEADOW_CARDS), &meadow_card_indices(MEADOW_CARDS)),
            corners(
                device,
                &meadow_card_corners(MEADOW_CARDS_FAR, MEADOW_CARDS),
                &meadow_card_indices(MEADOW_CARDS_FAR),
            ),
        ];
        let (art_top, art_reach, art_wind_reach) = card_measures(&art.variants, &art.boxes);
        let green = art.green;
        LabGrassPass {
            blended,
            opaque,
            frame_buf,
            frame_bg,
            slot_layout,
            slot_buf: None,
            slot_bg: None,
            px_sheet,
            meadow_sheet,
            geos,
            lanes: None,
            pending_writes: Vec::new(),
            per_cell: 0,
            slots: 0,
            height: LAB_GRASS.height,
            slot_box: Vec::new(),
            slot_count: Vec::new(),
            slot_frame: Vec::new(),
            slot_span: Vec::new(),
            slot_card_h: Vec::new(),
            slot_card_rise: Vec::new(),
            slot_card_tilt: Vec::new(),
            art_top,
            art_reach,
            art_wind_reach,
            px_variants: PX_VARIANTS as f32,
            tones: GRASS_TONES,
            tones_classic: GRASS_TONES_CLASSIC,
            art_ground: meadow_art_ground(GRASS_TONES[1], green),
            art_ground_classic: meadow_art_ground(GRASS_TONES_CLASSIC[1], green),
            art_green: green,
            art_hue: art.hue as f32,
            art: art_uniforms(art),
            calls: Vec::new(),
            style: GrassStyle::Meadow,
            drawn: GrassDrawn::default(),
        }
    }

    /// setTones: the four tones a lane paints with, and the meadow's art ground anchored to the middle one.
    pub fn set_tones(&mut self, tones: [[f64; 3]; 4], classic: bool) {
        let ground = meadow_art_ground(tones[1], self.art_green);
        if classic {
            (self.tones_classic, self.art_ground_classic) = (tones, ground);
        } else {
            (self.tones, self.art_ground) = (tones, ground);
        }
    }

    /// The slot buffers' lanes are made on the first [`LabGrassPass::set`] after a resize (the field sizes the
    /// slots through [`GrassSlots`], which has no device).
    fn ensure_buffers(&mut self, device: &wgpu::Device) {
        if self.lanes.is_some() || self.slots == 0 {
            return;
        }
        let n = (self.slots * self.per_cell) as u64;
        let lane = |bytes: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("grass lane"),
                size: (n * bytes).max(4),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        self.lanes = Some([lane(8), lane(4), lane(4)]);
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("grass slots"),
            size: self.slots as u64 * SLOT_STRIDE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.slot_bg = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("grass slots"),
            layout: &self.slot_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &buf,
                    offset: 0,
                    size: wgpu::BufferSize::new(64),
                }),
            }],
        }));
        self.slot_buf = Some(buf);
    }

    /// _cellLights: the frame's lights whose reach meets the box, nearest first, at most GRASS_CELL_LIGHTS.
    fn cell_lights(points: &[([f32; 4], [f32; 3])], b: &[f64; 6]) -> Vec<i32> {
        let mut kept: Vec<(f64, i32)> = Vec::with_capacity(GRASS_CELL_LIGHTS);
        for (i, (p, _)) in points.iter().enumerate().take(GRASS_MAX_LIGHTS) {
            let (x, y, z, r) = (p[0] as f64, p[1] as f64, p[2] as f64, p[3] as f64);
            let dx = (b[0] - x).max(0.0).max(x - b[3]);
            let dy = (b[1] - y).max(0.0).max(y - b[4]);
            let dz = (b[2] - z).max(0.0).max(z - b[5]);
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2.is_nan() || d2 >= r * r {
                continue;
            }
            if kept.len() == GRASS_CELL_LIGHTS && d2 >= kept[GRASS_CELL_LIGHTS - 1].0 {
                continue;
            }
            if kept.len() == GRASS_CELL_LIGHTS {
                kept.pop();
            }
            let at = kept.partition_point(|(d, _)| *d <= d2);
            kept.insert(at, (d2, i as i32));
        }
        kept.into_iter().map(|(_, i)| i).collect()
    }

    /// The frame: uploads what the field wrote since the last one, the frame's uniforms, and which slots draw
    /// (culled to the view and the range, nearest first in a sprite style) with their level of detail and prefix.
    pub fn set(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, f: &GrassFrame) {
        self.ensure_buffers(device);
        self.calls.clear();
        self.drawn = GrassDrawn::default();
        let writes = std::mem::take(&mut self.pending_writes);
        let (Some(lanes), Some(slot_buf)) = (self.lanes.clone(), self.slot_buf.clone()) else { return };
        for (slot, p) in writes {
            if p.count == 0 {
                continue;
            }
            let base = (slot * self.per_cell) as u64;
            queue.write_buffer(&lanes[0], base * 8, bytemuck::cast_slice(&p.a));
            queue.write_buffer(&lanes[1], base * 4, &p.b);
            queue.write_buffer(&lanes[2], base * 4, &p.c);
        }
        self.style = f.style;
        let pixel = f.style != GrassStyle::Smooth;
        let meadow = f.style == GrassStyle::Meadow;
        let lane = f.lane.is_some();
        let wind = if f.sway { f.wind_v } else { [0.0; 2] };
        let card_reach = self.art_reach + self.art_wind_reach * (wind[0] as f64).hypot(wind[1] as f64);
        let c3 = |c: [f32; 3]| if lane { c.map(|v| el_decode(v as f64) as f32) } else { c };
        let v4 = |a: [f32; 3], w: f32| [a[0], a[1], a[2], w];
        let tones = if lane { self.tones } else { self.tones_classic };
        let art_ground = if lane { self.art_ground } else { self.art_ground_classic };
        let fog =
            f.fog.unwrap_or(GrassFog { mode: 0, density: 0.0, range: [1e9, 1e9], color: [1.0; 3], cam_pos: f.eye });
        let (ind, ind_col) = f.indirect.unwrap_or(([0.0; 4], [0.0; 3]));
        let mut u: Vec<f32> = Vec::with_capacity(FRAME_FLOATS);
        u.extend_from_slice(&f.vp);
        u.extend(v4(f.eye, f.range));
        u.extend(v4(f.sun_dir, f.sun_scale));
        u.extend(v4(f.moon_dir, f.moon_scale));
        u.extend([wind[0], wind[1], f.time, meadow as u32 as f32]);
        let hs = height_span(self.height).max(1e-6);
        u.extend([height_floor(self.height) as f32, hs as f32, WIDTH_MIN as f32, WIDTH_SPAN as f32]);
        u.extend(v4(c3(f.amb), f.dim));
        u.extend(v4(c3(f.sun_col), lane as u32 as f32));
        u.extend(v4(c3(f.moon_col), f.lane.unwrap_or(1.0)));
        for t in tones {
            u.extend(v4(t.map(|v| v as f32), 0.0));
        }
        u.extend(v4(art_ground.map(|v| v as f32), self.art_hue));
        let variants = if meadow { MEADOW_SLOTS as f32 } else { self.px_variants };
        u.extend([pixel as u32 as f32, variants, PX_RAMP_STEPS, PX_TINT_BANDS]);
        u.extend(v4(fog.color, fog.mode as f32));
        u.extend([fog.density, fog.range[0], fog.range[1], f.target_height]);
        u.extend(v4(fog.cam_pos, 0.0));
        u.extend(ind);
        u.extend(v4(c3(ind_col), 0.0));
        let points = &f.points[..f.points.len().min(GRASS_MAX_LIGHTS)];
        for k in 0..GRASS_MAX_LIGHTS {
            u.extend(points.get(k).map_or([0.0; 4], |p| p.0));
        }
        for k in 0..GRASS_MAX_LIGHTS {
            u.extend(points.get(k).map_or([0.0; 4], |p| v4(c3(p.1), 0.0)));
        }
        u.extend_from_slice(&self.art);
        debug_assert_eq!(u.len(), FRAME_FLOATS);
        queue.write_buffer(&self.frame_buf, 0, bytemuck::cast_slice(&u));

        // _drawVisibleSlots: the cells in view, then their draws.
        let planes = frustum_planes(&f.vp);
        let (eye, range) = ([f.eye[0] as f64, f.eye[1] as f64, f.eye[2] as f64], f.range as f64);
        let mut shown: Vec<(usize, f64)> = Vec::new();
        for (slot, b) in self.slot_box.iter().enumerate() {
            let Some(b) = b else { continue };
            let dx = (b[0] - eye[0]).max(0.0).max(eye[0] - b[3]);
            let dz = (b[2] - eye[2]).max(0.0).max(eye[2] - b[5]);
            if dx * dx + dz * dz > range * range {
                continue;
            }
            let seen = if meadow {
                let r = self.slot_card_h[slot] * card_reach;
                let t = r * self.slot_card_tilt[slot];
                [b[0] - r, b[1] - t, b[2] - r, b[3] + r, b[4] + self.slot_card_rise[slot] + t, b[5] + r]
            } else {
                *b
            };
            if aabb_outside(&planes, &seen) || self.slot_count[slot] == 0 {
                continue;
            }
            shown.push((slot, (dx * dx + dz * dz).sqrt()));
        }
        if pixel {
            dfo_js::sort_by(&mut shown, |a, b| a.1 - b.1); // stable: one distance keeps the slots' order
        }
        let mut block = [0u8; SLOT_STRIDE as usize];
        for (slot, dn) in shown {
            let n = self.slot_count[slot];
            let fade = 1.0 - smoothstep(range * 0.55, range, dn);
            let per_tuft = if meadow { MEADOW_BLADES_PER_TUFT } else { PX_BLADES_PER_TUFT };
            let m = if pixel { n.div_ceil(per_tuft) } else { n };
            let budget = m.min((m as f64 * fade * 1.15).ceil() as usize);
            if budget == 0 {
                continue;
            }
            let far = pixel || dn > range * GRASS_FAR_AT;
            let cards_far = dn > range * (MEADOW_NEAR_AT + MEADOW_NEAR_BAND);
            let geo = match (meadow, cards_far, far) {
                (true, true, _) => Geo::CardsFar,
                (true, false, _) => Geo::Cards,
                (false, _, true) => Geo::Far,
                (false, _, false) => Geo::Near,
            };
            let fr = &self.slot_frame[slot * 4..slot * 4 + 4];
            let lights = if points.is_empty() {
                Vec::new()
            } else {
                Self::cell_lights(points, self.slot_box[slot].as_ref().unwrap())
            };
            let mut idx = [-1i32; GRASS_CELL_LIGHTS];
            idx[..lights.len()].copy_from_slice(&lights);
            let head: [f32; 8] = [
                fr[0] as f32,
                fr[1] as f32,
                fr[2] as f32,
                fr[3] as f32,
                m as f32,
                self.slot_span[slot],
                lights.len() as f32,
                0.0,
            ];
            block[..32].copy_from_slice(bytemuck::cast_slice(&head));
            block[32..64].copy_from_slice(bytemuck::cast_slice(&idx));
            queue.write_buffer(&slot_buf, slot as u64 * SLOT_STRIDE, &block[..64]);
            self.calls.push(DrawCall { slot, geo, budget: budget as u32 });
            let d = &mut self.drawn;
            d.slots += 1;
            d.blades += budget;
            d.kept += n;
            match geo {
                Geo::Cards => d.card_slots += 1,
                Geo::CardsFar => {
                    d.card_slots += 1;
                    d.cards_far_slots += 1
                }
                Geo::Far => d.far_slots += 1,
                Geo::Near => {}
            }
        }
    }

    /// The field's draws, into a pass whose colour target is this pass's format and whose depth is the world's.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let (Some(lanes), Some(slot_bg)) = (&self.lanes, &self.slot_bg) else { return };
        if self.calls.is_empty() {
            return;
        }
        pass.set_pipeline(if self.style == GrassStyle::Smooth { &self.blended } else { &self.opaque });
        pass.set_bind_group(0, &self.frame_bg, &[]);
        let sheet = if self.style == GrassStyle::Meadow { &self.meadow_sheet } else { &self.px_sheet };
        pass.set_bind_group(2, sheet, &[]);
        for c in &self.calls {
            let g = &self.geos[c.geo as usize];
            pass.set_vertex_buffer(0, g.vbuf.slice(..));
            pass.set_index_buffer(g.ibuf.slice(..), wgpu::IndexFormat::Uint16);
            let base = (c.slot * self.per_cell) as u64;
            pass.set_vertex_buffer(1, lanes[0].slice(base * 8..));
            pass.set_vertex_buffer(2, lanes[1].slice(base * 4..));
            pass.set_vertex_buffer(3, lanes[2].slice(base * 4..));
            pass.set_bind_group(1, slot_bg, &[(c.slot as u64 * SLOT_STRIDE) as u32]);
            pass.draw_indexed(0..g.count, 0, 0..c.budget);
        }
    }
}

impl GrassSlots for LabGrassPass {
    fn alloc_slots(&mut self, per_cell: usize, slots: usize, cell: f64, height: f64) {
        let _ = cell; // the slot's own span decodes its blades (writeSlot), not the cell's size
        (self.per_cell, self.slots, self.height) = (per_cell, slots, height);
        self.lanes = None;
        self.slot_buf = None;
        self.slot_bg = None;
        self.pending_writes.clear();
        self.slot_box = vec![None; slots];
        self.slot_count = vec![0; slots];
        self.slot_frame = vec![0.0; slots * 4];
        self.slot_span = vec![0.0; slots];
        self.slot_card_h = vec![0.0; slots];
        self.slot_card_rise = vec![0.0; slots];
        self.slot_card_tilt = vec![0.0; slots];
    }

    fn write_slot(&mut self, slot: usize, placed: &GrassCell) {
        let p = pack_slot(placed, self.height, self.art_top);
        self.slot_box[slot] = p.bbox;
        self.slot_count[slot] = p.count;
        self.slot_frame[slot * 4..slot * 4 + 4].copy_from_slice(&p.frame);
        self.slot_span[slot] = p.span;
        (self.slot_card_h[slot], self.slot_card_rise[slot], self.slot_card_tilt[slot]) =
            (p.card_h, p.card_rise, p.card_tilt);
        self.pending_writes.retain(|(s, _)| *s != slot);
        self.pending_writes.push((slot, p));
    }

    fn clear_slot(&mut self, slot: usize) {
        self.slot_box[slot] = None;
        self.slot_count[slot] = 0;
    }

    fn shift_slots(&mut self, offset: [f64; 3]) {
        for s in 0..self.slots {
            let f = &mut self.slot_frame[s * 4..s * 4 + 4];
            f[0] += offset[0];
            f[1] += offset[2];
            f[2] += offset[1];
            if let Some(b) = &mut self.slot_box[s] {
                for k in 0..6 {
                    b[k] += offset[k % 3];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grass_art::{meadow_boxes, MEADOW_VARIANTS};

    fn fnv(b: &[u8]) -> u32 {
        b.iter().fold(0x811c9dc5u32, |h, &v| (h ^ v as u32).wrapping_mul(0x01000193))
    }
    fn f32s(v: &[f32]) -> u32 {
        fnv(bytemuck::cast_slice(v))
    }

    // Pins from src/render/labGrass.js run under Node (the same inputs).
    #[test]
    fn the_numbers_are_the_js_numbers() {
        assert_eq!(
            (grass_cell_seed(3, -7, LAB_GRASS.seed), grass_cell_seed(-12, 40, LAB_GRASS.seed)),
            (1782808333, 1522241898)
        );
        assert_eq!(grass_clump(12.5, -33.25), 0.7103786460101027);
        assert_eq!(grass_clump(-400.1, 81.7), 0.4344035656152787);
        assert_eq!(pack_height_slope(0.5, 0.1, -0.3, 7), 33734);
        assert_eq!(pack_height_slope(1.0, 0.9, 0.9, 3), 65206);
        assert_eq!(pack_height_slope(0.0, f64::NAN, 0.0, 0), 0);
        assert_eq!(disc_slot_count(LAB_GRASS.span, GRASS_CELL, 240), 394);
        assert_eq!(grass_per_cell(LAB_GRASS.density, LAB_GRASS.density_span, GRASS_CELL), 6122);
        assert_eq!(lab_blade_corners(2)[..12], [0.0, 0.0, 1.0, 0.0, 1.0, 0.5, 0.0, 0.0, 1.0, 0.5, 0.0, 0.5]);
        assert_eq!(provoke_first(&[0, 1, 2, 3, 0, 2]), [2, 0, 1, 2, 3, 0]);
    }

    fn ask_cell() -> GrassCell {
        let mut keep = |x: f64, z: f64| {
            if (x.floor() as i64 + z.floor() as i64) % 7 == 0 {
                None
            } else {
                Some(x * 0.01 + z * 0.02)
            }
        };
        let mut ground = |x: f64, _z: f64| Some([0.2 + x * 0.001, 0.3, 0.1]);
        let mut slope = |_x: f64, z: f64| Some([0.1, 0.9, -0.2 + z * 0.001]);
        let mut ask = GrassAsk {
            keep: &mut keep,
            ground: Some(&mut ground as AtFn),
            slope: Some(&mut slope as AtFn),
            height: 38.0,
        };
        GrassCell::place(2, -3, 6122, LAB_GRASS.seed, GRASS_CELL, [0.0, 0.0], None, &mut ask)
    }

    #[test]
    fn a_cell_grows_the_js_blades() {
        let c = ask_cell();
        assert_eq!(c.count, 5232);
        assert_eq!(
            (f32s(&c.inst), f32s(&c.inst2), f32s(&c.root_y), f32s(&c.ground), f32s(&c.slope)),
            (3499686781, 979900339, 723997459, 1489707690, 2325968218)
        );
    }

    #[test]
    fn a_cell_in_slices_is_the_same_bytes() {
        let whole = ask_cell();
        let mut keep = |x: f64, z: f64| {
            if (x.floor() as i64 + z.floor() as i64) % 7 == 0 {
                None
            } else {
                Some(x * 0.01 + z * 0.02)
            }
        };
        let mut ground = |x: f64, _z: f64| Some([0.2 + x * 0.001, 0.3, 0.1]);
        let mut slope = |_x: f64, z: f64| Some([0.1, 0.9, -0.2 + z * 0.001]);
        let mut ask = GrassAsk {
            keep: &mut keep,
            ground: Some(&mut ground as AtFn),
            slope: Some(&mut slope as AtFn),
            height: 38.0,
        };
        let mut c = GrassCell::begin(2, -3, 6122, LAB_GRASS.seed, GRASS_CELL, [0.0, 0.0], Some(whole.clone()));
        while !c.step(1500, &mut ask) {}
        assert_eq!((c.inst, c.count), (whole.inst, whole.count));
    }

    #[test]
    fn the_pack_is_the_js_pack() {
        let p = pack_slot(&ask_cell(), 38.0, card_measures(&MEADOW_VARIANTS, &meadow_boxes()).0);
        let b = p.bbox.unwrap();
        assert_eq!(b[0], 59.860965728759766);
        assert_eq!(b[4], 0.3471735715866089);
        assert_eq!(p.frame, [59.860965728759766, -90.25569152832031, -1.1961387395858765, 1.5433123111724854]);
        assert_eq!(p.span, 30.572_723);
        assert_eq!((p.card_h, p.card_rise), (0.7152941176470589, 0.887595748200136));
        assert!((p.card_tilt - 0.3333333333333334).abs() < 1e-15);
        assert_eq!((fnv(bytemuck::cast_slice(&p.a)), fnv(&p.b), fnv(&p.c)), (2779192893, 236281001, 96175378));
    }

    #[test]
    fn the_light_is_grass_lits() {
        let light = GrassLight {
            sun_dir: [0.3, 0.8, 0.2],
            amb: [0.4, 0.4, 0.5],
            sun_col: [1.0, 0.9, 0.8],
            sun_scale: 0.8,
            normal: Some([0.1, 0.95, 0.0]),
            points: vec![GrassPoint { at: [1.0, 1.0, 0.0], range: 5.0, color: [1.0, 0.5, 0.2] }],
            ..Default::default()
        };
        let c = grass_lit([0.2, 0.3, 0.1], 0.7, &light, false, 1.0, None);
        let js = [0.3347814854472991, 0.4347600211011628, 0.11649488528937159];
        assert!((0..3).all(|i| (c[i] - js[i]).abs() < 1e-14), "{c:?}");
        let lane = GrassLight { normal: None, points: vec![], ..light };
        let c = grass_lit([0.2, 0.3, 0.1], 0.7, &lane, true, 1.3, None);
        let js = [0.2947741116616915, 0.42305788768102964, 0.11323200318886212];
        assert!((0..3).all(|i| (c[i] - js[i]).abs() < 1e-14), "{c:?}");
    }

    #[test]
    fn the_records_are_the_js_records() {
        let sq = |c: [u8; 3]| [c[0], c[1], c[2], 255].repeat(64);
        let raw = [[30, 40, 150], [110, 80, 50], [50, 90, 40], [100, 100, 100], [52, 88, 44], [105, 82, 52]].map(sq);
        let t: Vec<Tile> = raw.iter().map(|c| Tile { width: 8, height: 8, colors: c }).collect();
        assert_eq!(grass_records_of(&t), [2, 4]);
        assert_eq!(floor_records_of(&t), [1, 2, 4, 5]);
        assert_eq!(tile_mean_colour(&t[4]), [0.20392156862745098, 0.34509803921568627, 0.17254901960784313]);
    }

    struct Recorder {
        writes: Vec<usize>,
        clears: Vec<usize>,
    }
    impl GrassSlots for Recorder {
        fn alloc_slots(&mut self, _: usize, _: usize, _: f64, _: f64) {}
        fn write_slot(&mut self, slot: usize, _: &GrassCell) {
            self.writes.push(slot);
        }
        fn clear_slot(&mut self, slot: usize) {
            self.clears.push(slot);
        }
        fn shift_slots(&mut self, _: [f64; 3]) {}
    }

    #[test]
    fn the_field_fills_nearest_first_and_frees_what_falls_out() {
        let mut rec = Recorder { writes: vec![], clears: vec![] };
        let o = FieldOptions { density: 20_000.0, range: 60.0, span: 75.0, ..Default::default() };
        let mut field = GrassField::new(&mut rec, o, Box::new(|| 0.0));
        let mut keep = |_x: f64, _z: f64| Some(0.0);
        let mut ask = GrassAsk { keep: &mut keep, ground: None, slope: None, height: 38.0 };
        let mut frames = 0;
        while field.update(0.0, 0.0, &mut ask, &mut rec) > 0 {
            frames += 1;
            assert!(frames < 200, "the field never filled");
        }
        let filled = field.live();
        assert!(filled > 0 && filled <= field.slots);
        // walk far: every cell falls out and is freed
        field.update(10_000.0, 0.0, &mut ask, &mut rec);
        assert_eq!(rec.clears.len(), filled);
    }
}
