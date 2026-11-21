//! A town's own outline instead of DFU's rect (src/world/townShape.js, src/world/terrain/terrainTiles.js): the tiles its
//! buildings, misc models and flats stand on, a margin about them that wanders on the town's seed, its holes filled.
//! Only the outline's tiles are stamped; the ground is flattened to it and eased back to the land (blendShapedTerrain);
//! its tiles over the sea go back to the land (townGroundMask), and a road paves a ring round it (townRoadRing).
//!
//! Not ported: a walled city past the Bay's round (townRound), the mods' crop fields (townFieldTiles: their model
//! ids are no vanilla block's) and World of Daggerfall's sites.

use dfo_assets::blocks::{BlocksFile, RmbBlock};
use dfo_assets::maps::Location;

use crate::location::{dry_puddles, tile_origin, LocationRect, GROUND_RECORD_LIMIT};
use crate::roads::ring;
use crate::sampler::{
    HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, SCALED_OCEAN_ELEVATION, STREAMING_TERRAIN_SCALE,
    TERRAIN_SIZE,
};
use crate::tiles::WORLD_MAP_TILE_DIM;

const T: usize = 16;
const D: usize = WORLD_MAP_TILE_DIM;
const H: usize = HEIGHTMAP_DIMENSION;
/// TOWN_SHAPE: the margin about the buildings, its wander either way, the wander's cell, the margin kept over water.
pub const MARGIN: f64 = 4.5;
pub const WANDER: f64 = 3.0;
pub const WANDER_SCALE: f64 = 14.0;
pub const SEA_MARGIN: f64 = 1.5;
/// The tiles about a town's grid its outline may reach into.
const SHAPE_PAD: usize = 9;
/// A misc record's block units a tile.
const RECORD_TILE_UNITS: i32 = 256;
/// How far past its outline a town's ground eases back at the least, in samples; the grade the ease rises at most.
const SHAPE_BLEND_TILES: f64 = 12.0;
const SHAPE_GRADE: f64 = 0.6;
/// The band at a pixel's edge a town's margin keeps off at the least, in samples.
const SHAPE_EDGE_TILES: f64 = 4.0;
/// The metres over the sea a sample fades from the shore's ease into the cone.
const SHAPE_SHORE_M: f64 = 10.0;

/// A town's outline on its pixel and what the kernel made of it on the ground.
#[derive(Debug, Clone)]
pub struct TownShape {
    /// townShapeField's codes over the pixel's tiles (`x + y * 128`): 0 outside, else 1 + the distance to a building's
    /// tile in quarter tiles.
    pub shape: Vec<u8>,
    /// townGroundMask: 1 a tile of the town's ground (the outline less its margin over water or near the pixel's edge).
    pub mask: Vec<u8>,
    /// townRoadRing over the mask (roads::ring codes).
    pub ring: Vec<u8>,
}

/// tileDistance: each cell's Euclidean distance to the nearest taken one (Felzenszwalb's transform); infinity on none.
pub fn tile_distance(occ: &[u8], w: usize, h: usize) -> Vec<f64> {
    const INF: f64 = 1e20;
    let mut d: Vec<f64> = occ.iter().map(|&v| if v != 0 { 0.0 } else { INF }).collect();
    let mut f = vec![0.0f64; w.max(h)];
    let line = |n: usize, g: &[f64], out: &mut [f64]| {
        let (mut v, mut z) = (vec![0usize; n], vec![0.0f64; n + 1]);
        let mut k = 0usize;
        z[0] = -INF;
        z[1] = INF;
        let sq = |q: usize| (q * q) as f64;
        for q in 1..n {
            let mut s = (g[q] + sq(q) - (g[v[k]] + sq(v[k]))) / (2.0 * q as f64 - 2.0 * v[k] as f64);
            while s <= z[k] {
                k -= 1;
                s = (g[q] + sq(q) - (g[v[k]] + sq(v[k]))) / (2.0 * q as f64 - 2.0 * v[k] as f64);
            }
            k += 1;
            v[k] = q;
            z[k] = s;
            z[k + 1] = INF;
        }
        k = 0;
        for (q, o) in out.iter_mut().enumerate().take(n) {
            while z[k + 1] < q as f64 {
                k += 1;
            }
            let dq = q as f64 - v[k] as f64;
            *o = dq * dq + g[v[k]];
        }
    };
    let mut g = vec![0.0f64; w.max(h)];
    for x in 0..w {
        for y in 0..h {
            g[y] = d[y * w + x];
        }
        line(h, &g[..h], &mut f[..h]);
        for y in 0..h {
            d[y * w + x] = f[y];
        }
    }
    for y in 0..h {
        g[..w].copy_from_slice(&d[y * w..y * w + w]);
        line(w, &g[..w], &mut f[..w]);
        d[y * w..y * w + w].copy_from_slice(&f[..w]);
    }
    d.iter().map(|&v| if v >= INF / 2.0 { f64::INFINITY } else { v.sqrt() }).collect()
}

/// The outline's own noise: an integer hash in [0, 1).
fn hash01(seed: u32, x: i32, y: i32) -> f64 {
    let mut h = seed ^ 0x9e3779b9;
    for v in [x, y] {
        h = (h ^ v as u32).wrapping_mul(0x85ebca6b);
        h ^= h >> 13;
        h = h.wrapping_mul(0xc2b2ae35);
        h ^= h >> 16;
    }
    h as f64 / 4294967296.0
}

/// shapeWander: two octaves of smoothed value noise on the town's seed, in [-1, 1].
pub fn shape_wander(seed: u32, x: i32, y: i32) -> f64 {
    let (mut v, mut amp, mut sum, mut s) = (0.0, 1.0, 0.0, WANDER_SCALE);
    for o in 0..2u32 {
        let (fx, fy) = (x as f64 / s, y as f64 / s);
        let (ix, iy) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - ix, fy - iy);
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        // the JS's `seed + o * 0x51ed27` is a double, cut to 32 bits by hash01's XOR
        let k = (seed as u64 + o as u64 * 0x51ed27) as u32;
        let (ix, iy) = (ix as i32, iy as i32);
        let (a, b, c, d) = (hash01(k, ix, iy), hash01(k, ix + 1, iy), hash01(k, ix, iy + 1), hash01(k, ix + 1, iy + 1));
        v += amp * (a + (b - a) * sx + (c + (d - c) * sx - (a + (b - a) * sx)) * sy);
        sum += amp;
        amp *= 0.5;
        s /= 2.0;
    }
    (v / sum) * 2.0 - 1.0
}

/// Every cell the outside cannot reach (4-connected from the edge through `open` cells) is closed.
fn holes(open: impl Fn(usize) -> bool, w: usize, h: usize) -> Vec<bool> {
    let mut seen = vec![false; w * h];
    let mut stack = Vec::new();
    let push = |i: usize, seen: &mut Vec<bool>, stack: &mut Vec<usize>| {
        if open(i) && !seen[i] {
            seen[i] = true;
            stack.push(i);
        }
    };
    for x in 0..w {
        push(x, &mut seen, &mut stack);
        push((h - 1) * w + x, &mut seen, &mut stack);
    }
    for y in 0..h {
        push(y * w, &mut seen, &mut stack);
        push(y * w + w - 1, &mut seen, &mut stack);
    }
    while let Some(i) = stack.pop() {
        let (x, y) = (i % w, i / w);
        if x > 0 {
            push(i - 1, &mut seen, &mut stack);
        }
        if x < w - 1 {
            push(i + 1, &mut seen, &mut stack);
        }
        if y > 0 {
            push(i - w, &mut seen, &mut stack);
        }
        if y < h - 1 {
            push(i + w, &mut seen, &mut stack);
        }
    }
    (0..w * h).map(|i| open(i) && !seen[i]).collect()
}

/// townShapeField (no core): 0 outside, else 1 + the distance to a building's tile in quarter tiles (254 the most).
/// A town with no taken tile is its whole box, each tile 1.
pub fn town_shape_field(occ: &[u8], w: usize, h: usize, seed: u32) -> Vec<u8> {
    let mut out = vec![0u8; w * h];
    if !occ.iter().any(|&v| v != 0) {
        out.fill(1);
        return out;
    }
    let dist = tile_distance(occ, w, h);
    let wander = WANDER.min(MARGIN - 0.5);
    let enc = |d: f64| 1 + (d * 4.0).round().min(253.0) as u8;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if dist[i] <= MARGIN + wander * shape_wander(seed, x as i32, y as i32) {
                out[i] = enc(dist[i]);
            }
        }
    }
    let shut = holes(|i| out[i] == 0, w, h);
    for (i, s) in shut.into_iter().enumerate() {
        if s {
            out[i] = enc(dist[i]);
        }
    }
    out
}

/// shapeFieldDistance: a field code's distance to a building's tile, in tiles; infinity outside.
pub fn shape_field_distance(v: u8) -> f64 {
    if v == 0 {
        f64::INFINITY
    } else {
        (v as f64 - 1.0) / 4.0
    }
}

/// townTiles: the tiles a town's grid stands on, row-major from the south-west, (w * 16) x (h * 16): each block's
/// town-map bytes (a 4 x 4 cell not all 0 takes its tile) and each misc model's and flat's tile with the eight about it.
fn town_tiles(w: usize, h: usize, rmbs: &[Option<RmbBlock>]) -> Vec<u8> {
    let (ww, hh) = (w * T, h * T);
    let mut occ = vec![0u8; ww * hh];
    for by in 0..h {
        for bx in 0..w {
            let Some(rmb) = &rmbs[by * w + bx] else { continue };
            let am = &rmb.fld_header.auto_map_data;
            for r in 0..64 {
                for c in 0..64 {
                    if am.get(r * 64 + c).copied().unwrap_or(0) != 0 {
                        occ[(by * T + (T - 1 - (r >> 2))) * ww + bx * T + (c >> 2)] = 1;
                    }
                }
            }
        }
    }
    for by in 0..h {
        for bx in 0..w {
            let Some(rmb) = &rmbs[by * w + bx] else { continue };
            let places = rmb
                .misc3d_object_records
                .iter()
                .map(|r| (r.x_pos, r.z_pos))
                .chain(rmb.misc_flat_object_records.iter().map(|r| (r.x_pos, r.z_pos)));
            for (xp, zp) in places {
                let (tx, ty) = (xp.div_euclid(RECORD_TILE_UNITS), (zp + 4096).div_euclid(RECORD_TILE_UNITS));
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (x, y) = ((bx * T) as i32 + tx + dx, (by * T) as i32 + ty + dy);
                        if x >= 0 && (x as usize) < ww && y >= 0 && (y as usize) < hh {
                            occ[y as usize * ww + x as usize] = 1;
                        }
                    }
                }
            }
        }
    }
    occ
}

/// A location's blocks as the JS's locationBlocks reads them: a wall's carrier (TESW*.RMB) or an unknown name is none.
fn location_blocks(loc: &Location, blocks: &BlocksFile) -> Vec<Option<RmbBlock>> {
    let e = &loc.exterior.exterior_data;
    (0..e.width as usize * e.height as usize)
        .map(|i| {
            let name = blocks.check_name(e.block_names.get(i)?);
            if is_wall_carrier(&name) {
                return None;
            }
            let mut rmb = blocks.block(blocks.block_index(&name)?).ok()?.rmb_block?;
            dry_puddles(&mut rmb.fld_header.ground_data.ground_tiles);
            Some(rmb)
        })
        .collect()
}

/// src/world/townShape.js isWallCarrier.
fn is_wall_carrier(name: &str) -> bool {
    let u = name.to_ascii_uppercase();
    u.len() > "TESW.RMB".len()
        && u.starts_with("TESW")
        && u.ends_with(".RMB")
        && u[4..u.len() - 4].bytes().all(|b| b.is_ascii_alphanumeric())
}

/// locationShapeField: the town's outline over its pixel's tiles (`x + y * 128`), None for a grid with no block read.
fn shape_of(loc: &Location, rmbs: &[Option<RmbBlock>], origin: (i32, i32)) -> Option<Vec<u8>> {
    let e = &loc.exterior.exterior_data;
    let (w, h) = (e.width as usize, e.height as usize);
    if !rmbs.iter().any(Option::is_some) {
        return None;
    }
    let occ = town_tiles(w, h, rmbs);
    let (ww, hh) = (w * T, h * T);
    let (pw, ph) = (ww + 2 * SHAPE_PAD, hh + 2 * SHAPE_PAD);
    let mut padded = vec![0u8; pw * ph];
    for y in 0..hh {
        padded[(y + SHAPE_PAD) * pw + SHAPE_PAD..][..ww].copy_from_slice(&occ[y * ww..y * ww + ww]);
    }
    let field = town_shape_field(&padded, pw, ph, loc.map_table_data.map_id as u32);
    let (x0, y0) = (origin.0 - SHAPE_PAD as i32, origin.1 - SHAPE_PAD as i32);
    let mut out = vec![0u8; D * D];
    for y in 0..ph {
        for x in 0..pw {
            let (px, py) = (x0 + x as i32, y0 + y as i32);
            if (0..D as i32).contains(&px) && (0..D as i32).contains(&py) {
                out[px as usize + py as usize * D] = field[y * pw + x];
            }
        }
    }
    Some(out)
}

/// setLocationTiles on a town's outline: only the outline's tiles of the blocks' ground are stamped (a zero tile as 0xFF)
/// into `tilemap` (`x + y * 128`); the rect is their bounds with the type's clearance. The outline is None where the
/// JS stands the grid whole (no block read), and then the whole ground is stamped, as set_location_tiles does.
pub fn set_town_tiles(
    loc: &Location,
    blocks: &BlocksFile,
    tilemap: &mut [u8],
) -> Option<(LocationRect, Option<Vec<u8>>)> {
    let origin = tile_origin(loc);
    let rmbs = location_blocks(loc, blocks);
    let shape = shape_of(loc, &rmbs, origin);
    let e = &loc.exterior.exterior_data;
    let w = e.width as usize;
    let (mut x_min, mut y_min, mut x_max, mut y_max) = (i32::MAX, i32::MAX, 0, 0);
    for (i, rmb) in rmbs.iter().enumerate() {
        let Some(rmb) = rmb else { continue };
        let (bx, by) = ((i % w) as i32, (i / w) as i32);
        let ground = &rmb.fld_header.ground_data.ground_tiles;
        for ty in 0..T as i32 {
            for tx in 0..T as i32 {
                let tile = &ground[tx as usize][T - 1 - ty as usize];
                let (x, y) = (origin.0 + bx * T as i32 + tx, origin.1 + by * T as i32 + ty);
                let on = (0..D as i32).contains(&x) && (0..D as i32).contains(&y);
                let inside = shape.as_ref().is_none_or(|s| on && s[x as usize + y as usize * D] != 0);
                if tile.texture_record >= GROUND_RECORD_LIMIT || !inside {
                    continue;
                }
                (x_min, x_max, y_min, y_max) = (x_min.min(x), x_max.max(x), y_min.min(y), y_max.max(y));
                if on {
                    tilemap[x as usize + y as usize * D] =
                        if tile.tile_bitfield == 0 { 0xff } else { tile.tile_bitfield };
                }
            }
        }
    }
    if x_min == i32::MAX {
        return None;
    }
    let clear = if loc.map_table_data.location_type == 0 { 3 } else { 2 };
    Some((
        LocationRect { x_min: x_min - clear, x_max: x_max + clear, y_min: y_min - clear, y_max: y_max + clear },
        shape,
    ))
}

fn sample_height(s: f32) -> f64 {
    (s as f64 * MAX_TERRAIN_HEIGHT) as f32 as f64
}

fn is_water(s: f32) -> bool {
    sample_height(s) <= SCALED_OCEAN_ELEVATION
}

/// shapeGrade: SHAPE_GRADE as a sample's rise in normalized heights.
fn shape_grade() -> f64 {
    SHAPE_GRADE * (TERRAIN_SIZE / (H - 1) as f64) / (MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE)
}

/// townGroundMask: the outline less every margin tile past SEA_MARGIN that is wet or nearer the pixel's edge than the
/// ease needs. `ground` the samples before any blend (`x * 129 + y`).
pub fn town_ground_mask(shape: &[u8], ground: &[f32]) -> Vec<u8> {
    let at = |x: usize, y: usize| ground[y.min(H - 1) + x.min(H - 1) * H];
    let wet = |x: usize, y: usize| is_water(at(x, y));
    let (mut sum, mut n) = (0.0f64, 0usize);
    for (i, &v) in shape.iter().enumerate().take(D * D) {
        if v != 0 && !wet(i % D, i / D) {
            sum += at(i % D, i / D) as f64;
            n += 1;
        }
    }
    let level = if n > 0 { sum / n as f64 } else { 0.0 };
    let grade = shape_grade();
    let mut mask = vec![0u8; D * D];
    for y in 0..D {
        for x in 0..D {
            let v = shape[x + y * D];
            if v == 0 {
                continue;
            }
            let e = x.min(y).min(D - 1 - x).min(D - 1 - y);
            let side = if e == x {
                at(0, y)
            } else if e == D - 1 - x {
                at(H - 1, y)
            } else if e == y {
                at(x, 0)
            } else {
                at(x, H - 1)
            };
            let edge = (e as f64) < SHAPE_EDGE_TILES.max((level - side as f64).abs() / grade);
            let keep = shape_field_distance(v) <= SEA_MARGIN || !(edge || wet(x, y) || wet(x + 1, y + 1));
            mask[x + y * D] = keep as u8;
        }
    }
    mask
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn ease_cone(d: f64) -> f64 {
    if d < 9.0 {
        (32.0 / 3.0) * smooth(d / SHAPE_BLEND_TILES)
    } else {
        d
    }
}

/// blendShapedTerrain: `samples` flattened to the town's ground at the mean of its land (a step over the beach at the
/// least) and eased back; `ground` the samples before the blend. Answers the height, or None on a town over no land
/// (the caller then flattens DFU's rect).
pub fn blend_shaped_terrain(samples: &mut [f32], shape: &[u8], ground: &[f32]) -> Option<f32> {
    let mask = town_ground_mask(shape, ground);
    let mut inside = vec![0u8; H * H];
    for y in 0..H {
        for x in 0..H {
            let on = (0..2).any(|dy| {
                (0..2).any(|dx| {
                    let (tx, ty) = (x as i32 + dx - 1, y as i32 + dy - 1);
                    tx >= 0
                        && ty >= 0
                        && (tx as usize) < D
                        && (ty as usize) < D
                        && mask[tx as usize + ty as usize * D] != 0
                })
            });
            inside[y * H + x] = on as u8;
        }
    }
    let (mut sum, mut gsum, mut n) = (0.0f64, 0.0f64, 0usize);
    for y in 0..H {
        for x in 0..H {
            let idx = y + x * H;
            if inside[y * H + x] != 0 && !is_water(ground[idx]) {
                sum += samples[idx] as f64;
                n += 1;
            }
        }
    }
    if n == 0 {
        return None;
    }
    let floor = ((SCALED_BEACH_ELEVATION + 1.0) / MAX_TERRAIN_HEIGHT) as f32;
    let target = ((sum / n as f64) as f32).max(floor);
    for y in 0..H {
        for x in 0..H {
            let idx = y + x * H;
            if inside[y * H + x] != 0 && !is_water(ground[idx]) {
                gsum += ground[idx] as f64;
            }
        }
    }
    let level = gsum / n as f64;
    let dist = tile_distance(&inside, H, H);
    let mut stood_at = vec![0u8; H * H];
    for ty in 0..D {
        for tx in 0..D {
            if mask[tx + ty * D] == 0 || shape_field_distance(shape[tx + ty * D]) > 1.0 {
                continue;
            }
            for dy in 0..2 {
                for dx in 0..2 {
                    stood_at[(ty + dy) * H + tx + dx] = 1;
                }
            }
        }
    }
    let stood = tile_distance(&stood_at, H, H);
    let grade = shape_grade();
    for y in 0..H {
        for x in 0..H {
            let idx = y + x * H;
            let d = dist[y * H + x];
            let e = x.min(y).min(H - 1 - x).min(H - 1 - y);
            if e == 0 {
                continue;
            }
            let g = ground[idx] as f64;
            let off = (level - g).abs();
            let cone =
                smooth((d / SHAPE_BLEND_TILES).min(1.0)).min(if off > 0.0 { ease_cone(d) * grade / off } else { 1.0 });
            let shore = ((sample_height(ground[idx]) - SCALED_OCEAN_ELEVATION) * STREAMING_TERRAIN_SCALE
                / SHAPE_SHORE_M)
                .clamp(0.0, 1.0);
            let kept =
                cone * shore + (1.0 - shore) * (1.0 - smooth((1.0 - d / SHAPE_BLEND_TILES.max(off / grade)).max(0.0)));
            let side = if e == x {
                ground[y]
            } else if e == H - 1 - x {
                ground[y + (H - 1) * H]
            } else if e == y {
                ground[x * H]
            } else {
                ground[H - 1 + x * H]
            };
            let band = SHAPE_EDGE_TILES.max((level - side as f64).abs() / grade);
            let e = e as f64;
            let run = stood[y * H + x].min(d + SEA_MARGIN + 1.0).min(d.max(band - e));
            let s = if run > 0.0 { (1.0 - kept).min(e / (e + run)) } else { 1.0 };
            if s > 0.0 {
                let h = samples[idx] as f64;
                samples[idx] = (h + (target as f64 - h) * s) as f32;
            }
        }
    }
    Some(target)
}

/// unstampOffShape: the outline's tiles the mask took back (over the sea) are the land's again.
pub fn unstamp_off_shape(tilemap: &mut [u8], shape: &[u8], mask: &[u8]) {
    for i in 0..mask.len() {
        if shape[i] != 0 && mask[i] == 0 {
            tilemap[i] = 0;
        }
    }
}

/// townRoadRing: the tiles off the town's ground within 2.5 of it (a road), and half tiles on its angled steps.
pub fn town_road_ring(mask: &[u8]) -> Vec<u8> {
    let dist = tile_distance(mask, D, D);
    let mut rng: Vec<u8> = (0..D * D).map(|i| if mask[i] == 0 && dist[i] <= 2.5 { ring::ROAD } else { 0 }).collect();
    let on = |a: &[u8], x: i32, y: i32| {
        x >= 0 && y >= 0 && (x as usize) < D && (y as usize) < D && a[y as usize * D + x as usize] != 0
    };
    // a corner by its two sides (y north): [north or south, east or west, its code]
    let corners = [(1, -1, ring::NW), (1, 1, ring::NE), (-1, 1, ring::SE), (-1, -1, ring::SW)];
    let mut half = vec![0u8; D * D];
    for y in 0..D as i32 {
        for x in 0..D as i32 {
            let i = y as usize * D + x as usize;
            let is_ring = |x: i32, y: i32| on(&rng, x, y) && rng[y as usize * D + x as usize] == ring::ROAD;
            let is_town = |x: i32, y: i32| on(mask, x, y);
            for (k, &(ny, ex, code)) in corners.iter().enumerate() {
                let sides = |f: &dyn Fn(i32, i32) -> bool| [f(x, y + ny), f(x + ex, y)];
                let others = |f: &dyn Fn(i32, i32) -> bool| [f(x, y - ny), f(x - ex, y)];
                if rng[i] == 0
                    && mask[i] == 0
                    && sides(&is_ring).iter().all(|&b| b)
                    && !others(&is_ring).iter().any(|&b| b)
                    && !others(&is_town).iter().any(|&b| b)
                {
                    half[i] = code;
                } else if rng[i] != 0 && sides(&is_town).iter().all(|&b| b) && others(&is_ring).iter().all(|&b| b) {
                    half[i] = corners[(k + 2) % 4].2;
                }
            }
        }
    }
    for i in 0..D * D {
        if half[i] != 0 {
            rng[i] = half[i];
        }
    }
    rng
}

/// The kernel's town after its blend: the mask off `ground` (the samples before it), the stamp off the sea given
/// back, and the ring.
pub fn finish_town(shape: Vec<u8>, ground: &[f32], tilemap: &mut [u8]) -> TownShape {
    let mask = town_ground_mask(&shape, ground);
    unstamp_off_shape(tilemap, &shape, &mask);
    let ring = town_road_ring(&mask);
    TownShape { shape, mask, ring }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_euclidean() {
        let mut occ = vec![0u8; 10 * 8];
        occ[2 * 10 + 3] = 1;
        let d = tile_distance(&occ, 10, 8);
        assert_eq!(d[2 * 10 + 3], 0.0);
        assert_eq!(d[5 * 10 + 7], 5.0);
        assert!(tile_distance(&[0; 4], 2, 2).iter().all(|v| v.is_infinite()));
    }

    #[test]
    fn the_shape_holds_every_building_and_fills_its_holes() {
        let (w, h) = (60, 60);
        let mut occ = vec![0u8; w * h];
        for i in 20..40 {
            for j in [20, 39] {
                occ[j * w + i] = 1;
                occ[i * w + j] = 1;
            }
        }
        let f = town_shape_field(&occ, w, h, 12345);
        assert!((0..w * h).filter(|&i| occ[i] != 0).all(|i| f[i] == 1));
        assert_ne!(f[30 * w + 30], 0, "the square inside is the town's");
        assert_eq!(f[0], 0);
        assert!(shape_wander(7, 3, 4).abs() <= 1.0);
    }

    #[test]
    fn a_ring_wraps_a_square_town() {
        let mut mask = vec![0u8; D * D];
        for y in 50..70 {
            for x in 50..70 {
                mask[y * D + x] = 1;
            }
        }
        let r = town_road_ring(&mask);
        assert_eq!(r[60 * D + 49], ring::ROAD);
        assert_eq!(r[60 * D + 48], ring::ROAD);
        assert_eq!(r[60 * D + 47], 0, "three tiles out is past the ring");
        assert_eq!(r[60 * D + 60], 0);
    }
}
