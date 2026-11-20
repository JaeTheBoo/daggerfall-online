//! The jungle's own trails (`src/world/jungle/jungleTrails.js`): dirt worn through its floor where a field on the
//! world's lattice crosses its middle value, two families of it, each a value noise seen through a warp of its own.
//! A pure function of the world tile, so a trail runs on unbroken across every pixel's edge.

use std::cell::RefCell;

use super::region::{eco_hash, jungle_depth_at, JUNGLE_EDGE, JUNGLE_WANDER_MAX};
use crate::sampler::TERRAIN_SIZE;

const WORLD_MAP_TILE_DIM: usize = 128;
const WATER: u8 = 0;
const DIRT: u8 = 1;
/// src/world/terrain/terrainNature.js NATURE_CLEARANCE.
const NATURE_CLEARANCE: f64 = 4.0;

/// One family: its field's lattice (tiles), its salt, its lattice's turn (cos, sin) and its warp (cell, amp).
pub struct Family {
    pub cell: f64,
    pub salt: i32,
    pub turn: [f64; 2],
    pub warp_cell: f64,
    pub warp_amp: f64,
}
pub const FAMILIES: [Family; 2] = [
    Family { cell: 176.0, salt: 701, turn: [4.0 / 5.0, 3.0 / 5.0], warp_cell: 112.0, warp_amp: 18.0 },
    Family { cell: 240.0, salt: 709, turn: [12.0 / 13.0, -5.0 / 13.0], warp_cell: 160.0, warp_amp: 26.0 },
];
/// The lattice's values are held this far off the middle value either side.
pub const GAP: f64 = 0.1;
/// A trail's half width (tiles).
pub const HALF: f64 = 0.75;
/// The painter's block (tiles square).
pub const BLOCK: usize = 4;
const NB: usize = WORLD_MAP_TILE_DIM / BLOCK;

fn s3(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
fn ds3(t: f64) -> f64 {
    6.0 * t * (1.0 - t)
}
fn lattice(ix: f64, iz: f64, salt: i32) -> f64 {
    let v = eco_hash(ix, iz, salt) * (1.0 - 2.0 * GAP);
    if v < 0.5 - GAP {
        v
    } else {
        v + 2.0 * GAP
    }
}
/// Value noise at (x, z) tiles: its value and its gradient (per tile).
fn value_noise(x: f64, z: f64, cell: f64, salt: i32) -> [f64; 3] {
    let (qx, qz) = (x / cell, z / cell);
    let (ix, iz) = (qx.floor(), qz.floor());
    let (fx, fz) = (qx - ix, qz - iz);
    let a = lattice(ix, iz, salt);
    let b = lattice(ix + 1.0, iz, salt);
    let c = lattice(ix, iz + 1.0, salt);
    let d = lattice(ix + 1.0, iz + 1.0, salt);
    let (ux, uz) = (s3(fx), s3(fz));
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    [top + (bot - top) * uz, (((b - a) * (1.0 - uz) + (d - c) * uz) * ds3(fx)) / cell, ((bot - top) * ds3(fz)) / cell]
}

/// How far the warp can stretch a step at most.
pub fn warp_stretch(fam: &Family) -> f64 {
    1.0 + (2.0 * fam.warp_amp * 3.0) / fam.warp_cell
}
fn steepest(fam: &Family) -> f64 {
    ((1.5 * std::f64::consts::SQRT_2) / fam.cell) * warp_stretch(fam)
}

/// A family's field at a world tile point: (warp u, warp v, field f, the warp's amplitude).
fn field(wx: f64, wz: f64, fam: &Family) -> ([f64; 3], [f64; 3], [f64; 3], f64) {
    let [c, s] = fam.turn;
    let (x, z) = (c * wx - s * wz, s * wx + c * wz);
    let u = value_noise(x, z, fam.warp_cell, fam.salt + 1);
    let v = value_noise(x, z, fam.warp_cell, fam.salt + 2);
    let a = 2.0 * fam.warp_amp;
    let f = value_noise(x + a * (u[0] - 0.5), z + a * (v[0] - 0.5), fam.cell, fam.salt);
    (u, v, f, a)
}

fn family_distance(wx: f64, wz: f64, fam: &Family) -> f64 {
    let (u, v, f, a) = field(wx, wz, fam);
    let gx = f[1] * (1.0 + a * u[1]) + f[2] * a * v[1];
    let gz = f[1] * a * u[2] + f[2] * (1.0 + a * v[2]);
    let off = (f[0] - 0.5).abs();
    let g = (gx * gx + gz * gz).sqrt();
    if g > 0.0 {
        off / g
    } else if off > 0.0 {
        f64::INFINITY
    } else {
        0.0
    }
}

/// How far (tiles) the world tile point (wx east, wz north) stands from the nearest trail's line.
pub fn trail_distance(wx: f64, wz: f64) -> f64 {
    FAMILIES.iter().fold(f64::INFINITY, |d, fam| d.min(family_distance(wx, wz, fam)))
}

thread_local! {
    /// The last pixel's blocks, as the JS keeps them: the painter and the trees read the same pixel's in turn.
    static BLOCKS: RefCell<Option<(i32, i32, Vec<f64>)>> = const { RefCell::new(None) };
}

/// A pixel's blocks: for each family, NB x NB floors (tiles) under how near its line comes to any point of a block.
pub fn trail_blocks(px: i32, py: i32) -> Vec<f64> {
    if let Some(b) = BLOCKS.with(|c| c.borrow().as_ref().filter(|b| b.0 == px && b.1 == py).map(|b| b.2.clone())) {
        return b;
    }
    let b = BLOCK as f64;
    let h = b / 2.0;
    let r = std::f64::consts::SQRT_2 * h;
    let (ox, oz) = ((px * WORLD_MAP_TILE_DIM as i32) as f64, (-py * WORLD_MAP_TILE_DIM as i32) as f64);
    let mut out = vec![0f64; FAMILIES.len() * NB * NB];
    for (k, fam) in FAMILIES.iter().enumerate() {
        for j in 0..NB {
            for i in 0..NB {
                let (_, _, f, _) = field(ox + i as f64 * b + h, oz + j as f64 * b + h, fam);
                // a rounding's margin, toward near
                out[(k * NB + j) * NB + i] = (f[0] - 0.5).abs() / steepest(fam) - r - 1e-9;
            }
        }
    }
    BLOCKS.with(|c| *c.borrow_mut() = Some((px, py, out.clone())));
    out
}

/// How far (m) a pixel-local point stands from the nearest trail's dirt; 0 on it.
pub fn trail_room(px: i32, py: i32, x: f64, z: f64) -> f64 {
    let t = WORLD_MAP_TILE_DIM as f64;
    let scale = TERRAIN_SIZE / t;
    0f64.max((trail_distance(px as f64 * t + x / scale, -py as f64 * t + z / scale) - HALF) * scale)
}

/// Whether a disc of `reach` (m) about a pixel-local point stands clear of every trail's dirt.
pub fn trail_clear(px: i32, py: i32, x: f64, z: f64, reach: f64) -> bool {
    let scale = TERRAIN_SIZE / WORLD_MAP_TILE_DIM as f64;
    let bx = (x / scale / BLOCK as f64).floor();
    let bz = (z / scale / BLOCK as f64).floor();
    if bx >= 0.0 && bx < NB as f64 && bz >= 0.0 && bz < NB as f64 {
        let blocks = trail_blocks(px, py);
        let need = HALF + reach / scale;
        let (bx, bz) = (bx as usize, bz as usize);
        if (0..FAMILIES.len()).all(|k| blocks[(k * NB + bz) * NB + bx] >= need) {
            return true;
        }
    }
    trail_room(px, py, x, z) >= reach
}

/// Whether a pixel's 3x3 of the jungle's field can reach JUNGLE_EDGE's inside anywhere in it.
pub fn trails_reach(nine: &[f64; 9]) -> bool {
    let hi = nine.iter().fold(f64::NEG_INFINITY, |h, &v| h.max(v));
    hi * TERRAIN_SIZE + JUNGLE_WANDER_MAX >= JUNGLE_EDGE[1]
}

/// A location's rect in tiles, and its town's outline (128 x 128, src/world/terrain/terrainTiles.js locationShapeField's) if it has one.
pub struct TrailRect {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    pub shape: Option<Vec<u8>>,
}

fn corner_cleared_in(rect: &TrailRect, dist: Option<&[f64]>, x: i32, y: i32) -> bool {
    let Some(dist) = dist else {
        return x >= rect.x_min && x <= rect.x_max && y >= rect.y_min && y <= rect.y_max;
    };
    let t = WORLD_MAP_TILE_DIM as i32;
    for ty in 0.max(y - 1)..=(t - 1).min(y) {
        for tx in 0.max(x - 1)..=(t - 1).min(x) {
            if dist[(ty * t + tx) as usize] <= NATURE_CLEARANCE {
                return true;
            }
        }
    }
    false
}

/// Whether a corner (0..128 a side) is a town's: a corner of any tile of its clearing, or a rect's own bounds.
pub fn corner_cleared(rect: &TrailRect, x: i32, y: i32) -> bool {
    let t = WORLD_MAP_TILE_DIM;
    let dist = rect.shape.as_ref().map(|s| crate::town::tile_distance(s, t, t));
    corner_cleared_in(rect, dist.as_deref(), x, y)
}

/// The trails into a pixel's tile data (129 x 129 corners, x + y * 129) before the marching squares run: a corner on
/// a trail, on land, off the clearing, where the jungle is whole, is dirt; each unpainted tile with two such corners
/// goes into `paths` (a new mask where a trail ran and none was handed).
#[allow(clippy::too_many_arguments)]
pub fn paint_jungle_trails(
    tile_data: &mut [u8],
    tilemap: &[u8],
    paths: Option<Vec<u8>>,
    px: i32,
    py: i32,
    nine: Option<&[f64; 9]>,
    whole: bool,
    rect: Option<&TrailRect>,
) -> Option<Vec<u8>> {
    let Some(nine) = nine else { return paths };
    if !whole && !trails_reach(nine) {
        return paths;
    }
    let t = WORLD_MAP_TILE_DIM;
    let d = t + 1;
    let scale = TERRAIN_SIZE / t as f64;
    let (ox, oz) = ((px * t as i32) as f64, (-py * t as i32) as f64);
    let blocks = trail_blocks(px, py);
    let dist = rect.and_then(|r| r.shape.as_ref()).map(|s| crate::town::tile_distance(s, t, t));
    let mut on = vec![0u8; d * d];
    let mut n = 0;
    for by in (0..t).step_by(BLOCK) {
        for bx in (0..t).step_by(BLOCK) {
            let near: Vec<&Family> = FAMILIES
                .iter()
                .enumerate()
                .filter(|(k, _)| blocks[(k * NB + by / BLOCK) * NB + bx / BLOCK] <= HALF)
                .map(|(_, f)| f)
                .collect();
            if near.is_empty() {
                continue;
            }
            // the block's own corners, and the pixel's last row and column with the last block's
            let y_end = if by + BLOCK == t { d } else { by + BLOCK };
            let x_end = if bx + BLOCK == t { d } else { bx + BLOCK };
            for y in by..y_end {
                for x in bx..x_end {
                    let i = x + y * d;
                    if tile_data[i] == WATER {
                        continue;
                    }
                    let dd = near
                        .iter()
                        .fold(f64::INFINITY, |m, fam| m.min(family_distance(ox + x as f64, oz + y as f64, fam)));
                    if dd > HALF {
                        continue;
                    }
                    if rect.is_some_and(|r| corner_cleared_in(r, dist.as_deref(), x as i32, y as i32)) {
                        continue;
                    }
                    if !whole && jungle_depth_at(px, py, nine, x as f64 * scale, y as f64 * scale) < JUNGLE_EDGE[1] {
                        continue;
                    }
                    on[i] = 1;
                    tile_data[i] = DIRT;
                    n += 1;
                }
            }
        }
    }
    if n == 0 {
        return paths;
    }
    let mut paths = paths.unwrap_or_else(|| vec![0u8; t * t]);
    for y in 0..t {
        for x in 0..t {
            let (k, i) = (y * t + x, x + y * d);
            if tilemap[k] == 0 && on[i] + on[i + 1] + on[i + d] + on[i + d + 1] >= 2 {
                paths[k] = 1;
            }
        }
    }
    Some(paths)
}
