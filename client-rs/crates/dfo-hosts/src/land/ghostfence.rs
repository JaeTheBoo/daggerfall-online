//! The Ghostfence stood on a pixel (src/scenes/ghostfenceBuild.js), its display side: the curtain's solid quads over
//! the ground a run crosses, the pylons' and the Ghostgate's foot matrices and footprints, and the land props cleared
//! from the lava and the fence. The fence's frame, runs and pylon places (src/world/tamriel/ghostfence.js) and the lava's
//! bed (src/world/tamriel/redMountain.js) come in from their own homes; the models are dfo-scene::ghostfence::model's.

use dfo_scene::ghostfence::model::{gate as ghostgate, pylon, CURTAIN_FROM};
use dfo_scene::lands::props::{land_measures, LAND_PROP_FLOATS};
use dfo_terrain::nature::walk_ground_at;
use dfo_terrain::sampler::{HEIGHTMAP_DIMENSION, TERRAIN_SIZE};
use dfo_terrain::snow::ground::surface_height_at;

/// The curtain's solid reaches the collar's rim.
pub const CURTAIN_SOLID_TOP: f64 = pylon::COLLAR_TO + pylon::COLLAR_RIM;
/// A pylon whose ground falls this far under its plinth stands on a footing.
pub const FOOTING_FROM: f64 = 0.5;
/// Nothing stands within this of the fence (past the Ghostgate's depth).
pub const FENCE_CLEAR: f64 = ghostgate::DEPTH + 2.0;
/// src/world/terrain/terrainSurface.js GROUND_UNDER_INSET.
pub const GROUND_UNDER_INSET: f64 = 0.25;

fn ground(samples: &[f32], x: f64, z: f64) -> f64 {
    surface_height_at(samples, x.clamp(0.0, TERRAIN_SIZE), z.clamp(0.0, TERRAIN_SIZE), 1)
}

/// `groundAlong`: the lowest and highest drawn ground under a segment, read where it crosses the grid's lines and
/// diagonals and at its ends.
pub fn ground_along(samples: &[f32], ax: f64, az: f64, bx: f64, bz: f64) -> (f64, f64) {
    let cell = TERRAIN_SIZE / 128.0;
    let (dx, dz) = (bx - ax, bz - az);
    let mut ts = vec![0.0, 1.0];
    let mut cross = |a: f64, d: f64| {
        if d.abs() < 1e-12 {
            return;
        }
        let (lo, hi) = (a.min(a + d), a.max(a + d));
        let mut k = (lo / cell).ceil();
        while k * cell <= hi {
            let t = (k * cell - a) / d;
            if t > 0.0 && t < 1.0 {
                ts.push(t);
            }
            k += 1.0;
        }
    };
    cross(ax, dx);
    cross(az, dz);
    cross(az - ax, dz - dx);
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for t in ts {
        let y = ground(samples, ax + dx * t, az + dz * t);
        lo = lo.min(y);
        hi = hi.max(y);
    }
    (lo, hi)
}

/// src/world/terrain/terrainSurface.js `lowestGroundUnder`: the lowest walk ground under a box's inset footprint
/// ([minX, _, minZ, maxX, _, maxZ]).
pub fn lowest_ground_under(samples: &[f32], b: [f64; 6]) -> f64 {
    let cell = TERRAIN_SIZE / (HEIGHTMAP_DIMENSION - 1) as f64;
    let span = |lo: f64, hi: f64| {
        let a = (lo + (hi - lo) * GROUND_UNDER_INSET).clamp(0.0, TERRAIN_SIZE);
        let b = (hi - (hi - lo) * GROUND_UNDER_INSET).clamp(0.0, TERRAIN_SIZE);
        let mut out = vec![a, (a + b) / 2.0, b];
        let mut g = (a / cell).ceil() * cell;
        while g < b {
            out.push(g);
            g += cell;
        }
        out
    };
    let (xs, zs) = (span(b[0], b[3]), span(b[2], b[5]));
    let mut low = f64::INFINITY;
    for x in &xs {
        for z in &zs {
            low = low.min(walk_ground_at(samples, *x, *z));
        }
    }
    low
}

/// `footMatrix`: a foot at (x, y, z) facing along the run's tangent (tx, tz), column-major.
pub fn foot_matrix(x: f64, y: f64, z: f64, tx: f64, tz: f64) -> [f32; 16] {
    [tx, 0.0, tz, 0.0, 0.0, 1.0, 0.0, 0.0, -tz, 0.0, tx, 0.0, x, y, z, 1.0].map(|v| v as f32)
}

/// `footprint`: a turned foot's ground box, `along` the tangent and `across` it (half-extents).
pub fn footprint(x: f64, z: f64, tx: f64, tz: f64, along: f64, across: f64) -> [f64; 6] {
    let ex = tx.abs() * along + tz.abs() * across;
    let ez = tz.abs() * along + tx.abs() * across;
    [x - ex, 0.0, z - ez, x + ex, 0.0, z + ez]
}

/// A pylon's seat: the ground at its middle, and the lowest under its plinth (a footing stands where the ground falls
/// FOOTING_FROM past its seat).
pub fn pylon_seat(samples: &[f32], x: f64, z: f64, tx: f64, tz: f64) -> (f64, f64) {
    let p = pylon::PLINTH[0];
    (ground(samples, x, z), lowest_ground_under(samples, footprint(x, z, tx, tz, p, p)))
}

/// The Ghostgate's seat: the lowest ground under its whole footprint.
pub fn ghostgate_seat(samples: &[f32], x: f64, z: f64, tx: f64, tz: f64) -> f64 {
    lowest_ground_under(samples, footprint(x, z, tx, tz, ghostgate::HALF, ghostgate::DEPTH))
}

/// The curtain's solid over a run's cuts on this pixel: each pair of cuts (pixel-local [ax, az, bx, bz] whose middle
/// stands on this pixel) as a quad from CURTAIN_FROM over the lowest ground to CURTAIN_SOLID_TOP over the highest.
/// Returns positions (4 corners a quad) and indices (two triangles a quad).
pub fn curtain_quads(samples: &[f32], segments: &[[f64; 4]]) -> (Vec<f32>, Vec<u32>) {
    let mut quads = Vec::with_capacity(segments.len() * 12);
    for &[ax, az, bx, bz] in segments {
        let (lo, hi) = ground_along(samples, ax, az, bx, bz);
        let (bottom, top) = (lo + CURTAIN_FROM, hi + CURTAIN_SOLID_TOP);
        quads.extend([ax, bottom, az, bx, bottom, bz, bx, top, bz, ax, top, az].map(|v| v as f32));
    }
    let q = (quads.len() / 12) as u32;
    let indices = (0..q).flat_map(|k| [4 * k, 4 * k + 1, 4 * k + 2, 4 * k, 4 * k + 2, 4 * k + 3]).collect();
    (quads, indices)
}

/// `clearedLandProps`: the landmarks left standing where `clear(x, z, reach)` (fireClearing's: the lava's bed and the
/// fence's clearing) does not claim them, each by its reach at its scale.
pub fn cleared_land_props(clear: impl Fn(f64, f64, f64) -> bool, raw: &[f32]) -> Vec<f32> {
    let mut kept = Vec::new();
    for p in raw.chunks_exact(LAND_PROP_FLOATS) {
        let kind = p[5] as usize;
        let reach = land_measures(kind, p[6] as u32).map_or(0.0, |m| m.reach) * p[4] as f64;
        if !clear(p[0] as f64, p[2] as f64, reach) {
            kept.extend_from_slice(p);
        }
    }
    kept
}
