//! World of Daggerfall's loader (`src/world/worldOfDaggerfall/wodLocationLoader.js`, the port of LocationLoader.cs):
//! the instance list and how it grows, AddLocation's decision of which instances stand on a tile (the first valid
//! one naming a map pixel takes it), the smoothing arm that flattens the ground under a site, and the object loop.
//! The C# math is float: every step of the flatten and the placement rounds through f32 as the JS's Math.fround.
//!
//! **Departure:** the session's per-pixel index is built eagerly on each append rather than lazily when first asked;
//! the scan and the walk answer the same.

use super::data::{LocationObject, LocationPrefab};
use super::pack::RegionPack;

/// The tile's heightmap span in samples.
pub const WOD_TERRAIN_SIZE: i32 = 128;
/// One map pixel in Unity units, a C# float.
pub const WOD_TERRAIN_PIXEL_SIZE: f32 = 819.2;
/// TERRAINPIXELSIZE / TERRAIN_SIZE.
pub const WOD_TERRAIN_SIZE_MULTI: f32 = WOD_TERRAIN_PIXEL_SIZE / WOD_TERRAIN_SIZE as f32;
/// MaxTerrainHeight * StreamingWorld.TerrainScale: 1539 * 1.25.
pub const WOD_TERRAIN_HEIGHT_MAX: f32 = (1539.0f64 * 1.25) as f32;
/// The folder Awake loads before any region event.
pub const WOD_AWAKE_REGION: i32 = 17;
/// The ocean region the mod refuses to load.
pub const WOD_REFUSED_REGION: i32 = 31;
/// The regions whose low tiles (worldHeight <= 2) are sea, asked of the pixel's own region.
pub const WOD_OCEAN_REGIONS: [i32; 5] = [31, 3, 29, 28, 30];
/// The kernel's heightmap dimension (src/world/terrain/terrainSampler.js HEIGHTMAP_DIMENSION).
pub const HEIGHTMAP_DIMENSION: usize = 129;
/// A sample of the sea: SCALED_OCEAN_ELEVATION (fround(3.4 * 8)) over MAX_TERRAIN_HEIGHT, a float.
pub const SEA_SAMPLE: f32 = ((3.4f64 * 8.0) as f32 as f64 / 1539.0) as f32;
/// How far from a site's rect the flatten still lerps a sample of the sea.
pub const SEA_RAMP: f32 = 2.0;

/// The map's pixel grid every instance's worldX/worldY names (BAY-OWN: the mod's data is the Bay's 1000 x 500).
const PIX_W: i32 = 1000;
const PIX_H: i32 = 500;
fn pixel_slot(x: i32, y: i32) -> Option<usize> {
    (x >= 0 && y >= 0 && x < PIX_W && y < PIX_H).then(|| (y * PIX_W + x) as usize)
}

/// Each pixel's instances in list order and every type-0 instance's position, ascending.
#[derive(Clone, Debug, Default)]
struct PixelIndex {
    first: Vec<i32>,
    next: Vec<i32>,
    type0: Vec<i32>,
}

/// Whether a type-0 instance stands strictly between list positions `a` and `b`.
fn type0_between(t0: &[i32], a: i32, b: i32) -> bool {
    let lo = t0.partition_point(|&v| v <= a);
    lo < t0.len() && t0[lo] < b
}

/// The instance list, as LocationLoader holds it: appended to region by region and never cleared.
#[derive(Clone, Debug, Default)]
pub struct LocationSession {
    pub count: usize,
    pub world_x: Vec<i32>,
    pub world_y: Vec<i32>,
    pub terrain_x: Vec<i32>,
    pub terrain_y: Vec<i32>,
    pub kind: Vec<i32>,
    pub location_id: Vec<i32>,
    pub name: Vec<String>,
    pub prefab: Vec<String>,
    /// Folder order, as loaded.
    pub regions: Vec<i32>,
    index: PixelIndex,
}

impl LocationSession {
    pub fn has_region(&self, region: i32) -> bool {
        self.regions.contains(&region)
    }

    /// Appends one region folder's instances (in its load order); false when the region was already in the list (a
    /// second copy could never win a pixel its first did not).
    pub fn append_region(&mut self, region: i32, cols: &RegionPack) -> bool {
        if self.has_region(region) {
            return false;
        }
        self.world_x.extend(&cols.world_x);
        self.world_y.extend(&cols.world_y);
        self.terrain_x.extend(&cols.terrain_x);
        self.terrain_y.extend(&cols.terrain_y);
        self.kind.extend(&cols.kind);
        self.location_id.extend(&cols.location_id);
        self.name.extend(cols.name.iter().cloned());
        self.prefab.extend(cols.prefab.iter().cloned());
        self.count += cols.count;
        self.regions.push(region);
        self.reindex();
        true
    }

    fn reindex(&mut self) {
        let mut first = vec![-1i32; (PIX_W * PIX_H) as usize];
        let mut next = vec![-1i32; self.count];
        let mut type0 = Vec::new();
        for i in (0..self.count).rev() {
            if let Some(p) = pixel_slot(self.world_x[i], self.world_y[i]) {
                next[i] = first[p];
                first[p] = i as i32;
            }
            if self.kind[i] == 0 {
                type0.push(i as i32);
            }
        }
        type0.reverse();
        self.index = PixelIndex { first, next, type0 };
    }
}

/// The map data AddLocation's loop reads of a tile (worldHeight the raw WOODS byte; `region_index` the pixel's own
/// region, the sea's 31).
#[derive(Clone, Copy, Debug, Default)]
pub struct TileInfo {
    pub map_pixel_x: i32,
    pub map_pixel_y: i32,
    pub has_location: bool,
    pub world_height: f64,
    pub region_index: Option<i32>,
}

/// A site's rect on the tile, in samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// One instance placed on the tile.
#[derive(Clone, Debug)]
pub struct Pick<'a> {
    pub index: usize,
    pub prefab: &'a LocationPrefab,
    pub flatten: bool,
    pub rect: Rect,
}

/// The port's site clearance: false refuses an instance as the road test does.
pub type SiteClear<'a> = &'a dyn Fn(&str, &LocationPrefab, Rect) -> bool;

/// The loop's callbacks: the prefab by name (None for a missing file), Basic Roads' road|track mask at a map pixel
/// (None: the mod absent), and the port's site clearance (None: the mod exactly).
pub struct PickEnv<'a, 'p> {
    pub get_prefab: &'a dyn Fn(&str) -> Option<&'p LocationPrefab>,
    pub paths_point: Option<&'a dyn Fn(i32, i32) -> i32>,
    pub site_clear: Option<SiteClear<'a>>,
}

struct State<'p> {
    out: Vec<Pick<'p>>,
    has_location: bool,
    ocean: bool,
    paths_data_point: i32,
}

fn pick_state<'p>(tile: &TileInfo) -> State<'p> {
    State {
        out: Vec::new(),
        has_location: tile.has_location,
        ocean: WOD_OCEAN_REGIONS.contains(&tile.region_index.unwrap_or(-1)) && tile.world_height <= 2.0,
        paths_data_point: 0,
    }
}

/// The loop's body for an instance on the tile's own pixel.
fn consider<'p>(st: &mut State<'p>, s: &LocationSession, env: &PickEnv<'_, 'p>, i: usize, t: i32) {
    let (tx, ty) = (s.terrain_x[i], s.terrain_y[i]);
    if tx <= 0 || ty <= 0 || tx > 128 || ty > 128 {
        return;
    }
    if let Some(f) = env.paths_point {
        st.paths_data_point = f(s.world_x[i], s.world_y[i]) & 0xff;
    }
    if st.paths_data_point != 0 {
        return;
    }
    let Some(prefab) = (env.get_prefab)(&s.prefab[i]) else { return };
    // the C# pairs terrainX with the prefab's HEIGHT here, the transpose of the rect below
    if tx.saturating_add(prefab.height) > 128 || ty.saturating_add(prefab.width) > 128 {
        return;
    }
    if tx.saturating_add(prefab.height) > 127 || ty.saturating_add(prefab.width) > 127 {
        return;
    }
    let rect = Rect { x: tx, y: ty, width: prefab.width, height: prefab.height };
    if let Some(f) = env.site_clear {
        if !f(&s.prefab[i], prefab, rect) {
            return;
        }
    }
    let flatten = t == 0 || t == 2;
    if flatten {
        st.has_location = true;
    }
    st.out.push(Pick { index: i, prefab, flatten, rect });
}

/// AddLocation's decision for one tile, walked on the tile's own pixel; the same answer as [`pick_locations_scan`].
pub fn pick_locations<'p>(tile: &TileInfo, s: &LocationSession, env: &PickEnv<'_, 'p>) -> Vec<Pick<'p>> {
    let Some(p) = pixel_slot(tile.map_pixel_x, tile.map_pixel_y) else {
        return pick_locations_scan(tile, s, env);
    };
    if s.index.first.is_empty() {
        return pick_locations_scan(tile, s, env);
    }
    let mut st = pick_state(tile);
    let mut prev = -1;
    let mut i = s.index.first[p];
    while i >= 0 {
        // between this pixel's last instance and this one only a type 0 acts (it ends the call)
        if (st.has_location || st.ocean) && type0_between(&s.index.type0, prev, i) {
            return st.out;
        }
        prev = i;
        let u = i as usize;
        let t = s.kind[u];
        if (st.has_location || st.ocean) && t == 0 {
            return st.out;
        }
        if !((st.has_location || st.ocean) && t == 2) {
            consider(&mut st, s, env, u, t);
        }
        i = s.index.next[u];
    }
    st.out
}

/// AddLocation's loop verbatim: the whole list scanned for the tile.
pub fn pick_locations_scan<'p>(tile: &TileInfo, s: &LocationSession, env: &PickEnv<'_, 'p>) -> Vec<Pick<'p>> {
    let mut st = pick_state(tile);
    for i in 0..s.count {
        let t = s.kind[i];
        if st.has_location {
            if t == 0 {
                return st.out;
            } else if t == 2 {
                continue;
            }
        }
        if st.ocean {
            if t == 0 {
                return st.out;
            } else if t == 2 {
                continue;
            }
        }
        if tile.map_pixel_x != s.world_x[i] || tile.map_pixel_y != s.world_y[i] {
            continue;
        }
        consider(&mut st, s, env, i, t);
    }
    st.out
}

/// GetDistanceFromRect in C# floats.
pub fn distance_from_rect(rect: Rect, x: f32, y: f32) -> f32 {
    let (x_min, x_max) = (rect.x as f32, (rect.x + rect.width) as f32);
    let (y_min, y_max) = (rect.y as f32, (rect.y + rect.height) as f32);
    let mut sq = 0f32;
    if x > x_max {
        sq += (x - x_max) * (x - x_max);
    } else if x < x_min {
        sq += (x_min - x) * (x_min - x);
    }
    if y > y_max {
        sq += (y - y_max) * (y - y_max);
    } else if y < y_min {
        sq += (y_min - y) * (y_min - y);
    }
    (sq as f64).sqrt() as f32
}

/// The smoothing arm over the kernel's samples (DFU's heightmapSamples[y, x] is samples[x * dim + y]): the rect's
/// mean (bounds inclusive), then every interior sample lerped toward it by 1 / (distance + 1); a sample of the sea
/// more than SEA_RAMP from the rect stays the sea. Returns the mean.
pub fn flatten_for_location(samples: &mut [f32], rect: Rect, dim: usize) -> f32 {
    let mut count = 0u32;
    let mut tmp = 0f32;
    for x in rect.x..=rect.x + rect.width {
        for y in rect.y..=rect.y + rect.height {
            // past the samples the JS reads undefined: the mean goes NaN, never a panic
            tmp += samples.get(x as usize * dim + y as usize).copied().unwrap_or(f32::NAN);
            count += 1;
        }
    }
    let avg = (tmp as f64 / count as f64) as f32;
    for x in 1..=127usize {
        for y in 1..=127usize {
            let i = x * dim + y;
            let a = samples[i];
            let d = distance_from_rect(rect, x as f32, y as f32);
            if a <= SEA_SAMPLE && avg > a && d > SEA_RAMP {
                continue;
            }
            let t = (1.0 / (d + 1.0)).clamp(0.0, 1.0);
            samples[i] = a + (avg - a) * t;
        }
    }
    avg
}

/// The rect MapData.locationRect ends holding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocationRect {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
}

/// Runs a pick list's smoothing arms in order: per pick the average its objects stand on, and the last rect.
pub fn apply_picks(samples: &mut [f32], picks: &[Pick], initial_average: f32) -> (Vec<f32>, Option<LocationRect>) {
    let mut averages = Vec::with_capacity(picks.len());
    let mut average = initial_average;
    let mut location_rect = None;
    for p in picks {
        if p.flatten {
            average = flatten_for_location(samples, p.rect, HEIGHTMAP_DIMENSION);
            let r = p.rect;
            location_rect = Some(LocationRect { x_min: r.x, x_max: r.x + r.width, y_min: r.y, y_max: r.y + r.height });
        }
        averages.push(average);
    }
    (averages, location_rect)
}

/// The object loop for one pick: every object `validate` accepts, at its tile-local position.
pub fn place_objects<'p>(
    pick: &Pick<'p>,
    average_height: f32,
    validate: impl Fn(i32, &str) -> bool,
) -> Vec<(&'p LocationObject, [f32; 3])> {
    let base_x = pick.rect.x as f32 * WOD_TERRAIN_SIZE_MULTI;
    let base_y = average_height * WOD_TERRAIN_HEIGHT_MAX;
    let base_z = pick.rect.y as f32 * WOD_TERRAIN_SIZE_MULTI;
    pick.prefab
        .obj
        .iter()
        .filter(|o| validate(o.kind, &o.name))
        .map(|o| (o, [base_x + o.pos.x, base_y + o.pos.y, base_z + o.pos.z]))
        .collect()
}
