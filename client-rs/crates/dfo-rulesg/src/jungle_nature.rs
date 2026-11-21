//! Port of the rule half of src/world/terrain/jungleNature.js: the jungle's numbers ([`JUNGLE`]), which tiles of a
//! pixel the jungle owns and how much ([`jungle_tiles`]: the share, the border's stands, each tile's ground, slope,
//! light, glade and open fields, and the ground a graht-oak's foot may cover), the canopy's sites and species, and the
//! glade field. These feed dfo-scene's graht_sites (grahtHost's stand) and the trail test (dfo-terrain's trails).
//!
//! The JS functions this needs from other files come in as closures, so this crate does not depend on the drawing
//! crates: the jungle share at a point (jungleRegion.js `jungleShare(jungleDepthAt(...))`), the forest field
//! (terrainNature.js forestCover), a town's clearing (natureCleared) and the places' pull (placesPull).
//!
//! Not ported here: jungleLayout's flats (the canopy, understorey and floor trees) and the roadside pairs
//! (jungleRoadside.js standPairs). The crate README lists them as gaps.

use dfo_js::to_int32;

/// src/world/terrain/terrainSampler.js TERRAIN_SIZE: a map pixel's side (m).
pub const TERRAIN_SIZE: f64 = 32768.0 * 0.025;
/// src/world/terrain/terrainSampler.js HEIGHTMAP_DIMENSION.
pub const HEIGHTMAP_DIMENSION: usize = 129;
/// src/world/terrain/terrainSampler.js MAX_TERRAIN_HEIGHT.
pub const MAX_TERRAIN_HEIGHT: f64 = 1539.0;
/// src/world/terrain/terrainSampler.js STREAMING_TERRAIN_SCALE.
pub const STREAMING_TERRAIN_SCALE: f64 = 1.25;
/// src/world/terrain/terrainSampler.js SCALED_BEACH_ELEVATION.
pub const SCALED_BEACH_ELEVATION: f64 = 40.0;
/// src/world/terrain/terrainTiles.js WORLD_MAP_TILE_DIM: a pixel's tiles a side.
pub const WORLD_MAP_TILE_DIM: usize = 128;
/// src/world/jungle/jungleRegion.js JUNGLE_EDGE: `[out, in]` (m).
pub const JUNGLE_EDGE: [f64; 2] = [60.0, 480.0];
/// src/world/jungle/jungleRegion.js JUNGLE_WANDER_MAX (m).
pub const JUNGLE_WANDER_MAX: f64 = 190.0;
/// src/world/jungle/grahtOaks.js GRAHT_LAND_RECORDS: the tile records a graht-oak's foot may cover.
pub const GRAHT_LAND_RECORDS: [u8; 11] = [1, 2, 3, 10, 11, 12, 15, 16, 17, 51, 53];

/// One octave of the border's stand noise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Octave {
    pub cell: f64,
    pub weight: f64,
}

/// src/world/terrain/jungleNature.js JUNGLE: the jungle's numbers. Tiles are DFU's (6.4 m). A species is
/// jungleModels.js JUNGLE_SPECIES's index (0 banyan, 1 kapok, 2 fig, 3 flame, 4 mahogany).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JungleLaw {
    pub cell: usize,
    pub canopy: f64,
    pub glade_off: [f64; 2],
    pub glade_edge: [f64; 2],
    pub emergent: f64,
    pub emergent_scale: [f64; 2],
    pub canopy_scale: [f64; 2],
    pub under: f64,
    pub gap_under: f64,
    pub under_scale: [f64; 2],
    pub under_clear: f64,
    pub crown: f64,
    pub palm: f64,
    pub cover: f64,
    pub glade_cover: f64,
    pub cover_clear: f64,
    /// The ground's share by DFU's tile record 1 (dirt), 2 (grass), 3 (stone); any other record grows nothing.
    pub ground: [f64; 3],
    pub max_steep: f64,
    pub floor_steep: f64,
    pub stands: [Octave; 2],
    pub stands_stretch: f64,
    pub stands_salt: i32,
    pub inset: [f64; 2],
    pub under_inset: [f64; 2],
    pub tile_inset: [f64; 2],
    pub base: [f64; 5],
    pub grove_cell: f64,
    pub grove_floor: f64,
    pub grove_gain: f64,
    pub grove_salt: i32,
    pub low: f64,
    pub high: f64,
    pub lowland: [f64; 5],
    pub upland: [f64; 5],
    pub light: f64,
    /// `(species, weight)` pools.
    pub emergents: [(usize, f64); 2],
    pub young: [(usize, f64); 4],
}

/// src/world/terrain/jungleNature.js JUNGLE.
pub const JUNGLE: JungleLaw = JungleLaw {
    cell: 2,
    canopy: 0.9,
    glade_off: [4096.5, -2048.5],
    glade_edge: [0.385, 0.44],
    emergent: 0.08,
    emergent_scale: [1.28, 1.55],
    canopy_scale: [0.8, 1.18],
    under: 0.16,
    gap_under: 0.42,
    under_scale: [0.36, 0.62],
    under_clear: 4.5,
    crown: 9.0,
    palm: 0.05,
    cover: 0.5,
    glade_cover: 0.68,
    cover_clear: 2.2,
    ground: [0.7, 1.0, 0.2],
    max_steep: 34.0,
    floor_steep: 50.0,
    stands: [Octave { cell: 8.0, weight: 0.65 }, Octave { cell: 2.0, weight: 0.35 }],
    stands_stretch: 2.0,
    stands_salt: 541,
    inset: [0.25, 0.75],
    under_inset: [0.2, 0.8],
    tile_inset: [0.1, 0.9],
    base: [1.0, 0.75, 1.0, 0.45, 0.95],
    grove_cell: 32.0,
    grove_floor: 0.25,
    grove_gain: 1.5,
    grove_salt: 523,
    low: 25.0,
    high: 120.0,
    lowland: [1.8, 0.7, 1.4, 1.0, 0.7],
    upland: [0.6, 1.6, 0.9, 0.8, 1.5],
    light: 3.0,
    emergents: [(1, 1.0), (4, 0.8)],
    young: [(3, 0.5), (2, 0.25), (0, 0.15), (4, 0.1)],
};

/// src/world/terrain/jungleNature.js JUNGLE_PALMS: archive 500's Tree records (the mid storey).
pub const JUNGLE_PALMS: [u32; 7] = [12, 13, 14, 15, 16, 18, 30];
/// src/world/terrain/jungleNature.js JUNGLE_COVER: archive 500's other records (the floor).
pub const JUNGLE_COVER: [u32; 24] =
    [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 17, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31];

/// `Math.tan(JUNGLE.maxSteep in radians) ** 2`, as V8 computes it.
pub const TAN_MAX_SQ: f64 = 0.4549617392929703;
/// `Math.tan(JUNGLE.floorSteep in radians) ** 2`, as V8 computes it.
pub const TAN_FLOOR_SQ: f64 = 1.4202766254612063;

/// The ground's share of a tile record (JUNGLE.ground), None for a record that grows nothing.
pub fn ground_share(record: u8) -> Option<f64> {
    match record {
        1..=3 => Some(JUNGLE.ground[record as usize - 1]),
        _ => None,
    }
}

fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    let t = clamp01((v - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// `Math.min(1, Math.max(0, v))`: -0 reads as +0, NaN stays NaN.
pub(crate) fn clamp01(v: f64) -> f64 {
    if v.is_nan() {
        v
    } else if v > 0.0 {
        v.min(1.0)
    } else {
        0.0
    }
}

/// src/world/ecotone.js ecoOrigin: a pixel's first world tile on each axis (ECOTONE.row0 512).
pub fn eco_origin(px: i32, py: i32) -> [f64; 2] {
    [f64::from(px) * 128.0, f64::from(512 - py) * 128.0]
}

/// src/world/ecotone.js ecoHash: the lattice hash, its top 24 bits as [0, 1).
fn eco_hash(ix: f64, iz: f64, salt: i32) -> f64 {
    let mut h = (to_int32(ix) as u32).wrapping_mul(0x8da6b343)
        ^ (to_int32(iz) as u32).wrapping_mul(0xd8163841)
        ^ (salt as u32).wrapping_mul(0xcb1ab31f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846ca68b);
    h ^= h >> 16;
    f64::from(h >> 8) / 16777216.0
}

/// src/world/ecotone.js ecoNoise: value noise on a lattice of `cell` tiles at a pixel-local point (tiles).
pub fn eco_noise(origin: [f64; 2], tx: f64, tz: f64, cell: f64, salt: i32) -> f64 {
    let (qx, qz) = (tx / cell, tz / cell);
    let (fx0, fz0) = (qx.floor(), qz.floor());
    let (ix, iz) = (origin[0] / cell + fx0, origin[1] / cell + fz0);
    let (fx, fz) = (qx - fx0, qz - fz0);
    let (ux, uz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let a = eco_hash(ix, iz, salt);
    let b = eco_hash(ix + 1.0, iz, salt);
    let c = eco_hash(ix, iz + 1.0, salt);
    let d = eco_hash(ix + 1.0, iz + 1.0, salt);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uz
}

/// src/world/terrain/jungleNature.js jungleStandNoise: a tile's border stand noise in [0, 1], pixel-local tiles.
pub fn jungle_stand_noise(origin: [f64; 2], tx: f64, tz: f64) -> f64 {
    let mut n = 0.0;
    for (k, o) in JUNGLE.stands.iter().enumerate() {
        n += o.weight * eco_noise(origin, tx, tz, o.cell, JUNGLE.stands_salt + k as i32);
    }
    clamp01((n - 0.5) * JUNGLE.stands_stretch + 0.5)
}

/// src/world/terrain/jungleNature.js canopySite: whether the cell whose first world tile is (wx, wz) is a canopy site
/// (every other cell, a quincunx on the world's lattice).
pub fn canopy_site(wx: f64, wz: f64) -> bool {
    to_int32((wx + wz) / JUNGLE.cell as f64) & 1 == 0
}

/// src/world/terrain/jungleNature.js jungleWhole: whether the jungle owns every tile of a pixel whose 3x3 is `nine`.
pub fn jungle_whole(nine: &[f64; 9]) -> bool {
    let lo = nine.iter().fold(f64::INFINITY, |a, &b| a.min(b));
    lo * TERRAIN_SIZE - JUNGLE_WANDER_MAX >= JUNGLE_EDGE[1]
}

/// Whether the jungle's line, wander and all, can reach a tile of a pixel whose 3x3 is `nine` (jungleLayout's early out).
pub fn jungle_reaches(nine: &[f64; 9]) -> bool {
    let hi = nine.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
    hi * TERRAIN_SIZE + JUNGLE_WANDER_MAX > -JUNGLE_EDGE[0]
}

/// src/world/terrain/jungleNature.js pick: the index a draw in [0, 1) picks from `weights`.
pub fn pick(weights: &[f64], draw: f64) -> usize {
    let sum: f64 = weights.iter().sum();
    let mut at = draw * sum;
    for (i, w) in weights.iter().enumerate() {
        at -= w;
        if at < 0.0 {
            return i;
        }
    }
    weights.len().saturating_sub(1)
}

/// src/world/terrain/jungleNature.js fromPool: a species from a fixed `(species, weight)` pool.
pub fn from_pool(pool: &[(usize, f64)], draw: f64) -> usize {
    let w: Vec<f64> = pool.iter().map(|p| p.1).collect();
    pool.get(pick(&w, draw)).map_or(0, |p| p.0)
}

/// src/world/terrain/jungleNature.js canopySpecies: a canopy tree's species at pixel-local tile (tx, tz), its ground
/// `above` the beach (m), its `light` (0 closed canopy, 1 a glade) and a draw in [0, 1).
pub fn canopy_species(origin: [f64; 2], tx: f64, tz: f64, above: f64, light: f64, draw: f64) -> usize {
    let low_w = 1.0 - smoothstep(0.0, JUNGLE.low, above);
    let high_w = smoothstep(JUNGLE.low, JUNGLE.high, above);
    let w: Vec<f64> = (0..5)
        .map(|s| {
            let grove = JUNGLE.grove_floor
                + JUNGLE.grove_gain * eco_noise(origin, tx, tz, JUNGLE.grove_cell, JUNGLE.grove_salt + s as i32);
            let ground = lerp(1.0, JUNGLE.lowland[s], low_w) * lerp(1.0, JUNGLE.upland[s], high_w);
            JUNGLE.base[s] * grove * ground * if s == 3 { 1.0 + JUNGLE.light * light } else { 1.0 }
        })
        .collect();
    pick(&w, draw)
}

/// src/world/terrain/jungleNature.js GLADE_LATTICE: the glades' lattice step (tiles).
pub const GLADE_LATTICE: usize = 4;

/// A pixel's glade field (jungleNature.js gladeField): the forest field sampled on the world's lattice, read bilinearly.
pub struct GladeField {
    n: usize,
    g: Vec<f64>,
}

impl GladeField {
    /// gladeField(px, py), with `forest_cover(tx, tz)` the forests' field (terrainNature.js forestCover).
    pub fn new(px: i32, py: i32, forest_cover: &dyn Fn(f64, f64) -> f64) -> Self {
        let l = GLADE_LATTICE as f64;
        let n = WORLD_MAP_TILE_DIM / GLADE_LATTICE + 1;
        let dim = WORLD_MAP_TILE_DIM as f64;
        let ox = f64::from(px) * dim + JUNGLE.glade_off[0];
        let oz = -f64::from(py) * dim + JUNGLE.glade_off[1];
        let mut g = vec![0.0; n * n];
        for j in 0..n {
            for i in 0..n {
                g[j * n + i] = forest_cover(ox + i as f64 * l, oz + j as f64 * l);
            }
        }
        GladeField { n, g }
    }

    /// The field at pixel-local tile (x, y).
    pub fn at(&self, x: f64, y: f64) -> f64 {
        let (n, g, l) = (self.n, &self.g, GLADE_LATTICE as f64);
        let (fx, fy) = (x / l, y / l);
        let i = ((n - 2) as f64).min(fx.floor());
        let j = ((n - 2) as f64).min(fy.floor());
        let (u, v) = (fx - i, fy - j);
        let (i, j) = (i.max(0.0) as usize, j.max(0.0) as usize);
        (g[j * n + i] * (1.0 - u) + g[j * n + i + 1] * u) * (1.0 - v)
            + (g[(j + 1) * n + i] * (1.0 - u) + g[(j + 1) * n + i + 1] * u) * v
    }
}

/// What [`jungle_tiles`] reads of a pixel. Arrays are the terrain job's: the heightmap is
/// HEIGHTMAP_DIMENSION squared (`x * dim + y`), the tilemap and paths WORLD_MAP_TILE_DIM squared (`y * dim + x`).
pub struct JungleIn<'a> {
    pub px: i32,
    pub py: i32,
    /// The jungle field's 3x3 (jungleRegion.js jungleNine).
    pub nine: &'a [f64; 9],
    /// Whether a canopy zone closes this pixel (the job's `canopy` 3x3 is set): a graht-oak's foot then lies on any
    /// GRAHT_LAND_RECORDS tile.
    pub canopy: bool,
    pub heightmap: &'a [f32],
    pub tilemap: &'a [u8],
    /// The beach heights (the job's `beach`), None to read the heightmap.
    pub beach: Option<&'a [f32]>,
    /// The road painter's track mask, None for none.
    pub paths: Option<&'a [u8]>,
    /// `jungleShare(jungleDepthAt(px, py, nine, x, z))` at a pixel-local point (m).
    pub share_at: &'a dyn Fn(f64, f64) -> f64,
    /// terrainNature.js forestCover at a world tile (the glade field's source).
    pub forest_cover: &'a dyn Fn(f64, f64) -> f64,
    /// Whether a place's rect clears tile (x, y) (terrainNature.js natureCleared over the town and the places).
    pub cleared: &'a dyn Fn(usize, usize) -> bool,
    /// terrainNature.js placesPull(pois, x, y).
    pub pull: &'a dyn Fn(usize, usize) -> f64,
}

/// A pixel's jungle tiles (jungleLayout's tile arrays), each WORLD_MAP_TILE_DIM squared, index `y * dim + x`.
#[derive(Clone, Debug, PartialEq)]
pub struct JungleTiles {
    /// Every tile the jungle's (jungleWhole).
    pub whole: bool,
    /// The jungle's share at each tile's middle.
    pub share: Vec<f32>,
    /// 1 where the jungle owns the tile (its share beat the border's stand noise).
    pub mine: Vec<u8>,
    /// The ground's share of every chance (0: nothing of the jungle's grows there).
    pub ground: Vec<f32>,
    /// The ground's gradient squared.
    pub g2: Vec<f32>,
    /// How open the sky is: 1 in a glade, 0 under closed canopy, less the places' pull.
    pub light: Vec<f32>,
    /// The glade's light alone.
    pub glade: Vec<f32>,
    /// How far the tile lies in a place's fields.
    pub open: Vec<f32>,
    /// 1 where a graht-oak's foot may cover the tile (land, its slope read).
    pub foot: Vec<u8>,
}

impl JungleTiles {
    /// grahtSites' `growsOn(ti)`.
    pub fn grows_on(&self, ti: usize) -> bool {
        self.foot.get(ti).is_some_and(|&f| f > 0)
    }

    /// grahtSites' `steepAt(ti)`: steeper than the trees' maxSteep.
    pub fn steep_at(&self, ti: usize) -> bool {
        self.g2.get(ti).is_some_and(|&g| f64::from(g) > TAN_MAX_SQ)
    }

    /// src/world/terrain/jungleNature.js pairTile: whether a roadside pair's trunk may stand on tile (tx, ty).
    pub fn pair_tile(&self, tx: usize, ty: usize) -> bool {
        let ti = ty * WORLD_MAP_TILE_DIM + tx;
        ti < self.share.len()
            && self.share[ti] >= 1.0
            && self.ground[ti] > 0.0
            && f64::from(self.g2[ti]) <= TAN_MAX_SQ
            && self.open[ti] == 0.0
    }
}

/// src/world/terrain/jungleNature.js jungleLayout's tile pass: which tiles the jungle owns and how each stands. None
/// where the jungle reaches no tile (the JS then answers the pixel's own flats). Short arrays read as 0.
pub fn jungle_tiles(a: &JungleIn) -> Option<JungleTiles> {
    if !jungle_reaches(a.nine) {
        return None;
    }
    let whole = jungle_whole(a.nine);
    let t_dim = WORLD_MAP_TILE_DIM;
    let h_dim = HEIGHTMAP_DIMENSION;
    let scale = TERRAIN_SIZE / t_dim as f64;
    let origin = eco_origin(a.px, a.py);
    let n = t_dim * t_dim;
    let mut share = vec![0f32; n];
    let mut mine = vec![0u8; n];
    let mut any = false;
    for y in 0..t_dim {
        for x in 0..t_dim {
            let j = if whole { 1.0 } else { (a.share_at)((x as f64 + 0.5) * scale, (y as f64 + 0.5) * scale) };
            if j <= 0.0 {
                continue;
            }
            share[y * t_dim + x] = j as f32;
            if j >= 1.0 || jungle_stand_noise(origin, x as f64 + 0.5, y as f64 + 0.5) < j {
                mine[y * t_dim + x] = 1;
                any = true;
            }
        }
    }
    if !any {
        return None;
    }
    let y_scale = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
    let cell = TERRAIN_SIZE / (h_dim - 1) as f64;
    let at = |a_: usize, b: usize| f64::from(a.heightmap.get(a_ * h_dim + b).copied().unwrap_or(0.0)) * y_scale;
    let beach = a.beach.unwrap_or(a.heightmap);
    let mut ground_of = vec![0f32; n];
    let mut g2_of = vec![0f32; n];
    let mut light_of = vec![0f32; n];
    let mut glade_of = vec![0f32; n];
    let mut open_of = vec![0f32; n];
    let mut foot_of = vec![0u8; n];
    let glade = GladeField::new(a.px, a.py, a.forest_cover);
    for y in 0..t_dim {
        for x in 0..t_dim {
            let ti = y * t_dim + x;
            if mine[ti] == 0 {
                continue;
            }
            let record = a.tilemap.get(ti).copied().unwrap_or(0) & 0x3f;
            let ground = ground_share(record);
            let land = ground.is_some() || (a.canopy && GRAHT_LAND_RECORDS.contains(&record));
            if !land || a.paths.is_some_and(|p| p.get(ti).is_some_and(|&v| v != 0)) {
                continue;
            }
            if (a.cleared)(x, y) {
                continue;
            }
            let hl = at(x.saturating_sub(1), y);
            let hr = at((h_dim - 1).min(x + 1), y);
            let hd = at(x, y.saturating_sub(1));
            let hu = at(x, (h_dim - 1).min(y + 1));
            let gx = (hr - hl) / (2.0 * cell);
            let gz = (hu - hd) / (2.0 * cell);
            let g2 = gx * gx + gz * gz;
            if g2 > TAN_FLOOR_SQ {
                continue;
            }
            let hx = (h_dim - 1).min((h_dim as f64 * (x as f64 / t_dim as f64)).trunc() as usize);
            let hy = (h_dim - 1).min((h_dim as f64 * (y as f64 / t_dim as f64)).trunc() as usize);
            let sample = beach.get(hy + hx * h_dim).copied().unwrap_or(0.0);
            // terrainTiles.js sampleHeight: Math.fround(sample * MAX_TERRAIN_HEIGHT)
            if f64::from((f64::from(sample) * MAX_TERRAIN_HEIGHT) as f32) < SCALED_BEACH_ELEVATION {
                continue;
            }
            foot_of[ti] = 1;
            g2_of[ti] = g2 as f32;
            let Some(ground) = ground else { continue };
            ground_of[ti] = ground as f32;
            let closed = smoothstep(JUNGLE.glade_edge[0], JUNGLE.glade_edge[1], glade.at(x as f64, y as f64));
            let pull = (a.pull)(x, y);
            light_of[ti] = (1.0 - clamp01(closed + pull)) as f32;
            glade_of[ti] = (1.0 - closed) as f32;
            open_of[ti] = clamp01(-pull) as f32;
        }
    }
    Some(JungleTiles {
        whole,
        share,
        mine,
        ground: ground_of,
        g2: g2_of,
        light: light_of,
        glade: glade_of,
        open: open_of,
        foot: foot_of,
    })
}
