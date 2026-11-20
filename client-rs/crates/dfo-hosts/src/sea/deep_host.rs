//! Deep Waters' host as the engine runs it (src/scenes/deepWater/deepWatersHost.js `createDeepWatersHost`): which
//! pixel goes to the builder next (the near promote at once, the rest deferred nearest-first, a refreshed tile ahead
//! of all), one build in flight, the settings' change re-promoting every standing pixel, and each build's result
//! stood on its pixel: the cap's patched tilemap (or the streamed one back), the floor's walls, the GPU half and the
//! floor's build version.
//!
//! The build itself (dfo-terrain `deepwaters` and `seafloor`) runs where the host puts it; the JS's worker trip
//! becomes `next_build` / `landed`. The swimmer's water column (swimmableSeafloorY, rawWaterColumn) is the motor's
//! law and stays with the rules thread.

use std::collections::{HashMap, HashSet};

use dfo_terrain::deepwaters::surface::SurfaceMesh;
use dfo_terrain::seafloor::FloorMesh;

use super::deep::{wall_collider_indices, SYNC_BUILD_CHEBYSHEV_RADIUS};

/// A pixel's key: its map pixel.
pub type Key = (i32, i32);

fn chebyshev(a: Key, b: Key) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// One build's answer (DeepWatersClient.buildPixel's), None for a dry pixel.
#[derive(Default)]
pub struct DeepBuild {
    pub ocean: bool,
    pub fallback: bool,
    pub biome_climate_index: i32,
    pub holes: Option<Vec<u8>>,
    pub floor: Option<FloorMesh>,
    pub surface: Option<SurfaceMesh>,
    /// The cap's patched tilemap, and whether the pixel's own ground is hidden (the pure ocean).
    pub cap_tilemap: Option<Vec<u8>>,
    pub cap_hide: bool,
}

/// What stands on a pixel.
pub struct Standing<G> {
    pub build: DeepBuild,
    /// DeepWaterFloorMesh.BuildVersion, 0 with no floor.
    pub floor_version: u32,
    /// The heightmap generation the floor was built from (LastBuiltHeightmapSamples).
    pub built_samples: u64,
    pub gpu: Option<G>,
    /// The walls' collider bucket, while they stand.
    pub walls: Option<String>,
}

/// What the host asks of the streaming world, the collider and the GPU.
pub trait DeepWorld {
    /// A built pixel (StreamingWorld's terrain entry).
    type Entry: Copy + Eq;
    /// The GPU half (dfo-render `DeepPixelGpu`).
    type Gpu;
    /// The pixel standing at `key` now.
    fn built(&self, key: Key) -> Option<Self::Entry>;
    /// The heightmap generation of the pixel now.
    fn samples(&self, e: Self::Entry) -> u64;
    /// The patched tilemap uploaded, or (None) the one the pixel streamed with.
    fn set_tilemap(&mut self, e: Self::Entry, tilemap: Option<&[u8]>);
    /// The walls' collider: `indices` over the floor's positions, filed under `bucket`.
    fn add_walls(&mut self, e: Self::Entry, bucket: &str, positions: &[f32], indices: &[u32]);
    fn remove_walls(&mut self, bucket: &str);
    fn create_gpu(&mut self, e: Self::Entry, b: &DeepBuild) -> Option<Self::Gpu>;
    fn update_floor(&mut self, g: &Self::Gpu, positions: &[f32]);
    fn destroy_gpu(&mut self, g: Self::Gpu);
}

/// A build the host sends out: its pixel, its entry, and whether its time counts as promote work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildJob<E> {
    pub key: Key,
    pub entry: E,
    pub timed: bool,
}

/// createDeepWatersHost's bookkeeping.
pub struct DeepHost<W: DeepWorld> {
    ready: bool,
    disposed: bool,
    deferred: HashMap<Key, W::Entry>,
    urgent: HashSet<Key>,
    in_flight: Option<Key>,
    promote_deferred: HashSet<Key>,
    floor_build_version: u32,
    promote_ms: f64,
    patched: HashSet<Key>,
    standing: HashMap<Key, Standing<W::Gpu>>,
    walls: HashSet<String>,
}

impl<W: DeepWorld> Default for DeepHost<W> {
    fn default() -> Self {
        DeepHost {
            ready: false,
            disposed: false,
            deferred: HashMap::new(),
            urgent: HashSet::new(),
            in_flight: None,
            promote_deferred: HashSet::new(),
            floor_build_version: 0,
            promote_ms: 0.0,
            patched: HashSet::new(),
            standing: HashMap::new(),
            walls: HashSet::new(),
        }
    }
}

impl<W: DeepWorld> DeepHost<W> {
    /// The bake landed: every standing pixel deferred (RefreshLoadedTiles).
    pub fn bake_ready(&mut self, built: impl IntoIterator<Item = (Key, W::Entry)>) {
        if self.disposed {
            return;
        }
        self.ready = true;
        self.refresh_all(built);
    }

    pub fn ready(&self) -> bool {
        self.ready
    }

    pub fn pending_count(&self) -> usize {
        self.deferred.len() + usize::from(self.in_flight.is_some())
    }

    fn refresh_all(&mut self, built: impl IntoIterator<Item = (Key, W::Entry)>) {
        self.deferred.extend(built);
    }

    /// HandlePromote's synchronous arm: a pixel within one of the player's is built now (true), the world awaiting
    /// it before it publishes; never while the bake is not in.
    pub fn promote_near(&self, key: Key, here: Key) -> bool {
        !self.disposed && self.ready && chebyshev(key, here) <= SYNC_BUILD_CHEBYSHEV_RADIUS
    }

    /// The world published a pixel: stand the near build it awaited, or defer it.
    pub fn published(&mut self, w: &mut W, key: Key, e: W::Entry, build: Option<Option<DeepBuild>>) {
        if self.disposed {
            return;
        }
        match build {
            Some(b) => self.apply(w, key, e, b, None),
            None if self.ready => {
                self.deferred.insert(key, e);
                self.promote_deferred.insert(key);
            }
            None => {}
        }
    }

    /// destroyPixel: the pixel's Deep Waters leave with it.
    pub fn destroyed(&mut self, w: &mut W, key: Key) {
        self.deferred.remove(&key);
        self.urgent.remove(&key);
        self.release(w, key);
        self.patched.remove(&key);
    }

    /// LoadSettings: a change to the mod's settings re-promotes every standing pixel while heavy work may run.
    pub fn settings_changed(&mut self, heavy: bool, built: impl IntoIterator<Item = (Key, W::Entry)>) {
        if self.ready && heavy && !self.disposed {
            self.refresh_all(built);
        }
    }

    /// The next deferred build to send out: a refreshed tile first, else the nearest to `here`; one at a time. A
    /// deferred pixel no longer standing is dropped.
    pub fn next_build(&mut self, w: &W, here: Key) -> Option<BuildJob<W::Entry>> {
        if self.disposed || !self.ready || self.in_flight.is_some() || self.deferred.is_empty() {
            return None;
        }
        let mut best: Option<(i32, Key)> = None;
        let mut gone = Vec::new();
        for (k, e) in &self.deferred {
            if w.built(*k) != Some(*e) {
                gone.push(*k);
                continue;
            }
            let d = if self.urgent.contains(k) { -1 } else { chebyshev(*k, here) };
            // ties go to the lower key: the JS's map order is insertion order, which this keeps no record of
            if best.is_none_or(|(bd, bk)| d < bd || (d == bd && *k < bk)) {
                best = Some((d, *k));
            }
        }
        for k in gone {
            self.deferred.remove(&k);
            self.urgent.remove(&k);
        }
        let (_, key) = best?;
        let entry = self.deferred.remove(&key)?;
        self.urgent.remove(&key);
        self.in_flight = Some(key);
        Some(BuildJob { key, entry, timed: self.promote_deferred.remove(&key) })
    }

    /// A build came back (None: it failed). Stood when its pixel still stands; `ms` its standing's time, counted as
    /// promote work for a timed job.
    pub fn landed(&mut self, w: &mut W, job: BuildJob<W::Entry>, build: Option<Option<DeepBuild>>, ms: f64) {
        if self.in_flight == Some(job.key) {
            self.in_flight = None;
        }
        let Some(b) = build else { return };
        if !self.disposed && w.built(job.key) == Some(job.entry) {
            self.apply(w, job.key, job.entry, b, job.timed.then_some(ms));
        }
    }

    /// The promote work since the last flush (DeepWaterPromoteTiming.CurrentTotalMs), and its flush.
    pub fn promote_ms(&self) -> f64 {
        self.promote_ms
    }
    pub fn flush_promote_timing(&mut self) {
        self.promote_ms = 0.0;
    }

    fn release(&mut self, w: &mut W, key: Key) {
        let Some(s) = self.standing.remove(&key) else { return };
        if let Some(g) = s.gpu {
            w.destroy_gpu(g);
        }
        if let Some(b) = s.walls {
            w.remove_walls(&b);
            self.walls.remove(&b);
        }
    }

    fn stand_walls(&mut self, w: &mut W, key: Key, e: W::Entry) {
        let Some(s) = self.standing.get_mut(&key) else { return };
        if let Some(b) = s.walls.take() {
            w.remove_walls(&b);
            self.walls.remove(&b);
        }
        let Some(floor) = &s.build.floor else { return };
        if let Some(wall) = wall_collider_indices(&floor.indices, floor.floor_grid_index_count) {
            let bucket = format!("{},{}:deepwaters", key.0, key.1);
            w.add_walls(e, &bucket, &floor.positions, &wall);
            self.walls.insert(bucket.clone());
            s.walls = Some(bucket);
        }
    }

    fn apply(&mut self, w: &mut W, key: Key, e: W::Entry, build: Option<DeepBuild>, timed: Option<f64>) {
        self.release(w, key);
        // the cap: the patched TileMap, or the one the pixel streamed (DeepWaterTerrainCapRenderer.Restore)
        match build.as_ref().and_then(|b| b.cap_tilemap.as_deref()) {
            Some(t) => {
                w.set_tilemap(e, Some(t));
                self.patched.insert(key);
            }
            None => {
                if self.patched.remove(&key) {
                    w.set_tilemap(e, None);
                }
            }
        }
        if let Some(ms) = timed {
            self.promote_ms += ms;
        }
        let Some(b) = build.filter(|b| b.floor.is_some() || b.surface.is_some() || b.ocean) else { return };
        let floor_version = if b.floor.is_some() {
            self.floor_build_version += 1;
            self.floor_build_version
        } else {
            0
        };
        let gpu = if b.floor.is_some() || b.surface.is_some() { w.create_gpu(e, &b) } else { None };
        self.standing.insert(key, Standing { build: b, floor_version, built_samples: w.samples(e), gpu, walls: None });
        self.stand_walls(w, key, e);
    }

    /// The pixel's standing Deep Waters.
    pub fn standing(&self, key: Key) -> Option<&Standing<W::Gpu>> {
        self.standing.get(&key)
    }

    /// floorOf: the built floor's version and biome climate for the decorations (dfo-hosts `deep_decor`).
    pub fn floor_of(&self, key: Key) -> Option<(&FloorMesh, u32, i32)> {
        let s = self.standing.get(&key)?;
        Some((s.build.floor.as_ref()?, s.floor_version, s.build.biome_climate_index))
    }

    /// IsSeafloorCurrent: a floor built, for this pixel, from the heightmap it stands on now.
    pub fn is_seafloor_current(&self, w: &W, key: Key, e: W::Entry) -> bool {
        self.standing.get(&key).is_some_and(|s| {
            s.build.floor.as_ref().is_some_and(|f| !f.heights.vertex_local_y.is_empty())
                && w.built(key) == Some(e)
                && s.built_samples == w.samples(e)
        })
    }

    /// GetSeafloorBuildVersion: -1 with no floor.
    pub fn seafloor_build_version(&self, key: Key) -> i64 {
        self.floor_of(key).map_or(-1, |(_, v, _)| i64::from(v))
    }

    /// CommitSeafloorChanges: the mesh's new vertices taken, its height grid read back off them, the walls stood
    /// again, the drawn floor uploaded again. False with no floor or a vertex count that differs.
    pub fn commit_seafloor_changes(&mut self, w: &mut W, key: Key, e: W::Entry, positions: &[f32]) -> bool {
        let Some(s) = self.standing.get_mut(&key) else { return false };
        let Some(f) = s.build.floor.as_mut() else { return false };
        if positions.len() != f.positions.len() {
            return false;
        }
        f.positions.copy_from_slice(positions);
        let grid = &mut f.heights.vertex_local_y;
        if positions.len() / 3 >= grid.len() {
            for (i, g) in grid.iter_mut().enumerate() {
                *g = positions[i * 3 + 1];
            }
        }
        if let Some(g) = &s.gpu {
            w.update_floor(g, positions);
        }
        self.stand_walls(w, key, e);
        true
    }

    /// RefreshLoadedTile: off while the terrain may not be mutated; a current floor stays unless forced; else the
    /// pixel goes to the front of the deferred queue.
    pub fn refresh_loaded_tile(&mut self, w: &W, key: Key, e: W::Entry, force: bool, can_mutate: bool) {
        if self.disposed || !self.ready || !can_mutate || (!force && self.is_seafloor_current(w, key, e)) {
            return;
        }
        self.deferred.insert(key, e);
        self.urgent.insert(key);
    }

    /// The pure-ocean hide: the pixel's ground is not drawn.
    pub fn hidden(&self, key: Key) -> bool {
        self.standing.get(&key).is_some_and(|s| s.build.cap_hide)
    }

    /// The floors' wall buckets (the probes that read the world as the mod's rays do skip them).
    pub fn wall_buckets(&self) -> &HashSet<String> {
        &self.walls
    }

    /// dispose: nothing more is sent, every standing pixel released.
    pub fn dispose(&mut self, w: &mut W) {
        self.disposed = true;
        self.deferred.clear();
        let keys: Vec<Key> = self.standing.keys().copied().collect();
        for k in keys {
            self.release(w, k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct World {
        built: HashMap<Key, u32>,
        tilemaps: Vec<(u32, bool)>,
        walls: Vec<String>,
        gpus: u32,
        freed: u32,
    }

    impl DeepWorld for World {
        type Entry = u32;
        type Gpu = u32;
        fn built(&self, key: Key) -> Option<u32> {
            self.built.get(&key).copied()
        }
        fn samples(&self, _: u32) -> u64 {
            1
        }
        fn set_tilemap(&mut self, e: u32, t: Option<&[u8]>) {
            self.tilemaps.push((e, t.is_some()));
        }
        fn add_walls(&mut self, _: u32, b: &str, _: &[f32], _: &[u32]) {
            self.walls.push(b.to_string());
        }
        fn remove_walls(&mut self, b: &str) {
            self.walls.retain(|w| w != b);
        }
        fn create_gpu(&mut self, _: u32, _: &DeepBuild) -> Option<u32> {
            self.gpus += 1;
            Some(self.gpus)
        }
        fn update_floor(&mut self, _: &u32, _: &[f32]) {}
        fn destroy_gpu(&mut self, _: u32) {
            self.freed += 1;
        }
    }

    fn floor() -> FloorMesh {
        FloorMesh {
            positions: vec![0.0; 12],
            indices: vec![0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2],
            floor_grid_index_count: 0,
            heights: dfo_terrain::seafloor::FloorHeights { vertex_local_y: vec![0.0; 4], floor_quad_water: vec![] },
            ..FloorMesh::default()
        }
    }

    #[test]
    fn deferred_builds_go_nearest_first_one_at_a_time_and_a_refresh_jumps_the_queue() {
        let mut w = World::default();
        for (i, k) in [(0, 0), (5, 5), (2, 1)].into_iter().enumerate() {
            w.built.insert(k, i as u32);
        }
        let mut h: DeepHost<World> = DeepHost::default();
        assert!(!h.promote_near((0, 0), (0, 0)), "not before the bake");
        h.bake_ready(w.built.clone());
        assert!(h.promote_near((1, 1), (0, 0)) && !h.promote_near((2, 0), (0, 0)));
        let job = h.next_build(&w, (0, 0)).unwrap();
        assert_eq!(job.key, (0, 0));
        assert!(h.next_build(&w, (0, 0)).is_none(), "one in flight");
        h.landed(&mut w, job, Some(None), 0.0);
        h.refresh_loaded_tile(&w, (5, 5), 1, true, true);
        assert_eq!(h.next_build(&w, (0, 0)).unwrap().key, (5, 5));
    }

    #[test]
    fn a_build_stands_its_cap_walls_and_floor_and_a_dry_one_gives_the_tilemap_back() {
        let mut w = World::default();
        w.built.insert((3, 4), 7);
        let mut h: DeepHost<World> = DeepHost::default();
        h.bake_ready([]);
        let b = DeepBuild { floor: Some(floor()), cap_tilemap: Some(vec![1]), ..DeepBuild::default() };
        h.published(&mut w, (3, 4), 7, Some(Some(b)));
        assert_eq!(h.seafloor_build_version((3, 4)), 1);
        assert_eq!(w.walls, vec!["3,4:deepwaters".to_string()]);
        assert!(h.is_seafloor_current(&w, (3, 4), 7));
        assert!(h.commit_seafloor_changes(
            &mut w,
            (3, 4),
            7,
            &[0.0, 2.0, 0.0, 0.0, 3.0, 0.0, 0.0, 4.0, 0.0, 0.0, 5.0, 0.0]
        ));
        assert_eq!(
            h.standing((3, 4)).unwrap().build.floor.as_ref().unwrap().heights.vertex_local_y,
            vec![2.0, 3.0, 4.0, 5.0]
        );
        h.published(&mut w, (3, 4), 7, Some(None));
        assert_eq!(w.tilemaps, vec![(7, true), (7, false)]);
        assert!(w.walls.is_empty() && w.freed == 1 && h.standing((3, 4)).is_none());
    }
}
