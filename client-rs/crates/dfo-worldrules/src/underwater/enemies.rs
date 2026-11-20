//! src/world/underwater/underwaterEnemies.js: which foe the deep stands at a depth, where in the water column it stands,
//! how many treasure guards a wreck gets, and the view tests that keep a spawn out of the player's sight.
//!
//! The draws are Unity's unseeded `Random`, so they take the host's roll in the order the C# makes them.
//!
//! CLIENT-DECIDES: src/world/underwater/underwaterEnemies.js:117 `pickEnemyForDepth` (and :97, :112, :114): which
//! foe, boss included. :123 `pickTreasureGuardType` and :183 `rollTreasureGuardCount`: a wreck's guards and their
//! number. Server: pick the type from the depth it knows for the spot, and roll the guards with the wreck.
// The negated comparisons keep the JS's answers for NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_motor::jsmath::{fround as f32, hypot2, max, min, sqrt};

use crate::fish::{clamp01, range_float, range_int, round_to_int, Column, Roll, WaterColumns, DEPTH_EDGE_SOFTNESS, V3};

/// The mobile ids the deep stands (src/characters/mobile/mobileTypes.js).
pub mod mobile {
    pub const NYMPH: f64 = 10.0;
    pub const SLAUGHTERFISH: f64 = 11.0;
    pub const SKELETAL_WARRIOR: f64 = 15.0;
    pub const ZOMBIE: f64 = 17.0;
    pub const GHOST: f64 = 18.0;
    pub const WRAITH: f64 = 23.0;
    pub const VAMPIRE: f64 = 28.0;
    pub const VAMPIRE_ANCIENT: f64 = 30.0;
    pub const LICH: f64 = 32.0;
    pub const ANCIENT_LICH: f64 = 33.0;
    pub const ICE_ATRONACH: f64 = 38.0;
    pub const DREUGH: f64 = 41.0;
    pub const LAMIA: f64 = 42.0;
}
use mobile as m;

/// One row of the depth table: the foe, its weight and the band of the sea's depth it keeps to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AquaticEntry {
    pub kind: f64,
    pub weight: f64,
    pub min_depth_fraction: f64,
    pub max_depth_fraction: f64,
}

/// DepthAquaticTable as (foe, weight, band low, band high); the band's edges are float32 in the C#.
const TABLE: [(f64, f64, f64, f64); 11] = [
    (m::SLAUGHTERFISH, 60.0, 0.0, 0.7),
    (m::LAMIA, 18.0, 0.0, 0.45),
    (m::NYMPH, 10.0, 0.0, 0.55),
    (m::DREUGH, 25.0, 0.15, 1.0),
    (m::ZOMBIE, 6.0, 0.4, 1.0),
    (m::SKELETAL_WARRIOR, 7.0, 0.45, 1.0),
    (m::GHOST, 7.0, 0.5, 1.0),
    (m::WRAITH, 5.0, 0.6, 1.0),
    (m::ICE_ATRONACH, 4.0, 0.7, 1.0),
    (m::VAMPIRE, 3.0, 0.75, 1.0),
    (m::LICH, 2.0, 0.85, 1.0),
];

/// DepthAquaticTable, in its order.
pub fn depth_aquatic_table() -> [AquaticEntry; 11] {
    TABLE.map(|(kind, weight, lo, hi)| AquaticEntry {
        kind,
        weight,
        min_depth_fraction: f32(lo),
        max_depth_fraction: f32(hi),
    })
}

/// RareTypes, the treasure guards.
pub const RARE_TYPES: [f64; 7] =
    [m::GHOST, m::SKELETAL_WARRIOR, m::WRAITH, m::ZOMBIE, m::ICE_ATRONACH, m::VAMPIRE, m::LICH];
/// BossTypes.
pub const BOSS_TYPES: [f64; 2] = [m::ANCIENT_LICH, m::VAMPIRE_ANCIENT];
/// The treasure guards' team.
pub const TREASURE_GUARD_TEAM: &str = "Undead";

pub const SPAWN_VIEWPORT_MARGIN: f64 = 0.08;
pub const MINIMUM_COLUMN_DEPTH: f64 = 4.0;
pub const ENEMY_SEAFLOOR_CLEARANCE: f64 = 2.5;
pub const FLOOR_ENEMY_SEAFLOOR_CLEARANCE: f64 = 0.5;
pub const ENEMY_SURFACE_CLEARANCE: f64 = 3.0;
pub const DEEP_SWIMMER_FLOOR_BIAS_START: f64 = 0.55;
pub const DEEP_SWIMMER_FLOOR_BAND_TOP: f64 = 0.35;
pub const TREASURE_GUARD_DISTANCE: [f64; 2] = [8.0, 30.0];
pub const MAX_TREASURE_GUARD_COUNT: f64 = 5.0;
pub const ENEMY_FREQUENCY_FOR_MAX_TREASURE_GUARDS: f64 = 0.6;
pub const ENEMY_ATTEMPTS_PER_PIXEL: f64 = 96.0;
pub const ENEMY_FREQUENCY_AT_MIDPOINT: f64 = 0.5;
pub const MAX_PENDING_ENEMY_SPAWNS_PER_FRAME: f64 = 1.0;
pub const BOSS_SPAWN_CHANCE: f64 = 0.01;
pub const BOSS_MIN_DEPTH_FRACTION: f64 = 0.6;
pub const TREASURE_GUARD_BOSS_CHANCE: f64 = 0.02;
/// The foe cap with no mod instance.
pub const DEFAULT_ENEMY_CAP: f64 = 8.0;

/// GetEnemyRoster: every foe the deep can stand, the table's first, then the rare, then the bosses, each once.
pub fn enemy_roster() -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for t in TABLE.iter().map(|e| e.0).chain(RARE_TYPES).chain(BOSS_TYPES) {
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// DepthBandWeight: the weight inside the band, falling off over the edge softness past either edge.
pub fn depth_band_weight(e: &AquaticEntry, depth_fraction: f64) -> f64 {
    if depth_fraction >= e.min_depth_fraction && depth_fraction <= e.max_depth_fraction {
        return f32(e.weight);
    }
    let off = if depth_fraction < e.min_depth_fraction {
        f32(e.min_depth_fraction - depth_fraction)
    } else {
        f32(depth_fraction - e.max_depth_fraction)
    };
    f32(e.weight * clamp01(f32(1.0 - f32(off / f32(DEPTH_EDGE_SOFTNESS)))))
}

/// PickAquaticForDepth: the table walked by its weights at this depth; the Slaughterfish when nothing weighs.
pub fn pick_aquatic_for_depth(depth_fraction: f64, roll: Roll) -> f64 {
    let d = clamp01(f32(depth_fraction));
    let table = depth_aquatic_table();
    let mut total = 0.0;
    for e in &table {
        total = f32(total + depth_band_weight(e, d));
    }
    if total <= 0.0 {
        return m::SLAUGHTERFISH;
    }
    let mut r = f32(roll() * total);
    for e in &table {
        let w = depth_band_weight(e, d);
        if r < w {
            return e.kind;
        }
        r = f32(r - w);
    }
    table[0].kind
}

fn pick_of(list: &[f64], roll: Roll) -> Option<f64> {
    let i = range_int(0.0, list.len() as f64, roll);
    if i >= 0.0 {
        list.get(i as usize).copied()
    } else {
        None
    }
}

/// PickBoss (none only when the roll is out of 0..1).
pub fn pick_boss(roll: Roll) -> Option<f64> {
    pick_of(&BOSS_TYPES, roll)
}

/// PickRare (none only when the roll is out of 0..1).
pub fn pick_rare(roll: Roll) -> Option<f64> {
    pick_of(&RARE_TYPES, roll)
}

/// PickEnemyForDepth: past 0.6 of the depth a boss one time in a hundred, else the table.
pub fn pick_enemy_for_depth(depth_fraction: f64, roll: Roll) -> Option<f64> {
    if depth_fraction >= BOSS_MIN_DEPTH_FRACTION && roll() < BOSS_SPAWN_CHANCE {
        return pick_boss(roll);
    }
    Some(pick_aquatic_for_depth(depth_fraction, roll))
}

/// PickTreasureGuardType: the boss first when one is due, else a rare one.
pub fn pick_treasure_guard_type(include_boss: bool, boss_spawned: bool, roll: Roll) -> Option<f64> {
    if include_boss && !boss_spawned {
        pick_boss(roll)
    } else {
        pick_rare(roll)
    }
}

/// MustSpawnOnFloor: the walkers stand on the sea floor.
pub fn must_spawn_on_floor(kind: f64) -> bool {
    [
        m::ZOMBIE,
        m::SKELETAL_WARRIOR,
        m::ICE_ATRONACH,
        m::NYMPH,
        m::LICH,
        m::ANCIENT_LICH,
        m::VAMPIRE,
        m::VAMPIRE_ANCIENT,
    ]
    .contains(&kind)
}

/// The band a foe may stand in at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpawnColumn {
    pub floor_y: f64,
    pub surface_y: f64,
    pub column: Column,
    pub depth_fraction: f64,
}

/// TryResolveSpawnColumn: the rendered floor plus 2.5 m and the surface less 3 m, at least 4 m apart; the depth over
/// the sea's water depth. None where there is no such column.
pub fn resolve_spawn_column(w: &dyn WaterColumns, x: f64, z: f64, water_depth: f64) -> Option<SpawnColumn> {
    let col = w.column(x, z)?;
    let floor_y = w.rendered_seafloor_y(&col, x, z) + ENEMY_SEAFLOOR_CLEARANCE;
    let surface_y = col.ocean_y - ENEMY_SURFACE_CLEARANCE;
    if surface_y - floor_y < MINIMUM_COLUMN_DEPTH {
        return None;
    }
    Some(SpawnColumn { floor_y, surface_y, column: col, depth_fraction: clamp01(col.depth / max(1.0, water_depth)) })
}

/// PickEnemyPosition: a floor-bound foe half a metre over the floor; a swimmer anywhere in the column, and past 0.55
/// of the depth leaning into its lowest 0.35.
#[allow(clippy::too_many_arguments)]
pub fn pick_enemy_position(
    x: f64,
    z: f64,
    floor_y: f64,
    surface_y: f64,
    kind: f64,
    depth_fraction: f64,
    roll: Roll,
) -> V3 {
    if must_spawn_on_floor(kind) {
        return [x, floor_y - ENEMY_SEAFLOOR_CLEARANCE + FLOOR_ENEMY_SEAFLOOR_CLEARANCE, z];
    }
    let mut t = roll();
    let bias = clamp01((depth_fraction - DEEP_SWIMMER_FLOOR_BIAS_START) / 0.45);
    if bias > 0.0 {
        t += (range_float(0.0, DEEP_SWIMMER_FLOOR_BAND_TOP, roll) - t) * bias;
    }
    [x, floor_y + (surface_y - floor_y) * t, z]
}

/// AlignFloorEnemyController: the controller's centre over its feet, half a metre under the point.
pub fn align_floor_enemy_y(y: f64, controller_height: f64) -> f64 {
    y - FLOOR_ENEMY_SEAFLOOR_CLEARANCE + controller_height * 0.52
}

/// ScaledAttemptsPerPixel: 96 times the frequency over its midpoint's 0.5.
pub fn scaled_enemy_attempts_per_pixel(frequency: f64) -> f64 {
    max(0.0, round_to_int(f32(ENEMY_ATTEMPTS_PER_PIXEL * f32(f32(frequency) / ENEMY_FREQUENCY_AT_MIDPOINT))))
}

/// DeepWaterWorld.RollCount: the whole part, and one more by the fraction's chance.
pub fn roll_count(scaled_count: f64, roll: Roll) -> f64 {
    let mut n = dfo_motor::jsmath::floor(max(0.0, scaled_count));
    if roll() < scaled_count - n {
        n += 1.0;
    }
    n
}

/// RollTreasureGuardCount: RollCount of 5 times the frequency over 0.6 (held to 1), held to 0..5.
pub fn roll_treasure_guard_count(frequency: f64, roll: Roll) -> f64 {
    let scaled = f32(MAX_TREASURE_GUARD_COUNT * clamp01(f32(frequency) / ENEMY_FREQUENCY_FOR_MAX_TREASURE_GUARDS));
    min(MAX_TREASURE_GUARD_COUNT, max(0.0, roll_count(scaled, roll)))
}

/// DeepWaterWorld.PickRingDistance: uniform over the ring's area.
pub fn pick_ring_distance(min_d: f64, max_d: f64, roll: Roll) -> f64 {
    let a = f32(min_d * min_d);
    let b = f32(max_d * max_d);
    sqrt(f32(a + f32(f32(b - a) * f32(roll()))))
}

/// IsBehindPlayerHeading: the camera has a flat heading, and the point lies more than 12 m off (flat) behind it.
pub fn is_behind_player_heading(p: V3, player_pos: V3, cam_forward: V3) -> bool {
    let (fx, fz) = (cam_forward[0], cam_forward[2]);
    if fx * fx + fz * fz < 0.001 {
        return false;
    }
    let dx = p[0] - player_pos[0];
    let dz = p[2] - player_pos[2];
    if dx * dx + dz * dz < 144.0 {
        return false;
    }
    fx * dx + fz * dz < 0.0
}

/// SpawnRevealDistance: the vision, and twice the player's flat speed on top.
pub fn spawn_reveal_distance(vision: f64, velocity: V3) -> f64 {
    vision + hypot2(velocity[0], velocity[2]) * 2.0
}

/// The camera as the view test reads it: its forward, `WorldToViewportPoint`, and the reveal distance.
pub struct View<'a> {
    pub forward: V3,
    pub viewport: &'a dyn Fn(V3) -> V3,
    pub reveal_distance: f64,
}

/// IsOutsideImmediateView: behind the heading, no; behind the camera, yes; on screen (within the margin), only past
/// the reveal distance; past the visible distance, yes; else off the sides or the bottom, yes, and off the top only past
/// the margin. No camera: yes.
pub fn is_outside_immediate_view(
    p: V3,
    player_pos: V3,
    visible_distance: f64,
    margin: f64,
    view: Option<&View>,
) -> bool {
    let Some(view) = view else { return true };
    if is_behind_player_heading(p, player_pos, view.forward) {
        return false;
    }
    let v = (view.viewport)(p);
    if v[2] <= 0.0 {
        return true;
    }
    let dx = p[0] - player_pos[0];
    let dz = p[2] - player_pos[2];
    let flat_sq = dx * dx + dz * dz;
    if v[0] >= -margin && v[0] <= 1.0 + margin && v[1] >= -margin && v[1] <= 1.0 + margin {
        return flat_sq > view.reveal_distance * view.reveal_distance;
    }
    if flat_sq > visible_distance * visible_distance {
        return true;
    }
    if !(v[0] < -margin) && !(v[0] > 1.0 + margin) && !(v[1] < -margin) {
        return v[1] > 1.0 + margin;
    }
    true
}
