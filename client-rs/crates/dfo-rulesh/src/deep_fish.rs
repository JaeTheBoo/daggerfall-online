//! src/scenes/deepWater/deepWatersFish.js `createDeepWatersFish` and the pulse and spawners it runs,
//! src/scenes/deepWater/deepWatersEncounters.js (`createFishSpawner`, `createEnemySpawner`, `createEncounterPulse`,
//! `trySpawnTreasureGuards`, `clampMaxLiveFish`): the deep's fish and foes over the streamed pixels.
//!
//! The pulse, every frame: a dozen queued destroys; five of the fish's queued spawns and one of the foes'; then, a
//! tenth of a second apart, the tick - no heavy work, everything cleared; out of the outdoor water context, or a lane
//! switched off, for two seconds, that lane cleared; else the loaded pixels within 300 m (the nearest edge) kept, the
//! rest released to the destroy queue, and the water pixels within 200 m each given their attempts, the nearest first.
//! A fish is a loot container holding its species' item; it swims by [`crate::fish_swim`] and is gone once its item is
//! taken.
//!
//! Left to the drawing host: the fish's pictures (`createFishPictures`, dfo-hosts `sea::deep_decor`), the draw groups
//! (`drawGroups`), the click boxes (`lootTargets`, dfo-hosts `sea::deep`) and the loot window's hooks (`lootHooks`).
//! One roll stream serves the spawns and the fish (the JS hands the frame's and the deps' roll; Unity has one).
//!
//! CLIENT-DECIDES: src/scenes/deepWater/deepWatersEncounters.js:190 `tickPopulate` (which species, where, how many: the
//! species is the item the player takes) and :532 `trySpawnTreasureGuards` (a wreck's guards). Server: stand the fish
//! and the foes per player, or check a taken fish's template against the pixel's climate and depth.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use dfo_motor::jsmath::{cos, fround as f32, max, min, sin};
use dfo_worldrules::fish::{
    fish_billboard_size, pick_schoolmate_position, pick_species, range_float, range_int, resolve_fish_position,
    scaled_attempts_per_pixel, school_radius, Species, WaterColumns, MAX_LIVE_FISH_LIMIT,
    MAX_PENDING_FISH_SPAWNS_PER_FRAME,
};
use dfo_worldrules::underwater::enemies::{
    is_outside_immediate_view, pick_enemy_for_depth, pick_enemy_position, pick_ring_distance, pick_treasure_guard_type,
    resolve_spawn_column, roll_treasure_guard_count, scaled_enemy_attempts_per_pixel, View,
    MAX_PENDING_ENEMY_SPAWNS_PER_FRAME, SPAWN_VIEWPORT_MARGIN, TREASURE_GUARD_BOSS_CHANCE, TREASURE_GUARD_DISTANCE,
    TREASURE_GUARD_TEAM,
};

use crate::fish_swim::{Fish, FishFrame, FishInit, FishWorld, School, SchoolRef};
use crate::transients::{Tracker, Transients};

type V3 = [f64; 3];
/// A roll: `Random.value`.
pub type Roll<'a> = &'a mut dyn FnMut() -> f64;

pub const TICK_INTERVAL: f64 = 0.1;
pub const POPULATE_RADIUS: f64 = 200.0;
pub const DESPAWN_RADIUS: f64 = 300.0;
pub const MAX_PENDING_DESTROYS_PER_FRAME: usize = 12;
pub const FISH_ATTEMPTS_PER_PIXEL_PER_TICK: f64 = 2.0;
pub const ENEMY_ATTEMPTS_PER_PIXEL_PER_TICK: f64 = 4.0;
pub const DISABLE_CLEAR_GRACE_SECONDS: f64 = 2.0;
/// src/world/deepWater/deepWaterFloor.js `TILE_WORLD_SIZE`: a pixel's side.
pub const TILE_WORLD_SIZE: f64 = 819.2;
/// The key prefix a fish's activation target carries.
pub const FISH_KEY_PREFIX: &str = "dwFish:";
/// The mod's cut-out for a fish.
pub const FISH_CUTOFF: f64 = 0.1;

/// AddFishClickCollider's depth: at least 0.35 m, else a quarter of the width.
pub fn fish_box_depth(w: f64) -> f64 {
    max(0.35, w * 0.25)
}

/// MaxLiveFish, clamped as ApplySettings clamps it (`v | 0`, 0 .. 1080).
pub fn clamp_max_live_fish(v: f64) -> f64 {
    min(MAX_LIVE_FISH_LIMIT, max(0.0, f64::from(dfo_js::to_int32(v))))
}

/// NearestEdgeDistanceSq: the squared flat distance from a point to a pixel's square (0 inside it).
pub fn nearest_edge_distance_sq(p: V3, origin_x: f64, origin_z: f64, size: f64) -> f64 {
    let dx = max(max(origin_x - p[0], 0.0), p[0] - (origin_x + size));
    let dz = max(max(origin_z - p[2], 0.0), p[2] - (origin_z + size));
    dx * dx + dz * dz
}

/// PassiveFishFrequency (scaled), MaxLiveFish, WaterDepth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishSettings {
    pub frequency: f64,
    pub max_live: f64,
    pub water_depth: f64,
}

/// SpawnUnderwaterEnemies, EnemyFrequency (scaled), MaxLiveEnemies, WaterDepth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnemySettings {
    pub on: bool,
    pub frequency: f64,
    pub max_live: f64,
    pub water_depth: f64,
}

/// The water columns a spawn reads, and the terrain a column stands on (the column's `entry`).
pub trait DeepWorld: FishWorld {
    type Entry: Clone + PartialEq;
    /// The terrain of the column at (x, z) (the last column asked there).
    fn column_entry(&self, x: f64, z: f64) -> Option<Self::Entry>;
}

/// What the fish and the foes ask of the host. `Foe` is a foe's handle.
pub trait DeepHost<E>: Transients<Self::Foe> {
    type Foe: Clone + PartialEq;
    fn fish_settings(&mut self) -> FishSettings;
    fn enemy_settings(&mut self) -> EnemySettings;
    fn can_run_heavy(&mut self) -> bool;
    fn exterior_water_context(&mut self) -> bool;
    fn player_position(&mut self) -> Option<V3>;
    /// DeepWaterTerrainLookup.GetLoadedTerrains.
    fn loaded_pixels(&mut self) -> Vec<E>;
    /// IsWaterPixel: ocean-connected with a distance field.
    fn is_water_pixel(&mut self, e: &E) -> bool;
    fn pixel_origin(&mut self, e: &E) -> V3;
    /// DeepWaterWorld.TileKey.
    fn key_of(&mut self, e: &E) -> String;
    /// DeepWaterTileData.BiomeClimateIndex of a column's terrain (None: the column has none).
    fn climate_index_of(&mut self, e: Option<&E>) -> Option<f64>;
    /// LoadFishTexture's answer: the species' picture is in.
    fn picture_loaded(&mut self, s: &'static Species) -> bool;
    /// The catalog's spawnable species (a weight and a picture), in order.
    fn spawnable(&mut self) -> Vec<&'static Species>;
    /// TryCreateFishItem: whether the item was made.
    fn make_item(&mut self, s: &'static Species) -> bool;
    /// PassiveFishResources.UpdateInventoryState.
    fn update_inventory_state(&mut self);
    /// The foes' lane: present at all, can populate (the switch on and a frequency), and its attempts a pixel a tick
    /// (none while another player stands the deep).
    fn has_enemies(&mut self) -> bool;
    fn enemy_attempts(&mut self) -> f64;
    /// SpawnEnemy: the foe's handle, or None when it never stands. A foe that fails later is
    /// [`DeepFish::enemy_failed`].
    fn spawn_enemy(&mut self, pos: V3, kind: f64) -> Option<Self::Foe>;
    /// UnderwaterEncounterPulse.QueueDestroy's SetActive(false).
    fn hide_foe(&mut self, f: &Self::Foe);
    /// A fish caught (its item taken into the pack): the questlines' act.
    fn fish_caught(&mut self);
}

/// A spawner's group: one a pixel.
#[derive(Debug, Clone)]
struct Group<O> {
    id: u64,
    key: String,
    objects: Tracker<O>,
    attempts_remaining: f64,
    live_or_pending: f64,
    active: bool,
}

/// A spawn queued, stood when its turn comes.
struct PendingFish {
    group: u64,
    pos: V3,
    species: &'static Species,
    school: Option<SchoolRef>,
}

struct PendingFoe {
    group: u64,
    pos: V3,
    kind: f64,
}

/// A queued destroy: a fish, or a foe.
#[derive(Debug, Clone, PartialEq)]
enum Doomed<F> {
    Fish(u64),
    Foe(F),
}

/// A fish in the world: its swim, its species, its billboard's size (w, h), whether pumped and drawn.
pub struct LiveFish {
    pub id: u64,
    pub key: String,
    pub fish: Fish,
    pub species: &'static Species,
    pub size: (f64, f64),
    pub active: bool,
    pub gone: bool,
}

/// The fish, the foes and their pulse.
pub struct DeepFish<F> {
    pub fishes: Vec<LiveFish>,
    next_fish_id: u64,
    next_group_id: u64,
    fish_groups: Vec<Group<u64>>,
    fish_pending: Vec<PendingFish>,
    fish_live: f64,
    foe_groups: Vec<Group<F>>,
    foe_pending: Vec<PendingFoe>,
    foe_live: f64,
    /// The foes stood whose count is still theirs to give back (`giveBack`): the foe and its group's id.
    // shortcut: an entry stays until the foe fails or the deep resets; trim on the foe's death if it ever matters.
    foe_counted: Vec<(F, u64)>,
    next_tick_time: f64,
    disabled_since: [f64; 2],
    keep_keys: HashSet<String>,
    pending_destroys: Vec<Doomed<F>>,
}

impl<F> Default for DeepFish<F> {
    fn default() -> Self {
        Self {
            fishes: Vec::new(),
            next_fish_id: 0,
            next_group_id: 0,
            fish_groups: Vec::new(),
            fish_pending: Vec::new(),
            fish_live: 0.0,
            foe_groups: Vec::new(),
            foe_pending: Vec::new(),
            foe_live: 0.0,
            foe_counted: Vec::new(),
            next_tick_time: 0.0,
            disabled_since: [-1.0, -1.0],
            keep_keys: HashSet::new(),
            pending_destroys: Vec::new(),
        }
    }
}

fn fish_live(list: &[LiveFish], id: u64) -> Option<&LiveFish> {
    list.iter().find(|o| o.id == id)
}

/// `remove(o)`: a fish caught when its item was taken; gone from the list.
fn remove_fish<E, H: DeepHost<E>>(list: &mut Vec<LiveFish>, h: &mut H, id: u64) {
    if let Some(i) = list.iter().position(|o| o.id == id) {
        let o = &mut list[i];
        if !o.gone && o.fish.loot_items == Some(0) {
            h.fish_caught();
        }
        o.gone = true;
        list.remove(i);
    }
}

/// A fish's Unity `== null`: removed, gone, or its swim destroyed.
fn fish_destroyed(list: &[LiveFish], id: u64) -> bool {
    fish_live(list, id).is_none_or(|o| o.gone || o.fish.destroyed)
}

/// The fish trackers' world: the list, and the host for the caught act.
struct FishWorldOf<'a, E, H: DeepHost<E>> {
    list: &'a mut Vec<LiveFish>,
    host: &'a mut H,
    _e: std::marker::PhantomData<E>,
}

impl<E, H: DeepHost<E>> Transients<u64> for FishWorldOf<'_, E, H> {
    fn destroyed(&self, o: &u64) -> bool {
        fish_destroyed(self.list, *o)
    }
    fn position(&self, o: &u64) -> V3 {
        fish_live(self.list, *o).map_or([0.0; 3], |f| f.fish.position)
    }
    fn destroy(&mut self, o: &u64) {
        remove_fish(self.list, self.host, *o);
    }
}

impl<F: Clone + PartialEq> DeepFish<F> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn count(&self) -> usize {
        self.fishes.len()
    }

    /// The fish spawner's live count (the queued counted).
    pub fn fish_live_count(&self) -> f64 {
        self.fish_live
    }

    pub fn fish_pending_count(&self) -> usize {
        self.fish_pending.len()
    }

    pub fn foe_live_count(&self) -> f64 {
        self.foe_live
    }

    pub fn foe_pending_count(&self) -> usize {
        self.foe_pending.len()
    }

    pub fn pending_destroy_count(&self) -> usize {
        self.pending_destroys.len()
    }

    /// The fish a key names, while it swims with its item.
    pub fn fish_for(&self, key: &str) -> Option<&LiveFish> {
        self.fishes.iter().find(|o| o.key == key && !o.gone && o.active && o.fish.loot_items.is_some_and(|n| n > 0))
    }

    /// The loot window took a fish's item(s): `left` remain.
    pub fn set_loot_items(&mut self, key: &str, left: usize) {
        if let Some(o) = self.fishes.iter_mut().find(|o| o.key == key) {
            o.fish.loot_items = Some(left);
        }
    }

    /// A recentre moved the world by `offset`: the fish and their schools with it.
    pub fn offset_all(&mut self, offset: V3) {
        let mut schools: Vec<SchoolRef> = Vec::new();
        for o in &mut self.fishes {
            o.fish.shift(offset);
            if let Some(s) = &o.fish.school {
                if !schools.iter().any(|k| Rc::ptr_eq(k, s)) {
                    schools.push(s.clone());
                }
            }
        }
        for s in schools {
            let mut s = s.borrow_mut();
            for (c, o) in s.center.iter_mut().zip(offset) {
                *c += o;
            }
        }
    }

    // ── the fish spawner (UnderwaterPassiveFishSpawner's host half) ──

    fn fish_clear_all<E, H: DeepHost<E>>(&mut self, h: &mut H) {
        let groups = std::mem::take(&mut self.fish_groups);
        for mut g in groups {
            g.active = false;
            let mut w = FishWorldOf { list: &mut self.fishes, host: h, _e: std::marker::PhantomData };
            g.objects.clear(&mut w);
        }
        self.fish_pending.clear();
        self.fish_live = 0.0;
    }

    fn fish_group_active(&self, id: u64) -> bool {
        self.fish_groups.iter().any(|g| g.id == id && g.active)
    }

    /// SpawnFish: queued - counted live now, stood when its turn comes.
    fn fish_reserve(&mut self, group: u64, pos: V3, species: &'static Species, school: Option<SchoolRef>) -> bool {
        let Some(g) = self.fish_groups.iter_mut().find(|g| g.id == group && g.active) else { return false };
        self.fish_pending.push(PendingFish { group, pos, species, school });
        g.live_or_pending += 1.0;
        self.fish_live += 1.0;
        true
    }

    /// SpawnPassiveFish: the picture loaded and the item made, or nothing.
    fn make_fish<E, H: DeepHost<E>>(&mut self, h: &mut H, p: PendingFish, time: f64, roll: Roll) -> Option<u64> {
        let s = p.species;
        if !h.picture_loaded(s) {
            return None;
        }
        if !h.make_item(s) {
            return None;
        }
        let height = s.billboard_height * range_float(s.min_height_multiplier, s.max_height_multiplier, roll);
        let size = fish_billboard_size(s, height);
        let init = FishInit {
            position: p.pos,
            cruise_multiplier: s.cruise_speed_multiplier,
            flee_multiplier: s.flee_speed_multiplier,
            dart_hold_min: s.flee_dart_hold_min,
            dart_hold_max: s.flee_dart_hold_max,
        };
        let fish = Fish::new(init, Some(1), p.school, time, roll);
        self.next_fish_id += 1;
        let id = self.next_fish_id;
        self.fishes.push(LiveFish {
            id,
            key: format!("{FISH_KEY_PREFIX}{id}"),
            fish,
            species: s,
            size,
            active: true,
            gone: false,
        });
        Some(id)
    }

    /// PumpPendingSpawns: five a frame; a spawn whose group left is dropped, one that fails un-counted.
    fn fish_pump_pending<E, H: DeepHost<E>>(&mut self, h: &mut H, time: f64, roll: Roll) {
        let mut n = MAX_PENDING_FISH_SPAWNS_PER_FRAME as usize;
        while n > 0 && !self.fish_pending.is_empty() {
            n -= 1;
            let r = self.fish_pending.remove(0);
            let group = r.group;
            if !self.fish_group_active(group) {
                continue;
            }
            match self.make_fish(h, r, time, roll) {
                Some(id) => {
                    if let Some(g) = self.fish_groups.iter_mut().find(|g| g.id == group) {
                        g.objects.add(Some(id));
                    }
                }
                None => {
                    if let Some(g) = self.fish_groups.iter_mut().find(|g| g.id == group) {
                        g.live_or_pending = max(0.0, g.live_or_pending - 1.0);
                    }
                    self.fish_live = max(0.0, self.fish_live - 1.0);
                }
            }
        }
    }

    /// TickPopulate (the fish): the pixel's attempts, while the tick's budget lasts.
    #[allow(clippy::too_many_arguments)]
    fn fish_tick_populate<E, H: DeepHost<E>, W: DeepWorld<Entry = E>>(
        &mut self,
        h: &mut H,
        w: &W,
        time: f64,
        entry: &E,
        key: &str,
        mut budget: f64,
        roll: Roll,
    ) {
        if budget <= 0.0 {
            return;
        }
        let gi = match self.fish_groups.iter().position(|g| g.key == key) {
            Some(i) => i,
            None => {
                let freq = h.fish_settings().frequency;
                self.next_group_id += 1;
                self.fish_groups.push(Group {
                    id: self.next_group_id,
                    key: key.to_string(),
                    objects: Tracker::new(),
                    attempts_remaining: scaled_attempts_per_pixel(freq),
                    live_or_pending: 0.0,
                    active: true,
                });
                self.fish_groups.len() - 1
            }
        };
        if self.fish_groups[gi].attempts_remaining <= 0.0 {
            return;
        }
        let gid = self.fish_groups[gi].id;
        let live_cap = h.fish_settings().max_live;
        let origin = h.pixel_origin(entry);
        let s = h.fish_settings();
        while budget > 0.0 && self.fish_groups[gi].attempts_remaining > 0.0 {
            if self.fish_live >= live_cap {
                self.fish_groups[gi].attempts_remaining = 0.0;
                break;
            }
            budget -= 1.0;
            self.fish_groups[gi].attempts_remaining -= 1.0;
            let x = origin[0] + roll() * TILE_WORLD_SIZE;
            let z = origin[2] + roll() * TILE_WORLD_SIZE;
            // ResolveSpeciesContext: the pixel's biome climate and the column's depth over the sea's WaterDepth
            let (climate, depth_fraction) = match w.column(x, z) {
                None => (0.0, 0.0),
                Some(col) => {
                    let depth = max(1.0, h.fish_settings().water_depth);
                    let c = h.climate_index_of(w.column_entry(x, z).as_ref()).unwrap_or(0.0);
                    (c, min(1.0, max(0.0, col.depth / depth)))
                }
            };
            let spawnable = h.spawnable();
            let Some(species) = pick_species(&spawnable, climate, depth_fraction, roll) else { continue };
            let Some((first, _)) = resolve_fish_position(w, x, z, species, s.water_depth, roll) else { continue };
            let size =
                min(range_int(species.min_school_size, species.max_school_size + 1.0, roll), live_cap - self.fish_live);
            if size <= 0.0 {
                self.fish_groups[gi].attempts_remaining = 0.0;
                break;
            }
            self.spawn_school(w, time, first, species, size, live_cap, gid, roll);
        }
    }

    /// SpawnSchool: the first at the point; the rest on the ring, while the live count allows.
    #[allow(clippy::too_many_arguments)]
    fn spawn_school<W: WaterColumns>(
        &mut self,
        w: &W,
        time: f64,
        first: V3,
        species: &'static Species,
        size: f64,
        live_cap: f64,
        group: u64,
        roll: Roll,
    ) {
        let radius = school_radius(size);
        let school = (size > 1.0).then(|| {
            Rc::new(RefCell::new(School::new(
                first,
                radius,
                species.cruise_speed_multiplier,
                species.flee_speed_multiplier,
                time,
                roll,
            )))
        });
        let mut placed: Option<Vec<V3>> = (size > 1.0).then(Vec::new);
        if !self.fish_reserve(group, first, species, school.clone()) {
            return;
        }
        if let Some(p) = placed.as_mut() {
            p.push(first);
        }
        let mut i = 1.0;
        while i < size {
            i += 1.0;
            if self.fish_live >= live_cap {
                break;
            }
            let mate = pick_schoolmate_position(w, first, radius, placed.as_deref(), roll);
            if let Some((pos, _)) = mate {
                if self.fish_reserve(group, pos, species, school.clone()) {
                    if let Some(p) = placed.as_mut() {
                        p.push(pos);
                    }
                }
            }
        }
    }

    // ── the foes' spawner (UnderwaterEnemySpawner's host half) ──

    fn foe_clear_all<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H) {
        for mut g in std::mem::take(&mut self.foe_groups) {
            g.active = false;
            g.objects.clear(h);
        }
        self.foe_pending.clear();
        self.foe_live = 0.0;
    }

    /// dropPending: the reservations not yet stood, given back (the deep this player stood is another's now).
    pub fn drop_pending_foes(&mut self) {
        for r in std::mem::take(&mut self.foe_pending) {
            if let Some(g) = self.foe_groups.iter_mut().find(|g| g.id == r.group && g.active) {
                g.live_or_pending = max(0.0, g.live_or_pending - 1.0);
                self.foe_live = max(0.0, self.foe_live - 1.0);
            }
        }
    }

    /// The `giveBack` of a foe that never stood after all: its group's count given back once, and not after the
    /// group left.
    pub fn enemy_failed(&mut self, foe: &F) {
        let Some(i) = self.foe_counted.iter().position(|(f, _)| f == foe) else { return };
        let (_, gid) = self.foe_counted.remove(i);
        if let Some(g) = self.foe_groups.iter_mut().find(|g| g.id == gid && g.active) {
            g.live_or_pending = max(0.0, g.live_or_pending - 1.0);
            self.foe_live = max(0.0, self.foe_live - 1.0);
        }
    }

    /// PumpPendingSpawns (the foes): one a frame.
    fn foe_pump_pending<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H) {
        let mut n = MAX_PENDING_ENEMY_SPAWNS_PER_FRAME as usize;
        while n > 0 && !self.foe_pending.is_empty() {
            n -= 1;
            let r = self.foe_pending.remove(0);
            if !self.foe_groups.iter().any(|g| g.id == r.group && g.active) {
                continue;
            }
            match h.spawn_enemy(r.pos, r.kind) {
                Some(foe) => {
                    self.foe_counted.push((foe.clone(), r.group));
                    if let Some(g) = self.foe_groups.iter_mut().find(|g| g.id == r.group) {
                        g.objects.add(Some(foe));
                    }
                }
                None => {
                    if let Some(g) = self.foe_groups.iter_mut().find(|g| g.id == r.group) {
                        g.live_or_pending = max(0.0, g.live_or_pending - 1.0);
                    }
                    self.foe_live = max(0.0, self.foe_live - 1.0);
                }
            }
        }
    }

    /// TickPopulate (the foes): a point on the pixel, its column, a foe for the column's depth, its place there.
    fn foe_tick_populate<E, H: DeepHost<E, Foe = F>, W: DeepWorld<Entry = E>>(
        &mut self,
        h: &mut H,
        w: &W,
        entry: &E,
        key: &str,
        mut budget: f64,
        roll: Roll,
    ) {
        if budget <= 0.0 {
            return;
        }
        let gi = match self.foe_groups.iter().position(|g| g.key == key) {
            Some(i) => i,
            None => {
                let freq = h.enemy_settings().frequency;
                self.next_group_id += 1;
                self.foe_groups.push(Group {
                    id: self.next_group_id,
                    key: key.to_string(),
                    objects: Tracker::new(),
                    attempts_remaining: scaled_enemy_attempts_per_pixel(freq),
                    live_or_pending: 0.0,
                    active: true,
                });
                self.foe_groups.len() - 1
            }
        };
        if self.foe_groups[gi].attempts_remaining <= 0.0 {
            return;
        }
        let s = h.enemy_settings();
        let origin = h.pixel_origin(entry);
        while budget > 0.0 && self.foe_groups[gi].attempts_remaining > 0.0 {
            if self.foe_live >= s.max_live {
                self.foe_groups[gi].attempts_remaining = 0.0;
                break;
            }
            budget -= 1.0;
            self.foe_groups[gi].attempts_remaining -= 1.0;
            let x = origin[0] + roll() * TILE_WORLD_SIZE;
            let z = origin[2] + roll() * TILE_WORLD_SIZE;
            let Some(c) = resolve_spawn_column(w, x, z, s.water_depth) else { continue };
            let kind = pick_enemy_for_depth(c.depth_fraction, roll).unwrap_or(f64::NAN);
            let pos = pick_enemy_position(x, z, c.floor_y, c.surface_y, kind, c.depth_fraction, roll);
            // ReserveEnemySpawn: the column always stands here (resolve_spawn_column found it)
            let g = &mut self.foe_groups[gi];
            self.foe_pending.push(PendingFoe { group: g.id, pos, kind });
            g.live_or_pending += 1.0;
            self.foe_live += 1.0;
        }
    }

    // ── the pulse (UnderwaterEncounterPulse) ──

    fn doomed_live<E, H: DeepHost<E, Foe = F>>(&self, h: &H, o: &Doomed<F>) -> bool {
        match o {
            Doomed::Fish(id) => !fish_destroyed(&self.fishes, *id),
            Doomed::Foe(f) => !h.destroyed(f),
        }
    }

    fn doom<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H, o: Doomed<F>) {
        match o {
            Doomed::Fish(id) => remove_fish(&mut self.fishes, h, id),
            Doomed::Foe(f) => h.destroy(&f),
        }
    }

    /// QueueDestroy: inactive now, gone when its turn comes; a destroyed one is not queued.
    fn queue_destroy<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H, o: Doomed<F>) {
        if !self.doomed_live(h, &o) {
            return;
        }
        match &o {
            Doomed::Fish(id) => {
                if let Some(f) = self.fishes.iter_mut().find(|f| f.id == *id) {
                    f.active = false;
                }
            }
            Doomed::Foe(f) => h.hide_foe(f),
        }
        self.pending_destroys.push(o);
    }

    /// PumpPendingDestroys: a dozen turns a frame; one destroyed meanwhile spends its turn.
    fn pump_pending_destroys<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H) {
        let mut n = MAX_PENDING_DESTROYS_PER_FRAME;
        while n > 0 && !self.pending_destroys.is_empty() {
            n -= 1;
            let o = self.pending_destroys.remove(0);
            if self.doomed_live(h, &o) {
                self.doom(h, o);
            }
        }
    }

    fn clear_everything<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H, enemies: bool) {
        while !self.pending_destroys.is_empty() {
            let o = self.pending_destroys.remove(0);
            if self.doomed_live(h, &o) {
                self.doom(h, o);
            }
        }
        self.fish_clear_all(h);
        if enemies {
            self.foe_clear_all(h);
        }
    }

    /// HandleDisable: off for two seconds running, the lane is cleared.
    fn handle_disable<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H, lane: usize, enabled: bool, time: f64) {
        if enabled {
            self.disabled_since[lane] = -1.0;
        } else if self.disabled_since[lane] < 0.0 {
            self.disabled_since[lane] = time;
        } else if time - self.disabled_since[lane] >= DISABLE_CLEAR_GRACE_SECONDS {
            if lane == 0 {
                self.fish_clear_all(h);
            } else {
                self.foe_clear_all(h);
            }
        }
    }

    /// The frame's work, in DeepWaters.Update's order: the encounter pulse, then the fish's swim.
    pub fn pump<E, H: DeepHost<E, Foe = F>, W: DeepWorld<Entry = E>>(
        &mut self,
        h: &mut H,
        w: &W,
        f: &FishFrame,
        roll: Roll,
    ) {
        self.pulse(h, w, f.time, roll);
        let mut i = self.fishes.len();
        while i > 0 {
            i -= 1;
            if i >= self.fishes.len() {
                continue;
            }
            let o = &mut self.fishes[i];
            if o.gone || !o.active {
                continue;
            }
            if !o.fish.managed_update(w, f, roll) {
                let id = o.id;
                remove_fish(&mut self.fishes, h, id);
            }
        }
    }

    /// UnderwaterEncounterPulse.Pump.
    fn pulse<E, H: DeepHost<E, Foe = F>, W: DeepWorld<Entry = E>>(&mut self, h: &mut H, w: &W, time: f64, roll: Roll) {
        let enemies = h.has_enemies();
        self.pump_pending_destroys(h);
        self.fish_pump_pending(h, time, roll);
        if enemies {
            self.foe_pump_pending(h);
        }
        if time < self.next_tick_time {
            return;
        }
        self.next_tick_time = time + TICK_INTERVAL;
        if !h.can_run_heavy() {
            self.clear_everything(h, enemies);
            return;
        }
        h.update_inventory_state();
        let context = h.exterior_water_context();
        let fish_on = context && h.fish_settings().frequency > 0.0 && !h.spawnable().is_empty();
        self.handle_disable(h, 0, fish_on, time);
        let foe_on = enemies && context && {
            let s = h.enemy_settings();
            s.on && s.frequency > 0.0
        };
        if enemies {
            self.handle_disable(h, 1, foe_on, time);
        }
        let pos = h.player_position();
        let Some(pos) = pos.filter(|_| fish_on || foe_on) else { return };
        // CollectPixels: kept within 300 m (the nearest edge), populated within 200 m if water, nearest first
        self.keep_keys.clear();
        let mut candidates: Vec<(E, String, f64)> = Vec::new();
        for e in h.loaded_pixels() {
            let o = h.pixel_origin(&e);
            let d = nearest_edge_distance_sq(pos, o[0], o[2], TILE_WORLD_SIZE);
            if d > DESPAWN_RADIUS * DESPAWN_RADIUS {
                continue;
            }
            let key = h.key_of(&e);
            self.keep_keys.insert(key.clone());
            if d <= POPULATE_RADIUS * POPULATE_RADIUS && h.is_water_pixel(&e) {
                candidates.push((e, key, d));
            }
        }
        candidates.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
        if fish_on {
            self.fish_tick_despawn(h);
        }
        if foe_on {
            self.foe_tick_despawn(h);
        }
        for (e, key, _) in &candidates {
            if fish_on {
                self.fish_tick_populate(h, w, time, e, key, FISH_ATTEMPTS_PER_PIXEL_PER_TICK, roll);
            }
            if foe_on {
                let n = h.enemy_attempts();
                self.foe_tick_populate(h, w, e, key, n, roll);
            }
        }
    }

    /// TickDespawn (the fish): a group whose pixel is not kept releases its fish to the destroy queue.
    fn fish_tick_despawn<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H) {
        let (keep, gone): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.fish_groups).into_iter().partition(|g| self.keep_keys.contains(&g.key));
        self.fish_groups = keep;
        for mut g in gone {
            g.active = false;
            self.fish_live = max(0.0, self.fish_live - g.live_or_pending);
            let mut out = Vec::new();
            g.objects.release(|o| out.push(o));
            for o in out {
                self.queue_destroy(h, Doomed::Fish(o));
            }
        }
    }

    fn foe_tick_despawn<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H) {
        let (keep, gone): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.foe_groups).into_iter().partition(|g| self.keep_keys.contains(&g.key));
        self.foe_groups = keep;
        for mut g in gone {
            g.active = false;
            self.foe_live = max(0.0, self.foe_live - g.live_or_pending);
            let mut out = Vec::new();
            g.objects.release(|o| out.push(o));
            for o in out {
                self.queue_destroy(h, Doomed::Foe(o));
            }
        }
    }

    /// OnTransientReset (UnderwaterEncounterPulse.ResetState, the spawners' ClearAll).
    pub fn reset<E, H: DeepHost<E, Foe = F>>(&mut self, h: &mut H) {
        self.next_tick_time = 0.0;
        self.disabled_since = [-1.0, -1.0];
        self.keep_keys.clear();
        let enemies = h.has_enemies();
        self.clear_everything(h, enemies);
    }
}

/// What the guards' stand asks of the host.
pub struct GuardAsk<'a> {
    pub centre: V3,
    pub on: bool,
    pub frequency: f64,
    pub water_depth: f64,
    pub can_run_heavy: bool,
    pub player_pos: Option<V3>,
    /// UnderwaterVisionDistance.
    pub vision: f64,
    pub view: Option<View<'a>>,
}

/// A guard spawned: its position, kind, team and the column entry it stands in; whether it stood.
pub type GuardSpawn<'a, E> = dyn FnMut(V3, f64, &str, Option<E>) -> bool + 'a;

/// TrySpawnRareEnemiesNearTreasureCluster: the guards, rare foes on the Undead's team - their count off the enemy
/// frequency, one a boss two times in a hundred - on a ring 8 to 30 m round the wreck, outside the player's immediate
/// view, 8 tries a guard and 15 more; none placed, one at the centre if it is out of view. `spawn_guard(pos, kind,
/// team, entry)` answers at once. How many stood.
pub fn try_spawn_treasure_guards<W: DeepWorld>(
    w: &W,
    a: &GuardAsk,
    roll: Roll,
    spawn_guard: &mut GuardSpawn<W::Entry>,
) -> f64 {
    let Some(player) = a.player_pos.filter(|_| a.on && a.can_run_heavy) else { return 0.0 };
    let boss = roll() < TREASURE_GUARD_BOSS_CHANCE;
    let mut count = roll_treasure_guard_count(a.frequency, roll);
    if boss {
        count = max(1.0, count);
    }
    if count <= 0.0 {
        return 0.0;
    }
    let (mut spawned, mut tries, mut boss_spawned) = (0.0, 0.0, false);
    let stand = |x: f64, z: f64, boss_spawned: bool, roll: Roll| {
        let c = resolve_spawn_column(w, x, z, a.water_depth)?;
        let entry = w.column_entry(x, z);
        let kind = pick_treasure_guard_type(boss, boss_spawned, roll).unwrap_or(f64::NAN);
        let pos = pick_enemy_position(x, z, c.floor_y, c.surface_y, kind, c.depth_fraction, roll);
        let outside = is_outside_immediate_view(pos, player, a.vision, SPAWN_VIEWPORT_MARGIN, a.view.as_ref());
        Some((pos, kind, entry, outside))
    };
    while spawned < count && tries < 8.0 * count + 15.0 {
        tries += 1.0;
        let angle = range_float(0.0, f32(std::f64::consts::PI * 2.0), roll);
        let d = pick_ring_distance(TREASURE_GUARD_DISTANCE[0], TREASURE_GUARD_DISTANCE[1], roll);
        let Some((pos, kind, entry, outside)) =
            stand(a.centre[0] + cos(angle) * d, a.centre[2] + sin(angle) * d, boss_spawned, roll)
        else {
            continue;
        };
        if !outside || !spawn_guard(pos, kind, TREASURE_GUARD_TEAM, entry) {
            continue;
        }
        if boss {
            boss_spawned = true;
        }
        spawned += 1.0;
    }
    if spawned == 0.0 {
        if let Some((pos, kind, entry, true)) = stand(a.centre[0], a.centre[2], boss_spawned, roll) {
            spawned = if spawn_guard(pos, kind, TREASURE_GUARD_TEAM, entry) { 1.0 } else { 0.0 };
        }
    }
    spawned
}
