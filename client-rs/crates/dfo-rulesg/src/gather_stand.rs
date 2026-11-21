//! Where each of a pixel's day of gathering nodes stands, as the gathering host builds its node table
//! (`src/scenes/gatherHost.js` `stand`: `kinds.flatMap((k) => k.nodesOf(ctx))`, the kinds in
//! `src/scenes/professionsHost.js`'s order: herbs, mining, trees, hunting, fishing). Which nodes the day holds is
//! [`crate::node_law`]'s; this module stands them on the pixel's ground:
//!
//! - where DFU's own nature would stand on a tile (`src/world/terrain/terrainNature.js` `natureStandsAt`, `groundAt`,
//!   `insideRocks`), which every node's ground reads;
//! - each kind's stand (`src/scenes/herbHost.js` `standPatches`, `src/scenes/mineHost.js` `standMineNodes` and
//!   `standDungeonVeins`, `src/scenes/treeHost.js` `standTrees`, `src/scenes/fishHost.js` `standSchools`).
//!
//! Pure: the pixel's ground, the book's word on it and the day are handed in. Nothing here decides a yield: the
//! service rolls every harvest (server-account/src/professions.js).
//!
//! Full paths of the JS this module ports: `src/scenes/gatherHost.js`, `src/scenes/herbHost.js`,
//! `src/scenes/mineHost.js`, `src/scenes/treeHost.js`, `src/scenes/fishHost.js`, `src/world/terrain/terrainNature.js`.

use crate::node_law::{
    boulders, dungeon_veins, herb_patches, herb_table, school_spots, trees, vein_table, veins, wood_table, Ground,
    SCHOOLS_PER_PIXEL,
};
use dfo_motor::camera::pow;
use dfo_motor::jsmath::{atan, atan2, cos, hypot2, sin};
use dfo_terrain::sampler::{
    HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE,
};
use dfo_terrain::tiles::WORLD_MAP_TILE_DIM;
use serde::Serialize;
use serde_json::Value;
use std::f64::consts::PI;

// ---------------------------------------------------------------- the ground (src/world/terrain/terrainNature.js)

/// `MAX_STEEPNESS`, `SLOPE_SINK_RATIO`, `NATURE_CLEARANCE`.
pub const MAX_STEEPNESS: f64 = 50.0;
pub const SLOPE_SINK_RATIO: f64 = 70.0;
pub const NATURE_CLEARANCE: f64 = 4.0;
const TILES: usize = WORLD_MAP_TILE_DIM;

/// A pixel's ground: its heightmap samples (129 x 129, x-major) and its tile map (128 x 128, row y).
#[derive(Clone, Copy, Debug)]
pub struct Terrain<'a> {
    pub samples: &'a [f32],
    pub tilemap: &'a [u8],
    /// AUDIT LANDFORMS II H2: DFU's own blend in a location's pixel, whose beach line is asked instead.
    pub beach: Option<&'a [f32]>,
}

/// A location's rect in tiles (`locationRect`): min-inclusive, max-exclusive; with its outline (`shape`) a town keeps
/// the tiles within NATURE_CLEARANCE of its outline instead.
#[derive(Clone, Debug, PartialEq)]
pub struct LocationRect {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    /// `outlineDistance(shape)`: each tile's distance to the outline, made once ([`LocationRect::with_shape`]).
    outline: Option<Vec<f64>>,
}

impl LocationRect {
    /// A rect with no outline (a capital, a World of Daggerfall site).
    pub fn new(x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Self {
        Self { x_min, x_max, y_min, y_max, outline: None }
    }
    /// A town's rect with its outline (128 x 128, 1 a tile of the town).
    pub fn with_shape(mut self, shape: &[u8]) -> Self {
        self.outline = Some(dfo_terrain::town::tile_distance(shape, TILES, TILES));
        self
    }
    /// `outlineDistance(shape)[y * 128 + x]`: tile (x, y)'s distance to the town's outline; None with no outline.
    pub fn outline_at(&self, x: usize, y: usize) -> Option<f64> {
        self.outline.as_ref().map(|d| d.get(y * TILES + x).copied().unwrap_or(f64::INFINITY))
    }
    /// `natureCleared(rect, x, y)`.
    pub fn cleared(&self, x: usize, y: usize) -> bool {
        if let Some(d) = &self.outline {
            return d.get(y * TILES + x).is_some_and(|d| *d <= NATURE_CLEARANCE);
        }
        let (x, y) = (x as f64, y as f64);
        x >= self.x_min - NATURE_CLEARANCE
            && x < self.x_max + NATURE_CLEARANCE
            && y >= self.y_min - NATURE_CLEARANCE
            && y < self.y_max + NATURE_CLEARANCE
    }
}

/// A rock piece's footprint, `[x0, y0, z0, x1, y1, z1]` pixel-local.
pub type Rock = [f64; 6];
/// A stand's road question (`clear(x, z)`): whether a node may stand at a pixel-local point.
pub type Clear<'a> = &'a dyn Fn(f64, f64) -> bool;
/// The pixel's verge (`verge(x, z, reach)`, world/road/roadVerge.js vergeClear): clear of the roads by `reach`.
pub type Verge<'a> = &'a dyn Fn(f64, f64, f64) -> bool;

/// `insideRocks(rocks, x, z)`.
pub fn inside_rocks(rocks: &[Rock], x: f64, z: f64) -> bool {
    rocks.iter().any(|b| x > b[0] && x < b[3] && z > b[2] && z < b[5])
}

/// `sampleHeight`: a sample's height, as a float32.
fn sample_height(s: f32) -> f64 {
    (f64::from(s) * MAX_TERRAIN_HEIGHT) as f32 as f64
}

/// `natureStandsAt`: the pixel-local stand DFU's nature would give a flat on tile (x, y), or None.
pub fn nature_stands_at(
    t: &Terrain,
    rect: Option<&LocationRect>,
    x: f64,
    y: f64,
    clear: Option<Clear>,
) -> Option<[f64; 3]> {
    let h_dim = HEIGHTMAP_DIMENSION;
    let t_dim = TILES as f64;
    if !(x >= 0.0 && x < t_dim && y >= 0.0 && y < t_dim) || x.fract() != 0.0 || y.fract() != 0.0 {
        return None;
    }
    let (xi, yi) = (x as usize, y as usize);
    let height_scale = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
    let cell = TERRAIN_SIZE / (h_dim - 1) as f64;
    let at = |a: usize, b: usize| t.samples.get(a * h_dim + b).map_or(f64::NAN, |s| f64::from(*s)) * height_scale;
    if rect.is_some_and(|r| r.cleared(xi, yi)) {
        return None;
    }
    let tile = t.tilemap.get(yi * TILES + xi)? & 0x3f;
    if !(1..=3).contains(&tile) {
        return None;
    }
    let (hl, hr) = (at(xi.saturating_sub(1), yi), at((xi + 1).min(h_dim - 1), yi));
    let (hd, hu) = (at(xi, yi.saturating_sub(1)), at(xi, (yi + 1).min(h_dim - 1)));
    let steepness = atan(hypot2((hr - hl) / (2.0 * cell), (hu - hd) / (2.0 * cell))) * (180.0 / PI);
    if steepness > MAX_STEEPNESS {
        return None;
    }
    let hx = ((h_dim as f64 * (x / t_dim)).trunc() as usize).min(h_dim - 1);
    let hy = ((h_dim as f64 * (y / t_dim)).trunc() as usize).min(h_dim - 1);
    let line = t.beach.unwrap_or(t.samples);
    if sample_height(*line.get(hy + hx * h_dim)?) < SCALED_BEACH_ELEVATION {
        return None;
    }
    let scale = TERRAIN_SIZE / t_dim;
    if clear.is_some_and(|c| !c(x * scale, y * scale)) {
        return None;
    }
    let ground = dfo_terrain::nature::walk_ground_at(t.samples, x * scale, y * scale);
    Some([x * scale, ground - steepness / SLOPE_SINK_RATIO, y * scale])
}

/// `groundAt(heightmapData, mx, mz)`: the ground's height at a pixel-local point, bilinear between its samples.
pub fn ground_at(samples: &[f32], mx: f64, mz: f64) -> f64 {
    let h_dim = HEIGHTMAP_DIMENSION;
    let last = (h_dim - 1) as f64;
    let cell = TERRAIN_SIZE / TILES as f64;
    let (fx, fz) = ((mx / cell).min(last).max(0.0), (mz / cell).min(last).max(0.0));
    let (x0, z0) = (fx.floor().min(last - 1.0), fz.floor().min(last - 1.0));
    let (tx, tz) = (fx - x0, fz - z0);
    let (x0, z0) = (x0 as usize, z0 as usize);
    let h = |a: usize, b: usize| samples.get(a * h_dim + b).map_or(f64::NAN, |s| f64::from(*s));
    let top = h(x0, z0) * (1.0 - tz) + h(x0, z0 + 1) * tz;
    let bot = h(x0 + 1, z0) * (1.0 - tz) + h(x0 + 1, z0 + 1) * tz;
    (top * (1.0 - tx) + bot * tx) * MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE
}

/// The tile a law point (u, v) falls on.
fn tile_of(u: f64) -> f64 {
    (u * TILES as f64).floor().min((TILES - 1) as f64)
}

// ---------------------------------------------------------------- the kinds' stands

/// The node table's row: one node a kind stood on the pixel, as its kind's `nodesOf` gives it, with `kind` (the
/// kind's id) set as gatherHost.js does. Fields a kind does not give are None.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GatherNode {
    /// The node's id (`nodeKey`, `dveinKey`, a school's).
    pub key: String,
    /// The kind's id: `herb`, `mine`, `tree` or `haul` (Fishing's).
    pub kind: &'static str,
    /// `vein`, `boulder`, `dvein` or `tree`; None for an herb patch and a school.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub what: Option<&'static str>,
    /// The law's slot (a school's `k`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<&'static str>,
    /// An herb patch's plant template, and whether it is out of season.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub herb: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off_season: Option<bool>,
    /// A tree of a rare wood.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rare: Option<bool>,
    /// A vein of the region's signature ore.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<bool>,
    /// The forest flat a tree is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flat: Option<ForestFlat>,
    /// Where it stands, pixel-local metres (a dungeon vein's in the dungeon's frame).
    pub local: [f64; 3],
    /// A vein's or a boulder's rock piece (`Some(None)`: none).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rock: Option<Option<Rock>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<f64>,
    /// A fish school.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub school: Option<bool>,
}

impl GatherNode {
    fn new(key: String, kind: &'static str, local: [f64; 3]) -> Self {
        Self {
            key,
            kind,
            what: None,
            slot: None,
            k: None,
            tier: None,
            material: None,
            herb: None,
            off_season: None,
            rare: None,
            signature: None,
            flat: None,
            local,
            rock: None,
            lift: None,
            reach: None,
            school: None,
        }
    }
}

/// A forest's tree flat (`entry.forest.trees[i]`): its id, its group and place in it, where it stands, and (Real
/// forests) how wooded its tile is.
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct ForestFlat {
    pub id: f64,
    pub group: String,
    pub i: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub wood: Option<f64>,
}

/// `nodeKey({ kind, x, y, day, slot })`.
fn node_key(kind: &str, g: &Ground, slot: f64) -> String {
    use dfo_js::num_str;
    format!("{kind}:{}:{}:{}:{}", num_str(g.x), num_str(g.y), num_str(g.day), num_str(slot))
}

/// `PATCH_MARK.w`: a patch's glow's width (m).
const PATCH_MARK_W: f64 = 2.2;

/// `standPatches`: the day's patches, each where nature stands on its tile, never in a rock nor over a road.
pub fn stand_patches(
    g: &Ground,
    seasonal_eye: bool,
    t: &Terrain,
    rect: Option<&LocationRect>,
    rocks: &[Rock],
    verge: Option<Verge>,
) -> Vec<GatherNode> {
    if herb_table(g.climate).is_empty() {
        return Vec::new();
    }
    let road = verge.map(|v| move |x, z| v(x, z, PATCH_MARK_W / 2.0));
    let clear = road.as_ref().map(|c| c as Clear);
    let mut out = Vec::new();
    for p in herb_patches(g, seasonal_eye) {
        let Some(base) = nature_stands_at(t, rect, tile_of(p.u), tile_of(p.v), clear) else { continue };
        if inside_rocks(rocks, base[0], base[2]) {
            continue;
        }
        let mut n = GatherNode::new(node_key("herb", g, p.slot), "herb", base);
        n.slot = Some(p.slot);
        n.herb = Some(p.herb);
        n.tier = Some(p.tier as f64);
        n.off_season = Some(p.off_season);
        out.push(n);
    }
    out
}

/// `FOREST.woods`: a flat at least this wooded is the woods'.
const FOREST_WOODS: f64 = 0.5;
/// `TRUNK_LIFT`: a tree's aim point over its foot (m).
const TRUNK_LIFT: f64 = 1.2;

/// `standTrees`: the day's trees, each at the unclaimed forest flat nearest its law point, never one in a rock.
pub fn stand_trees(g: &Ground, forest: &[ForestFlat], rocks: &[Rock]) -> Vec<GatherNode> {
    let mut out = Vec::new();
    if wood_table(g.climate).is_empty() || forest.is_empty() {
        return out;
    }
    let woods: Vec<&ForestFlat> = forest.iter().filter(|f| f.wood.unwrap_or(0.0) >= FOREST_WOODS).collect();
    let from: Vec<&ForestFlat> = if woods.is_empty() { forest.iter().collect() } else { woods };
    let flats: Vec<&ForestFlat> = from.into_iter().filter(|f| !inside_rocks(rocks, f.x, f.z)).collect();
    let mut claimed: Vec<f64> = Vec::new();
    for t in trees(g) {
        let (lx, lz) = (t.u * TERRAIN_SIZE, t.v * TERRAIN_SIZE);
        let mut best: Option<&ForestFlat> = None;
        let mut best_d = f64::INFINITY;
        for f in &flats {
            if claimed.contains(&f.id) {
                continue;
            }
            let d = pow(f.x - lx, 2.0) + pow(f.z - lz, 2.0);
            if d < best_d {
                best_d = d;
                best = Some(f);
            }
        }
        let Some(best) = best else { break };
        claimed.push(best.id);
        let mut n = GatherNode::new(node_key("tree", g, t.slot), "tree", [best.x, best.y, best.z]);
        n.what = Some("tree");
        n.slot = Some(t.slot);
        n.tier = Some(t.tier);
        n.material = Some(t.material);
        n.rare = Some(t.special);
        n.flat = Some(best.clone());
        n.lift = Some(TRUNK_LIFT);
        out.push(n);
    }
    out
}

/// mineHost.js's footing constants: `ROCK_OFFSET`, `NODE_SPACING_M`, `FOOT_INSET_M`, `VEIN_STONE_REACH`,
/// `FOOT_SIDES`, `BOULDER_LIFT`, and the glows' widths (`MINE_MARKS`).
const ROCK_OFFSET: f64 = 0.4;
const NODE_SPACING_M: f64 = 6.0;
const FOOT_INSET_M: f64 = 0.5;
const VEIN_STONE_REACH: i64 = 24;
const FOOT_SIDES: usize = 8;
const BOULDER_LIFT: f64 = 0.4;
const VEIN_MARK_W: f64 = 1.6;
const BOULDER_MARK_W: f64 = 2.1;

/// `onPixel`: a pixel-local point FOOT_INSET_M inside the pixel.
fn on_pixel(x: f64, z: f64) -> bool {
    let inside = FOOT_INSET_M..=TERRAIN_SIZE - FOOT_INSET_M;
    inside.contains(&x) && inside.contains(&z)
}

/// `rockFoot(box, x, z)`: the footprint's point nearest (x, z), on its edge, ROCK_OFFSET out from its centre.
pub fn rock_foot(b: &Rock, x: f64, z: f64) -> [f64; 2] {
    let (cx, cz) = ((b[0] + b[3]) / 2.0, (b[2] + b[5]) / 2.0);
    let mut qx = b[0].max(b[3].min(x));
    let mut qz = b[2].max(b[5].min(z));
    if qx > b[0] && qx < b[3] && qz > b[2] && qz < b[5] {
        let d = [qx - b[0], b[3] - qx, qz - b[2], b[5] - qz];
        let m = (1..4).fold(0, |m, i| if d[i] < d[m] { i } else { m });
        match m {
            0 => qx = b[0],
            1 => qx = b[3],
            2 => qz = b[2],
            _ => qz = b[5],
        }
    }
    let (mut dx, mut dz) = (qx - cx, qz - cz);
    let l = hypot2(dx, dz);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    dx /= l;
    dz /= l;
    [qx + dx * ROCK_OFFSET, qz + dz * ROCK_OFFSET]
}

/// `toBox`: the distance from (x, z) to a box's footprint (0 inside).
fn to_box(b: &Rock, x: f64, z: f64) -> f64 {
    hypot2((b[0] - x).max(0.0).max(x - b[3]), (b[2] - z).max(0.0).max(z - b[5]))
}

/// `footTargets`: (x, z), then the FOOT_SIDES bearings by how near they turn to it, as far points.
fn foot_targets(b: &Rock, x: f64, z: f64) -> Vec<[f64; 2]> {
    let (cx, cz) = ((b[0] + b[3]) / 2.0, (b[2] + b[5]) / 2.0);
    let far = (b[3] - b[0]).max(b[5] - b[2]) + 10.0;
    let toward = atan2(z - cz, x - cx);
    let mut sides: Vec<(f64, f64)> = (0..FOOT_SIDES)
        .map(|k| {
            let a = (k as f64 * 2.0 * PI) / FOOT_SIDES as f64;
            (a, atan2(sin(a - toward), cos(a - toward)).abs())
        })
        .collect();
    dfo_js::sort_by(&mut sides, |p, q| {
        let d = p.1 - q.1;
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            p.0 - q.0
        }
    });
    std::iter::once([x, z]).chain(sides.into_iter().map(|(a, _)| [cx + cos(a) * far, cz + sin(a) * far])).collect()
}

/// `nearestStone`: the stone tile nearest (tx, ty) within `reach` tiles where nature could stand, outside every rock.
fn nearest_stone(
    t: &Terrain,
    rect: Option<&LocationRect>,
    tx: f64,
    ty: f64,
    rocks: &[Rock],
    clear: Option<Clear>,
) -> Option<[f64; 3]> {
    let reach = VEIN_STONE_REACH;
    let (mut best, mut best_d) = (None, i64::MAX);
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let d = dx * dx + dy * dy;
            if d >= best_d || d > reach * reach {
                continue;
            }
            let (x, y) = (tx as i64 + dx, ty as i64 + dy);
            if x < 0 || y < 0 || x >= TILES as i64 || y >= TILES as i64 {
                continue;
            }
            if t.tilemap.get(y as usize * TILES + x as usize).is_none_or(|v| v & 0x3f != 3) {
                continue;
            }
            if let Some(at) = nature_stands_at(t, rect, x as f64, y as f64, clear) {
                if !inside_rocks(rocks, at[0], at[2]) {
                    best = Some(at);
                    best_d = d;
                }
            }
        }
    }
    best
}

/// What `standMineNodes` reads of a pixel beside its law ground.
#[derive(Clone, Copy)]
pub struct MineGround<'a> {
    pub terrain: Terrain<'a>,
    pub rect: Option<&'a LocationRect>,
    /// The pixel's own rock pieces.
    pub rocks: &'a [Rock],
    /// ROCK-NEAR: the built neighbours' pieces reaching in.
    pub near: &'a [Rock],
    pub verge: Option<Verge<'a>>,
    /// STONE-HEAPS: World of Daggerfall's rock fields stand here (the Bay's ground).
    pub fields: bool,
}

/// `standMineNodes`: the day's veins and boulders, each at a rock piece's clear foot, else on the stone near its law
/// point. The veins first, then the boulders.
pub fn stand_mine_nodes(g: &Ground, surveyed: bool, m: &MineGround) -> Vec<GatherNode> {
    let pieces = m.rocks;
    let solid: Vec<Rock> = pieces.iter().chain(m.near.iter()).copied().collect();
    let mut taken: Vec<[f64; 2]> = Vec::new();
    let t = &m.terrain;
    let on_stone = |u: f64, v: f64, half: f64, ok: Option<Clear>| -> Option<[f64; 3]> {
        let road = m.verge.map(|vg| move |x, z| vg(x, z, half));
        let pass = |x: f64, z: f64| road.as_ref().is_none_or(|r| r(x, z)) && ok.is_none_or(|o| o(x, z));
        let pass: Option<Clear> = if ok.is_some() || road.is_some() { Some(&pass) } else { None };
        nearest_stone(t, m.rect, tile_of(u), tile_of(v), &solid, pass).or_else(|| {
            nature_stands_at(t, m.rect, tile_of(u), tile_of(v), pass).filter(|a| !inside_rocks(&solid, a[0], a[2]))
        })
    };
    let spaced_of =
        |taken: &[[f64; 2]], x: f64, z: f64| !taken.iter().any(|t| hypot2(t[0] - x, t[1] - z) < NODE_SPACING_M);
    let claim = |taken: &mut Vec<[f64; 2]>, x: f64, z: f64| -> Option<(Rock, [f64; 2])> {
        let mut order: Vec<(usize, f64)> = pieces.iter().enumerate().map(|(i, b)| (i, to_box(b, x, z))).collect();
        dfo_js::sort_by(&mut order, |a, b| {
            let d = a.1 - b.1;
            if d != 0.0 && !d.is_nan() {
                d
            } else {
                a.0 as f64 - b.0 as f64
            }
        });
        for (i, _) in order {
            for [tx, tz] in foot_targets(&pieces[i], x, z) {
                let foot = rock_foot(&pieces[i], tx, tz);
                if !on_pixel(foot[0], foot[1]) || inside_rocks(&solid, foot[0], foot[1]) {
                    continue;
                }
                if !spaced_of(taken, foot[0], foot[1]) {
                    continue;
                }
                taken.push(foot);
                return Some((pieces[i], foot));
            }
        }
        None
    };
    let mut stones = Vec::new();
    for b in boulders(g) {
        let (mut local, mut rock) = (None, None);
        if let Some((r, [fx, fz])) = claim(&mut taken, b.u * TERRAIN_SIZE, b.v * TERRAIN_SIZE) {
            local = Some([fx, ground_at(t.samples, fx, fz), fz]);
            rock = Some(r);
        } else if !m.fields {
            let snapshot = taken.clone();
            let spaced = |x: f64, z: f64| spaced_of(&snapshot, x, z);
            if let Some(at) = on_stone(b.u, b.v, BOULDER_MARK_W / 2.0, Some(&spaced)) {
                local = Some(at);
                taken.push([at[0], at[2]]);
            }
        }
        let Some(local) = local else { continue };
        let mut n = GatherNode::new(node_key("boulder", g, b.slot), "mine", local);
        n.what = Some("boulder");
        n.slot = Some(b.slot);
        n.tier = Some(b.tier);
        n.material = Some(b.material);
        n.rock = Some(rock);
        n.lift = Some(BOULDER_LIFT);
        stones.push(n);
    }
    let mut out = Vec::new();
    if !vein_table(g.climate).is_empty() {
        for v in veins(g, surveyed) {
            let claimed = claim(&mut taken, v.u * TERRAIN_SIZE, v.v * TERRAIN_SIZE);
            let rock = claimed.map(|c| c.0);
            let mut local = claimed.map(|(_, [fx, fz])| [fx, ground_at(t.samples, fx, fz), fz]);
            if local.is_none() {
                let half = VEIN_MARK_W / 2.0;
                let snapshot = taken.clone();
                let spaced = |x: f64, z: f64| spaced_of(&snapshot, x, z);
                let at = (if m.fields { None } else { on_stone(v.u, v.v, half, Some(&spaced)) })
                    .or_else(|| on_stone(v.u, v.v, half, None));
                if let Some(at) = at {
                    local = Some(at);
                    if !m.fields {
                        taken.push([at[0], at[2]]);
                    }
                }
            }
            let Some(local) = local else { continue };
            let mut n = GatherNode::new(node_key("vein", g, v.slot), "mine", local);
            n.what = Some("vein");
            n.slot = Some(v.slot);
            n.tier = Some(v.tier);
            n.material = Some(v.material);
            n.signature = Some(v.special);
            n.rock = Some(rock);
            n.lift = Some(0.5);
            out.push(n);
        }
    }
    out.extend(stones);
    out
}

/// `standDungeonVeins`: the dungeon's veins of the day where `wall(marker, bearing)` lays them, in its frame.
pub fn stand_dungeon_veins(
    dungeon: f64,
    day: f64,
    climate: f64,
    confirmed: bool,
    wall: &dyn Fn(f64, f64) -> Option<[f64; 3]>,
) -> Vec<GatherNode> {
    let mut out = Vec::new();
    for v in dungeon_veins(dungeon, day, climate, confirmed) {
        let Some(at) = wall(v.marker, v.bearing) else { continue };
        let key = format!("dvein:{}:{}:{}", dfo_js::num_str(dungeon), dfo_js::num_str(day), dfo_js::num_str(v.slot));
        let mut n = GatherNode::new(key, "mine", at);
        n.what = Some("dvein");
        n.slot = Some(v.slot);
        n.tier = Some(v.tier);
        n.material = Some(v.material);
        n.lift = Some(0.4);
        n.reach = Some(2.5);
        out.push(n);
    }
    out
}

/// `standSchools`: the day's fish schools, each on the first open water its spots find.
pub fn stand_schools(px: f64, py: f64, day: f64, t: &Terrain) -> Vec<GatherNode> {
    let scale = TERRAIN_SIZE / TILES as f64;
    let mut out = Vec::new();
    for k in 0..SCHOOLS_PER_PIXEL {
        let k = k as f64;
        for (u, v) in school_spots(px, py, day, k) {
            let (tx, ty) = (tile_of(u), tile_of(v));
            let raw = t.tilemap.get(ty as usize * TILES + tx as usize).copied();
            if dfo_motor::exterior::player_tile_map_index(raw) != dfo_motor::exterior::WATER_TILE_INDEX {
                continue;
            }
            let (x, z) = ((tx + 0.5) * scale, (ty + 0.5) * scale);
            let key = format!(
                "school:{}:{}:{}:{}",
                dfo_js::num_str(px),
                dfo_js::num_str(py),
                dfo_js::num_str(day),
                dfo_js::num_str(k)
            );
            let mut n = GatherNode::new(key, "haul", [x, ground_at(t.samples, x, z), z]);
            n.k = Some(k);
            n.school = Some(true);
            out.push(n);
            break;
        }
    }
    out
}

// ---------------------------------------------------------------- the node table (gatherHost.js stand)

/// What the profession book says that the node table reads: whether the professions are open to this character, and
/// its specialisations at rank 100 (`book.track(p).specs[100]`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BookWord {
    /// `book.state.open === true`.
    pub open: bool,
    /// Herbalism's rank-100 specialisation (`seasonal-eye` stands the off-season herbs).
    pub herbalism100: Option<String>,
    /// Mining's rank-100 specialisation (`stonebreaker`, the Surveyor, draws its veins over the whole table).
    pub mining100: Option<String>,
}

/// professionLaw.js `SURVEYOR`.
pub const SURVEYOR: &str = "stonebreaker";

/// What the host knows of a built pixel (`entry`, `deps.pixelInfo` with the jungle word): its law ground (climate,
/// region, jungle; the day and pixel), its terrain, its location's rect, its rocks and its neighbours', its verge and
/// its forest's tree flats.
pub struct PixelEntry<'a> {
    pub ground: Ground,
    pub terrain: Terrain<'a>,
    pub rect: Option<&'a LocationRect>,
    pub rocks: &'a [Rock],
    pub near: &'a [Rock],
    pub verge: Option<Verge<'a>>,
    pub forest: &'a [ForestFlat],
}

/// gatherHost.js `stand(entry)`'s `rec.nodes`: the node table of one built pixel - none while the book is shut, for a
/// pixel with no ground word, or one the witnesses confirmed as something else; else herbs, mining, trees, hunting
/// (none on the ground) and fishing, as `book.pixel(px, py)` (`fact`) holds the pixel confirmed or not.
/// Not stood here: a Motherlode (net/motherlodeBook.js standingOn, a book of its own) and the settlement filter
/// (`deps.settled`, the host's).
pub fn pixel_nodes(entry: &PixelEntry, book: &BookWord, fact: Option<&Value>) -> Vec<GatherNode> {
    if !book.open {
        return Vec::new();
    }
    let info = &entry.ground;
    let state = fact.and_then(|f| f.get("state")).and_then(Value::as_str);
    let confirmed = matches!(state, Some("confirmed" | "disputed"));
    if let (true, Some(f)) = (confirmed, fact) {
        let num = |k: &str| f.get(k).and_then(Value::as_f64);
        let jungle = f.get("jungle") == Some(&Value::Bool(true));
        if num("climate") != Some(info.climate) || num("region") != info.region || jungle != info.jungle {
            return Vec::new();
        }
    }
    let g = Ground { confirmed, ..*info };
    let rocks_near: Vec<Rock> = entry.rocks.iter().chain(entry.near.iter()).copied().collect();
    let seasonal_eye = book.herbalism100.as_deref() == Some("seasonal-eye");
    let surveyed = book.mining100.as_deref() == Some(SURVEYOR);
    let mut out = stand_patches(&g, seasonal_eye, &entry.terrain, entry.rect, &rocks_near, entry.verge);
    let mine = MineGround {
        terrain: entry.terrain,
        rect: entry.rect,
        rocks: entry.rocks,
        near: entry.near,
        verge: entry.verge,
        fields: dfo_travel::world::in_bay(g.x, g.y),
    };
    out.extend(stand_mine_nodes(&g, surveyed, &mine));
    out.extend(stand_trees(&g, entry.forest, &rocks_near));
    out.extend(stand_schools(g.x, g.y, g.day, &entry.terrain));
    out
}
