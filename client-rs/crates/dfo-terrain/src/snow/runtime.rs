//! The snow stood round the player (src/systems/snowfallRuntime.js): DynamicSnowController's local window,
//! MidDetailSnowRing, StreamedSnowBlanketPrototype's blanket over every loaded tile, FarTrackMask, SnowContextData
//! and BlanketSurfaceSamples. It keeps the meshes and the masks as arrays and says what changed; a surface pass uploads
//! and draws them, and the host hands it the frame and the world (`SnowWorld`).
//!
//! The tiers, as the mod stands them: the local window (MeshResolution vertices a side over (SnowRadius + 12) x 2
//! metres, recentred progressively when the player is RecenterDistance from its centre, its track, static and context
//! masks scrolling with it; it draws only while the middle ring is not ready); the middle ring (257 vertices a side
//! over 320 m, rebuilt round the player snapped to 10 m when they are 20 m from its centre, its tracks a 641-pixel
//! history at 0.5 m); the blanket (65 x 65 vertices over every loaded tile); the far track mask (641 pixels at 1 m).
//!
//! Every build runs on the caller's thread (the JS can post them to a worker); the progressive builds stop for the
//! frame once the snow has spent `frame_budget_ms` (infinite: the mod's sample budgets alone).

use super::law::*;
use super::{distance_f, to_fixed, ToGlobal};
use crate::seafloor::{f32r, round_to_int};
use dfo_mw::jsmath::hypot;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

// ---- the constants the assembly carries ---------------------------------------------------------------------------

pub const SNOW_SURFACE_OFFSET: f64 = 0.008_f32 as f64;
/// LocalGuardBand: the window's grid reaches 12 m past the snow radius.
pub const SNOW_GUARD_BAND: f64 = 12.0;
const TERRAIN_RETRY_SECONDS: f64 = 0.25;
const REFILL_INTERVAL_SECONDS: f64 = 0.5;
const MAX_STATIC_MASK: usize = 192;
const RECENTER_SAMPLES: i64 = 1024;
const FULL_REBUILD_SAMPLES: i64 = 3072;
const CATCH_UP_SAMPLES: i64 = 4096;
/// The port's pace: the progressive builds stop for the frame once the frame's snow has spent this many milliseconds,
/// under the mod's own sample budgets.
pub const SNOW_FRAME_BUDGET_MS: f64 = 2.0;
/// The clock asked every 128 samples.
const BUDGET_CHECK: i64 = 127;
const RETARGET_DELAY_SECONDS: f64 = 0.05;
const MAX_PENDING_TRACKS: usize = 256;
const HARD_BOUNDARY_CONTACT_WIDTH: f64 = 3.0;
const NPC_SAMPLE_INTERVAL_SECONDS: f64 = 0.1;
const MAX_NPC_SEGMENT: f64 = 4.0;
/// 320 m.
const MAX_NPC_TRACK_DISTANCE_SQ: f64 = 102_400.0;

/// MidDetailSnowRing's sizes.
pub mod mid {
    pub const RADIUS: f64 = 160.0;
    pub const VISIBLE: f64 = 128.0;
    pub const OVERLAP: f64 = 24.0;
    pub const MESH: usize = 257;
    pub const STATIC_RES: usize = 321;
    pub const SAMPLES: i64 = 4096;
    pub const CATCH_UP: i64 = 8192;
    pub const RECENTER: f64 = 20.0;
    pub const SNAP: f64 = 10.0;
    pub const HISTORY: usize = 641;
    pub const PENDING_MAX: usize = 512;
    pub const CLIP_START: f64 = 104.0;
}
/// StreamedSnowBlanketPrototype's sizes.
pub mod blanket {
    pub const MESH: usize = 65;
    pub const STATIC_RES: usize = 128;
    pub const SAMPLES_PER_FRAME: usize = 1024;
    pub const PRUNE_SECONDS: f64 = 5.0;
}
/// FarTrackMask's sizes.
pub mod far {
    pub const RES: usize = 641;
    pub const RADIUS: f64 = 320.0;
    pub const RECENTER: f64 = 48.0;
    pub const SNAP: f64 = 16.0;
}

/// The world's metres a snow context's box is held to: the world grid's pixels either way of the Bay's corner,
/// 819.2 m a pixel, the global z north from the Bay's south edge (499 - py). DFU held it to the Bay's own map.
pub fn snow_world_metres() -> Rect {
    let span = crate::WORLD_PIXEL_SPAN as f64;
    Rect {
        min_x: -(span - 1.0) * 819.2,
        max_x: span * 819.2,
        min_z: (500.0 - span) * 819.2,
        max_z: (499.0 + span) * 819.2,
    }
}

// ---- the world the snow reads -------------------------------------------------------------------------------------

/// One loaded terrain tile (a map pixel's ground) as the snow reads it.
pub trait SnowTile {
    fn map_x(&self) -> i32;
    fn map_y(&self) -> i32;
    /// Metres a side (819.2).
    fn size(&self) -> f64;
    /// DaggerfallTerrain.TileMap's bytes (record << 2 | turn), 128 x 128, row 0 south.
    fn tile_map(&self) -> &[u8];
    /// SnowCoverageData.GetWinterArchive.
    fn winter_archive(&self) -> i32;
    /// The tile's scene origin [x, y, z] now (its south-west corner).
    fn origin(&self) -> [f64; 3];
    /// The drawn ground's y in the tile's frame.
    fn height(&self, lx: f64, lz: f64) -> f64;
    /// The ground's unit normal there.
    fn normal(&self, lx: f64, lz: f64) -> [f64; 3];
    /// A place the port stands no snow whatever its tile (the carved sea).
    fn bare(&self, _lx: f64, _lz: f64) -> bool {
        false
    }
    /// Its Basic Roads classification, if any.
    fn roads(&self) -> Option<Rc<BasicRoadsTerrain>>;
    /// Changes when the tile's ground is rebuilt (DaggerfallTerrain.OnPromoteTerrainData).
    fn stamp(&self) -> u64 {
        0
    }
}
pub type Tile = Rc<dyn SnowTile>;

/// The same tile (the same loaded ground), by identity.
pub fn same_tile(a: &Tile, b: &Tile) -> bool {
    std::ptr::eq(Rc::as_ptr(a) as *const (), Rc::as_ptr(b) as *const ())
}
fn holds(list: &[Tile], t: &Tile) -> bool {
    list.iter().any(|x| same_tile(x, t))
}

/// The world the snow stands on.
pub trait SnowWorld: ToGlobal {
    /// The loaded tile under a scene point.
    fn terrain_at(&self, x: f64, z: f64) -> Option<Tile>;
    /// The loaded tiles within `ring` pixels of the player's, nearest ring first.
    fn terrains_near(&self, ring: i32) -> Vec<Tile>;
    /// The loaded tiles on the map pixels a global box (metres) touches, row by row.
    fn terrains_in(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Tile>;
    /// The vanilla locations' rectangles (global metres) on the map pixels the box touches.
    fn settlements(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Rect>;
    /// Location Loader's authored footprints near a global point; None without Location Loader.
    fn footprints(&self, _gx: f64, _gz: f64, _radius: f64) -> Option<Vec<Rect>> {
        None
    }
    /// StreamingWorld.TerrainDistance.
    fn terrain_distance(&self) -> Option<f64> {
        None
    }
}

fn near_ring(world: &dyn SnowWorld) -> i32 {
    world.terrain_distance().unwrap_or(3.0).clamp(1.0, 4.0) as i32
}

// ---- SnowContextData's sampling ------------------------------------------------------------------------------------

/// One Basic Roads tile the context reads, at its global place.
#[derive(Clone)]
pub struct RoadEntry {
    pub data: Rc<BasicRoadsTerrain>,
    pub x: f64,
    pub z: f64,
    pub tile_metres: f64,
    pub archive: i32,
    pub map_x: i32,
    pub map_y: i32,
}

/// SnowContextData: the vanilla locations, the authored footprints and the Basic Roads tiles round a centre, and the
/// four weights a place takes from them (settlement, location cap, path, berm).
#[derive(Clone, Default)]
pub struct SnowContext {
    pub settlements: Vec<Rect>,
    pub locations: Vec<Rect>,
    pub roads: Vec<RoadEntry>,
    pub settings: Option<Rc<SnowSettings>>,
    pub settlement_feather: f64,
    pub location_feather: f64,
}

impl SnowContext {
    /// Prepare(sceneCenter, radius, feather, loaderFeather, settings).
    pub fn prepare(
        &mut self,
        world: &dyn SnowWorld,
        (cx, cz): (f64, f64),
        radius: f64,
        feather: f64,
        loader_feather: f64,
        s: &Rc<SnowSettings>,
    ) {
        self.settlements.clear();
        self.roads.clear();
        self.settings = Some(s.clone());
        self.settlement_feather = feather;
        self.location_feather = loader_feather;
        let [gx, gz] = world.to_global(cx, cz);
        self.locations = if s.location_loader_integration {
            world.footprints(gx, gz, radius + loader_feather).unwrap_or_default()
        } else {
            Vec::new()
        };
        let reach = if s.basic_roads_integration { s.path_boundary_feather.max(s.road_berm_width) } else { 0.0 };
        let span = ((radius + feather.max(reach)) * 40.0).ceil() / 40.0;
        let w = snow_world_metres();
        let (min_gx, min_gz) = (w.min_x.max(gx - span), w.min_z.max(gz - span));
        let (max_gx, max_gz) = (w.max_x.min(gx + span), w.max_z.min(gz + span));
        if s.basic_roads_integration {
            for t in world.terrains_in(min_gx, min_gz, max_gx, max_gz) {
                let Some(roads) = t.roads() else { continue };
                if roads.path_tiles == 0 && roads.road_tiles == 0 {
                    continue;
                }
                let o = t.origin();
                let [ox, oz] = world.to_global(o[0], o[2]);
                self.roads.push(RoadEntry {
                    data: roads,
                    x: ox,
                    z: oz,
                    tile_metres: f32r(t.size() / 128.0),
                    archive: t.winter_archive(),
                    map_x: t.map_x(),
                    map_y: t.map_y(),
                });
            }
        }
        self.settlements = world.settlements(min_gx, min_gz, max_gx, max_gz);
    }

    /// Sample(scenePosition): Color32(settlement, location cap, path, berm).
    pub fn sample(&self, world: &dyn ToGlobal, coverage: &SnowCoverage, x: f64, z: f64) -> [u8; 4] {
        let (mut path, mut berm, mut settle, mut cap) = (0u8, 0u8, 0u8, 0u8);
        let s = self.settings.as_deref();
        if (!self.roads.is_empty() && s.is_some()) || !self.settlements.is_empty() || !self.locations.is_empty() {
            let [gx, gz] = world.to_global(x, z);
            if let Some(s) = s.filter(|_| !self.roads.is_empty()) {
                for r in &self.roads {
                    let tx = f32r((gx - r.x) / r.tile_metres);
                    let tz = f32r((gz - r.z) / r.tile_metres);
                    if tx < -1.0 || tz < -1.0 || tx > 129.0 || tz > 129.0 {
                        continue;
                    }
                    path = path.max(r.data.sample_path(tx, tz, r.tile_metres, s.path_boundary_feather));
                    if s.road_berms_enabled {
                        berm =
                            berm.max(r.data.sample_berm(tx, tz, r.tile_metres, s.road_berm_width, r.archive, coverage));
                    }
                }
            }
            if !self.settlements.is_empty() {
                settle = rect_weight(&self.settlements, gx, gz, self.settlement_feather);
            }
            if !self.locations.is_empty() {
                cap = rect_weight(&self.locations, gx, gz, self.location_feather);
            }
        }
        [settle, cap, path, berm]
    }

    /// PathTile(scenePosition, out tileUv): the track tile under a point, and the point's place in it.
    pub fn path_tile(&self, world: &dyn ToGlobal, x: f64, z: f64) -> Option<(u8, f64, f64)> {
        if self.roads.is_empty() {
            return None;
        }
        let [gx, gz] = world.to_global(x, z);
        for r in &self.roads {
            let tx = f32r((gx - r.x) / r.tile_metres);
            let tz = f32r((gz - r.z) / r.tile_metres);
            if tx < 0.0 || tz < 0.0 || tx >= 128.0 || tz >= 128.0 {
                continue;
            }
            let (ix, iz) = (tx.floor(), tz.floor());
            return Some((r.data.path_tile(ix as i32, iz as i32), f32r(tx - ix), f32r(tz - iz)));
        }
        None
    }
    /// PathLandCoverage: 1 on a track's painted ground.
    pub fn path_land_coverage(&self, world: &dyn ToGlobal, x: f64, z: f64) -> f64 {
        match self.path_tile(world, x, z) {
            Some((tile, u, v)) if tile != 0 && path_edge_distance(tile, u, v) <= 0.0 => 1.0,
            _ => 0.0,
        }
    }
    /// The Basic Roads tile of a map pixel among the context's, the first as PathTile's loop finds it.
    pub fn road_of(&self, map_x: i32, map_y: i32) -> Option<&RoadEntry> {
        self.roads.iter().find(|r| r.map_x == map_x && r.map_y == map_y)
    }
    /// PathTile(mapX, mapY, tileX, tileZ).
    pub fn path_tile_at(&self, map_x: i32, map_y: i32, tx: i32, tz: i32) -> u8 {
        self.road_of(map_x, map_y).map_or(0, |r| r.data.path_tile(tx, tz))
    }
    /// Whether `o` was prepared over the same ground a sample reads: the same Basic Roads tiles at the same places, the
    /// same settlements' rectangles, under the same settings, and no footprint (found in a circle round the centre).
    pub fn same_ground(&self, o: &SnowContext) -> bool {
        let same_settings = match (&o.settings, &self.settings) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same_settings
            || o.settlement_feather != self.settlement_feather
            || !self.locations.is_empty()
            || !o.locations.is_empty()
            || o.roads.len() != self.roads.len()
            || o.settlements.len() != self.settlements.len()
        {
            return false;
        }
        let roads = self.roads.iter().zip(&o.roads).all(|(a, b)| {
            Rc::ptr_eq(&a.data, &b.data)
                && a.x == b.x
                && a.z == b.z
                && a.tile_metres == b.tile_metres
                && a.archive == b.archive
        });
        roads && self.settlements == o.settlements
    }
    pub fn sample_settlement(&self, world: &dyn ToGlobal, x: f64, z: f64) -> u8 {
        if self.settlements.is_empty() {
            return 0;
        }
        let [gx, gz] = world.to_global(x, z);
        rect_weight(&self.settlements, gx, gz, self.settlement_feather)
    }
    pub fn sample_location_cap(&self, world: &dyn ToGlobal, x: f64, z: f64) -> u8 {
        if self.locations.is_empty() {
            return 0;
        }
        let [gx, gz] = world.to_global(x, z);
        rect_weight(&self.locations, gx, gz, self.location_feather)
    }
}

/// TerrainData.GetSteepness: the normal's angle to up, in degrees.
fn steepness_of(n: &[f64; 3]) -> f64 {
    libm::acos(n[1].clamp(-1.0, 1.0)) * (180.0 / std::f64::consts::PI)
}

/// TrySampleStaticSnow: the tile's coverage (its mask under its turn; a record off the masks is snow unless it is
/// record 0), raised to 1 on a track's painted ground, and the depth multiplier the slope leaves, encoded into `out`.
/// False where no loaded terrain holds the point.
#[allow(clippy::too_many_arguments)]
fn sample_static_snow(
    world: &dyn SnowWorld,
    coverage: &SnowCoverage,
    context: &SnowContext,
    s: &SnowSettings,
    x: f64,
    z: f64,
    out: &mut [u8],
    t: Option<&Tile>,
) -> bool {
    let Some(t) = t else { return false };
    let map = t.tile_map();
    if map.len() < 16384 {
        return false;
    }
    let og = t.origin();
    let (lx, lz) = (x - og[0], z - og[2]);
    let u = 0f64.max(1f64.min(f32r(lx / t.size())));
    let v = 0f64.max(1f64.min(f32r(lz / t.size())));
    let (fx, fz) = (f32r(128.0 * u), f32r(128.0 * v));
    let ix = (fx.trunc()).clamp(0.0, 127.0);
    let iz = (fz.trunc()).clamp(0.0, 127.0);
    let tile = map[iz as usize * 128 + ix as usize];
    let mut cov = if t.bare(lx, lz) {
        Some(0.0)
    } else {
        coverage.sample(t.winter_archive(), tile, 0f64.max(1f64.min(f32r(fx - ix))), 0f64.max(1f64.min(f32r(fz - iz))))
    }
    .unwrap_or(if tile >> 2 != 0 { 1.0 } else { 0.0 });
    cov = cov.max(context.path_land_coverage(world, x, z));
    let mult = if cov > 0.0 {
        static_snow_multiplier(cov, f32r(steepness_of(&t.normal(lx, lz))), s.max_snow_slope)
    } else {
        0.0
    };
    encode_static_snow(mult, cov, out);
    true
}

/// A tier's uniforms (what the surface pass hands its shader).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnowUniforms {
    pub origin: [f64; 3],
    pub depths: [f64; 4],
    pub limits: [f64; 4],
    pub dyn_map: [f64; 4],
    pub dyn_texel: [f64; 4],
    pub stat_map: [f64; 4],
    pub far_map: Option<[f64; 4]>,
    pub flags: [f64; 4],
    pub radius: [f64; 4],
    pub inner: [f64; 4],
    pub outer: [f64; 4],
    pub boundary_fade: f64,
    pub darkening: f64,
}

/// What to upload of a mask: the whole of it, or a rectangle of pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskUpload {
    Full,
    Rect { x: usize, z: usize, w: usize, h: usize },
}

/// The pixels of a mask a frame changed, for a partial upload: a rectangle grown by each pixel written; `full` when
/// the whole mask changed (a scroll, a refill, a projection).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirtyRect {
    pub full: bool,
    x0: usize,
    z0: usize,
    x1: Option<usize>,
    z1: usize,
}

impl Default for DirtyRect {
    fn default() -> Self {
        DirtyRect { full: true, x0: usize::MAX, z0: usize::MAX, x1: None, z1: 0 }
    }
}

impl DirtyRect {
    pub fn all(&mut self) {
        self.full = true;
    }
    pub fn add(&mut self, x: usize, z: usize) {
        self.x0 = self.x0.min(x);
        self.x1 = Some(self.x1.map_or(x, |a| a.max(x)));
        self.z0 = self.z0.min(z);
        self.z1 = self.z1.max(z);
    }
    pub fn any(&self) -> bool {
        self.full || self.x1.is_some()
    }
    /// What to upload, and the rectangle cleared: None for nothing.
    pub fn take(&mut self) -> Option<MaskUpload> {
        if !self.any() {
            return None;
        }
        let out = if self.full {
            MaskUpload::Full
        } else {
            let x1 = self.x1.unwrap();
            MaskUpload::Rect { x: self.x0, z: self.z0, w: x1 - self.x0 + 1, h: self.z1 - self.z0 + 1 }
        };
        *self = DirtyRect { full: false, ..DirtyRect::default() };
        Some(out)
    }
}

/// A grid's two triangles a cell, as the mod's meshes wind them.
pub fn grid_indices(res: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity((res - 1) * (res - 1) * 6);
    for i in 0..res - 1 {
        for j in 0..res - 1 {
            let a = (i * res + j) as u32;
            let b = a + res as u32;
            out.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    out
}

/// BlanketSurfaceSamples: one tile's 65 x 65 blanket vertices, sampled once each as the middle ring asks for them,
/// and their barycentric blend under a point (At).
pub struct BlanketSamples {
    pub t: Tile,
    samples: HashMap<usize, BlanketVertex>,
}

impl BlanketSamples {
    pub fn new(t: Tile) -> Self {
        BlanketSamples { t, samples: HashMap::new() }
    }
    /// Covered(u, v).
    pub fn covered(&self, coverage: &SnowCoverage, context: &SnowContext, u: f64, v: f64) -> bool {
        let t = &self.t;
        let ix = (u * 128.0).trunc().clamp(0.0, 127.0) as usize;
        let iz = (v * 128.0).trunc().clamp(0.0, 127.0) as usize;
        if t.bare(f32r(u * t.size()), f32r(v * t.size())) {
            return false;
        }
        if coverage.is_fully_snow_covered(t.winter_archive(), t.tile_map()[iz * 128 + ix]) {
            return true;
        }
        let b = context.path_tile_at(t.map_x(), t.map_y(), ix as i32, iz as i32);
        b != 0 && path_edge_distance(b, f32r(f32r(u * 128.0) - ix as f64), f32r(f32r(v * 128.0) - iz as f64)) <= 0.0
    }
    /// Vertex(x, z).
    pub fn vertex(
        &mut self,
        world: &dyn ToGlobal,
        coverage: &SnowCoverage,
        context: &SnowContext,
        x: usize,
        z: usize,
    ) -> BlanketVertex {
        let key = z * 65 + x;
        if let Some(s) = self.samples.get(&key) {
            return *s;
        }
        let t = &self.t;
        let (u, v) = (f32r(x as f64 / 64.0), f32r(z as f64 / 64.0));
        let (lx, lz) = (f32r(u * t.size()), f32r(v * t.size()));
        let og = t.origin();
        let covered = self.covered(coverage, context, u, v);
        let s = BlanketVertex {
            height: t.height(lx, lz),
            normal: t.normal(lx, lz),
            context_a: if covered {
                let [r, g, b, a] = context.sample(world, coverage, f32r(og[0] + lx), f32r(og[2] + lz));
                context_of(r, g, b, a)
            } else {
                SNOW_EXCLUDED
            },
            offset: if covered { SNOW_SURFACE_OFFSET } else { 0.0 },
        };
        self.samples.insert(key, s);
        s
    }
    /// At(u, v, groundHeight, groundNormal).
    #[allow(clippy::too_many_arguments)]
    pub fn at(
        &mut self,
        world: &dyn ToGlobal,
        coverage: &SnowCoverage,
        context: &SnowContext,
        u: f64,
        v: f64,
        ground_height: f64,
        ground_normal: [f64; 3],
    ) -> QuadBlend {
        if !self.covered(coverage, context, u, v) {
            return QuadBlend {
                height: ground_height,
                normal: ground_normal,
                context_a: SNOW_EXCLUDED,
                context_b: SNOW_EXCLUDED,
                context_c: SNOW_EXCLUDED,
                blend: [1.0, 0.0, 0.0],
                offset: 0.0,
            };
        }
        let x = f32r(u.clamp(0.0, 1.0) * 64.0);
        let z = f32r(v.clamp(0.0, 1.0) * 64.0);
        let (ix, iz) = (x.floor().min(63.0) as usize, z.floor().min(63.0) as usize);
        let a = self.vertex(world, coverage, context, ix, iz);
        let r = self.vertex(world, coverage, context, ix + 1, iz);
        let tp = self.vertex(world, coverage, context, ix, iz + 1);
        let c = self.vertex(world, coverage, context, ix + 1, iz + 1);
        interpolate_quad(&a, &r, &tp, &c, f32r(x - ix as f64), f32r(z - iz as f64))
    }
}

// ---- the frame's input --------------------------------------------------------------------------------------------

/// The player as the frame hands it (scene metres, feet).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnowPlayer {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub grounded: bool,
    pub swimming: bool,
    pub levitating: bool,
}

/// A foe or a townsperson near the player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnowNpc {
    pub id: u64,
    pub x: f64,
    pub z: f64,
    pub active: bool,
    pub grounded: bool,
    /// A foe's controller radius.
    pub radius: f64,
    /// A townsperson.
    pub citizen: bool,
}

/// DynamicSnowController.Update's frame. `now` real seconds; `player` the switch's player (None: the snow sees no
/// player); `raw_player` the motor's whatever the switch (the status line's); `corpses` the scan, every body lying
/// outdoors in global metres.
#[derive(Clone, Debug, Default)]
pub struct SnowFrameIn {
    pub now: f64,
    pub inside: bool,
    pub player: Option<SnowPlayer>,
    pub raw_player: Option<SnowPlayer>,
    pub winter: bool,
    pub desert: bool,
    pub snowing: bool,
    pub game_seconds: f64,
    pub npcs: Vec<SnowNpc>,
    pub corpses: Vec<CorpseRef>,
}

/// What the surface pass draws this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VisibleTiers {
    pub local: bool,
    pub mid: bool,
    pub blanket: bool,
    pub far: bool,
}

/// The mod's whole save record: the track field's and the snowpack's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnowSaveData {
    pub tracks: TrackRecord,
    pub snowpack: SnowpackRecord,
}

// ---- the tiers' state ---------------------------------------------------------------------------------------------

type Segment = [f64; 6];

/// The local window (DynamicSnowController).
pub struct LocalWindow {
    pub res: usize,
    pub mres: usize,
    pub sres: usize,
    pub pos: Vec<f32>,
    pub nrm: Vec<f32>,
    pub uv: Vec<f32>,
    next_pos: Vec<f32>,
    next_nrm: Vec<f32>,
    pub index: Vec<u32>,
    /// The track mask (red: the snow left).
    pub dynamic: Vec<u8>,
    scroll: Vec<u8>,
    pub statics: Vec<u8>,
    next_statics: Vec<u8>,
    pub context: Vec<u8>,
    next_context: Vec<u8>,
    pub center: [f64; 2],
    pub dyn_center: [f64; 2],
    pub stat_center: [f64; 2],
    pub lattice: [f64; 2],
    pub base_y: f64,
    pub has_center: bool,
    pub mesh_ready: bool,
    pub static_ready: bool,
    pub height_rebuild: bool,
    pub static_rebuild: bool,
    pub resource_rebuild: bool,
    pub requires_full_projection: bool,
    pub has_deformation: bool,
    pub recentering: bool,
    pub full_rebuild: bool,
    pub outrun: bool,
    next_center: [f64; 2],
    next_dyn: [f64; 2],
    next_stat: [f64; 2],
    mesh_delta: [i64; 2],
    stat_delta: [i64; 2],
    pub mesh_cursor: usize,
    pub stat_cursor: usize,
    pub next_retry: f64,
    last_stamp: [f64; 2],
    pub has_last_stamp: bool,
    pub pending: VecDeque<Segment>,
    pub visible: bool,
}

/// The middle ring (MidDetailSnowRing).
pub struct MidRing {
    pub uv: Vec<f32>,
    pub index: Vec<u32>,
    pub pos: Vec<f32>,
    pub nrm: Vec<f32>,
    next_pos: Vec<f32>,
    next_nrm: Vec<f32>,
    pub ctx_a: Vec<f32>,
    pub ctx_b: Vec<f32>,
    pub ctx_c: Vec<f32>,
    pub heights: Vec<f32>,
    pub bnrm: Vec<f32>,
    next_ctx_a: Vec<f32>,
    next_ctx_b: Vec<f32>,
    next_ctx_c: Vec<f32>,
    next_heights: Vec<f32>,
    next_bnrm: Vec<f32>,
    mesh_tile: Vec<u8>,
    next_mesh_tile: Vec<u8>,
    stat_tile: Vec<u8>,
    next_stat_tile: Vec<u8>,
    tiles: Vec<Tile>,
    build_tiles: Vec<Tile>,
    source: Option<MidSource>,
    reuse: Option<MidReuse>,
    pub statics: Vec<u8>,
    next_statics: Vec<u8>,
    pub context: Vec<u8>,
    next_context: Vec<u8>,
    pub history: Vec<u8>,
    scroll: Vec<u8>,
    context0: SnowContext,
    pub center: [f64; 2],
    pub build_center: [f64; 2],
    pub lattice: [f64; 2],
    pub local_center: [f64; 2],
    pub base_y: f64,
    pub active: bool,
    pub ready: bool,
    pub building: bool,
    pub rebuild_pending: bool,
    pub has_deformation: bool,
    pub visible: bool,
    pub last_history_changed: u32,
    pub mesh_cursor: usize,
    pub static_cursor: usize,
    pub next_retry: f64,
    pub history_dirty: bool,
    pub pending: VecDeque<Segment>,
    pub completed: u64,
    pub cancelled: u64,
    blankets: Vec<BlanketSamples>,
}

/// The last build's samples, the next build's to copy from.
#[derive(Clone)]
struct MidSource {
    center: [f64; 2],
    tiles: Vec<Tile>,
    context: SnowContext,
}
struct MidReuse {
    center: [f64; 2],
    tiles: Vec<Tile>,
    mesh: [i64; 2],
    stat: [i64; 2],
}

/// A blanket tile's overlay: its mesh, its vertices' contexts and its static mask.
pub struct Overlay {
    pub t: Option<Tile>,
    pub ready: bool,
    pub dead: bool,
    pub pos: Vec<f32>,
    pub nrm: Vec<f32>,
    pub ctx: Vec<f32>,
    pub statics: Vec<u8>,
    pub context_revision: i64,
    pub stamp: u64,
    pub min_y: f32,
    pub max_y: f32,
}
pub type OverlayRef = Rc<RefCell<Overlay>>;

struct BlanketBuild {
    t: Tile,
    o: OverlayRef,
    cursor: usize,
    pos: Vec<f32>,
    nrm: Vec<f32>,
    stamp: u64,
}

/// The blanket (StreamedSnowBlanketPrototype).
pub struct Blanket {
    pub uv: Vec<f32>,
    pub index: Vec<u32>,
    /// The overlays in the order they were made.
    pub overlays: Vec<(Tile, OverlayRef)>,
    pub live: Vec<Tile>,
    queue: VecDeque<Tile>,
    building: Option<BlanketBuild>,
    pub active: bool,
    pub context_revision: i64,
    last_pixel: Option<(i32, i32)>,
    pub completed: u64,
    pub failed: u64,
    pub inner_radius: f64,
    pub handoff: [f64; 2],
    context0: SnowContext,
    next_prune: f64,
}

impl Blanket {
    fn overlay(&self, t: &Tile) -> Option<&OverlayRef> {
        self.overlays.iter().find(|(k, _)| same_tile(k, t)).map(|(_, o)| o)
    }
}

/// The far track mask (FarTrackMask).
pub struct FarMask {
    pub pixels: Vec<u8>,
    scroll: Vec<u8>,
    pub center: [f64; 2],
    pub lattice: [f64; 2],
    pub ready: bool,
    pub rebuilds: u64,
    pub last_changed: u32,
    /// Whether the mask may hold a track (its red under 255).
    pub deformed: bool,
}

/// What changed since the surface pass last asked.
#[derive(Default)]
pub struct SnowDirty {
    pub local_mesh: bool,
    pub local_static: bool,
    pub mid: bool,
    pub blanket: Vec<OverlayRef>,
    pub depths: bool,
    pub grid_rebuilt: bool,
}

impl SnowDirty {
    fn blanket_add(&mut self, o: &OverlayRef) {
        if !self.blanket.iter().any(|x| Rc::ptr_eq(x, o)) {
            self.blanket.push(o.clone());
        }
    }
}

/// The three track masks' changed pixels.
#[derive(Default)]
pub struct SnowRects {
    pub local: DirtyRect,
    pub mid: DirtyRect,
    pub far: DirtyRect,
}

#[derive(Clone, Copy, Default)]
struct NpcTarget {
    has_anchor: bool,
    last: [f64; 2],
}

/// The status line's extras the runtime does not keep.
#[derive(Clone, Debug, Default)]
pub struct StatusExtra {
    /// `status_terrain_line`'s answer for the player's climate and the season, if known.
    pub terrain: Option<String>,
    pub ambient: [f64; 3],
    pub surface: bool,
    pub uploads: u64,
    pub roads: Option<String>,
}

/// The status line's terrain part: the climate's index and type, the season (src/systems/gameDate.js SEASONS: Fall 0, Spring 1,
/// Summer 2, Winter 3) and the archive the ground should wear.
pub fn status_terrain_line(climate: i32, season: i32) -> String {
    let cs = dfo_assets::maps::world_climate_settings(climate);
    let kind = match cs.climate_type {
        -1 => "None".to_string(),
        0 => "Desert".to_string(),
        100 => "Mountain".to_string(),
        300 => "Temperate".to_string(),
        400 => "Swamp".to_string(),
        n => n.to_string(),
    };
    let season_name = ["Fall", "Spring", "Summer", "Winter"].get(season as usize).copied().unwrap_or("undefined");
    let expected = cs.ground_archive + (cs.climate_type != 0 && season == 3) as i32;
    format!(
        "climateIndex={climate} climateType={kind} season={season_name} expectedArchive={expected} \
         bundledWinterArchives=103,303,403"
    )
}

// ---- the runtime ---------------------------------------------------------------------------------------------------

pub struct SnowfallRuntime {
    pub world: Rc<dyn SnowWorld>,
    pub coverage: Rc<SnowCoverage>,
    pub settings: Rc<SnowSettings>,
    pub frame_budget_ms: f64,
    clock: Box<dyn Fn() -> f64>,
    frame_start: f64,
    pub snowpack: SnowpackState,
    pub tracks: PersistentTrackField,
    pub corpses: CorpseImpressions,
    pub context: SnowContext,
    corpse_scan_pending: bool,
    corpse_projection_pending: bool,
    last_game_seconds: f64,
    next_refill_time: f64,
    refill_remainder: f64,
    pub is_snowing: bool,
    has_environment_eligibility: bool,
    pub last_environment_eligible: bool,
    npc_targets: HashMap<u64, NpcTarget>,
    next_npc_sample_time: f64,
    pub npc_segments_written: u64,
    pub npc_sample_passes: u64,
    pub stamp_attempts: u64,
    pub stamps_written: u64,
    pub last_stamp_changed: u32,
    pub last_stamp_status: String,
    pub stale_cancellations: u64,
    pub outer_center: Option<[f64; 2]>,
    pub local: LocalWindow,
    pub mid: MidRing,
    pub blanket: Blanket,
    pub far: FarMask,
    pub dirty: SnowDirty,
    pub rects: SnowRects,
}

fn default_clock() -> Box<dyn Fn() -> f64> {
    let start = std::time::Instant::now();
    Box::new(move || start.elapsed().as_secs_f64() * 1000.0)
}

/// The grid's uv, j over res - 1 across and i over res - 1 up.
fn grid_uv(res: usize, div: f64) -> Vec<f32> {
    let mut uv = vec![0f32; res * res * 2];
    for i in 0..res {
        for j in 0..res {
            let k = i * res + j;
            uv[k * 2] = (j as f64 / div) as f32;
            uv[k * 2 + 1] = (i as f64 / div) as f32;
        }
    }
    uv
}

fn put4(a: &mut [f64; 4], x: f64, y: f64, z: f64, w: f64) {
    *a = [x, y, z, w];
}

fn inside_reach(seg: &Segment, c: [f64; 2], reach: f64) -> bool {
    let [sx, sz, ex, ez, ..] = *seg;
    sx.max(ex) >= f32r(c[0] - reach)
        && sx.min(ex) <= f32r(c[0] + reach)
        && sz.max(ez) >= f32r(c[1] - reach)
        && sz.min(ez) <= f32r(c[1] + reach)
}

/// The preserved rectangle a scroll of (dx, dz) keeps of a mask whose last pixel is `last`.
fn kept(dx: i64, dz: i64, last: i64) -> [i64; 4] {
    [0.max(-dx), last.min(last - dx), 0.max(-dz), last.min(last - dz)]
}
const NONE_KEPT: [i64; 4] = [0, -1, 0, -1];

fn refill_red(px: &mut [u8], step: u32) -> bool {
    let mut any = false;
    for r in px.iter_mut().step_by(4) {
        if *r == 255 {
            continue;
        }
        let v = *r as u32 + step;
        if v >= 255 {
            *r = 255;
        } else {
            *r = v as u8;
            any = true;
        }
    }
    any
}

impl SnowfallRuntime {
    pub fn new(world: Rc<dyn SnowWorld>, coverage: Rc<SnowCoverage>, settings: Rc<SnowSettings>) -> Self {
        Self::with_budget(world, coverage, settings, SNOW_FRAME_BUDGET_MS, default_clock())
    }

    /// `frame_budget_ms`: f64::INFINITY for the mod's sample budgets alone; `clock` milliseconds.
    pub fn with_budget(
        world: Rc<dyn SnowWorld>,
        coverage: Rc<SnowCoverage>,
        settings: Rc<SnowSettings>,
        frame_budget_ms: f64,
        clock: Box<dyn Fn() -> f64>,
    ) -> Self {
        let mut snowpack = SnowpackState::default();
        snowpack.configure(&settings, false);
        let mut corpses = CorpseImpressions::default();
        corpses.enabled = settings.corpse_impressions_enabled;
        corpses.width = settings.corpse_impression_width;
        let local = new_local(&settings, [0.0; 2]);
        let mut rt = SnowfallRuntime {
            world,
            coverage,
            settings,
            frame_budget_ms,
            clock,
            frame_start: 0.0,
            snowpack,
            tracks: PersistentTrackField::default(),
            corpses,
            context: SnowContext::default(),
            corpse_scan_pending: true,
            corpse_projection_pending: false,
            last_game_seconds: 0.0,
            next_refill_time: 0.0,
            refill_remainder: 0.0,
            is_snowing: false,
            has_environment_eligibility: false,
            last_environment_eligible: false,
            npc_targets: HashMap::new(),
            next_npc_sample_time: 0.0,
            npc_segments_written: 0,
            npc_sample_passes: 0,
            stamp_attempts: 0,
            stamps_written: 0,
            last_stamp_changed: 0,
            last_stamp_status: "not evaluated".into(),
            stale_cancellations: 0,
            outer_center: None,
            local,
            mid: new_mid(),
            blanket: new_blanket(),
            far: new_far(),
            dirty: SnowDirty { local_mesh: true, local_static: true, mid: true, depths: true, ..Default::default() },
            rects: SnowRects::default(),
        };
        rt.snowpack.reset_clock(0.0);
        rt
    }

    // ---- the settings ----
    pub fn grid_radius(&self) -> f64 {
        f32r(self.settings.snow_radius + SNOW_GUARD_BAND)
    }
    pub fn grid_diameter(&self) -> f64 {
        f32r(self.grid_radius() * 2.0)
    }
    pub fn mask_texel(&self) -> f64 {
        f32r(self.grid_diameter() / (self.settings.mask_resolution as f64 - 1.0))
    }
    pub fn static_res(&self) -> usize {
        static_res_of(&self.settings)
    }
    pub fn static_texel(&self) -> f64 {
        f32r(self.grid_diameter() / (self.static_res() as f64 - 1.0))
    }
    pub fn mesh_cell(&self) -> f64 {
        f32r(self.grid_diameter() / (self.settings.mesh_resolution as f64 - 1.0))
    }
    pub fn rendered_depth(&self) -> f64 {
        let s = &self.settings;
        if s.debug_snow_depth_override > 0.0 {
            s.debug_snow_depth_override
        } else {
            f32r(self.snowpack.wilderness_depth)
        }
    }
    pub fn rendered_settlement_depth(&self) -> f64 {
        let s = &self.settings;
        if s.debug_snow_depth_override > 0.0 {
            s.debug_snow_depth_override
        } else {
            f32r(self.snowpack.settlement_depth)
        }
    }
    pub fn rendered_location_depth(&self) -> f64 {
        let s = &self.settings;
        if s.debug_snow_depth_override > 0.0 {
            s.debug_snow_depth_override
        } else {
            s.location_loader_maximum_depth
        }
    }

    /// DynamicSnowMod.LoadSettings / ApplySettings: the change's rebuilds, as the mod decides them from the keys that
    /// changed.
    pub fn apply_settings(&mut self, next: Rc<SnowSettings>) {
        let prev = self.settings.clone();
        if Rc::ptr_eq(&prev, &next) {
            return;
        }
        let rebuild_grid = prev.snow_radius != next.snow_radius
            || prev.mesh_resolution != next.mesh_resolution
            || prev.mask_resolution != next.mask_resolution;
        let rebuild_static =
            prev.max_snow_slope != next.max_snow_slope || prev.basic_roads_integration != next.basic_roads_integration;
        let rebuild_context = prev.settlement_boundary_feather != next.settlement_boundary_feather
            || prev.location_loader_integration != next.location_loader_integration
            || prev.location_loader_boundary_feather != next.location_loader_boundary_feather
            || prev.basic_roads_integration != next.basic_roads_integration
            || prev.path_boundary_feather != next.path_boundary_feather
            || prev.road_berms_enabled != next.road_berms_enabled
            || prev.road_berm_width != next.road_berm_width;
        let reevaluate = prev.activation_override != next.activation_override;
        let reset_phase = prev.snowfall_depth_step != next.snowfall_depth_step
            || prev.snowfall_depth_hours != next.snowfall_depth_hours
            || prev.melt_depth_step != next.melt_depth_step
            || prev.melt_depth_hours != next.melt_depth_hours;
        if rebuild_grid || rebuild_static || reevaluate {
            self.local.recentering = false;
            self.local.full_rebuild = false;
        }
        self.settings = next.clone();
        if self.corpses.enabled != next.corpse_impressions_enabled && next.corpse_impressions_enabled {
            self.corpse_scan_pending = true;
        }
        self.corpses.enabled = next.corpse_impressions_enabled;
        self.corpses.width = next.corpse_impression_width;
        if !self.corpses.enabled {
            self.corpses.clear();
        }
        self.corpse_projection_pending = true;
        self.snowpack.configure(&next, reset_phase);
        if rebuild_grid {
            self.local.resource_rebuild = true;
        }
        if rebuild_static || reevaluate {
            self.local.static_rebuild = true;
        }
        if rebuild_context && !rebuild_grid && !rebuild_static && !reevaluate {
            self.rebuild_committed_context();
        }
        if rebuild_context {
            self.blanket.context_revision += 1;
        }
        if rebuild_static || reevaluate {
            self.mid.rebuild_pending = true;
        } else if rebuild_context {
            self.mid.rebuild_pending = true;
            self.mid.building = false;
        }
        // a build going on samples the rest under the new settings
        self.mid.reuse = None;
    }

    // ---- the frame ----

    /// DynamicSnowController.Update: one frame of the snow.
    pub fn frame(&mut self, f: &SnowFrameIn) -> VisibleTiers {
        self.frame_start = (self.clock)();
        if self.local.resource_rebuild {
            self.rebuild_grid();
        }
        self.update_eligibility(f);
        if self.corpse_scan_pending {
            self.corpse_scan_pending = false;
            if self.corpses.enabled {
                for c in &f.corpses {
                    self.corpses.register(c);
                }
            }
            self.corpse_projection_pending = true;
        }
        self.process_snowpack(f);
        self.process_refill(f);
        let s = self.settings.clone();
        let player = match f.player {
            Some(p) if s.enabled && self.last_environment_eligible && !f.inside => p,
            _ => {
                self.mid_tick(false, None, f, false);
                self.blanket_tick(false, None, f, false, s.snow_radius);
                self.local.visible = false;
                self.local.has_last_stamp = false;
                self.reset_npc_anchors();
                return self.visible_tiers();
            }
        };
        let (px, pz) = (player.x, player.z);
        self.outer_center = Some([px, pz]);
        let (mesh_cell, mask_texel, static_texel) = (self.mesh_cell(), self.mask_texel(), self.static_texel());
        let l = &mut self.local;
        if !l.has_center {
            l.center = snap_to_grid(px, pz, mesh_cell, l.lattice[0], l.lattice[1]);
            l.dyn_center = snap_to_grid(px, pz, mask_texel, l.lattice[0], l.lattice[1]);
            l.stat_center = snap_to_grid(px, pz, static_texel, l.lattice[0], l.lattice[1]);
            l.has_center = true;
            l.height_rebuild = true;
            l.static_rebuild = true;
        }
        if l.recentering
            && hypot(&[px - l.next_center[0], pz - l.next_center[1]]) > (s.recenter_distance * 1.5).max(9.0)
        {
            self.cancel_for_retarget(f);
        }
        let l = &self.local;
        if !l.recentering && (l.height_rebuild || l.static_rebuild) && f.now >= l.next_retry {
            self.begin_recenter(px, pz, true);
        } else if !l.recentering
            && l.mesh_ready
            && l.static_ready
            && f.now >= l.next_retry
            && hypot(&[px - l.center[0], pz - l.center[1]]) > s.recenter_distance
        {
            self.begin_recenter(px, pz, false);
        }
        if self.local.recentering {
            self.process_recenter(px, pz, f);
        }
        self.local.visible = self.local.mesh_ready && self.local.static_ready;
        if self.local.mesh_ready && self.local.static_ready {
            self.stamp_player(&player);
            self.stamp_npcs(f, &player);
        } else {
            self.reset_npc_anchors();
        }
        if self.corpse_projection_pending {
            self.corpse_projection_pending = false;
            self.project_corpses_local();
            self.mid_project_corpses();
            self.far_project_corpses();
        }
        let distant = s.streamed_blanket_prototype && s.distant_tracks_enabled;
        self.far_tick(distant, px, pz);
        let l = &self.local;
        let allow_build = !l.recentering && !l.height_rebuild && !l.static_rebuild;
        let mid_shown = self.mid_tick(true, Some([px, pz]), f, allow_build);
        self.local.visible = self.local.mesh_ready && self.local.static_ready && !mid_shown;
        let inner = if mid_shown { mid::VISIBLE } else { s.snow_radius };
        self.blanket_tick(true, Some([px, pz]), f, allow_build && !self.mid.building, inner);
        self.visible_tiers()
    }

    /// What the surface pass draws this frame.
    pub fn visible_tiers(&self) -> VisibleTiers {
        VisibleTiers {
            local: self.local.visible,
            mid: self.mid.visible,
            blanket: self.blanket.active,
            far: self.far.ready && self.settings.streamed_blanket_prototype && self.settings.distant_tracks_enabled,
        }
    }

    /// UpdateEnvironmentEligibility.
    fn update_eligibility(&mut self, f: &SnowFrameIn) {
        let s = &self.settings;
        let eligible = s.activation_override == 1 || (s.activation_override != 2 && !f.desert && f.winter);
        if !self.has_environment_eligibility {
            self.has_environment_eligibility = true;
            self.last_environment_eligible = eligible;
            return;
        }
        if eligible == self.last_environment_eligible {
            return;
        }
        self.last_environment_eligible = eligible;
        self.local.recentering = false;
        self.local.full_rebuild = false;
        if !eligible {
            self.clear_dynamic_mask(true);
        }
        self.local.static_ready = false;
        self.local.static_rebuild = true;
    }

    /// ProcessSnowpack / HandleWeatherChange.
    fn process_snowpack(&mut self, f: &SnowFrameIn) {
        if f.snowing != self.is_snowing {
            if self.snowpack.advance(f.game_seconds, f.winter, f.desert, f.snowing) {
                self.dirty.depths = true;
            }
            self.is_snowing = f.snowing;
            return;
        }
        if self.snowpack.advance(f.game_seconds, f.winter, f.desert, self.is_snowing) {
            self.dirty.depths = true;
        }
    }

    /// ProcessRefill.
    fn process_refill(&mut self, f: &SnowFrameIn) {
        if f.now < self.next_refill_time {
            return;
        }
        self.next_refill_time = f.now + REFILL_INTERVAL_SECONDS;
        let now = f.game_seconds;
        if self.last_game_seconds == 0.0 || now < self.last_game_seconds {
            self.last_game_seconds = now;
            self.refill_remainder = 0.0;
            return;
        }
        let elapsed = now - self.last_game_seconds;
        self.last_game_seconds = now;
        let deformed = self.local.has_deformation || self.mid.has_deformation || self.tracks.has_deformation();
        if (!deformed && !self.corpses.has_impressions()) || elapsed == 0.0 {
            return;
        }
        let hours =
            if self.is_snowing { self.settings.snowfall_refill_hours } else { self.settings.passive_refill_hours };
        let share = if hours <= 0.0 { 1.0 } else { f32r(f32r(elapsed) / f32r(hours * 3600.0)) };
        if share >= 1.0 {
            if deformed {
                self.clear_dynamic_mask(true);
            }
            self.corpse_projection_pending = self.corpses.refill(255) || self.corpse_projection_pending;
            return;
        }
        self.refill_remainder = f32r(self.refill_remainder + f32r(share * 255.0));
        let step = self.refill_remainder.floor();
        if step <= 0.0 {
            return;
        }
        self.refill_remainder = f32r(self.refill_remainder - step);
        let step = step as u32;
        if deformed {
            // a tier with nothing in it is not swept
            if self.local.has_deformation {
                let any = refill_red(&mut self.local.dynamic, step);
                self.rects.local.all();
                self.local.has_deformation = any;
            }
            self.mid_refill(step);
            self.tracks.refill(step);
            self.far_refill(step);
        }
        self.corpse_projection_pending = self.corpses.refill(step) || self.corpse_projection_pending;
        if !self.local.has_deformation
            && !self.mid.has_deformation
            && !self.tracks.has_deformation()
            && !self.corpses.has_impressions()
        {
            self.refill_remainder = 0.0;
        }
    }

    /// ClearDynamicMask(clearPersistent).
    pub fn clear_dynamic_mask(&mut self, clear_persistent: bool) {
        let l = &mut self.local;
        l.dynamic.fill(255);
        self.rects.local.all();
        l.has_deformation = false;
        l.has_last_stamp = false;
        self.refill_remainder = 0.0;
        l.pending.clear();
        self.mid_clear_history();
        self.far_clear();
        if clear_persistent {
            self.tracks.clear();
        } else {
            self.local.requires_full_projection = true;
        }
        self.corpse_projection_pending = true;
    }

    fn rebuild_grid(&mut self) {
        let lattice = self.local.lattice;
        self.local = new_local(&self.settings, lattice);
        self.refill_remainder = 0.0;
        self.dirty.local_mesh = true;
        self.dirty.local_static = true;
        self.rects.local.all();
        self.dirty.grid_rebuilt = true;
    }

    /// BeginRecenter / BeginFullLocalRebuild.
    fn begin_recenter(&mut self, px: f64, pz: f64, full: bool) {
        let (mesh_cell, mask_texel, static_texel, radius) =
            (self.mesh_cell(), self.mask_texel(), self.static_texel(), self.grid_radius());
        let s = self.settings.clone();
        let l = &mut self.local;
        l.full_rebuild = full;
        l.next_center = snap_to_grid(px, pz, mesh_cell, l.lattice[0], l.lattice[1]);
        l.next_dyn = snap_to_grid(px, pz, mask_texel, l.lattice[0], l.lattice[1]);
        l.next_stat = snap_to_grid(px, pz, static_texel, l.lattice[0], l.lattice[1]);
        self.context.prepare(
            &*self.world,
            (l.next_stat[0], l.next_stat[1]),
            radius,
            s.settlement_boundary_feather,
            s.location_loader_boundary_feather,
            &s,
        );
        if full {
            l.mesh_delta = [l.res as i64, l.res as i64];
            l.stat_delta = [l.sres as i64, l.sres as i64];
        } else {
            l.mesh_delta = [
                round_to_int(f32r(f32r(l.next_center[0] - l.center[0]) / mesh_cell)) as i64,
                round_to_int(f32r(f32r(l.next_center[1] - l.center[1]) / mesh_cell)) as i64,
            ];
            l.stat_delta = [
                round_to_int(f32r(f32r(l.next_stat[0] - l.stat_center[0]) / static_texel)) as i64,
                round_to_int(f32r(f32r(l.next_stat[1] - l.stat_center[1]) / static_texel)) as i64,
            ];
        }
        l.mesh_cursor = 0;
        l.stat_cursor = 0;
        l.recentering = true;
    }

    /// ProcessRecenter.
    fn process_recenter(&mut self, px: f64, pz: f64, f: &SnowFrameIn) {
        let s = self.settings.clone();
        let dia = self.grid_diameter();
        let mut budget = if self.local.full_rebuild { FULL_REBUILD_SAMPLES } else { RECENTER_SAMPLES };
        if hypot(&[px - self.local.center[0], pz - self.local.center[1]]) > s.snow_radius * 0.65 {
            budget = budget.max(CATCH_UP_SAMPLES);
        }
        let res = self.local.res;
        let n = res * res;
        while self.local.mesh_cursor < n && budget > 0 {
            let l = &mut self.local;
            let k = l.mesh_cursor;
            l.mesh_cursor += 1;
            let i = k / res;
            let j = k - i * res;
            let sj = j as i64 + l.mesh_delta[0];
            let si = i as i64 + l.mesh_delta[1];
            let lx = f32r(f32r(f32r(j as f64 / (res as f64 - 1.0)) - 0.5) * dia);
            let lz = f32r(f32r(f32r(i as f64 / (res as f64 - 1.0)) - 0.5) * dia);
            if sj >= 0 && sj < res as i64 && si >= 0 && si < res as i64 {
                let from = (si * res as i64 + sj) as usize;
                l.next_pos[k * 3] = lx as f32;
                l.next_pos[k * 3 + 1] = l.pos[from * 3 + 1];
                l.next_pos[k * 3 + 2] = lz as f32;
                l.next_nrm[k * 3..k * 3 + 3].copy_from_slice(&l.nrm[from * 3..from * 3 + 3]);
                continue;
            }
            let wx = f32r(l.next_center[0] + lx);
            let wz = f32r(l.next_center[1] + lz);
            let Some(t) = self.world.terrain_at(wx, wz) else {
                self.cancel_for_retry(f);
                return;
            };
            let og = t.origin();
            let l = &mut self.local;
            l.next_pos[k * 3] = lx as f32;
            l.next_pos[k * 3 + 1] = (og[1] + t.height(wx - og[0], wz - og[2]) - l.base_y) as f32;
            l.next_pos[k * 3 + 2] = lz as f32;
            let nr = t.normal(wx - og[0], wz - og[2]);
            for (c, v) in nr.iter().enumerate() {
                l.next_nrm[k * 3 + c] = *v as f32;
            }
            budget -= 1;
            if (budget & BUDGET_CHECK) == 0 && !l.outrun && self.spent() {
                return;
            }
        }
        if self.local.mesh_cursor < n {
            return;
        }
        let sres = self.local.sres;
        let sn = sres * sres;
        while self.local.stat_cursor < sn && budget > 0 {
            let l = &mut self.local;
            let k = l.stat_cursor;
            l.stat_cursor += 1;
            let i = k / sres;
            let j = k - i * sres;
            let sj = j as i64 + l.stat_delta[0];
            let si = i as i64 + l.stat_delta[1];
            if sj >= 0 && sj < sres as i64 && si >= 0 && si < sres as i64 {
                // the row's whole in-range stretch from here in one copy a mask: a copy spends no budget
                let run = (sres - j).min(sres - sj as usize);
                let from = (si as usize * sres + sj as usize) * 4;
                l.next_statics[k * 4..(k + run) * 4].copy_from_slice(&l.statics[from..from + run * 4]);
                l.next_context[k * 4..(k + run) * 4].copy_from_slice(&l.context[from..from + run * 4]);
                l.stat_cursor = k + run;
                continue;
            }
            let wx = f32r(l.next_stat[0] + f32r(f32r(f32r(j as f64 / (sres as f64 - 1.0)) - 0.5) * dia));
            let wz = f32r(l.next_stat[1] + f32r(f32r(f32r(i as f64 / (sres as f64 - 1.0)) - 0.5) * dia));
            let t = self.world.terrain_at(wx, wz);
            let l = &mut self.local;
            let ok = sample_static_snow(
                &*self.world,
                &self.coverage,
                &self.context,
                &s,
                wx,
                wz,
                &mut l.next_statics[k * 4..k * 4 + 4],
                t.as_ref(),
            );
            if !ok {
                self.cancel_for_retry(f);
                return;
            }
            let c = self.context.sample(&*self.world, &self.coverage, wx, wz);
            let l = &mut self.local;
            l.next_context[k * 4..k * 4 + 4].copy_from_slice(&c);
            budget -= 1;
            if (budget & BUDGET_CHECK) == 0 && !l.outrun && self.spent() {
                return;
            }
        }
        if self.local.stat_cursor >= sn {
            self.commit_recenter();
        }
    }

    /// CommitRecenter.
    fn commit_recenter(&mut self) {
        let mt = self.mask_texel();
        let l = &self.local;
        let dx = round_to_int(f32r(f32r(l.next_dyn[0] - l.dyn_center[0]) / mt)) as i64;
        let dz = round_to_int(f32r(f32r(l.next_dyn[1] - l.dyn_center[1]) / mt)) as i64;
        if dx != 0 || dz != 0 {
            self.scroll_dynamic(dx, dz);
        }
        self.local_finish();
        self.restore_persistent_tracks(dx, dz);
        let l = &mut self.local;
        l.mesh_ready = true;
        l.static_ready = true;
        l.height_rebuild = false;
        l.static_rebuild = false;
        l.full_rebuild = false;
        l.recentering = false;
        l.outrun = false;
        l.next_retry = 0.0;
        self.dirty.local_mesh = true;
        self.dirty.local_static = true;
        self.replay_pending_tracks();
    }

    /// The recentre's own half of the commit: the window's arrays and centres committed, its static mask ramped.
    fn local_finish(&mut self) {
        let st = self.static_texel();
        let l = &mut self.local;
        std::mem::swap(&mut l.pos, &mut l.next_pos);
        std::mem::swap(&mut l.nrm, &mut l.next_nrm);
        std::mem::swap(&mut l.statics, &mut l.next_statics);
        std::mem::swap(&mut l.context, &mut l.next_context);
        l.center = l.next_center;
        l.dyn_center = l.next_dyn;
        l.stat_center = l.next_stat;
        let radius = 1f64.max((HARD_BOUNDARY_CONTACT_WIDTH / st).ceil());
        snow_contact_ramp(&mut l.statics, l.sres, l.sres, radius);
    }

    fn rebuild_committed_context(&mut self) {
        if !self.local.has_center {
            return;
        }
        let (center, count) = (self.local.stat_center, self.local.sres * self.local.sres);
        let mut px = std::mem::take(&mut self.local.context);
        self.fill_context(&mut px, center, count);
        self.local.context = px;
        self.dirty.local_static = true;
        if self.local.recentering {
            let (center, count) = (self.local.next_stat, self.local.stat_cursor);
            let mut px = std::mem::take(&mut self.local.next_context);
            self.fill_context(&mut px, center, count);
            self.local.next_context = px;
        }
    }
    fn fill_context(&mut self, px: &mut [u8], center: [f64; 2], count: usize) {
        let s = self.settings.clone();
        let (dia, radius, sres) = (self.grid_diameter(), self.grid_radius(), self.local.sres);
        self.context.prepare(
            &*self.world,
            (center[0], center[1]),
            radius,
            s.settlement_boundary_feather,
            s.location_loader_boundary_feather,
            &s,
        );
        for k in 0..count {
            let i = k / sres;
            let j = k - i * sres;
            let x = f32r(center[0] + f32r(f32r(f32r(j as f64 / (sres as f64 - 1.0)) - 0.5) * dia));
            let z = f32r(center[1] + f32r(f32r(f32r(i as f64 / (sres as f64 - 1.0)) - 0.5) * dia));
            let c = self.context.sample(&*self.world, &self.coverage, x, z);
            px[k * 4..k * 4 + 4].copy_from_slice(&c);
        }
    }

    fn cancel_for_retry(&mut self, f: &SnowFrameIn) {
        let l = &mut self.local;
        l.recentering = false;
        l.full_rebuild = false;
        l.next_retry = f.now + TERRAIN_RETRY_SECONDS;
    }
    fn cancel_for_retarget(&mut self, f: &SnowFrameIn) {
        let l = &mut self.local;
        // a whole window the player outran goes again at the mod's own pace (its sample budget alone)
        if l.full_rebuild {
            l.height_rebuild = true;
            l.static_rebuild = true;
            l.outrun = true;
        }
        self.stale_cancellations += 1;
        l.recentering = false;
        l.full_rebuild = false;
        l.next_retry = f.now + RETARGET_DELAY_SECONDS;
    }

    /// ScrollDynamicMask.
    fn scroll_dynamic(&mut self, dx: i64, dz: i64) {
        let l = &mut self.local;
        let moved = scroll_mask(&l.dynamic, &mut l.scroll, l.mres, dx, dz);
        self.rects.local.all();
        if !moved {
            l.dynamic.fill(255);
            l.has_deformation = false;
            self.refill_remainder = 0.0;
            return;
        }
        std::mem::swap(&mut l.dynamic, &mut l.scroll);
        l.has_deformation = contains_deformation(&l.dynamic);
        if !l.has_deformation && !self.mid.has_deformation && !self.corpses.has_impressions() {
            self.refill_remainder = 0.0;
        }
    }

    /// RestorePersistentTracksToLocalMask.
    fn restore_persistent_tracks(&mut self, dx: i64, dz: i64) {
        if !self.local.has_center {
            return;
        }
        let dia = self.grid_diameter();
        let l = &mut self.local;
        let r = l.mres as i64;
        let p =
            if !l.requires_full_projection && dx.abs() < r && dz.abs() < r { kept(dx, dz, r - 1) } else { NONE_KEPT };
        let n =
            self.tracks.apply_to_mask(&*self.world, &mut l.dynamic, l.mres, (l.dyn_center[0], l.dyn_center[1]), dia, p);
        l.requires_full_projection = false;
        self.project_corpses_local();
        if n > 0 {
            self.local.has_deformation = true;
            self.rects.local.all();
        }
    }
    fn project_corpses_local(&mut self) {
        let dia = self.grid_diameter();
        let l = &mut self.local;
        if l.has_center
            && self.corpses.project(&*self.world, &mut l.dynamic, l.mres, (l.dyn_center[0], l.dyn_center[1]), dia)
        {
            self.rects.local.all();
        }
    }

    // ---- the tracks ----

    /// StampPlayer.
    fn stamp_player(&mut self, p: &SnowPlayer) {
        let s = self.settings.clone();
        if !p.grounded || p.swimming || p.levitating {
            self.last_stamp_status = "not grounded".into();
            self.local.has_last_stamp = false;
            return;
        }
        if !self.local.has_last_stamp {
            self.local.last_stamp = [p.x, p.z];
            self.local.has_last_stamp = true;
            self.last_stamp_status = "grounded anchor established".into();
            return;
        }
        let last = self.local.last_stamp;
        let d = distance_f(last[0], last[1], p.x, p.z);
        if d < s.player_stamp_spacing {
            self.last_stamp_status = format!("waiting for spacing: {}m", to_fixed(d, 3));
            return;
        }
        self.stamp_attempts += 1;
        if d > 2f64.max(s.snow_radius * 1.25) {
            self.local.last_stamp = [p.x, p.z];
            self.last_stamp_changed = 0;
            self.last_stamp_status = format!("rejected teleport-sized segment: {}m", to_fixed(d, 2));
            return;
        }
        let (changed, inside) =
            self.stamp_track(last[0], last[1], p.x, p.z, s.player_track_width, s.player_remaining_snow);
        self.last_stamp_changed = changed;
        if changed > 0 {
            self.stamps_written += 1;
        }
        self.last_stamp_status = if inside {
            format!("segment {}m changed {} mask pixels", to_fixed(d, 2), changed)
        } else {
            format!("segment {}m queued until local window catches up", to_fixed(d, 2))
        };
        self.local.last_stamp = [p.x, p.z];
    }

    /// StampTrackSegment: answers the local pixels changed and whether the segment reaches the window.
    fn stamp_track(&mut self, sx: f64, sz: f64, ex: f64, ez: f64, width: f64, remaining: f64) -> (u32, bool) {
        let width = f32r(width + f32r(self.settings.impression_shoulder_width * 2.0));
        self.tracks.stamp_segment(&*self.world, (sx, sz), (ex, ez), width, remaining);
        self.far_stamp(sx, sz, ex, ez, width, remaining);
        self.mid_stamp(sx, sz, ex, ez, width, remaining);
        let r = self.grid_radius();
        let reach = f32r(r + f32r(width * 0.5));
        let c = self.local.dyn_center;
        let seg = [sx, sz, ex, ez, width, remaining];
        let inside = inside_reach(&seg, c, reach);
        let inner = 0f64.max(f32r(r - f32r(width * 0.5)));
        let fully = f32r(sx - c[0]).abs() <= inner
            && f32r(sz - c[1]).abs() <= inner
            && f32r(ex - c[0]).abs() <= inner
            && f32r(ez - c[1]).abs() <= inner;
        if !fully {
            let l = &mut self.local;
            while l.pending.len() >= MAX_PENDING_TRACKS {
                l.pending.pop_front();
            }
            l.pending.push_back(seg);
        }
        if !inside {
            return (0, false);
        }
        (self.rasterize_local(&seg), true)
    }
    fn rasterize_local(&mut self, seg: &Segment) -> u32 {
        let (r, dia) = (self.grid_radius(), self.grid_diameter());
        let l = &mut self.local;
        let rect = &mut self.rects.local;
        let mut on = |x: usize, z: usize| rect.add(x, z);
        let n = rasterize_track(
            &mut l.dynamic,
            l.mres,
            f32r(l.dyn_center[0] - r),
            f32r(l.dyn_center[1] - r),
            f32r((l.mres as f64 - 1.0) / dia),
            0.5,
            (seg[0], seg[1]),
            (seg[2], seg[3]),
            seg[4],
            seg[5],
            Some(&mut on),
        );
        if n > 0 {
            l.has_deformation = true;
        }
        n
    }
    /// ReplayPendingTracks.
    fn replay_pending_tracks(&mut self) {
        let r = self.grid_radius();
        let c = self.local.dyn_center;
        let list: Vec<Segment> = self.local.pending.drain(..).collect();
        let mut total = 0;
        for seg in list {
            let reach = f32r(r + f32r(seg[4] * 0.5));
            if !inside_reach(&seg, c, reach) {
                continue;
            }
            let n = self.rasterize_local(&seg);
            total += n;
            if n > 0 {
                self.stamps_written += 1;
            }
        }
        if total > 0 {
            self.last_stamp_changed = total;
        }
    }

    /// StampNpcs.
    fn stamp_npcs(&mut self, f: &SnowFrameIn, player: &SnowPlayer) {
        let s = self.settings.clone();
        if !s.npc_tracks_enabled {
            self.reset_npc_anchors();
            return;
        }
        if f.now < self.next_npc_sample_time {
            return;
        }
        self.next_npc_sample_time = f.now + NPC_SAMPLE_INTERVAL_SECONDS;
        self.npc_sample_passes += 1;
        let mut seen = HashSet::new();
        for n in &f.npcs {
            seen.insert(n.id);
            let t = *self.npc_targets.entry(n.id).or_default();
            let mut t = t;
            let far_off = (n.x - player.x).powi(2) + (n.z - player.z).powi(2) > MAX_NPC_TRACK_DISTANCE_SQ;
            if !n.active || !(n.citizen || n.grounded) || far_off {
                t.has_anchor = false;
            } else if !t.has_anchor {
                t.last = [n.x, n.z];
                t.has_anchor = true;
            } else {
                let d = distance_f(t.last[0], t.last[1], n.x, n.z);
                if d >= s.npc_stamp_spacing {
                    if d <= MAX_NPC_SEGMENT {
                        let mut width = s.npc_track_width;
                        if !n.citizen && n.radius > 0.0 {
                            width = f32r(0.3).max(f32r(1.4).min(width.max(f32r(n.radius * 1.2))));
                        }
                        let (changed, inside) =
                            self.stamp_track(t.last[0], t.last[1], n.x, n.z, width, s.npc_remaining_snow);
                        if changed > 0 || !inside {
                            self.npc_segments_written += 1;
                        }
                    }
                    t.last = [n.x, n.z];
                }
            }
            self.npc_targets.insert(n.id, t);
        }
        self.npc_targets.retain(|id, _| seen.contains(id));
    }
    fn reset_npc_anchors(&mut self) {
        for t in self.npc_targets.values_mut() {
            t.has_anchor = false;
        }
        self.next_npc_sample_time = 0.0;
    }

    /// HandleEnemyDeath: a foe fallen outdoors leaves its body's hollow.
    pub fn enemy_died(&mut self, corpse: &CorpseRef) {
        if self.corpses.register(corpse) {
            self.corpse_projection_pending = true;
        }
    }

    // ---- the middle ring (MidDetailSnowRing) ----

    fn mid_tick(
        &mut self,
        should_be_active: bool,
        player: Option<[f64; 2]>,
        f: &SnowFrameIn,
        allow_build: bool,
    ) -> bool {
        let m = &mut self.mid;
        m.active = should_be_active && self.settings.streamed_blanket_prototype;
        let Some(player) = player.filter(|_| m.active) else {
            m.visible = false;
            return false;
        };
        m.local_center = player;
        if m.building && hypot(&[player[0] - m.build_center[0], player[1] - m.build_center[1]]) > 112.0 {
            m.building = false;
            m.cancelled += 1;
            m.next_retry = f.now;
        }
        let far = !m.ready || hypot(&[player[0] - m.center[0], player[1] - m.center[1]]) > mid::RECENTER;
        if !m.building && (m.rebuild_pending || far) && f.now >= m.next_retry {
            self.mid_begin(player);
        }
        if self.mid.building && allow_build {
            self.mid_process(player, f);
        }
        let m = &mut self.mid;
        m.visible = m.ready && hypot(&[player[0] - m.center[0], player[1] - m.center[1]]) <= 32.0;
        m.visible
    }
    fn mid_begin(&mut self, player: [f64; 2]) {
        let s = self.settings.clone();
        let m = &mut self.mid;
        m.build_center = snap_to_grid(player[0], player[1], mid::SNAP, m.lattice[0], m.lattice[1]);
        m.context0.prepare(
            &*self.world,
            (m.build_center[0], m.build_center[1]),
            176.0,
            s.settlement_boundary_feather,
            s.location_loader_boundary_feather,
            &s,
        );
        self.mid_start();
    }
    /// The build begun round `build_center` over the prepared context.
    fn mid_start(&mut self) {
        let m = &mut self.mid;
        m.mesh_cursor = 0;
        m.static_cursor = 0;
        m.blankets.clear();
        m.build_tiles.clear();
        // The last build's samples, where this one's fall on the same place: the ring moves by whole cells, so most of
        // a rebuild is the last one's points again, copied; each copy spends the sample budget a sample does.
        let last = m.source.as_ref();
        let dx = m.build_center[0] - last.map_or(0.0, |l| l.center[0]);
        let dz = m.build_center[1] - last.map_or(0.0, |l| l.center[1]);
        let whole = |v: f64| v.is_finite() && v.fract() == 0.0;
        m.reuse = match last {
            Some(l)
                if m.context0.same_ground(&l.context)
                    && whole(dx / 1.25)
                    && whole(dz / 1.25)
                    && whole(dx)
                    && whole(dz) =>
            {
                Some(MidReuse {
                    center: l.center,
                    tiles: l.tiles.clone(),
                    mesh: [(dx / 1.25) as i64, (dz / 1.25) as i64],
                    stat: [dx as i64, dz as i64],
                })
            }
            _ => None,
        };
        m.building = true;
    }
    /// A tile's index among the build's (1 on).
    fn mid_tile(&mut self, t: &Tile) -> u8 {
        let list = &mut self.mid.build_tiles;
        let i = match list.iter().position(|x| same_tile(x, t)) {
            Some(i) => i,
            None => {
                list.push(t.clone());
                list.len() - 1
            }
        };
        (i + 1) as u8
    }
    fn mid_process(&mut self, player: [f64; 2], f: &SnowFrameIn) {
        let s = self.settings.clone();
        let n = mid::MESH * mid::MESH;
        let sn = mid::STATIC_RES * mid::STATIC_RES;
        let m = &self.mid;
        let mut budget = if hypot(&[player[0] - m.center[0], player[1] - m.center[1]]) > 80.0 {
            mid::CATCH_UP
        } else {
            mid::SAMPLES
        };
        let dia = 320.0;
        let reuse = self.mid.reuse.take();
        let r = reuse.as_ref();
        // runs of consecutive vertices (texels) copied from consecutive ones of the last build, one copy an array
        let mut run = (0usize, 0usize, 0usize); // (k, from, len)
        while self.mid.mesh_cursor < n && budget > 0 {
            let k = self.mid.mesh_cursor;
            self.mid.mesh_cursor += 1;
            let i = k / 257;
            let j = k - i * 257;
            let lx = f32r(f32r(f32r(j as f64 / 256.0) - 0.5) * dia);
            let lz = f32r(f32r(f32r(i as f64 / 256.0) - 0.5) * dia);
            let wx = f32r(self.mid.build_center[0] + lx);
            let wz = f32r(self.mid.build_center[1] + lz);
            let Some(t) = self.world.terrain_at(wx, wz) else {
                self.mid.reuse = reuse;
                self.mid_fail(f);
                return;
            };
            let ti = self.mid_tile(&t);
            let m = &mut self.mid;
            m.next_mesh_tile[k] = ti;
            m.next_pos[k * 3] = lx as f32;
            m.next_pos[k * 3 + 2] = lz as f32;
            // a vertex's offset is a whole number of 1.25 m cells, so a move of whole cells lands each on the last
            // build's very number: the tile is all there is to ask
            let from = r.and_then(|r| {
                let (oj, oi) = (j as i64 + r.mesh[0], i as i64 + r.mesh[1]);
                if !(0..257).contains(&oj) || !(0..257).contains(&oi) {
                    return None;
                }
                let from = (oi * 257 + oj) as usize;
                let prev = (m.mesh_tile[from] as usize).checked_sub(1).and_then(|x| r.tiles.get(x));
                prev.filter(|p| same_tile(p, &t)).map(|_| from)
            });
            if let Some(from) = from {
                m.next_pos[k * 3 + 1] = m.pos[from * 3 + 1];
                if run.2 > 0 && k == run.0 + run.2 && from == run.1 + run.2 {
                    run.2 += 1;
                } else {
                    mid_copy_mesh(m, &mut run);
                    run = (k, from, 1);
                }
            } else {
                let og = t.origin();
                let ground = og[1] + t.height(wx - og[0], wz - og[2]);
                m.next_pos[k * 3 + 1] = ground as f32;
                let nr = t.normal(wx - og[0], wz - og[2]);
                for (c, v) in nr.iter().enumerate() {
                    m.next_nrm[k * 3 + c] = *v as f32;
                }
                let bi = match m.blankets.iter().position(|b| same_tile(&b.t, &t)) {
                    Some(i) => i,
                    None => {
                        m.blankets.push(BlanketSamples::new(t.clone()));
                        m.blankets.len() - 1
                    }
                };
                let b = m.blankets[bi].at(
                    &*self.world,
                    &self.coverage,
                    &m.context0,
                    f32r((wx - og[0]) / t.size()),
                    f32r((wz - og[2]) / t.size()),
                    ground - og[1],
                    nr,
                );
                for c in 0..4 {
                    m.next_ctx_a[k * 4 + c] = b.context_a[c] as f32;
                    m.next_ctx_b[k * 4 + c] = b.context_b[c] as f32;
                    m.next_ctx_c[k * 4 + c] = b.context_c[c] as f32;
                }
                m.next_heights[k * 4] = (b.height + og[1]) as f32;
                m.next_heights[k * 4 + 1] = b.offset as f32;
                m.next_heights[k * 4 + 2] = b.blend[0] as f32;
                m.next_heights[k * 4 + 3] = b.blend[1] as f32;
                for c in 0..3 {
                    m.next_bnrm[k * 3 + c] = b.normal[c] as f32;
                }
            }
            budget -= 1;
            if (budget & BUDGET_CHECK) == 0 && self.spent() {
                mid_copy_mesh(&mut self.mid, &mut run);
                self.mid.reuse = reuse;
                return;
            }
        }
        mid_copy_mesh(&mut self.mid, &mut run);
        while self.mid.mesh_cursor >= n && self.mid.static_cursor < sn && budget > 0 {
            let k = self.mid.static_cursor;
            self.mid.static_cursor += 1;
            let i = k / 321;
            let j = k - i * 321;
            let bc = self.mid.build_center;
            let wx = f32r(bc[0] + f32r(f32r(f32r(j as f64 / 320.0) - 0.5) * dia));
            let wz = f32r(bc[1] + f32r(f32r(f32r(i as f64 / 320.0) - 0.5) * dia));
            let t = self.world.terrain_at(wx, wz);
            let ti = match &t {
                Some(t) => self.mid_tile(t),
                None => 0,
            };
            let m = &mut self.mid;
            m.next_stat_tile[k] = ti;
            // a texel's offset is not dyadic (j / 320 rounds): the place itself is asked, bit for bit
            let from = match (r, &t) {
                (Some(r), Some(t)) => {
                    let (oj, oi) = (j as i64 + r.stat[0], i as i64 + r.stat[1]);
                    let ok = (0..321).contains(&oj) && (0..321).contains(&oi);
                    let from = (oi * 321 + oj) as usize;
                    let same = ok
                        && (m.stat_tile[from] as usize)
                            .checked_sub(1)
                            .and_then(|x| r.tiles.get(x))
                            .is_some_and(|p| same_tile(p, t))
                        && f32r(r.center[0] + f32r(f32r(f32r(oj as f64 / 320.0) - 0.5) * dia)) == wx
                        && f32r(r.center[1] + f32r(f32r(f32r(oi as f64 / 320.0) - 0.5) * dia)) == wz;
                    same.then_some(from)
                }
                _ => None,
            };
            if let Some(from) = from {
                // ramped in r and a, which the commit's ramp makes again from b and g
                if run.2 > 0 && k == run.0 + run.2 && from == run.1 + run.2 {
                    run.2 += 1;
                } else {
                    mid_copy_static(m, &mut run);
                    run = (k, from, 1);
                }
            } else {
                let ok = sample_static_snow(
                    &*self.world,
                    &self.coverage,
                    &m.context0,
                    &s,
                    wx,
                    wz,
                    &mut m.next_statics[k * 4..k * 4 + 4],
                    t.as_ref(),
                );
                if !ok {
                    self.mid.reuse = reuse;
                    self.mid_fail(f);
                    return;
                }
                let c = m.context0.sample(&*self.world, &self.coverage, wx, wz);
                m.next_context[k * 4..k * 4 + 4].copy_from_slice(&c);
            }
            budget -= 1;
            if (budget & BUDGET_CHECK) == 0 && self.spent() {
                mid_copy_static(&mut self.mid, &mut run);
                self.mid.reuse = reuse;
                return;
            }
        }
        mid_copy_static(&mut self.mid, &mut run);
        self.mid.reuse = reuse;
        if self.mid.static_cursor >= sn {
            self.mid_commit();
        }
    }
    fn mid_fail(&mut self, f: &SnowFrameIn) {
        self.mid.building = false;
        self.mid.next_retry = f.now + TERRAIN_RETRY_SECONDS;
    }
    /// The frame's snow has spent its time: a progressive build stops where it stands.
    fn spent(&self) -> bool {
        (self.clock)() - self.frame_start > self.frame_budget_ms
    }
    fn mid_commit(&mut self) {
        let was_ready = self.mid.ready;
        let old = self.mid.center;
        self.mid_finish();
        let mut p = NONE_KEPT;
        if was_ready {
            let c = self.mid.center;
            let dx = round_to_int(f32r((c[0] - old[0]) / 0.5)) as i64;
            let dz = round_to_int(f32r((c[1] - old[1]) / 0.5)) as i64;
            self.mid_scroll(dx, dz);
            if dx.abs() < 641 && dz.abs() < 641 {
                p = kept(dx, dz, 640);
            }
        }
        let m = &mut self.mid;
        if self.tracks.apply_to_mask(&*self.world, &mut m.history, 641, (m.center[0], m.center[1]), 320.0, p) > 0 {
            m.has_deformation = true;
            m.history_dirty = true;
        }
        m.ready = true;
        self.mid_project_corpses();
        let m = &mut self.mid;
        m.building = false;
        m.rebuild_pending = false;
        m.completed += 1;
        self.dirty.mid = true;
        self.rects.mid.all();
        let list: Vec<Segment> = self.mid.pending.drain(..).collect();
        for seg in list {
            if self.mid_inside(&seg) && self.mid_rasterize(&seg) > 0 {
                self.mid.history_dirty = true;
            }
        }
    }
    /// The build's own half of the commit: its arrays committed, its tiles and centre, the next build's source, its
    /// static mask ramped.
    fn mid_finish(&mut self) {
        let m = &mut self.mid;
        std::mem::swap(&mut m.pos, &mut m.next_pos);
        std::mem::swap(&mut m.nrm, &mut m.next_nrm);
        std::mem::swap(&mut m.statics, &mut m.next_statics);
        std::mem::swap(&mut m.context, &mut m.next_context);
        std::mem::swap(&mut m.ctx_a, &mut m.next_ctx_a);
        std::mem::swap(&mut m.ctx_b, &mut m.next_ctx_b);
        std::mem::swap(&mut m.ctx_c, &mut m.next_ctx_c);
        std::mem::swap(&mut m.heights, &mut m.next_heights);
        std::mem::swap(&mut m.bnrm, &mut m.next_bnrm);
        std::mem::swap(&mut m.mesh_tile, &mut m.next_mesh_tile);
        std::mem::swap(&mut m.stat_tile, &mut m.next_stat_tile);
        m.tiles = std::mem::take(&mut m.build_tiles);
        m.center = m.build_center;
        m.source = Some(MidSource { center: m.center, tiles: m.tiles.clone(), context: m.context0.clone() });
        m.reuse = None;
        m.base_y = 0.0;
        snow_contact_ramp(&mut m.statics, 321, 321, 1f64.max((HARD_BOUNDARY_CONTACT_WIDTH / 1.0).ceil()));
    }
    fn mid_inside(&self, seg: &Segment) -> bool {
        let c = self.mid.center;
        let lim = f32r(160.0 - f32r(seg[4] * 0.5));
        f32r(seg[0] - c[0]).abs() <= lim
            && f32r(seg[1] - c[1]).abs() <= lim
            && f32r(seg[2] - c[0]).abs() <= lim
            && f32r(seg[3] - c[1]).abs() <= lim
    }
    fn mid_rasterize(&mut self, seg: &Segment) -> u32 {
        let m = &mut self.mid;
        let rect = &mut self.rects.mid;
        let mut on = |x: usize, z: usize| rect.add(x, z);
        let n = rasterize_track(
            &mut m.history,
            641,
            f32r(m.center[0] - 160.0),
            f32r(m.center[1] - 160.0),
            2.0,
            0.75,
            (seg[0], seg[1]),
            (seg[2], seg[3]),
            seg[4],
            seg[5],
            Some(&mut on),
        );
        if n > 0 {
            m.has_deformation = true;
            m.history_dirty = true;
        }
        n
    }
    fn mid_stamp(&mut self, sx: f64, sz: f64, ex: f64, ez: f64, width: f64, remaining: f64) {
        if !self.mid.active || width <= 0.0 {
            return;
        }
        let seg = [sx, sz, ex, ez, width, remaining];
        if !self.mid.ready || !self.mid_inside(&seg) {
            let m = &mut self.mid;
            while m.pending.len() >= mid::PENDING_MAX {
                m.pending.pop_front();
            }
            m.pending.push_back(seg);
            return;
        }
        self.mid.last_history_changed = self.mid_rasterize(&seg);
    }
    fn mid_refill(&mut self, step: u32) {
        let m = &mut self.mid;
        if !m.has_deformation || step == 0 {
            return;
        }
        m.has_deformation = refill_red(&mut m.history, step);
        m.history_dirty = true;
        self.rects.mid.all();
    }
    fn mid_clear_history(&mut self) {
        let m = &mut self.mid;
        m.history.fill(255);
        m.has_deformation = false;
        m.history_dirty = true;
        m.pending.clear();
        m.last_history_changed = 0;
        self.rects.mid.all();
    }
    fn mid_project_corpses(&mut self) {
        let m = &mut self.mid;
        if m.ready && self.corpses.project(&*self.world, &mut m.history, 641, (m.center[0], m.center[1]), 320.0) {
            m.history_dirty = true;
            self.rects.mid.all();
        }
    }
    fn mid_scroll(&mut self, dx: i64, dz: i64) {
        let m = &mut self.mid;
        if !scroll_mask(&m.history, &mut m.scroll, 641, dx, dz) {
            self.mid_clear_history();
            return;
        }
        std::mem::swap(&mut m.history, &mut m.scroll);
        m.has_deformation = contains_deformation(&m.history);
        m.history_dirty = true;
        self.rects.mid.all();
    }

    // ---- the blanket (StreamedSnowBlanketPrototype) ----

    fn blanket_tick(
        &mut self,
        should_be_active: bool,
        handoff: Option<[f64; 2]>,
        f: &SnowFrameIn,
        allow_build: bool,
        inner_radius: f64,
    ) {
        let was = self.blanket.active;
        self.blanket.active = should_be_active && self.settings.streamed_blanket_prototype && handoff.is_some();
        if !self.blanket.active {
            // SetActive(false) lets its queue go; its overlays and the ring's tiles are still pruned on the prune's
            // own schedule, so a tile the world destroyed meanwhile is let go
            if was {
                self.blanket.queue.clear();
            }
            let b = &self.blanket;
            let m = &self.mid;
            let holding =
                !b.overlays.is_empty() || b.building.is_some() || !m.tiles.is_empty() || !m.build_tiles.is_empty();
            if holding && !(b.next_prune != 0.0 && f.now < b.next_prune) {
                let near = self.world.terrains_near(near_ring(&*self.world));
                self.blanket_prune(f, &near);
                self.mid_let_go(&near);
            }
            return;
        }
        if !was {
            // SetActive(true): the visible tiles queue again
            self.blanket.last_pixel = None;
        }
        self.blanket.handoff = handoff.unwrap();
        self.blanket.inner_radius = inner_radius;
        let stale = self
            .blanket
            .overlays
            .iter()
            .find(|(_, o)| {
                let o = o.borrow();
                o.ready && o.context_revision != self.blanket.context_revision
            })
            .map(|(_, o)| o.clone());
        if let Some(o) = stale {
            self.blanket_context(&o);
        }
        let near = self.world.terrains_near(near_ring(&*self.world));
        self.blanket.live = near.clone();
        let key = near.first().map(|t| (t.map_x(), t.map_y()));
        if key != self.blanket.last_pixel {
            self.blanket.last_pixel = key;
            for t in &near {
                self.blanket_queue(t);
            }
        }
        if allow_build {
            self.blanket_process();
        }
        self.blanket_prune(f, &near);
    }
    /// PruneDestroyedTerrains (every 5 s in the mod): a tile no longer loaded is let go.
    fn blanket_prune(&mut self, f: &SnowFrameIn, near: &[Tile]) {
        let b = &mut self.blanket;
        if b.next_prune != 0.0 && f.now < b.next_prune {
            return;
        }
        b.next_prune = f.now + blanket::PRUNE_SECONDS;
        let gone: Vec<OverlayRef> =
            b.overlays.iter().filter(|(t, _)| !holds(near, t)).map(|(_, o)| o.clone()).collect();
        for o in gone {
            self.blanket_drop(&o);
        }
        let b = &mut self.blanket;
        if b.building.as_ref().is_some_and(|x| !holds(near, &x.t)) {
            b.building = None;
        }
        if !b.active {
            b.live.retain(|t| holds(near, t));
        }
        b.queue.retain(|t| holds(near, t));
    }
    /// The mid ring idle, a tile it sampled no longer standing: what it held of the ring's tiles goes, and the ring is
    /// built again where the player next stands outside.
    fn mid_let_go(&mut self, near: &[Tile]) {
        let m = &mut self.mid;
        if !m.tiles.iter().any(|t| !holds(near, t)) && !m.build_tiles.iter().any(|t| !holds(near, t)) {
            return;
        }
        m.tiles.clear();
        m.build_tiles.clear();
        m.blankets.clear();
        m.source = None;
        m.reuse = None;
        m.building = false;
        m.ready = false;
        m.rebuild_pending = true;
    }
    /// An overlay let go: out of the list, and its GPU half freed at the surface's next sync.
    fn blanket_drop(&mut self, o: &OverlayRef) {
        self.blanket.overlays.retain(|(_, x)| !Rc::ptr_eq(x, o));
        {
            let mut ov = o.borrow_mut();
            ov.dead = true;
            ov.t = None;
            ov.pos = Vec::new();
            ov.nrm = Vec::new();
            ov.ctx = Vec::new();
            ov.statics = Vec::new();
        }
        self.dirty.blanket_add(o);
    }
    fn blanket_queue(&mut self, t: &Tile) {
        let b = &mut self.blanket;
        if let Some(o) = b.overlay(t) {
            let o = o.borrow();
            if o.ready && o.stamp == t.stamp() {
                return;
            }
        }
        if !holds(b.queue.make_contiguous(), t) {
            b.queue.push_back(t.clone());
        }
    }
    /// HandleTerrainPromoted: a tile's ground was rebuilt; its blanket is again to make, and the nearer tiers' builds
    /// that overlap it start over. `replaced` is the tile's old ground, when the world made a new one.
    pub fn terrain_promoted(&mut self, t: &Tile, now: f64, replaced: Option<&Tile>) {
        let b = &mut self.blanket;
        if b.building.as_ref().is_some_and(|x| same_tile(&x.t, t) || replaced.is_some_and(|r| same_tile(&x.t, r))) {
            b.building = None;
        }
        if let Some(o) = b.overlay(t) {
            o.borrow_mut().ready = false;
        }
        if let Some(old) = replaced.and_then(|r| b.overlay(r)).cloned() {
            self.blanket_drop(&old);
        }
        if self.blanket.active {
            self.blanket_queue(t);
        }
        let og = t.origin();
        let size = t.size();
        let overlaps = |c: [f64; 2], r: f64| {
            og[0] <= c[0] + r && og[0] + size >= c[0] - r && og[2] <= c[1] + r && og[2] + size >= c[1] - r
        };
        let m = &mut self.mid;
        if (m.ready || m.building) && overlaps(if m.building { m.build_center } else { m.center }, mid::RADIUS) {
            m.building = false;
            m.rebuild_pending = true;
            m.next_retry = now;
        }
        let r = self.grid_radius();
        let l = &mut self.local;
        if l.has_center && overlaps(l.center, r) {
            l.recentering = false;
            l.full_rebuild = false;
            l.height_rebuild = true;
            l.static_rebuild = true;
            l.next_retry = now + RETARGET_DELAY_SECONDS;
        }
    }
    fn blanket_process(&mut self) {
        let n = blanket::MESH * blanket::MESH;
        while self.blanket.building.is_none() {
            let b = &mut self.blanket;
            let Some(t) = b.queue.pop_front() else { break };
            // a tile no longer standing in the drawn rings is not built
            if !holds(&b.live, &t) {
                continue;
            }
            if t.tile_map().len() < 16384 {
                b.failed += 1;
                continue;
            }
            let o = match b.overlay(&t) {
                Some(o) => o.clone(),
                None => {
                    let o = Rc::new(RefCell::new(Overlay {
                        t: Some(t.clone()),
                        ready: false,
                        dead: false,
                        pos: vec![0.0; n * 3],
                        nrm: vec![0.0; n * 3],
                        ctx: vec![0.0; n * 4],
                        statics: vec![0; blanket::STATIC_RES * blanket::STATIC_RES * 4],
                        context_revision: -1,
                        stamp: 0,
                        min_y: 0.0,
                        max_y: 0.0,
                    }));
                    b.overlays.push((t.clone(), o.clone()));
                    o
                }
            };
            let stamp = t.stamp();
            b.building = Some(BlanketBuild { t, o, cursor: 0, pos: vec![0.0; n * 3], nrm: vec![0.0; n * 3], stamp });
        }
        let Some(mut bb) = self.blanket.building.take() else { return };
        let end = n.min(bb.cursor + blanket::SAMPLES_PER_FRAME);
        let t = bb.t.clone();
        while bb.cursor < end {
            if (bb.cursor as i64 & BUDGET_CHECK) == 0 && bb.cursor > 0 && self.spent() {
                break;
            }
            let k = bb.cursor;
            bb.cursor += 1;
            let i = k / 65;
            let u = f32r((k - i * 65) as f64 / 64.0);
            let v = f32r(i as f64 / 64.0);
            let (lx, lz) = (f32r(u * t.size()), f32r(v * t.size()));
            bb.pos[k * 3] = lx as f32;
            bb.pos[k * 3 + 1] = t.height(lx, lz) as f32;
            bb.pos[k * 3 + 2] = lz as f32;
            let nr = t.normal(lx, lz);
            for (c, v) in nr.iter().enumerate() {
                bb.nrm[k * 3 + c] = *v as f32;
            }
        }
        if bb.cursor < n {
            self.blanket.building = Some(bb);
            return;
        }
        let o = bb.o.clone();
        {
            let mut ov = o.borrow_mut();
            // ApplyMeshBounds: the tile's ground's span
            let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
            for y in bb.pos.iter().skip(1).step_by(3) {
                lo = lo.min(*y);
                hi = hi.max(*y);
            }
            ov.pos = bb.pos;
            ov.nrm = bb.nrm;
            ov.stamp = bb.stamp;
            ov.min_y = lo;
            ov.max_y = hi;
        }
        self.blanket_context(&o);
        o.borrow_mut().ready = true;
        self.blanket.completed += 1;
        self.dirty.blanket_add(&o);
    }
    /// UpdateTileContext: the tile's static mask (a tile is snow edge to edge or not, and its track tile in blue) and
    /// its vertices' contexts (excluded off the snow).
    fn blanket_context(&mut self, o: &OverlayRef) {
        let s = self.settings.clone();
        let Some(t) = o.borrow().t.clone() else { return };
        let og = t.origin();
        let size = t.size();
        let b = &mut self.blanket;
        b.context0.prepare(
            &*self.world,
            (og[0] + size * 0.5, og[2] + size * 0.5),
            size * 0.5,
            s.settlement_boundary_feather,
            s.location_loader_boundary_feather,
            &s,
        );
        let full = self.coverage.full_by_tile(t.winter_archive());
        let road = b.context0.road_of(t.map_x(), t.map_y());
        let map = t.tile_map();
        let mut ov = o.borrow_mut();
        let px = &mut ov.statics;
        for k in 0..16384 {
            let all = full.is_some_and(|f| f[map[k] as usize] == 1);
            px[k * 4] = if all { 128 } else { 0 };
            px[k * 4 + 1] = if all { 255 } else { 0 };
            px[k * 4 + 2] = road.map_or(0, |r| r.data.path_tile((k % 128) as i32, (k / 128) as i32));
            px[k * 4 + 3] = 255;
        }
        for k in 0..65 * 65 {
            let (u, v) = (b.uv[k * 2] as f64, b.uv[k * 2 + 1] as f64);
            let ix = ((u * 128.0).trunc() as usize).min(127);
            let iz = ((v * 128.0).trunc() as usize).min(127);
            let mut covered = full.is_some_and(|f| f[map[iz * 128 + ix] as usize] == 1);
            let pb = ov.statics[(iz * 128 + ix) * 4 + 2];
            covered = covered
                || (pb != 0
                    && path_edge_distance(pb, f32r(f32r(u * 128.0) - ix as f64), f32r(f32r(v * 128.0) - iz as f64))
                        <= 0.0);
            if covered && t.bare(f32r(u * size), f32r(v * size)) {
                covered = false;
            }
            let c = if covered {
                let [r, g, bl, a] = b.context0.sample(
                    &*self.world,
                    &self.coverage,
                    f32r(og[0] + f32r(u * size)),
                    f32r(og[2] + f32r(v * size)),
                );
                context_of(r, g, bl, a)
            } else {
                SNOW_EXCLUDED
            };
            for (i, x) in c.iter().enumerate() {
                ov.ctx[k * 4 + i] = *x as f32;
            }
        }
        ov.context_revision = b.context_revision;
        drop(ov);
        self.dirty.blanket_add(o);
    }

    // ---- the far track mask (FarTrackMask) ----

    fn far_tick(&mut self, active: bool, px: f64, pz: f64) {
        if !active {
            return;
        }
        let fm = &mut self.far;
        if !fm.ready {
            fm.center = snap_to_grid(px, pz, far::SNAP, fm.lattice[0], fm.lattice[1]);
            fm.pixels.fill(255);
            fm.last_changed = self.tracks.apply_to_mask(
                &*self.world,
                &mut fm.pixels,
                641,
                (fm.center[0], fm.center[1]),
                640.0,
                NONE_KEPT,
            );
            fm.deformed = fm.last_changed > 0;
            fm.ready = true;
        } else if hypot(&[px - fm.center[0], pz - fm.center[1]]) > far::RECENTER {
            let old = fm.center;
            fm.center = snap_to_grid(px, pz, far::SNAP, fm.lattice[0], fm.lattice[1]);
            let dx = round_to_int(f32r(fm.center[0] - old[0])) as i64;
            let dz = round_to_int(f32r(fm.center[1] - old[1])) as i64;
            let moved = scroll_mask(&fm.pixels, &mut fm.scroll, 641, dx, dz);
            let mut p = NONE_KEPT;
            if !moved {
                fm.pixels.fill(255);
            } else {
                std::mem::swap(&mut fm.pixels, &mut fm.scroll);
                p = kept(dx, dz, 640);
            }
            fm.last_changed =
                self.tracks.apply_to_mask(&*self.world, &mut fm.pixels, 641, (fm.center[0], fm.center[1]), 640.0, p);
            // what the scroll kept, and what the field laid
            fm.deformed = (moved && fm.deformed) || fm.last_changed > 0;
        } else {
            return;
        }
        self.far_project_corpses();
        self.far.rebuilds += 1;
        self.rects.far.all();
    }
    fn far_stamp(&mut self, sx: f64, sz: f64, ex: f64, ez: f64, width: f64, remaining: f64) {
        let fm = &mut self.far;
        if !fm.ready || width <= 0.0 {
            return;
        }
        let reach = f32r(320.0 + f32r(width * 0.5));
        let c = fm.center;
        // the far mask's reach test is in double, as the JS's
        if !(sx.max(ex) >= c[0] - reach
            && sx.min(ex) <= c[0] + reach
            && sz.max(ez) >= c[1] - reach
            && sz.min(ez) <= c[1] + reach)
        {
            return;
        }
        let rect = &mut self.rects.far;
        let mut on = |x: usize, z: usize| rect.add(x, z);
        let n = rasterize_track(
            &mut fm.pixels,
            641,
            f32r(c[0] - 320.0),
            f32r(c[1] - 320.0),
            1.0,
            0.75,
            (sx, sz),
            (ex, ez),
            width,
            remaining,
            Some(&mut on),
        );
        if n > 0 {
            fm.last_changed = n;
            fm.deformed = true;
        }
    }
    fn far_refill(&mut self, step: u32) {
        let fm = &mut self.far;
        if !fm.ready || step == 0 || !fm.deformed {
            return;
        }
        let mut any = false;
        for r in fm.pixels.iter_mut().step_by(4) {
            if *r != 255 {
                *r = (*r as u32 + step).min(255) as u8;
                any = true;
            }
        }
        if any {
            self.rects.far.all();
        }
        fm.deformed = any;
    }
    fn far_clear(&mut self) {
        self.far.pixels.fill(255);
        self.far.last_changed = 0;
        self.far.deformed = false;
        self.rects.far.all();
    }
    fn far_project_corpses(&mut self) {
        let fm = &mut self.far;
        if fm.ready && self.corpses.project(&*self.world, &mut fm.pixels, 641, (fm.center[0], fm.center[1]), 640.0) {
            self.rects.far.all();
        }
    }

    // ---- the floating origin, the world's resets, the save ----

    /// HandleFloatingOrigin: everything the snow holds in the scene moves with it.
    pub fn offset_origin(&mut self, [ox, oy, oz]: [f64; 3]) {
        let shift = |p: &mut [f64; 2]| {
            p[0] = f32r(p[0] + ox);
            p[1] = f32r(p[1] + oz);
        };
        let l = &mut self.local;
        for p in [
            &mut l.lattice,
            &mut l.center,
            &mut l.dyn_center,
            &mut l.stat_center,
            &mut l.next_center,
            &mut l.next_dyn,
            &mut l.next_stat,
            &mut l.last_stamp,
        ] {
            shift(p);
        }
        let m = &mut self.mid;
        for p in [&mut m.lattice, &mut m.center, &mut m.build_center, &mut m.local_center] {
            shift(p);
        }
        shift(&mut self.far.center);
        shift(&mut self.far.lattice);
        self.local.base_y += oy;
        self.mid.base_y += oy;
        for seg in self.local.pending.iter_mut().chain(self.mid.pending.iter_mut()) {
            seg[0] += ox;
            seg[1] += oz;
            seg[2] += ox;
            seg[3] += oz;
        }
        for t in self.npc_targets.values_mut() {
            if t.has_anchor {
                t.last[0] += ox;
                t.last[1] += oz;
            }
        }
        if oy != 0.0 {
            self.mid.building = false;
            self.mid.rebuild_pending = true;
        }
        // every place the ring sampled is another number now
        self.mid.source = None;
        self.mid.reuse = None;
    }

    /// HandleTransitionInterior / HandleTransitionExterior / InvalidateSessionPresentation: the world the snow stood
    /// on is gone (a door, a load, a fast travel); every tier is built again where the player next stands outside.
    pub fn world_reset(&mut self, session: bool) {
        let b = &mut self.blanket;
        b.queue.clear();
        b.building = None;
        b.last_pixel = None;
        self.mid_clear_history();
        let m = &mut self.mid;
        m.ready = false;
        m.building = false;
        m.rebuild_pending = true;
        m.next_retry = 0.0;
        m.visible = false;
        self.far.ready = false;
        self.far.last_changed = 0;
        let l = &mut self.local;
        l.mesh_ready = false;
        l.static_ready = false;
        l.recentering = false;
        l.full_rebuild = false;
        l.height_rebuild = true;
        l.static_rebuild = true;
        l.next_retry = 0.0;
        l.visible = false;
        l.has_last_stamp = false;
        self.reset_npc_anchors();
        if session {
            self.clear_dynamic_mask(false);
            self.local.has_center = false;
            self.has_environment_eligibility = false;
        }
    }
    /// BeginSession: a new game or a load starting.
    pub fn begin_session(&mut self) {
        self.tracks.clear();
        self.snowpack.restore(None);
        self.npc_targets.clear();
        self.corpses.clear();
        self.corpse_scan_pending = false;
        self.last_game_seconds = 0.0;
        self.next_refill_time = 0.0;
        self.is_snowing = false;
        self.world_reset(true);
        self.corpse_projection_pending = false;
    }
    /// CompleteSession: the game is in; the clocks start from now (`now` real seconds, `snowing` the weather's now).
    pub fn complete_session(&mut self, game_seconds: f64, snowing: bool, now: f64) {
        self.world_reset(true);
        self.corpse_scan_pending = true;
        self.last_game_seconds = game_seconds;
        self.next_refill_time = now + REFILL_INTERVAL_SECONDS;
        self.refill_remainder = 0.0;
        self.is_snowing = snowing;
        self.snowpack.reset_clock(game_seconds);
        self.dirty.depths = true;
    }
    /// WriteTrackData: the persistent cells and the snowpack into the mod's record.
    pub fn write_save_data(&mut self, data: &mut SnowSaveData) {
        self.tracks.write_save_data(&mut data.tracks);
        self.snowpack.write(&mut data.snowpack);
    }
    /// RestoreTrackData.
    pub fn restore_save_data(&mut self, data: Option<&SnowSaveData>, game_seconds: f64) -> bool {
        self.snowpack.restore(data.map(|d| &d.snowpack));
        self.snowpack.reset_clock(game_seconds);
        self.dirty.depths = true;
        let ok = self.tracks.restore_save_data(data.map(|d| &d.tracks));
        self.local.has_last_stamp = false;
        self.reset_npc_anchors();
        self.far.ready = false;
        ok
    }

    // ---- what the shader is told, each tier ----

    /// The depths and the limits every tier's material carries (SnowDepthRules.Apply and SetSnowDepth).
    pub fn depth_uniforms(&self, u: &mut SnowUniforms) {
        let s = &self.settings;
        put4(
            &mut u.depths,
            self.rendered_depth(),
            self.rendered_settlement_depth(),
            self.rendered_location_depth(),
            s.path_maximum_depth,
        );
        let rise = if s.road_berms_enabled && s.basic_roads_integration { s.road_berm_rise } else { 0.0 };
        put4(
            &mut u.limits,
            rise,
            s.wilderness_maximum_depth,
            s.settlement_maximum_depth,
            s.corpse_remaining_snow_depth,
        );
    }
    /// The local window's material (ApplyMaterialSettings and ApplyMaskMappings).
    pub fn local_uniforms(&self, u: &mut SnowUniforms) {
        let (l, s) = (&self.local, &self.settings);
        let (r, mt, st) = (self.grid_radius(), self.mask_texel(), self.static_texel());
        u.origin = [l.center[0], l.base_y, l.center[1]];
        put4(
            &mut u.dyn_map,
            f32r(f32r(l.dyn_center[0] - r) - f32r(mt * 0.5)),
            f32r(f32r(l.dyn_center[1] - r) - f32r(mt * 0.5)),
            f32r(1.0 / f32r(mt * l.mres as f64)),
            0.0,
        );
        let m = l.mres as f64;
        put4(&mut u.dyn_texel, 1.0 / m, 1.0 / m, m, m);
        put4(
            &mut u.stat_map,
            f32r(f32r(l.stat_center[0] - r) - f32r(st * 0.5)),
            f32r(f32r(l.stat_center[1] - r) - f32r(st * 0.5)),
            f32r(1.0 / f32r(st * l.sres as f64)),
            0.0,
        );
        u.far_map = None;
        put4(&mut u.flags, 1.0, 0.0, 0.0, s.track_impression_strength);
        put4(&mut u.radius, r, 0.0, SNOW_SURFACE_OFFSET, s.texture_world_size);
        put4(&mut u.inner, 0.0, 0.0, 0.0, 0.0);
        let oc = self.outer_center.unwrap_or([0.0; 2]);
        put4(&mut u.outer, oc[0], oc[1], 0f64.max(s.snow_radius - 12.0), s.snow_radius);
        u.boundary_fade = if s.streamed_blanket_prototype { 0.0 } else { 1.0 };
        u.darkening = s.compression_darkening;
    }
    /// The middle ring's (its ApplyMaterialSettings, ApplyHandoffSettings and ApplyMaskMapping).
    pub fn mid_uniforms(&self, u: &mut SnowUniforms) {
        let (m, s) = (&self.mid, &self.settings);
        let (o0, o1) = (m.center[0] - 160.0, m.center[1] - 160.0);
        u.origin = [m.center[0], m.base_y, m.center[1]];
        put4(&mut u.dyn_map, f32r(o0 - 0.25), f32r(o1 - 0.25), f32r(1.0 / (0.5 * 641.0)), 0.0);
        put4(&mut u.dyn_texel, 1.0 / 641.0, 1.0 / 641.0, 641.0, 641.0);
        put4(&mut u.stat_map, f32r(o0 - 0.5), f32r(o1 - 0.5), f32r(1.0 / 321.0), 0.0);
        u.far_map = Some(self.far_mapping());
        put4(&mut u.flags, 1.0, 0.0, 1.0, s.track_impression_strength);
        put4(&mut u.radius, 160.0, 24.0, SNOW_SURFACE_OFFSET, s.texture_world_size);
        put4(&mut u.inner, m.local_center[0], m.local_center[1], 0.0, 0.0);
        put4(&mut u.outer, m.local_center[0], m.local_center[1], mid::CLIP_START, mid::VISIBLE);
        u.boundary_fade = 0.0;
        u.darkening = s.compression_darkening;
    }
    /// FarTrackMask.Mapping.
    pub fn far_mapping(&self) -> [f64; 4] {
        let c = self.far.center;
        [c[0] - 320.0, c[1] - 320.0, 0.0015625, 1.0]
    }
    /// The blanket's (its ApplyMaterialSettings, SetDistantTrackMask and Tick; a tile's static mapping its own).
    pub fn blanket_uniforms(&self, o: &Overlay, distant: bool, u: &mut SnowUniforms) {
        let (s, b) = (&self.settings, &self.blanket);
        let Some(t) = &o.t else { return };
        let og = t.origin();
        u.origin = og;
        u.dyn_map = if distant { self.far_mapping() } else { [0.0, 0.0, 1.0, 0.0] };
        put4(&mut u.dyn_texel, 1.0 / 641.0, 1.0 / 641.0, 641.0, 641.0);
        put4(&mut u.stat_map, og[0], og[2], 1.0 / t.size().max(0.001), 0.0);
        u.far_map = None;
        put4(&mut u.flags, 0.0, 1.0, 0.0, s.track_impression_strength);
        put4(&mut u.radius, 1.0, 0.0, SNOW_SURFACE_OFFSET, s.texture_world_size);
        put4(&mut u.inner, b.handoff[0], b.handoff[1], 0f64.max(b.inner_radius - 0.5), b.inner_radius);
        put4(&mut u.outer, 0.0, 0.0, 0.0, 0.0);
        u.boundary_fade = 0.0;
        u.darkening = if distant { s.compression_darkening } else { 0.0 };
    }
    /// The most the blanket stands over the ground it lies on: the deepest depth any context resolves and the surface
    /// offset.
    pub fn blanket_rise(&self) -> f64 {
        let s = &self.settings;
        self.rendered_depth()
            .max(self.rendered_settlement_depth())
            .max(self.rendered_location_depth())
            .max(s.wilderness_maximum_depth)
            .max(s.settlement_maximum_depth)
            + SNOW_SURFACE_OFFSET
    }

    /// The console's snow_status, line for line (GetRuntimeStatus).
    pub fn status(&self, f: Option<&SnowFrameIn>, x: &StatusExtra) -> String {
        let (l, s, m, b, fm) = (&self.local, &self.settings, &self.mid, &self.blanket, &self.far);
        let yes = |v: bool| if v { "True" } else { "False" };
        let (mut min, mut deformed) = (255u8, 0usize);
        for &r in l.dynamic.iter().step_by(4) {
            min = min.min(r);
            if r < 255 {
                deformed += 1;
            }
        }
        let p = f.and_then(|f| f.raw_player);
        let grounded = yes(p.is_some_and(|p| p.grounded));
        let swimming = yes(p.is_some_and(|p| p.swimming));
        let levitating = yes(p.is_some_and(|p| p.levitating));
        let terrain = match (&x.terrain, f) {
            (Some(t), Some(_)) => t.clone(),
            _ => "unavailable".into(),
        };
        let amb = x.ambient;
        let at = p.map(|p| [p.x, p.z]);
        let mid_progress = format!(
            "{}/{}+{}/{}",
            m.mesh_cursor,
            mid::MESH * mid::MESH,
            m.static_cursor,
            mid::STATIC_RES * mid::STATIC_RES
        );
        let ready = b.overlays.iter().filter(|(_, o)| o.borrow().ready).count();
        let visible =
            if b.active { b.overlays.iter().filter(|(t, o)| o.borrow().ready && holds(&b.live, t)).count() } else { 0 };
        let building = b
            .building
            .as_ref()
            .map_or("0/0".to_string(), |x| format!("{}/{}", x.cursor, blanket::MESH * blanket::MESH));
        let roads = if !s.basic_roads_integration {
            "basicRoads=disabled".to_string()
        } else {
            match at {
                Some(at) if !f.is_some_and(|f| f.inside) => {
                    let c = self.context.sample(&*self.world, &self.coverage, at[0], at[1]);
                    let depth = resolve_snow_depth(
                        &context_of(c[0], c[1], c[2], c[3]),
                        self.rendered_depth(),
                        self.rendered_settlement_depth(),
                        self.rendered_location_depth(),
                        s,
                    );
                    format!(
                        "basicRoads={} pathWeight={} pathCap={}m bermWeight={} contextDepth={}m (before coverage/tracks)",
                        x.roads.as_deref().unwrap_or("not sampled"),
                        to_fixed(c[2] as f64 / 255.0, 2),
                        to_fixed(s.path_maximum_depth, 2),
                        to_fixed(c[3] as f64 / 255.0, 2),
                        to_fixed(depth, 3)
                    )
                }
                _ => "basicRoads=exterior context unavailable".to_string(),
            }
        };
        let local_build = if !l.recentering {
            "idle"
        } else if l.full_rebuild {
            "full"
        } else {
            "recenter"
        };
        let sp = &self.snowpack;
        let tr = &self.tracks;
        let settle_w = at.map_or(0.0, |a| self.context.sample_settlement(&*self.world, a[0], a[1]) as f64 / 255.0);
        let cap_w = at.map_or(0.0, |a| self.context.sample_location_cap(&*self.world, a[0], a[1]) as f64 / 255.0);
        let last_stamp = if self.last_stamp_status == "not grounded" {
            format!(
                "rejected: grounded={grounded}, controllerGrounded={grounded}, swimming={swimming}, levitating={levitating}"
            )
        } else {
            self.last_stamp_status.clone()
        };
        [
            "Dynamic Snow runtime".to_string(),
            format!(
                "active={} exterior={} meshReady={} staticReady={}",
                yes(s.enabled && self.last_environment_eligible),
                yes(f.is_some_and(|f| !f.inside)),
                yes(l.mesh_ready),
                yes(l.static_ready)
            ),
            format!(
                "playerGrounded={grounded} controllerGrounded={grounded} swimming={swimming} levitating={levitating}"
            ),
            format!(
                "stampAttempts={} stampSegmentsWritten={} lastPixelsChanged={}",
                self.stamp_attempts, self.stamps_written, self.last_stamp_changed
            ),
            format!(
                "maskMinimum={min}/255 deformedPixels={deformed} dirty={} hasDeformation={} fullUpload={} pendingSegments={}",
                yes(self.rects.local.any()),
                yes(l.has_deformation),
                yes(self.rects.local.full),
                l.pending.len()
            ),
            format!(
                "localBuild={local_build} progress={}/{} staleRetargets={}",
                l.mesh_cursor + l.stat_cursor,
                l.res * l.res + l.sres * l.sres,
                self.stale_cancellations
            ),
            format!("terrain={terrain}"),
            format!(
                "lighting=ambient({},{},{}) probes={}",
                to_fixed(amb[0], 3),
                to_fixed(amb[1], 3),
                to_fixed(amb[2], 3),
                if x.surface { "Off" } else { "unavailable" }
            ),
            format!(
                "npcTargets={} npcSegmentsWritten={} npcSamplePasses={}",
                self.npc_targets.len(),
                self.npc_segments_written,
                self.npc_sample_passes
            ),
            format!("persistentTrackCells={}/65536", tr.count()),
            format!(
                "savePayload=v1 raw={}B compressed={}B base64={}chars evictions={} (last save)",
                tr.last_save_raw_bytes, tr.last_save_compressed_bytes, tr.last_save_base64_characters, tr.evicted_cells
            ),
            format!(
                "farTracks=ready={} center=({},{}) radius=320m cells={} changed={} rebuilds={}",
                yes(fm.ready),
                to_fixed(fm.center[0], 1),
                to_fixed(fm.center[1], 1),
                tr.count(),
                fm.last_changed,
                fm.rebuilds
            ),
            format!(
                "midDetail=active={} ready={} building={} center=({},{}) progress={mid_progress} builds={} retargets={} \
                 history={}px={} pending={} vertices={}",
                yes(m.active),
                yes(m.ready),
                yes(m.building),
                to_fixed(m.center[0], 1),
                to_fixed(m.center[1], 1),
                m.completed,
                m.cancelled,
                yes(m.has_deformation),
                m.last_history_changed,
                m.pending.len(),
                mid::MESH * mid::MESH
            ),
            format!(
                "streamedBlanket=enabled={} active={} readyTiles={ready} visibleTiles={visible} queued={} mesh={} \
                 building={building} builds={} failures={}",
                yes(s.streamed_blanket_prototype),
                yes(b.active),
                b.queue.len(),
                blanket::MESH,
                b.completed,
                b.failed
            ),
            format!("localVertices={} localMaskUploads={}", l.res * l.res, x.uploads),
            format!(
                "snowpack=vanillaLocation:{}m wilderness:{}m phase:{} progress:{}h renderedWilderness:{}m",
                to_fixed(sp.settlement_depth, 2),
                to_fixed(sp.wilderness_depth, 2),
                if sp.phase_was_snowing { "snow" } else { "clear" },
                to_fixed(sp.phase_progress_seconds / 3600.0, 2),
                to_fixed(self.rendered_depth(), 2)
            ),
            format!(
                "context=vanillaLocations:{} playerWeight:{} vanillaLocationDepth:{}m locationLoader:absent locations:{} \
                 playerCapWeight:{}",
                self.context.settlements.len(),
                to_fixed(settle_w, 2),
                to_fixed(self.rendered_settlement_depth(), 2),
                self.context.locations.len(),
                to_fixed(cap_w, 2)
            ),
            format!("lastStamp={last_stamp}"),
            format!("corpses active={}", self.corpses.active_count()),
            roads,
        ]
        .join("\n")
    }

    /// The far mask's pending track count, the local window's and the ring's (for a host's own checks).
    pub fn pending_counts(&self) -> (usize, usize) {
        (self.local.pending.len(), self.mid.pending.len())
    }
}

fn mid_copy_mesh(m: &mut MidRing, run: &mut (usize, usize, usize)) {
    let (k, a, len) = *run;
    if len == 0 {
        return;
    }
    let b = a + len;
    m.next_nrm[k * 3..(k + len) * 3].copy_from_slice(&m.nrm[a * 3..b * 3]);
    m.next_ctx_a[k * 4..(k + len) * 4].copy_from_slice(&m.ctx_a[a * 4..b * 4]);
    m.next_ctx_b[k * 4..(k + len) * 4].copy_from_slice(&m.ctx_b[a * 4..b * 4]);
    m.next_ctx_c[k * 4..(k + len) * 4].copy_from_slice(&m.ctx_c[a * 4..b * 4]);
    m.next_heights[k * 4..(k + len) * 4].copy_from_slice(&m.heights[a * 4..b * 4]);
    m.next_bnrm[k * 3..(k + len) * 3].copy_from_slice(&m.bnrm[a * 3..b * 3]);
    run.2 = 0;
}
fn mid_copy_static(m: &mut MidRing, run: &mut (usize, usize, usize)) {
    let (k, a, len) = *run;
    if len == 0 {
        return;
    }
    m.next_statics[k * 4..(k + len) * 4].copy_from_slice(&m.statics[a * 4..(a + len) * 4]);
    m.next_context[k * 4..(k + len) * 4].copy_from_slice(&m.context[a * 4..(a + len) * 4]);
    run.2 = 0;
}

fn static_res_of(s: &SnowSettings) -> usize {
    s.mask_resolution.min(s.mesh_resolution).min(MAX_STATIC_MASK)
}

fn new_local(s: &SnowSettings, lattice: [f64; 2]) -> LocalWindow {
    let (res, mres, sres) = (s.mesh_resolution, s.mask_resolution, static_res_of(s));
    let n = res * res;
    let mut statics = vec![0u8; sres * sres * 4];
    let mut normal = [0u8; 4];
    encode_static_snow(1.0, 1.0, &mut normal);
    for px in statics.chunks_exact_mut(4) {
        px.copy_from_slice(&normal);
    }
    LocalWindow {
        res,
        mres,
        sres,
        pos: vec![0.0; n * 3],
        nrm: vec![0.0; n * 3],
        uv: grid_uv(res, res as f64 - 1.0),
        next_pos: vec![0.0; n * 3],
        next_nrm: vec![0.0; n * 3],
        index: grid_indices(res),
        dynamic: full_snow_mask(mres),
        scroll: full_snow_mask(mres),
        statics,
        next_statics: vec![0; sres * sres * 4],
        context: vec![0; sres * sres * 4],
        next_context: vec![0; sres * sres * 4],
        center: [0.0; 2],
        dyn_center: [0.0; 2],
        stat_center: [0.0; 2],
        lattice,
        base_y: 0.0,
        has_center: false,
        mesh_ready: false,
        static_ready: false,
        height_rebuild: true,
        static_rebuild: true,
        resource_rebuild: false,
        requires_full_projection: true,
        has_deformation: false,
        recentering: false,
        full_rebuild: false,
        outrun: false,
        next_center: [0.0; 2],
        next_dyn: [0.0; 2],
        next_stat: [0.0; 2],
        mesh_delta: [0; 2],
        stat_delta: [0; 2],
        mesh_cursor: 0,
        stat_cursor: 0,
        next_retry: 0.0,
        last_stamp: [0.0; 2],
        has_last_stamp: false,
        pending: VecDeque::new(),
        visible: false,
    }
}

fn new_mid() -> MidRing {
    let n = mid::MESH * mid::MESH;
    let sn = mid::STATIC_RES * mid::STATIC_RES;
    MidRing {
        uv: grid_uv(mid::MESH, 256.0),
        index: grid_indices(mid::MESH),
        pos: vec![0.0; n * 3],
        nrm: vec![0.0; n * 3],
        next_pos: vec![0.0; n * 3],
        next_nrm: vec![0.0; n * 3],
        ctx_a: vec![0.0; n * 4],
        ctx_b: vec![0.0; n * 4],
        ctx_c: vec![0.0; n * 4],
        heights: vec![0.0; n * 4],
        bnrm: vec![0.0; n * 3],
        next_ctx_a: vec![0.0; n * 4],
        next_ctx_b: vec![0.0; n * 4],
        next_ctx_c: vec![0.0; n * 4],
        next_heights: vec![0.0; n * 4],
        next_bnrm: vec![0.0; n * 3],
        mesh_tile: vec![0; n],
        next_mesh_tile: vec![0; n],
        stat_tile: vec![0; sn],
        next_stat_tile: vec![0; sn],
        tiles: Vec::new(),
        build_tiles: Vec::new(),
        source: None,
        reuse: None,
        statics: vec![0; sn * 4],
        next_statics: vec![0; sn * 4],
        context: vec![0; sn * 4],
        next_context: vec![0; sn * 4],
        history: full_snow_mask(mid::HISTORY),
        scroll: full_snow_mask(mid::HISTORY),
        context0: SnowContext::default(),
        center: [0.0; 2],
        build_center: [0.0; 2],
        lattice: [0.0; 2],
        local_center: [0.0; 2],
        base_y: 0.0,
        active: false,
        ready: false,
        building: false,
        rebuild_pending: false,
        has_deformation: false,
        visible: false,
        last_history_changed: 0,
        mesh_cursor: 0,
        static_cursor: 0,
        next_retry: 0.0,
        history_dirty: false,
        pending: VecDeque::new(),
        completed: 0,
        cancelled: 0,
        blankets: Vec::new(),
    }
}

fn new_blanket() -> Blanket {
    Blanket {
        uv: grid_uv(blanket::MESH, 64.0),
        index: grid_indices(blanket::MESH),
        overlays: Vec::new(),
        live: Vec::new(),
        queue: VecDeque::new(),
        building: None,
        active: false,
        context_revision: 0,
        last_pixel: None,
        completed: 0,
        failed: 0,
        inner_radius: 0.0,
        handoff: [0.0; 2],
        context0: SnowContext::default(),
        next_prune: 0.0,
    }
}

fn new_far() -> FarMask {
    FarMask {
        pixels: full_snow_mask(far::RES),
        scroll: full_snow_mask(far::RES),
        center: [0.0; 2],
        lattice: [0.0; 2],
        ready: false,
        rebuilds: 0,
        last_changed: 0,
        deformed: false,
    }
}

/// SnowDepthRules.Resolve over a context's four bytes, for the status line and the tests.
pub fn resolve_context_bytes(bytes: [u8; 4], wild: f64, settle: f64, cap: f64, s: &SnowSettings) -> f64 {
    resolve_snow_depth(&context_of(bytes[0], bytes[1], bytes[2], bytes[3]), wild, settle, cap, s)
}
