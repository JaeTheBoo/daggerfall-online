//! world/underwater/underwaterLoot.js: where the sunken loot lies and how much of it a pulse lays. The pulse's two
//! rolls (a treasure cluster, the stray piles), the spot a pile may lie on, the floor under it, the wreck's depth, the
//! cluster's own spots, the debris round a pile and a wreck, the piles' and the rubble's pictures, and the seven item
//! kinds a pile's item is drawn from.
//!
//! The draws are Unity's unseeded `Random`, so they take the host's roll in the order the C# makes them.
//!
//! CLIENT-DECIDES: src/world/underwater/underwaterLoot.js:125 `shouldSpawnTreasureCluster` and :140
//! `rollStrayLootCount` (whether a wreck, how many stray piles); :250 `rollClusterTreasureCount`, :252
//! `rollClusterItemCount`, :284 `pickRandomItemKind` (a wreck's piles, items and each item's kind). Server: roll the
//! pulse per player and position, roll the contents and hand them on open.
// The negated comparisons keep the JS's answers for NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_motor::jsmath::{self, atan2, cos, fround as f32, max, min, sin, sqrt};

use super::enemies::roll_count;
use crate::fish::{clamp01, range_float, range_int, Roll, V3};

/// 2 pi as the C# writes it (a float).
fn two_pi() -> f64 {
    f32(std::f64::consts::PI * 2.0)
}

pub const LOOT_PULSE_DISTANCE: f64 = 90.0;
pub const MIN_PULSE_INTERVAL_SECONDS: f64 = 8.0;
pub const FAILED_PULSE_RETRY_SECONDS: f64 = 3.0;
pub const DESPAWN_DISTANCE: f64 = 140.0;
pub const FULL_STRAY_LOOT_PER_PULSE: f64 = 2.0;
pub const NORMAL_LOOT_MULTIPLIER: f64 = 2.0;
pub const TREASURE_COVE_STRAY_MULTIPLIER: f64 = 3.0;
pub const TREASURE_COVE_CLUSTER_CHANCE_MULTIPLIER: f64 = 3.0;
/// The cluster chance's cap (0.85 as a float).
pub fn max_cluster_chance() -> f64 {
    f32(0.85)
}
pub const CLUSTER_DEBRIS_RADIUS: f64 = 22.0;
pub const CLUSTER_DEBRIS_COUNT: f64 = 24.0;
pub const SHORE_LOOT_PULSE_MULTIPLIER: f64 = 0.125;
pub const LOOSE_LOOT_DEBRIS_CHANCE: f64 = 0.75;
/// A Treasure Cove's loose debris chance (0.95 as a float).
pub fn treasure_cove_loose_loot_debris_chance() -> f64 {
    f32(0.95)
}
pub const LOOSE_LOOT_DEBRIS_MIN_RADIUS: f64 = 1.5;
pub const LOOSE_LOOT_DEBRIS_MAX_RADIUS: f64 = 5.0;
pub const LOOSE_LOOT_DEBRIS_SPOT_ATTEMPTS: f64 = 4.0;
pub const NEARBY_WATER_PROBE_DIRECTIONS: f64 = 12.0;
pub const NEARBY_WATER_GATE_CHECK_INTERVAL: f64 = 2.0;
pub const DEFAULT_LOOT_MIN_SPAWN_DISTANCE: f64 = 42.0;
pub const DEFAULT_LOOT_MAX_SPAWN_DISTANCE: f64 = 72.0;
pub const MAX_STRAY_LOOT_PER_PULSE: f64 = 12.0;
pub const TREASURE_COVE_MAX_STRAY_LOOT_PER_PULSE: f64 = 18.0;
pub const FORWARD_SPAWN_ARC_DEGREES: f64 = 110.0;
/// The share of spots drawn ahead of the camera (0.7 as a float).
pub fn forward_bias_chance() -> f64 {
    f32(0.7)
}
pub const FOG_AHEAD_MAX_DISTANCE: f64 = 130.0;
pub const SEAFLOOR_Y_CLEARANCE: f64 = 2.0;
/// How far over the floor a pile lies (0.08 as a float).
pub fn loot_floor_lift() -> f64 {
    f32(0.08)
}
pub const SPAWN_SPOT_ATTEMPTS: f64 = 18.0;
pub const SPAWN_CELL_SIZE: f64 = 48.0;
pub const MAX_REMEMBERED_SPAWN_CELLS: f64 = 128.0;
pub const CLUSTER_LOOT_RADIUS: f64 = 11.0;
pub const CLUSTER_LOOT_MIN_SPACING: f64 = 3.0;
pub const CLUSTER_LOOT_SPOT_ATTEMPTS: usize = 8;
pub const WRECK_MINIMUM_DEPTH_FRACTION: f64 = 0.5;
/// The view test's margin for a loot spot (0.12 as a float).
pub fn loot_viewport_margin() -> f64 {
    f32(0.12)
}
pub const NEARBY_WATER_MINIMUM_DEPTH: f64 = 8.0;
pub const DEEP_WATER_PULSE_DEPTH: f64 = 8.0;
pub const DEFAULT_MAX_LIVE_LOOT_OBJECTS: f64 = 32.0;
pub const DEFAULT_MAX_LIVE_TREASURE_CLUSTERS: f64 = 3.0;
pub const DEFAULT_WATER_DEPTH: f64 = 200.0;

/// The piles' picture archive (TEXTURE.216).
pub const TREASURE_PILE_ARCHIVE: f64 = 216.0;
/// The 25 records of TEXTURE.216 a pile is drawn with.
pub const TREASURE_PILE_RECORDS: [f64; 25] = [
    0.0, 1.0, 3.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0,
    34.0, 36.0, 37.0, 38.0, 39.0, 40.0,
];
/// The 17 rubble flats (archive, record) the debris round a pile and a wreck is made of.
pub const RUBBLE_RECORDS: [(f64, f64); 17] = [
    (105.0, 0.0),
    (105.0, 5.0),
    (105.0, 6.0),
    (105.0, 7.0),
    (105.0, 8.0),
    (105.0, 9.0),
    (105.0, 10.0),
    (400.0, 0.0),
    (400.0, 1.0),
    (400.0, 4.0),
    (400.0, 6.0),
    (380.0, 1.0),
    (96.0, 0.0),
    (96.0, 2.0),
    (96.0, 3.0),
    (96.0, 4.0),
    (96.0, 5.0),
];
/// The TEXTURE files the rubble reads, in first-seen order.
pub const RUBBLE_ARCHIVES: [f64; 4] = [105.0, 400.0, 380.0, 96.0];

/// A whole number as JS writes it in a template string (`-0` as "0", huge ones in exponent form).
fn js_int_str(v: f64) -> String {
    if v.is_nan() {
        "NaN".into()
    } else if v.is_infinite() {
        (if v > 0.0 { "Infinity" } else { "-Infinity" }).into()
    } else if v.abs() < 1e21 {
        format!("{:.0}", if v == 0.0 { 0.0 } else { v })
    } else {
        let s = format!("{v:e}");
        match s.split_once('e') {
            Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
            _ => s,
        }
    }
}

/// DeepWaterWorld.WorldCellKey: the cell's two floored coordinates as one key, "x,z".
pub fn world_cell_key(x: f64, z: f64, cell_size: f64) -> String {
    let c = |v: f64| js_int_str(jsmath::floor(f32(f32(v) / cell_size)));
    format!("{},{}", c(x), c(z))
}

/// DeepWaterWorld.DepthSpawnMultiplier: 1 with no column under the player, else 1 to 2 by the column's depth over the
/// sea's water depth. `column_depth` is that column's depth.
pub fn depth_spawn_multiplier(column_depth: Option<f64>, water_depth: f64) -> f64 {
    match column_depth {
        None => 1.0,
        Some(d) => f32(1.0 + f32(clamp01(f32(d / max(1.0, water_depth))))),
    }
}

/// What the cluster roll reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClusterRoll {
    pub rate: f64,
    pub live_clusters: f64,
    pub max_live_clusters: f64,
    pub cove: bool,
    pub shore: f64,
    pub depth_multiplier: f64,
}

/// ShouldSpawnTreasureCluster: a rate above nothing, fewer live clusters than the cap, and a roll under the rate times
/// 2 (3 in a Treasure Cove) times the shore's share and the depth's, capped at 0.85. A NaN rate goes on, as in the C#.
pub fn should_spawn_treasure_cluster(s: &ClusterRoll, roll: Roll) -> bool {
    let rate = max(0.0, f32(s.rate));
    if rate <= 0.0 {
        return false;
    }
    if s.live_clusters >= s.max_live_clusters {
        return false;
    }
    let mult = if s.cove { TREASURE_COVE_CLUSTER_CHANCE_MULTIPLIER } else { NORMAL_LOOT_MULTIPLIER };
    let chance = min(f32(f32(f32(rate * mult) * f32(s.shore)) * f32(s.depth_multiplier)), max_cluster_chance());
    roll() < chance
}

/// What the stray loot roll reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrayRoll {
    pub cluster_spawned: bool,
    pub cove: bool,
    pub rate: f64,
    pub shore: f64,
    pub depth_multiplier: f64,
}

/// RollStrayLootCount: none after a cluster (but in a Treasure Cove); else RollCount of 2 times the rate times 2 (3 in
/// a cove) times the shore's and the depth's shares, held to 12 (18 in a cove).
pub fn roll_stray_loot_count(s: &StrayRoll, roll: Roll) -> f64 {
    if s.cluster_spawned && !s.cove {
        return 0.0;
    }
    let rate = max(0.0, f32(s.rate));
    if rate <= 0.0 {
        return 0.0;
    }
    let mult = if s.cove { TREASURE_COVE_STRAY_MULTIPLIER } else { NORMAL_LOOT_MULTIPLIER };
    let n = roll_count(
        f32(f32(f32(f32(FULL_STRAY_LOOT_PER_PULSE * rate) * mult) * f32(s.shore)) * f32(s.depth_multiplier)),
        roll,
    );
    let cap = if s.cove { TREASURE_COVE_MAX_STRAY_LOOT_PER_PULSE } else { MAX_STRAY_LOOT_PER_PULSE };
    min(cap, max(0.0, n))
}

/// PickSpawnAngle: the camera's flat heading (the player's when the camera has none) within 110 degrees either side
/// seven times in ten, else any angle; any angle with no heading at all (no draw spent on the bias).
pub fn pick_spawn_angle(cam_forward: Option<V3>, player_forward: Option<V3>, roll: Roll) -> f64 {
    let cam = cam_forward.unwrap_or([0.0; 3]);
    let [fx, _, fz] = match player_forward {
        Some(p) if cam[0] * cam[0] + cam[1] * cam[1] + cam[2] * cam[2] < 0.001 => p,
        _ => cam,
    };
    if fx * fx + fz * fz < 0.001 || roll() > forward_bias_chance() {
        return range_float(0.0, two_pi(), roll);
    }
    let arc = f32((FORWARD_SPAWN_ARC_DEGREES * std::f64::consts::PI) / 180.0);
    f32(atan2(fz, fx) + range_float(-arc, arc, roll))
}

/// DeepWaterWorld.TryPickFogAheadPoint: a point ahead of the camera's flat heading, within 45 degrees of it, just past
/// the reveal distance (+2 m and a random 25 m) and no farther than `max_distance`. None with no heading, or when the
/// reveal distance already reaches it.
pub fn try_pick_fog_ahead_point(
    pos: V3,
    max_distance: f64,
    cam_forward: Option<V3>,
    reveal_distance: f64,
    roll: Roll,
) -> Option<V3> {
    let [fx, _, fz] = cam_forward.unwrap_or([0.0; 3]);
    if fx * fx + fz * fz < 0.001 {
        return None;
    }
    let reveal = f32(reveal_distance + 2.0);
    if reveal >= max_distance {
        return None;
    }
    let quarter = f32(std::f64::consts::PI / 4.0);
    let angle = f32(atan2(fz, fx) + range_float(-quarter, quarter, roll));
    let d = min(f32(reveal + f32(roll() * 25.0)), max_distance);
    Some([pos[0] + cos(angle) * d, pos[1], pos[2] + sin(angle) * d])
}

/// The column under a loot spot as the floor test reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeafloorColumn {
    pub depth: f64,
    pub ocean_y: f64,
    pub rendered_seafloor_y: f64,
    /// Whether the column stands on a terrain.
    pub has_entry: bool,
}

/// ResolveSeafloorAt: the column's rendered floor plus 0.08 m, where the column stands on a terrain, is at least 2 m
/// deep and its rendered floor at least 2 m under the sea; else none.
pub fn resolve_seafloor_at(column: Option<&SeafloorColumn>) -> Option<f64> {
    let c = column?;
    if !c.has_entry || c.depth < SEAFLOOR_Y_CLEARANCE {
        return None;
    }
    if c.ocean_y - c.rendered_seafloor_y < SEAFLOOR_Y_CLEARANCE {
        return None;
    }
    Some(c.rendered_seafloor_y + loot_floor_lift())
}

/// IsDeepEnoughForWreck: a column there at least half the sea's water depth deep (a NaN depth is none).
pub fn is_deep_enough_for_wreck(column_depth: Option<f64>, water_depth: f64) -> bool {
    column_depth.is_some_and(|d| d >= f32(max(1.0, water_depth) * WRECK_MINIMUM_DEPTH_FRACTION))
}

/// IsFarEnoughFromClusterLoot: no spot of the cluster's within 3 m (flat).
pub fn is_far_enough_from_cluster_loot(p: V3, spots: &[V3]) -> bool {
    let lim = CLUSTER_LOOT_MIN_SPACING * CLUSTER_LOOT_MIN_SPACING;
    spots.iter().all(|s| {
        let dx = p[0] - s[0];
        let dz = p[2] - s[2];
        !(dx * dx + dz * dz < lim)
    })
}

fn disc_point(centre: V3, radius: f64, roll: Roll) -> V3 {
    let r = f32(f32(sqrt(roll())) * radius);
    let a = range_float(0.0, two_pi(), roll);
    [centre[0] + cos(a) * r, 0.0, centre[2] + sin(a) * r]
}

/// TryPickClusterLootSpot: 8 tries at a point uniform over the 11 m disc round the centre, 3 m from the cluster's
/// other spots. The point has a height of 0 (the floor is asked after).
pub fn pick_cluster_loot_spot(centre: V3, spots: &[V3], roll: Roll) -> Option<V3> {
    for _ in 0..CLUSTER_LOOT_SPOT_ATTEMPTS {
        let p = disc_point(centre, CLUSTER_LOOT_RADIUS, roll);
        if is_far_enough_from_cluster_loot(p, spots) {
            return Some(p);
        }
    }
    None
}

/// SpawnClusterDebris' point: uniform over the 22 m disc round the wreck.
pub fn pick_cluster_debris_point(centre: V3, roll: Roll) -> V3 {
    disc_point(centre, CLUSTER_DEBRIS_RADIUS, roll)
}

/// QueueLooseLootDebris' point: 1.5 to 5 m off the pile, any way round.
pub fn pick_loose_debris_point(pos: V3, roll: Roll) -> V3 {
    let r = range_float(LOOSE_LOOT_DEBRIS_MIN_RADIUS, LOOSE_LOOT_DEBRIS_MAX_RADIUS, roll);
    let a = range_float(0.0, two_pi(), roll);
    [pos[0] + cos(a) * r, pos[1], pos[2] + sin(a) * r]
}

/// SpawnClusterDebris' count: 24, 48 in a Treasure Cove.
pub fn cluster_debris_count(cove: bool) -> f64 {
    if cove {
        CLUSTER_DEBRIS_COUNT * 2.0
    } else {
        CLUSTER_DEBRIS_COUNT
    }
}

/// SpawnClusterTreasure's count: 3 to 5, 6 to 10 in a Treasure Cove.
pub fn roll_cluster_treasure_count(cove: bool, roll: Roll) -> f64 {
    if cove {
        range_int(6.0, 11.0, roll)
    } else {
        range_int(3.0, 6.0, roll)
    }
}

/// FillClusterContainer's count: 2 to 4, 4 to 8 in a Treasure Cove.
pub fn roll_cluster_item_count(cove: bool, roll: Roll) -> f64 {
    if cove {
        range_int(4.0, 9.0, roll)
    } else {
        range_int(2.0, 5.0, roll)
    }
}

/// SpawnLooseLootDebris' roll: under 0.75 (0.95 in a Treasure Cove) the pile gets 1 or 2 rubble flats, else none.
pub fn roll_loose_debris_count(cove: bool, roll: Roll) -> f64 {
    let chance = if cove { treasure_cove_loose_loot_debris_chance() } else { LOOSE_LOOT_DEBRIS_CHANCE };
    if !(roll() < chance) {
        return 0.0;
    }
    range_int(1.0, 3.0, roll)
}

fn index_of(len: usize, roll: Roll) -> Option<usize> {
    let i = range_int(0.0, len as f64, roll);
    if i >= 0.0 && (i as usize) < len {
        Some(i as usize)
    } else {
        None
    }
}

/// SpawnLootContainer's picture: one of the 25 treasure piles' records (none only for a roll out of 0..1).
pub fn pick_treasure_pile_record(roll: Roll) -> Option<f64> {
    index_of(TREASURE_PILE_RECORDS.len(), roll).map(|i| TREASURE_PILE_RECORDS[i])
}

/// A rubble flat, as its index in [`RUBBLE_RECORDS`] (none only for a roll out of 0..1).
pub fn pick_rubble_record(roll: Roll) -> Option<usize> {
    index_of(RUBBLE_RECORDS.len(), roll)
}

/// PickRubbleRecordExcept: a flat the pile's debris has not used yet (`used` holds indices); any once all 17 are.
pub fn pick_rubble_record_except(used: Option<&[usize]>, roll: Roll) -> Option<usize> {
    let distinct = used.map(|u| {
        let mut v: Vec<usize> = u.to_vec();
        v.sort_unstable();
        v.dedup();
        v
    });
    match distinct {
        Some(u) if u.len() < RUBBLE_RECORDS.len() => loop {
            let r = pick_rubble_record(roll)?;
            if !u.contains(&r) {
                return Some(r);
            }
        },
        _ => pick_rubble_record(roll),
    }
}

/// FillRandomItem's seven kinds by one roll: a religious item, a potion, jewellery, a gem, clothing, a weapon, armour.
pub fn pick_random_item_kind(v: f64) -> &'static str {
    let bands = [
        (0.25, "religious"),
        (0.45, "potion"),
        (0.6, "jewellery"),
        (0.75, "gem"),
        (0.85, "clothing"),
        (0.95, "weapon"),
    ];
    bands.iter().find(|(edge, _)| v < f32(*edge)).map_or("armor", |b| b.1)
}

/// PruneLiveClusters: a wreck's centre is forgotten past 140 m (flat) of the player, the last first.
pub fn prune_live_clusters(centres: &mut Vec<V3>, player_pos: V3) {
    let lim = DESPAWN_DISTANCE * DESPAWN_DISTANCE;
    centres.retain(|c| {
        let dx = c[0] - player_pos[0];
        let dz = c[2] - player_pos[2];
        !(dx * dx + dz * dz > lim)
    });
}

/// ComputeCentroidLocal: the mean of the placements' local points; zero for none.
pub fn centroid_local(locals: &[V3]) -> V3 {
    if locals.is_empty() {
        return [0.0; 3];
    }
    let mut c = [0.0; 3];
    for p in locals {
        c[0] += p[0];
        c[1] += p[1];
        c[2] += p[2];
    }
    let n = locals.len() as f64;
    [c[0] / n, c[1] / n, c[2] / n]
}
