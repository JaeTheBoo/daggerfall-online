//! src/scenes/deepWater/deepWatersLoot.js `createUnderwaterLoot`: the sunken loot's pulse over the streamed world (the
//! host half of UnderwaterLootSpawner.cs). The laws it runs (the counts, the spots, the floor, the records, the item
//! kinds) are dfo-worldrules `underwater::loot` and `underwater::enemies` (src/world/underwater/underwaterLoot.js,
//! src/world/underwater/underwaterEnemies.js); what a pile, a batch of rubble and a guard ARE in the world is the
//! host's [`LootHost`].
//!
//! The pulse, every frame: heavy work allowed, a loot or a wreck rate above nothing, the player in the outdoor water
//! context, and water 8 m deep within 72 m (asked every two seconds). The first such frame runs a pulse at once; after
//! it the player must move 90 m (flat) from the last pulse's anchor, and a pulse waits 8 s after one that stood
//! something and 3 s after one that stood nothing.
//!
//! CLIENT-DECIDES: src/scenes/deepWater/deepWatersLoot.js:332 `tryRunLootPulse` (whether a wreck and how many stray
//! piles stand, where, which records and which item kinds they hold: the client's own Unity roll). Server: roll the
//! pulse per player and position and hand the piles' contents on open.

use dfo_motor::jsmath::{cos, max, sin};
use dfo_worldrules::underwater::enemies::{is_outside_immediate_view, pick_ring_distance, View};
use dfo_worldrules::underwater::loot as l;
use dfo_worldrules::underwater::loot::{ClusterRoll, SeafloorColumn, StrayRoll};

use crate::transients::{Tracker, Transients};

type V3 = [f64; 3];
/// A roll: `Random.value`, a number in 0..1, from the frame's unseeded Unity stream.
pub type Roll<'a> = &'a mut dyn FnMut() -> f64;

/// The loot settings (DeepWaters.ApplySettings): SeafloorLootRate and TreasureClusterRate (scaled), MaxLiveLootObjects,
/// MaxLiveTreasureClusters, TreasureCove, WaterDepth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LootSettings {
    pub rate: f64,
    pub max_live: f64,
    pub cluster_rate: f64,
    pub max_clusters: f64,
    pub cove: bool,
    pub water_depth: f64,
}

/// TryGetWaterColumn's answer at a loot spot: the depth, the sea's height, the rendered floor, and the terrain it
/// stands on (None: no terrain).
#[derive(Debug, Clone, PartialEq)]
pub struct LootColumn<E> {
    pub depth: f64,
    pub ocean_y: f64,
    pub rendered_seafloor_y: f64,
    pub entry: Option<E>,
}

/// One flat of rubble queued on its terrain: the archive, the record and the point off the terrain's origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RubblePlacement {
    pub archive: f64,
    pub record: f64,
    pub local: V3,
}

/// What the pulse asks of the world. `Obj` is a tracked object's handle: a pile, or a rubble batch's anchor.
pub trait LootHost: Transients<Self::Obj> {
    type Entry: Clone + PartialEq;
    type Obj;
    fn settings(&mut self) -> LootSettings;
    /// DeepWaterRuntime.CanRunHeavyRuntimeWork.
    fn can_run_heavy(&mut self) -> bool;
    /// DeepWaterWorld.IsPlayerInExteriorWaterContext.
    fn exterior_water_context(&mut self) -> bool;
    /// TryGetPlayerPosition (the capsule's centre).
    fn player_position(&mut self) -> Option<V3>;
    /// TryGetWaterColumn.
    fn column(&mut self, x: f64, z: f64) -> Option<LootColumn<Self::Entry>>;
    /// HasNearbyWaterColumn.
    fn has_nearby_column(&mut self, x: f64, z: f64, near: f64, far: f64, directions: f64, minimum_depth: f64) -> bool;
    /// IsPlayerInOrAboveDeepWater.
    fn in_or_above_deep_water(&mut self, minimum_depth: f64) -> bool;
    /// The camera: its forward and SpawnRevealDistance, or None.
    fn view(&mut self) -> Option<(V3, f64)>;
    /// The camera's WorldToViewportPoint.
    fn viewport(&self, p: V3) -> V3;
    /// PlayerObject.transform.forward (the heading's fallback).
    fn player_forward(&mut self) -> Option<V3>;
    /// UnderwaterVisionDistance.
    fn vision(&mut self) -> f64;
    /// The terrain's world origin.
    fn pixel_origin(&mut self, e: &Self::Entry) -> V3;
    /// SpawnLootContainer: the pile stood, its base at `pos`.
    fn spawn_container(&mut self, pos: V3, record: f64, entry: &Self::Entry) -> Option<Self::Obj>;
    /// FillRandomItem's ItemBuilder call for a kind, added at the pile's back (nothing when no item is made).
    fn fill_item(&mut self, pile: &Self::Obj, kind: &'static str);
    /// UnderwaterDecorationBatchFactory.Spawn: how many placements stood, and the batch's anchor to track.
    fn spawn_rubble(&mut self, entry: &Self::Entry, placements: &[RubblePlacement])
        -> Option<(f64, Option<Self::Obj>)>;
    /// UnderwaterEnemySpawner.TrySpawnRareEnemiesNearTreasureCluster.
    fn spawn_guards(&mut self, centre: V3) -> f64;
}

/// A spot the pulse may stand on: the point, its terrain, its cell's key.
struct Spot<E> {
    spot: V3,
    entry: E,
    key: String,
}

/// The spawner's state (UnderwaterLootSpawner's fields).
pub struct UnderwaterLoot<O> {
    pub tracked: Tracker<O>,
    recent_cells: Vec<String>,
    clusters: Vec<V3>,
    anchor: Option<V3>,
    next_allowed_pulse_time: f64,
    next_gate_time: f64,
    gate_cached: bool,
    gate_result: bool,
    time: f64,
}

impl<O> Default for UnderwaterLoot<O> {
    fn default() -> Self {
        Self {
            tracked: Tracker::new(),
            recent_cells: Vec::new(),
            clusters: Vec::new(),
            anchor: None,
            next_allowed_pulse_time: 0.0,
            next_gate_time: 0.0,
            gate_cached: false,
            gate_result: false,
            time: 0.0,
        }
    }
}

fn seafloor<E: Clone>(c: Option<LootColumn<E>>) -> Option<(f64, E)> {
    let c = c?;
    let s = SeafloorColumn {
        depth: c.depth,
        ocean_y: c.ocean_y,
        rendered_seafloor_y: c.rendered_seafloor_y,
        has_entry: c.entry.is_some(),
    };
    l::resolve_seafloor_at(Some(&s)).map(|y| (y, c.entry.unwrap()))
}

impl<O> UnderwaterLoot<O> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The live wrecks.
    pub fn cluster_count(&self) -> usize {
        self.clusters.len()
    }

    /// The remembered cells.
    pub fn cell_count(&self) -> usize {
        self.recent_cells.len()
    }

    /// The time the next pulse may run.
    pub fn next_pulse(&self) -> f64 {
        self.next_allowed_pulse_time
    }

    /// CanRunLootPulse: the player's position, or None.
    fn can_run_loot_pulse<H: LootHost<Obj = O>>(&mut self, h: &mut H) -> Option<V3> {
        if !h.can_run_heavy() {
            return None;
        }
        let s = h.settings();
        if s.rate <= 0.0 && s.cluster_rate <= 0.0 {
            return None;
        }
        if !h.exterior_water_context() {
            return None;
        }
        let pos = h.player_position()?;
        if self.gate_cached && self.time < self.next_gate_time {
            return self.gate_result.then_some(pos);
        }
        self.gate_result = h.has_nearby_column(
            pos[0],
            pos[2],
            l::DEFAULT_LOOT_MIN_SPAWN_DISTANCE,
            l::DEFAULT_LOOT_MAX_SPAWN_DISTANCE,
            l::NEARBY_WATER_PROBE_DIRECTIONS,
            l::NEARBY_WATER_MINIMUM_DEPTH,
        );
        self.gate_cached = true;
        self.next_gate_time = self.time + l::NEARBY_WATER_GATE_CHECK_INTERVAL;
        self.gate_result.then_some(pos)
    }

    /// RememberSpawnCell: the cell kept, the oldest forgotten past 128.
    fn remember_spawn_cell(&mut self, key: String) {
        if self.recent_cells.contains(&key) {
            return;
        }
        self.recent_cells.push(key);
        while self.recent_cells.len() as f64 > l::MAX_REMEMBERED_SPAWN_CELLS {
            self.recent_cells.remove(0);
        }
    }

    /// PickSpawnSpot: 18 tries at a spot on the seafloor 42-72 m out, in no remembered cell, out of the immediate view.
    fn pick_spawn_spot<H: LootHost<Obj = O>>(
        &self,
        h: &mut H,
        pos: V3,
        min_distance: f64,
        max_distance: f64,
        roll: Roll,
    ) -> Option<Spot<H::Entry>> {
        let min_distance = max(0.0, min_distance);
        let max_distance = max(min_distance + 1.0, max_distance);
        let v = h.view();
        for _ in 0..l::SPAWN_SPOT_ATTEMPTS as usize {
            let ahead = if roll() < 0.5 {
                let reveal = match v {
                    Some((_, r)) => r,
                    None => h.vision(),
                };
                l::try_pick_fog_ahead_point(pos, l::FOG_AHEAD_MAX_DISTANCE, v.map(|v| v.0), reveal, roll)
            } else {
                None
            };
            let (x, z) = match ahead {
                Some(a) => (a[0], a[2]),
                None => {
                    let pf = h.player_forward();
                    let angle = l::pick_spawn_angle(v.map(|v| v.0), pf, roll);
                    let d = pick_ring_distance(min_distance, max_distance, roll);
                    (pos[0] + cos(angle) * d, pos[2] + sin(angle) * d)
                }
            };
            let key = l::world_cell_key(x, z, l::SPAWN_CELL_SIZE);
            if self.recent_cells.contains(&key) {
                continue;
            }
            let c = h.column(x, z);
            let Some((y, entry)) = seafloor(c) else { continue };
            let spot = [x, y, z];
            let vision = h.vision();
            let hh: &H = h;
            let vp = |p: V3| hh.viewport(p);
            let view = v.map(|(forward, reveal_distance)| View { forward, viewport: &vp, reveal_distance });
            if !is_outside_immediate_view(spot, pos, vision, l::loot_viewport_margin(), view.as_ref()) {
                continue;
            }
            return Some(Spot { spot, entry, key });
        }
        None
    }

    /// QueueRubbleSprite: the placement, off its terrain's origin, in its terrain's list (kept in first-queued order).
    fn queue_rubble<H: LootHost<Obj = O>>(
        h: &mut H,
        p: V3,
        entry: H::Entry,
        lists: &mut Vec<(H::Entry, Vec<RubblePlacement>)>,
        rec: (f64, f64),
    ) {
        let o = h.pixel_origin(&entry);
        let placement =
            RubblePlacement { archive: rec.0, record: rec.1, local: [p[0] - o[0], p[1] - o[1], p[2] - o[2]] };
        match lists.iter_mut().find(|(e, _)| *e == entry) {
            Some((_, list)) => list.push(placement),
            None => lists.push((entry, vec![placement])),
        }
    }

    /// SpawnRubbleBatches: a batch a terrain, its anchor tracked; the placements stood.
    fn spawn_rubble_batches<H: LootHost<Obj = O>>(
        &mut self,
        h: &mut H,
        lists: Vec<(H::Entry, Vec<RubblePlacement>)>,
    ) -> f64 {
        let mut total = 0.0;
        for (entry, list) in lists {
            if list.is_empty() {
                continue;
            }
            let Some((count, anchor)) = h.spawn_rubble(&entry, &list) else { continue };
            self.tracked.add(anchor);
            total += count;
        }
        total
    }

    /// FillRandomItem: one item of a kind drawn by Random.value.
    fn fill_random_item<H: LootHost<Obj = O>>(h: &mut H, pile: &O, roll: Roll) {
        let kind = l::pick_random_item_kind(roll());
        h.fill_item(pile, kind);
    }

    /// SpawnLooseLootDebris: one or two flats of rubble round a stray pile, three times in four (no record twice).
    fn spawn_loose_loot_debris<H: LootHost<Obj = O>>(&mut self, h: &mut H, pos: V3, roll: Roll) -> f64 {
        let cove = h.settings().cove;
        let n = l::roll_loose_debris_count(cove, roll);
        if n == 0.0 {
            return 0.0;
        }
        let mut lists = Vec::new();
        let mut used: Vec<usize> = Vec::new();
        for _ in 0..n as usize {
            for _ in 0..l::LOOSE_LOOT_DEBRIS_SPOT_ATTEMPTS as usize {
                let mut p = l::pick_loose_debris_point(pos, roll);
                let c = h.column(p[0], p[2]);
                let Some((y, entry)) = seafloor(c) else { continue };
                p[1] = y;
                let rec = l::pick_rubble_record_except(Some(&used), roll);
                let r = rec.map_or((f64::NAN, f64::NAN), |i| l::RUBBLE_RECORDS[i]);
                if let Some(i) = rec {
                    if !used.contains(&i) {
                        used.push(i);
                    }
                }
                Self::queue_rubble(h, p, entry, &mut lists, r);
                break;
            }
        }
        self.spawn_rubble_batches(h, lists)
    }

    /// TrySpawnStrayLoot: a pile on a spot, its item, its rubble.
    fn try_spawn_stray_loot<H: LootHost<Obj = O>>(&mut self, h: &mut H, pos: V3, roll: Roll) -> bool {
        let Some(s) =
            self.pick_spawn_spot(h, pos, l::DEFAULT_LOOT_MIN_SPAWN_DISTANCE, l::DEFAULT_LOOT_MAX_SPAWN_DISTANCE, roll)
        else {
            return false;
        };
        let record = l::pick_treasure_pile_record(roll).unwrap_or(f64::NAN);
        let Some(c) = h.spawn_container(s.spot, record, &s.entry) else { return false };
        Self::fill_random_item(h, &c, roll);
        self.tracked.add(Some(c));
        self.remember_spawn_cell(s.key);
        self.spawn_loose_loot_debris(h, s.spot, roll);
        true
    }

    /// SpawnClusterDebris: the wreck's rubble over 22 m.
    fn spawn_cluster_debris<H: LootHost<Obj = O>>(&mut self, h: &mut H, centre: V3, roll: Roll) -> f64 {
        let mut lists = Vec::new();
        let n = l::cluster_debris_count(h.settings().cove);
        for _ in 0..n as usize {
            let mut p = l::pick_cluster_debris_point(centre, roll);
            let c = h.column(p[0], p[2]);
            let Some((y, entry)) = seafloor(c) else { continue };
            p[1] = y;
            let rec = l::pick_rubble_record(roll).map_or((f64::NAN, f64::NAN), |i| l::RUBBLE_RECORDS[i]);
            Self::queue_rubble(h, p, entry, &mut lists, rec);
        }
        self.spawn_rubble_batches(h, lists)
    }

    /// SpawnClusterTreasure: the wreck's piles, 3 m apart within 11 m, each two to four items.
    fn spawn_cluster_treasure<H: LootHost<Obj = O>>(&mut self, h: &mut H, centre: V3, roll: Roll) -> f64 {
        let cove = h.settings().cove;
        let n = l::roll_cluster_treasure_count(cove, roll);
        let mut spots: Vec<V3> = Vec::new();
        let mut placed = 0.0;
        for _ in 0..n as usize {
            let Some(mut p) = l::pick_cluster_loot_spot(centre, &spots, roll) else { continue };
            let c = h.column(p[0], p[2]);
            let Some((y, entry)) = seafloor(c) else { continue };
            p[1] = y;
            let record = l::pick_treasure_pile_record(roll).unwrap_or(f64::NAN);
            let Some(c) = h.spawn_container(p, record, &entry) else { continue };
            let items = l::roll_cluster_item_count(cove, roll);
            for _ in 0..items as usize {
                Self::fill_random_item(h, &c, roll);
            }
            self.tracked.add(Some(c));
            spots.push(p);
            placed += 1.0;
        }
        placed
    }

    /// TrySpawnTreasureCluster: a wreck on a spot half the sea's depth deep - its rubble, its piles, its guards.
    fn try_spawn_treasure_cluster<H: LootHost<Obj = O>>(&mut self, h: &mut H, pos: V3, roll: Roll) -> bool {
        let Some(s) =
            self.pick_spawn_spot(h, pos, l::DEFAULT_LOOT_MIN_SPAWN_DISTANCE, l::DEFAULT_LOOT_MAX_SPAWN_DISTANCE, roll)
        else {
            return false;
        };
        let depth = h.column(s.spot[0], s.spot[2]).map(|c| c.depth);
        if !l::is_deep_enough_for_wreck(depth, h.settings().water_depth) {
            return false;
        }
        let debris = self.spawn_cluster_debris(h, s.spot, roll);
        let treasure = self.spawn_cluster_treasure(h, s.spot, roll);
        if debris == 0.0 && treasure == 0.0 {
            return false;
        }
        self.remember_spawn_cell(s.key);
        h.spawn_guards(s.spot);
        self.clusters.push(s.spot);
        true
    }

    /// TryRunLootPulse.
    fn try_run_loot_pulse<H: LootHost<Obj = O>>(&mut self, h: &mut H, force: bool, pos: V3, roll: Roll) {
        if !force && self.time < self.next_allowed_pulse_time {
            return;
        }
        let s = h.settings();
        self.tracked.prune(h, pos, l::DESPAWN_DISTANCE, s.max_live);
        l::prune_live_clusters(&mut self.clusters, pos);
        if self.tracked.count() as f64 >= s.max_live {
            return;
        }
        let shore =
            if h.in_or_above_deep_water(l::DEEP_WATER_PULSE_DEPTH) { 1.0 } else { l::SHORE_LOOT_PULSE_MULTIPLIER };
        let depth = |h: &mut H| l::depth_spawn_multiplier(h.column(pos[0], pos[2]).map(|c| c.depth), s.water_depth);
        let mut cluster = false;
        let mut stray = false;
        let cr = ClusterRoll {
            rate: s.cluster_rate,
            live_clusters: self.clusters.len() as f64,
            max_live_clusters: s.max_clusters,
            cove: s.cove,
            shore,
            depth_multiplier: depth(h),
        };
        if l::should_spawn_treasure_cluster(&cr, roll) {
            cluster = self.try_spawn_treasure_cluster(h, pos, roll);
        }
        let sr = StrayRoll { cluster_spawned: cluster, cove: s.cove, rate: s.rate, shore, depth_multiplier: depth(h) };
        let n = l::roll_stray_loot_count(&sr, roll);
        for _ in 0..n as usize {
            if self.try_spawn_stray_loot(h, pos, roll) {
                stray = true;
            }
        }
        self.next_allowed_pulse_time =
            self.time + if cluster || stray { l::MIN_PULSE_INTERVAL_SECONDS } else { l::FAILED_PULSE_RETRY_SECONDS };
    }

    /// Pump (DeepWaters.Update, after the fish): `time` is Time.time.
    pub fn pump<H: LootHost<Obj = O>>(&mut self, h: &mut H, time: f64, roll: Roll) {
        self.time = time;
        let Some(pos) = self.can_run_loot_pulse(h) else {
            self.anchor = None;
            return;
        };
        let Some(a) = self.anchor else {
            self.anchor = Some(pos);
            self.try_run_loot_pulse(h, true, pos, roll);
            return;
        };
        let (dx, dz) = (pos[0] - a[0], pos[2] - a[2]);
        if dx * dx + dz * dz < l::LOOT_PULSE_DISTANCE * l::LOOT_PULSE_DISTANCE {
            return;
        }
        self.anchor = Some(pos);
        self.try_run_loot_pulse(h, false, pos, roll);
    }

    /// ResetRuntimeState (OnTransientReset): the cells, the anchor, the clocks, the gate, every tracked object
    /// destroyed, the wrecks.
    pub fn reset(&mut self, w: &mut dyn Transients<O>) {
        self.recent_cells.clear();
        self.anchor = None;
        self.next_allowed_pulse_time = 0.0;
        self.gate_cached = false;
        self.gate_result = false;
        self.tracked.clear(w);
        self.clusters.clear();
    }
}
