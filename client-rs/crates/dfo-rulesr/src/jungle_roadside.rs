//! The jungle's roadside pairs (src/world/jungle/jungleRoadside.js): the owner's three pairs as measured
//! ([`JUNGLE_PAIR_MEASURES`], a constant of their files), the roadside's numbers, the drawn ground's lowest under a disc
//! and highest over a polygon, and the pairs a pixel stands astride its table's roads ([`stand_pairs`]).
//!
//! readPair and measurePair read the owner's OBJ files and their pictures to make the table (the node tests hold the
//! table to them): DRAWING, the measuring of meshes, not a rule the client runs.

use dfo_motor::jsmath::{acos, atan2, cos, hypot2, sin};
use dfo_scene::jungle::models::JUNGLE_SPECIES;
use dfo_terrain::nature::{tile_draw, walk_ground_at};
use dfo_terrain::pathdata::Paths;
use dfo_terrain::roadband::{road_room, ARMS, PATH_HALF_M};
use dfo_terrain::sampler::{HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE};
use dfo_terrain::tiles::WORLD_MAP_TILE_DIM;

/// A pair: its key, its file, and its two trees' species (the mahogany first).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JunglePair {
    pub key: &'static str,
    pub file: &'static str,
    pub trees: [usize; 2],
}

/// JUNGLE_PAIRS.
pub const JUNGLE_PAIRS: [JunglePair; 3] = [
    JunglePair { key: "leaning", file: "pine", trees: [4, 1] },
    JunglePair { key: "fig", file: "pine-1", trees: [4, 2] },
    JunglePair { key: "sunk", file: "pine2", trees: [4, 1] },
];

/// pairRecord: the record a pair's half is keyed by in the jungle's door.
pub fn pair_record(p: &JunglePair, side: usize) -> String {
    format!("jungle-pair-{}.{side}", p.key)
}

/// A pair as it stands, measured (metres at the owner's size).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairMeasure {
    pub roots: [[f64; 2]; 2],
    pub base: [f64; 2],
    pub feet: [f64; 2],
    pub height: f64,
    pub over: f64,
    pub reach: f64,
    pub under: &'static [[f64; 3]],
}

const LEANING_UNDER: [[f64; 3]; 61] = [
    [6.09, -4.3, 5.83],
    [5.61, -4.43, 5.81],
    [5.13, -4.57, 5.8],
    [5.0, -4.08, 5.8],
    [4.64, -4.7, 6.35],
    [3.55, -4.48, 5.77],
    [3.07, -4.61, 5.77],
    [2.58, -4.74, 5.77],
    [2.45, -4.26, 5.76],
    [1.97, -4.39, 5.76],
    [2.1, -4.87, 5.99],
    [1.62, -5.0, 6.43],
    [-1.06, -4.69, 6.41],
    [-1.54, -4.82, 6.41],
    [3.2, -5.09, 6.5],
    [3.68, -4.96, 6.59],
    [-0.93, -5.17, 6.61],
    [2.71, -5.22, 6.69],
    [-1.41, -5.3, 6.68],
    [2.23, -5.35, 6.94],
    [1.14, -5.13, 6.93],
    [-1.89, -5.44, 6.96],
    [0.65, -5.26, 7.1],
    [1.75, -5.48, 7.18],
    [0.17, -5.39, 7.33],
    [1.27, -5.61, 7.41],
    [-0.79, -5.66, 7.5],
    [-1.28, -5.79, 7.64],
    [0.78, -5.75, 7.72],
    [0.3, -5.88, 7.88],
    [-1.76, -5.92, 7.86],
    [-2.11, -0.83, 7.98],
    [-2.24, -0.35, 7.85],
    [-2.37, 0.13, 7.73],
    [-2.5, 0.62, 7.6],
    [-2.63, 1.1, 7.46],
    [-2.76, 1.58, 7.43],
    [-2.89, 2.06, 7.5],
    [-3.02, 2.55, 7.59],
    [-3.15, 3.03, 7.67],
    [-3.29, 3.51, 7.76],
    [-3.42, 3.99, 7.84],
    [-3.55, 4.48, 7.92],
    [-1.63, -6.4, 7.86],
    [-2.24, -6.05, 7.77],
    [-2.37, -5.57, 7.68],
    [-2.5, -5.08, 7.57],
    [-2.64, -4.6, 7.5],
    [-2.77, -4.12, 7.43],
    [-2.9, -3.64, 7.36],
    [-3.03, -3.15, 7.4],
    [-3.16, -2.67, 7.52],
    [-3.29, -2.19, 7.64],
    [-3.42, -1.71, 7.76],
    [-3.55, -1.22, 7.87],
    [-3.68, -0.74, 7.99],
    [-1.67, -4.34, 7.76],
    [-2.98, 6.19, 4.12],
    [-2.49, 6.32, 5.91],
    [-2.93, 4.12, 7.46],
    [-2.8, 3.64, 7.85],
];
const FIG_UNDER: [[f64; 3]; 2] = [[-0.14, -3.33, 7.76], [-1.7, 5.02, 7.46]];
const SUNK_UNDER: [[f64; 3]; 4] = [[-1.51, -4.83, 7.76], [-3.02, 6.17, 4.12], [-2.53, 6.3, 7.99], [-2.83, 3.62, 7.46]];

/// JUNGLE_PAIR_MEASURES, JUNGLE_PAIRS's order.
pub const JUNGLE_PAIR_MEASURES: [PairMeasure; 3] = [
    PairMeasure {
        roots: [[-4.439, 16.334], [4.439, -16.334]],
        base: [0.0, 0.21],
        feet: [6.42, 8.53],
        height: 22.55,
        over: 4.12,
        reach: 8.99,
        under: &LEANING_UNDER,
    },
    PairMeasure {
        roots: [[-3.256, 17.506], [3.256, -17.506]],
        base: [0.0, 0.0],
        feet: [6.42, 7.56],
        height: 22.55,
        over: 7.46,
        reach: 2.78,
        under: &FIG_UNDER,
    },
    PairMeasure {
        roots: [[-4.439, 15.926], [4.439, -15.926]],
        base: [0.0, -2.0],
        feet: [6.42, 8.53],
        height: 22.55,
        over: 4.12,
        reach: 4.28,
        under: &SUNK_UNDER,
    },
];

/// The sample spacing a pair is measured at (m).
pub const PAIR_MEASURE_STEP: f64 = 0.02;
/// The highest a drawn point over the road is kept in a pair's `under` (m, the owner's).
pub const UNDER_TOP: f64 = 8.0;
/// An `under` cell's side (m, the owner's).
pub const UNDER_CELL: f64 = 0.5;

/// JUNGLE_ROADSIDE: the roadside's numbers (metres unless said).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roadside {
    pub first: f64,
    pub step: f64,
    pub end: f64,
    pub jitter: f64,
    pub chance: f64,
    pub scale: [f64; 2],
    pub sink: f64,
    pub bury: f64,
    pub headroom: f64,
    pub clear: f64,
    pub salt: i32,
}

pub const JUNGLE_ROADSIDE: Roadside = Roadside {
    first: 44.0,
    step: 40.0,
    end: 24.0,
    jitter: 8.0,
    chance: 0.6,
    scale: [0.92, 1.08],
    sink: 0.3,
    bury: 3.0,
    headroom: 2.75,
    clear: 9.0,
    salt: 600,
};
/// How far inside its pixel a pair's trunk always stands (m).
pub const EDGE_MIN: f64 = 19.0;

const PIXEL: f64 = TERRAIN_SIZE;
const HALF: f64 = PIXEL / 2.0;
const H: usize = HEIGHTMAP_DIMENSION;

/// turnXZ: (x, z) turned as the trees' program turns a mesh's vertex.
pub fn turn_xz(x: f64, z: f64, t: f64) -> [f64; 2] {
    [cos(t) * x + sin(t) * z, -sin(t) * x + cos(t) * z]
}

/// lowestDrawn: the drawn ground's lowest under a disc of `r` about (x, z).
pub fn lowest_drawn(hm: &[f32], x: f64, z: f64, r: f64) -> f64 {
    let cell = PIXEL / (H - 1) as f64;
    let y_scale = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
    let last = H as i64 - 1;
    let at = |i: i64, j: i64| f64::from(hm[(i.clamp(0, last) * H as i64 + j.clamp(0, last)) as usize]);
    let mut lo = walk_ground_at(hm, x, z);
    let mut ask = |px: f64, pz: f64| lo = lo.min(walk_ground_at(hm, px, pz));
    let i0 = ((x - r) / cell).floor() as i64;
    let i1 = ((x + r) / cell).ceil() as i64;
    let j0 = ((z - r) / cell).floor() as i64;
    let j1 = ((z + r) / cell).ceil() as i64;
    let mut grid = f64::INFINITY;
    for i in i0.max(0)..=i1.min(last) {
        for j in j0.max(0)..=j1.min(last) {
            if hypot2(i as f64 * cell - x, j as f64 * cell - z) <= r {
                grid = grid.min(f64::from(hm[i as usize * H + j as usize]) * y_scale);
            }
        }
    }
    for i in i0..=i1 {
        let e = i as f64 * cell - x;
        if e.abs() <= r {
            let h = (r * r - e * e).sqrt();
            ask(i as f64 * cell, z + h);
            ask(i as f64 * cell, z - h);
        }
    }
    for j in j0..=j1 {
        let e = j as f64 * cell - z;
        if e.abs() <= r {
            let h = (r * r - e * e).sqrt();
            ask(x + h, j as f64 * cell);
            ask(x - h, j as f64 * cell);
        }
    }
    for k in i0 - j1..=i1 - j0 {
        let v = (k as f64 * cell - x + z) / (r * std::f64::consts::SQRT_2);
        if v.abs() > 1.0 {
            continue;
        }
        let w = acos(v);
        for t in [w - std::f64::consts::FRAC_PI_4, -w - std::f64::consts::FRAC_PI_4] {
            ask(x + r * cos(t), z + r * sin(t));
        }
    }
    for i in i0..i1 {
        for j in j0..j1 {
            let (h00, h10, h01, h11) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
            for (gx, gz) in [(h11 - h01, h01 - h00), (h10 - h00, h11 - h10)] {
                let g = hypot2(gx, gz);
                if g > 0.0 {
                    ask(x - r * gx / g, z - r * gz / g);
                }
            }
        }
    }
    lo.min(grid)
}

/// highestDrawn: the drawn ground's highest over a convex polygon (`corners` in order round it).
pub fn highest_drawn(hm: &[f32], corners: &[[f64; 2]]) -> f64 {
    let cell = PIXEL / (H - 1) as f64;
    let y_scale = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
    let mut hi = f64::NEG_INFINITY;
    let mut ask = |x: f64, z: f64| hi = hi.max(walk_ground_at(hm, x, z));
    let n = corners.len();
    for k in 0..n {
        let ([x0, z0], [x1, z1]) = (corners[k], corners[(k + 1) % n]);
        ask(x0, z0);
        for (f0, f1) in [(x0, x1), (z0, z1), (x0 - z0, x1 - z1)] {
            if f0 == f1 {
                continue;
            }
            let mut c = (f0.min(f1) / cell).ceil();
            while c * cell <= f0.max(f1) {
                let t = (c * cell - f0) / (f1 - f0);
                ask(x0 + (x1 - x0) * t, z0 + (z1 - z0) * t);
                c += 1.0;
            }
        }
    }
    let sign = |v: f64| {
        if v > 0.0 {
            1
        } else if v < 0.0 {
            -1
        } else {
            0
        }
    };
    let inside = |x: f64, z: f64| {
        let mut s = 0;
        for k in 0..n {
            let ([x0, z0], [x1, z1]) = (corners[k], corners[(k + 1) % n]);
            let c = sign((x1 - x0) * (z - z0) - (z1 - z0) * (x - x0));
            if c != 0 && s != 0 && c != s {
                return false;
            }
            if s == 0 {
                s = c;
            }
        }
        true
    };
    let (mut xmin, mut xmax, mut zmin, mut zmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for c in corners {
        xmin = xmin.min(c[0]);
        xmax = xmax.max(c[0]);
        zmin = zmin.min(c[1]);
        zmax = zmax.max(c[1]);
    }
    let last = (H - 1) as f64;
    let mut i = 0f64.max((xmin / cell).ceil());
    while i <= last.min((xmax / cell).floor()) {
        let mut j = 0f64.max((zmin / cell).ceil());
        while j <= last.min((zmax / cell).floor()) {
            if inside(i * cell, j * cell) {
                hi = hi.max(f64::from(hm[i as usize * H + j as usize]) * y_scale);
            }
            j += 1.0;
        }
        i += 1.0;
    }
    hi
}

/// One tree of a pair as it stands: its species, its far picture's record, where it stands (pixel-local m) and the
/// height its far picture stands at.
#[derive(Clone, Debug, PartialEq)]
pub struct PairTree {
    pub species: usize,
    pub record: u32,
    pub x: f64,
    pub z: f64,
    pub y: f64,
}

/// A pair as a pixel stands it: its kind (JUNGLE_PAIRS's index), scale, turn, anchor, height and trees.
#[derive(Clone, Debug, PartialEq)]
pub struct StoodPair {
    pub kind: usize,
    pub js: f64,
    pub turn: f64,
    pub ax: f64,
    pub az: f64,
    pub y: f64,
    pub trees: [PairTree; 2],
}

/// standPairs' job: the pixel, its network (the Bay's table and the layer past it), its samples, whether a tile stands
/// a jungle tree, and whether a foot of `r` at (x, z) keeps off the trails.
pub struct PairJob<'a> {
    pub px: i32,
    pub py: i32,
    pub net: Option<&'a Paths<'a>>,
    pub heightmap: &'a [f32],
    pub tile_ok: &'a dyn Fn(i32, i32) -> bool,
    pub trail_ok: &'a dyn Fn(f64, f64, f64) -> bool,
}

/// standPairs: the pairs a pixel stands astride its table's roads and tracks, in the jungle whole.
pub fn stand_pairs(job: &PairJob) -> Vec<StoodPair> {
    let bits = job.net.map_or(0, |n| n.table_paths_data_point(job.px, job.py));
    if bits == 0 {
        return Vec::new();
    }
    let r = JUNGLE_ROADSIDE;
    let tile = PIXEL / WORLD_MAP_TILE_DIM as f64;
    let (ox, oz) = (job.px * WORLD_MAP_TILE_DIM as i32, -job.py * WORLD_MAP_TILE_DIM as i32);
    let hm = job.heightmap;
    let mut out: Vec<StoodPair> = Vec::new();
    let mut trunks: Vec<[f64; 2]> = Vec::new();
    for &(bit, sx, sz) in &ARMS {
        if bits & bit == 0 {
            continue;
        }
        let hs = hypot2(sx, sz);
        let (len, rx, rz) = (hs * HALF, sx / hs, sz / hs);
        let mut s0 = r.first;
        while s0 <= len - r.end {
            let wx = ox + ((HALF + rx * s0) / tile).floor() as i32;
            let wz = oz + ((HALF + rz * s0) / tile).floor() as i32;
            let draw = |k: i32| tile_draw(wx, wz, r.salt + k);
            let here = s0;
            s0 += r.step;
            if draw(0) >= r.chance {
                continue;
            }
            let s = here + (draw(1) * 2.0 - 1.0) * r.jitter;
            let kind = (JUNGLE_PAIRS.len() - 1).min((draw(2) * JUNGLE_PAIRS.len() as f64).floor() as usize);
            let flip = draw(3) < 0.5;
            let js = r.scale[0] + (r.scale[1] - r.scale[0]) * draw(4);
            let m = &JUNGLE_PAIR_MEASURES[kind];
            let [[lax, laz], [lbx, lbz]] = m.roots;
            let (ux, uz) = if flip { (rz, -rx) } else { (-rz, rx) };
            let turn = atan2(lbz - laz, lbx - lax) - atan2(uz, ux);
            let (qx, qz) = (HALF + rx * s, HALF + rz * s);
            let mid = ((m.feet[0] - m.feet[1]) / 2.0) * js;
            let (ax, az) = (qx - ux * mid, qz - uz * mid);
            let trees: [(usize, f64, f64, f64); 2] = [0, 1].map(|t| {
                let [x, z] = m.roots[t];
                let [dx, dz] = turn_xz(x * js, z * js, turn);
                (JUNGLE_PAIRS[kind].trees[t], ax + dx, az + dz, m.feet[t] * js)
            });
            if !trees.iter().all(|t| (job.tile_ok)((t.1 / tile).floor() as i32, (t.2 / tile).floor() as i32)) {
                continue;
            }
            if !trees
                .iter()
                .all(|t| road_room(job.net, job.px, job.py, t.1, t.2, t.3) >= t.3 && (job.trail_ok)(t.1, t.2, t.3))
            {
                continue;
            }
            if trees.iter().any(|t| trunks.iter().any(|u| hypot2(t.1 - u[0], t.2 - u[1]) < r.clear * js)) {
                continue;
            }
            let y = lowest_drawn(hm, trees[0].1, trees[0].2, trees[0].3)
                .min(lowest_drawn(hm, trees[1].1, trees[1].2, trees[1].3))
                - r.sink;
            if trees.iter().any(|t| walk_ground_at(hm, t.1, t.2) - y > r.bury) {
                continue;
            }
            let h = (UNDER_CELL * js) / 2.0;
            let square = |x: f64, z: f64, across: f64, along: f64| {
                [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                    .map(|[i, j]| [x + ux * i * across + rx * j * along, z + uz * i * across + rz * j * along])
            };
            let hangs = m.under.iter().any(|&[cx, cz, cy]| {
                let [dx, dz] = turn_xz(cx * js, cz * js, turn);
                highest_drawn(hm, &square(ax + dx, az + dz, h, h)) + r.headroom > y + cy * js
            });
            if hangs {
                continue;
            }
            if highest_drawn(hm, &square(qx, qz, PATH_HALF_M, m.reach * js)) + r.headroom > y + UNDER_TOP * js {
                continue;
            }
            for t in &trees {
                trunks.push([t.1, t.2]);
            }
            let stood = [0, 1].map(|k| PairTree {
                species: trees[k].0,
                record: JUNGLE_SPECIES[trees[k].0].record,
                x: trees[k].1,
                z: trees[k].2,
                y: y + m.base[k] * js,
            });
            out.push(StoodPair { kind, js, turn, ax, az, y, trees: stood });
        }
    }
    out
}
