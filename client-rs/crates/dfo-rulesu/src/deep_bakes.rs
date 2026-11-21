//! The deep's bakes as the host composes them, and what the Bay's bake and the floor read beside the woods:
//! - src/world/etherWatersBake.js `waterFrameOf` with the continent's frame (TAMRIEL-DEEP), `DeepWatersBakes`' routing
//!   (`of`, `adoptPlanes`) and `worldBakes`' choice. The Eltheric and continent bakes themselves are ported in
//!   dfo-terrain `deepwaters::ether_bake` and `deepwaters::tamriel_bake` (its `tamriel_water_frame` is the frame
//!   taken here); dfo-terrain's own `water_frame_of` and `world_bakes` know the Eltheric alone.
//! - src/world/deepWater/deepWatersClient.js `deepWatersLocationRects`: the classic locations whose rects the bake
//!   reads (the pixels the bound cannot settle, and a town the meets read by water); src/world/deepWater/
//!   deepWatersBakeCache.js `rectsLookup` and `rectsFingerprint` (the bake's cache key).
//! - src/world/deepWater/deepWatersPixel.js `terrainLocalY` and `nearbyLocalYReader` (the floor's neighbours'
//!   heights, dfo-terrain `seafloor::NearbyLocalY`), with src/scenes/deepWater/deepWatersHost.js `jobFor`'s
//!   neighbours.

use std::collections::HashMap;

use dfo_terrain::deepwaters::bake::{PIXEL_LAND, PIXEL_MIXED};
use dfo_terrain::deepwaters::ether_bake::{BAY_FRAME, ETHER_FRAME};
use dfo_terrain::deepwaters::tamriel_bake::Frame as TamrielFrame;
use dfo_terrain::in_bay;
use dfo_terrain::location::LocationRect;
use dfo_terrain::sampler::HEIGHTMAP_DIMENSION;
use dfo_terrain::seafloor::{DW_TERRAIN_HEIGHT, TILE_WORLD_SIZE};

/// The bake a pixel's queries go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterBake {
    Bay,
    Ether,
    Tamriel,
}

/// `waterFrameOf` / `DeepWatersBakes.of`: the Eltheric's in its box (with it standing), the continent's past the
/// Bay's map within its frame (`tamriel`: that bake's frame, where it stands), the Bay's else.
pub fn water_bake_of(px: i32, py: i32, ether: bool, tamriel: Option<&TamrielFrame>) -> WaterBake {
    if ether && ETHER_FRAME.holds(px, py) {
        WaterBake::Ether
    } else if tamriel.is_some_and(|t| !BAY_FRAME.holds(px, py) && t.contains(px, py)) {
        WaterBake::Tamriel
    } else {
        WaterBake::Bay
    }
}

/// `adoptPlanes`' routing: a row by its frame name (`f`) to its bake - an Eltheric or continent row dropped where that
/// bake does not stand; every other row (a bad one too) the Bay's.
pub fn plane_row_bake(f: Option<&str>, ether: bool, tamriel: bool) -> Option<WaterBake> {
    match f {
        Some("ether") => ether.then_some(WaterBake::Ether),
        Some("tamriel") => tamriel.then_some(WaterBake::Tamriel),
        _ => Some(WaterBake::Bay),
    }
}

/// What `worldBakes` stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldBakes {
    /// No Bay bake: nothing.
    None,
    /// The Bay's alone.
    Bay,
    /// The composed bakes: the Eltheric's beside the Bay's when `ether`, and room for the continent's.
    Composed { ether: bool },
}

/// `worldBakes(bay, { ether, continent })`: composed when the Eltheric or the continent stands.
pub fn world_bakes(bay: bool, ether: bool, continent: bool) -> WorldBakes {
    match (bay, ether || continent) {
        (false, _) => WorldBakes::None,
        (true, false) => WorldBakes::Bay,
        (true, true) => WorldBakes::Composed { ether },
    }
}

/// A location rect row the bake reads: `[pixelId, xMin, xMax, yMin, yMax]`, its outline (128 x 128) where it has one,
/// and (with an outline) whether the meets read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RectRow {
    /// BAY-OWN: `py * 1000 + px`, the Bay's own pixel key (the bake's frame is WOODS.WLD's grid).
    pub id: i32,
    pub rect: LocationRect,
    pub shape: Option<Vec<u8>>,
    pub meets: bool,
}

/// One classic location as `deepWatersLocationRects` reads it.
pub struct RectLocation<'a> {
    pub px: i32,
    pub py: i32,
    /// SPAWNED-DUNGEONS1's clones are the port's, not the baker's.
    pub spawned: bool,
    /// ACROSS-EDGE: a town the meets read (townMeetsHost.js meetsTown).
    pub meets: bool,
    /// The location's rect and outline (terrainTiles.js locationRectReader), asked only of a row kept.
    pub rect_of: &'a dyn Fn() -> (LocationRect, Option<Vec<u8>>),
}

/// `deepWatersLocationRects`: a row for every location whose pixel the bound cannot settle (`classify` its PIXEL_*),
/// and for a town the meets read whose 3 x 3 holds a pixel not land.
pub fn location_rect_rows<'a>(
    locations: impl IntoIterator<Item = Option<RectLocation<'a>>>,
    classify: impl Fn(i32, i32) -> u8,
) -> Vec<RectRow> {
    let near_water = |px: i32, py: i32| (-1..=1).any(|dy| (-1..=1).any(|dx| classify(px + dx, py + dy) != PIXEL_LAND));
    let mut rows = Vec::new();
    for l in locations.into_iter().flatten() {
        // BAY-OWN: the rows are the Bay's classic locations (MAPS.BSA), read by the Bay's bake alone
        if l.spawned || !in_bay(l.px, l.py) {
            continue;
        }
        if classify(l.px, l.py) != PIXEL_MIXED && !(l.meets && near_water(l.px, l.py)) {
            continue;
        }
        let (rect, shape) = (l.rect_of)();
        let meets = l.meets && shape.is_some();
        rows.push(RectRow { id: l.py * 1000 + l.px, rect, shape, meets });
    }
    rows
}

/// `rectsLookup`: the rows by pixel (a later row of a pixel wins).
pub fn rects_lookup(rows: &[RectRow]) -> impl Fn(i32, i32) -> Option<RectRow> {
    let by: HashMap<i32, RectRow> = rows.iter().map(|r| (r.id, r.clone())).collect();
    // BAY-OWN: the rows' key is the Bay's own `py * 1000 + px`
    move |px, py| by.get(&(py * 1000 + px)).cloned()
}

fn fnv_byte(h: u32, b: u32) -> u32 {
    (h ^ b).wrapping_mul(0x0100_0193)
}

/// `rectsFingerprint`: FNV-1a over the rows by pixel, each field's low three bytes, the outline's bytes, and a mark
/// for a town the meets read - the bake cache's rects hash.
pub fn rects_fingerprint(rows: &[RectRow]) -> u32 {
    let mut sorted: Vec<&RectRow> = rows.iter().collect();
    sorted.sort_by_key(|r| r.id);
    let mut h = 0x811c_9dc5u32;
    for r in sorted {
        for v in [r.id, r.rect.x_min, r.rect.x_max, r.rect.y_min, r.rect.y_max] {
            let v = v as u32;
            for shift in [0, 8, 16] {
                h = fnv_byte(h, (v >> shift) & 0xff);
            }
        }
        if let Some(s) = &r.shape {
            h = s.iter().fold(h, |h, &b| fnv_byte(h, u32::from(b)));
        }
        if r.meets {
            h = fnv_byte(h, 0x6d);
        }
    }
    h
}

/// The lookup's slack past a pixel's footprint, metres.
const LOOKUP_SLACK: f64 = 0.25;

/// The JS's clamp01: NaN passes through, as `f64::clamp`'s.
fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * clamp01(t)
}

/// `terrainLocalY`: one terrain's bilinear height at a local point, the fraction clamped to it (samples `x * 129 + z`).
pub fn terrain_local_y(samples: &[f32], lx: f64, lz: f64, terrain_height: f64) -> f64 {
    if lx.is_nan() || lz.is_nan() {
        return f64::NAN;
    }
    let n = HEIGHTMAP_DIMENSION;
    let num3 = clamp01(lx / TILE_WORLD_SIZE) * (n - 1) as f64;
    let num4 = clamp01(lz / TILE_WORLD_SIZE) * (n - 1) as f64;
    let num5 = (num3.floor() as usize).min(n - 2);
    let num6 = (num4.floor() as usize).min(n - 2);
    let (num7, num8) = (num3 - num5 as f64, num4 - num6 as f64);
    let at = |row: usize, col: usize| f64::from(samples[col * n + row]);
    let num9 = lerp(at(num6, num5), at(num6, num5 + 1), num7);
    let num10 = lerp(at(num6 + 1, num5), at(num6 + 1, num5 + 1), num7);
    lerp(num9, num10, num8) * terrain_height
}

/// A pixel's cardinal neighbours' heights: west (px - 1), east (px + 1), south (py + 1), north (py - 1).
#[derive(Clone, Copy, Default)]
pub struct Neighbours<'a> {
    pub w: Option<&'a [f32]>,
    pub e: Option<&'a [f32]>,
    pub s: Option<&'a [f32]>,
    pub n: Option<&'a [f32]>,
}

/// `jobFor`'s neighbours: each built pixel's samples beside (px, py), None where none stands.
pub fn neighbours_of<'a>(px: i32, py: i32, at: impl Fn(i32, i32) -> Option<&'a [f32]>) -> Neighbours<'a> {
    Neighbours { w: at(px - 1, py), e: at(px + 1, py), s: at(px, py + 1), n: at(px, py - 1) }
}

/// `nearbyLocalYReader`: this pixel's own height at a point on it (its footprint and the slack), else the cardinal
/// neighbour the point falls on (at its own local point), None where it is not streamed, at a corner or not finite.
pub fn nearby_local_y(samples: &[f32], nb: &Neighbours, lx: f64, lz: f64) -> Option<f64> {
    if !lx.is_finite() || !lz.is_finite() {
        return None;
    }
    let size = TILE_WORLD_SIZE;
    let in_x = lx >= -LOOKUP_SLACK && lx <= size + LOOKUP_SLACK;
    let in_z = lz >= -LOOKUP_SLACK && lz <= size + LOOKUP_SLACK;
    if in_x && in_z {
        return Some(terrain_local_y(samples, lx, lz, DW_TERRAIN_HEIGHT));
    }
    let side = |v: f64| {
        if v < 0.0 {
            -1.0
        } else if v > size {
            1.0
        } else {
            0.0
        }
    };
    let (dx, dz) = (side(lx), side(lz));
    if dx != 0.0 && dz != 0.0 {
        return None;
    }
    let other = if dx < 0.0 {
        nb.w
    } else if dx > 0.0 {
        nb.e
    } else if dz < 0.0 {
        nb.s
    } else {
        nb.n
    }?;
    Some(terrain_local_y(other, lx - dx * size, lz - dz * size, DW_TERRAIN_HEIGHT))
}
