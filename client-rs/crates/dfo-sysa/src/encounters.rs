//! `src/systems/encounters.js`: RandomEncounters.cs, PlayerEntity.IntermittentEnemySpawn and FormulaHelper.RollRandomSpawn_*
//! verbatim, the passive watch's rolls, the enemy alert and GameManager.AreEnemiesNearby. The table is DFU's 45 lists
//! of 20 mobile ids (`src/characters/encounterTables.js`); a mod's table selector (`src/characters/encounterTableDoor.js`) is the host's to apply.
//! CLIENT-DECIDES: the page rolls which foe spawns and when.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's `!(a > b)` reads NaN as false; kept as written

use serde_json::Value;

use crate::js::{jsmath, truthy};

/// `ENCOUNTER_TABLES`: 0-18 by dungeon type, 19 underwater, 20-37 by climate, place and hour, 39-44 by building.
pub const ENCOUNTER_TABLES: [[i64; 20]; 45] = [
    [0, 15, 3, 0, 15, 3, 19, 15, 6, 17, 18, 17, 17, 18, 18, 23, 23, 28, 30, 32],
    [0, 3, 7, 12, 4, 7, 15, 7, 12, 5, 16, 21, 6, 21, 24, 20, 27, 20, 21, 24],
    [144, 136, 0, 4, 141, 133, 3, 129, 8, 145, 144, 136, 143, 24, 141, 23, 129, 21, 144, 28],
    [3, 0, 134, 15, 135, 6, 133, 6, 143, 138, 37, 138, 139, 17, 133, 36, 23, 18, 17, 135],
    [3, 1, 132, 140, 131, 15, 13, 140, 19, 140, 21, 22, 23, 27, 29, 140, 25, 26, 34, 31],
    [0, 3, 4, 6, 15, 6, 133, 7, 12, 16, 138, 16, 144, 38, 36, 26, 138, 28, 133, 30],
    [0, 3, 4, 5, 4, 6, 7, 9, 143, 13, 14, 16, 20, 21, 18, 144, 140, 143, 34, 32],
    [1, 3, 128, 131, 13, 133, 10, 37, 35, 36, 10, 27, 131, 129, 29, 26, 130, 128, 25, 31],
    [0, 0, 3, 6, 9, 133, 15, 15, 18, 19, 23, 18, 28, 23, 28, 28, 30, 28, 30, 30],
    [1, 128, 131, 130, 17, 128, 131, 37, 130, 38, 35, 36, 22, 27, 131, 32, 128, 131, 32, 33],
    [0, 144, 3, 13, 3, 13, 15, 6, 135, 13, 20, 21, 133, 13, 136, 28, 29, 13, 29, 31],
    [0, 3, 144, 7, 15, 6, 12, 9, 145, 14, 17, 16, 145, 18, 23, 144, 145, 32, 33, 30],
    [0, 3, 3, 6, 15, 2, 142, 6, 20, 136, 13, 6, 138, 18, 19, 6, 23, 6, 139, 32],
    [0, 4, 5, 7, 16, 12, 20, 16, 14, 16, 24, 20, 21, 16, 27, 26, 34, 16, 24, 25],
    [0, 3, 8, 135, 20, 9, 145, 13, 6, 22, 131, 10, 133, 128, 145, 28, 130, 138, 33, 31],
    [144, 143, 0, 3, 144, 8, 136, 141, 9, 143, 141, 14, 6, 144, 28, 136, 143, 30, 131, 33],
    [3, 1, 5, 5, 143, 35, 13, 14, 16, 18, 20, 36, 35, 128, 36, 23, 27, 26, 31, 33],
    [0, 3, 6, 15, 20, 138, 20, 17, 1, 18, 20, 22, 23, 132, 20, 133, 29, 20, 27, 31],
    [0, 0, 3, 0, 138, 3, 15, 3, 7, 141, 7, 1, 7, 1, 17, 19, 134, 136, 0, 0],
    [11, 11, 15, 11, 11, 41, 41, 11, 17, 41, 11, 38, 11, 41, 42, 41, 42, 17, 23, 18],
    [0, 3, 138, 139, 9, 136, 14, 144, 138, 137, 136, 135, 130, 128, 144, 138, 7, 28, 20, 139],
    [0, 5, 5, 8, 10, 34, 13, 16, 136, 20, 21, 139, 138, 144, 24, 129, 134, 136, 139, 145],
    [3, 3, 5, 6, 7, 133, 139, 9, 13, 14, 19, 20, 35, 24, 36, 144, 133, 28, 145, 34],
    [0, 3, 136, 7, 139, 129, 9, 145, 14, 144, 128, 131, 135, 138, 140, 141, 144, 143, 136, 139],
    [4, 2, 136, 7, 10, 13, 12, 16, 145, 21, 140, 141, 143, 24, 36, 136, 142, 28, 145, 139],
    [3, 4, 2, 8, 139, 142, 9, 34, 12, 16, 18, 21, 131, 22, 130, 23, 129, 28, 142, 145],
    [0, 138, 0, 3, 133, 3, 13, 14, 134, 143, 136, 138, 144, 141, 139, 130, 133, 28, 144, 145],
    [0, 4, 5, 6, 138, 13, 136, 16, 142, 20, 144, 145, 138, 143, 142, 141, 137, 134, 128, 129],
    [3, 3, 5, 6, 129, 136, 9, 13, 14, 16, 18, 20, 9, 5, 23, 139, 27, 133, 144, 130],
    [0, 135, 138, 140, 131, 134, 136, 144, 133, 138, 137, 142, 141, 28, 143, 144, 128, 129, 139, 145],
    [0, 1, 4, 5, 8, 10, 34, 16, 138, 20, 144, 131, 133, 136, 145, 130, 140, 138, 143, 133],
    [3, 4, 5, 6, 17, 9, 14, 13, 18, 20, 144, 133, 4, 143, 139, 130, 134, 133, 32, 139],
    [0, 3, 135, 134, 136, 141, 9, 137, 14, 144, 130, 135, 140, 136, 133, 139, 138, 28, 145, 130],
    [0, 4, 2, 7, 8, 34, 12, 14, 16, 141, 21, 134, 143, 24, 130, 139, 142, 136, 145, 129],
    [3, 4, 6, 17, 133, 145, 9, 34, 14, 16, 142, 22, 129, 140, 134, 136, 142, 133, 145, 131],
    [3, 133, 135, 17, 136, 140, 14, 143, 18, 131, 144, 139, 23, 145, 130, 138, 136, 28, 143, 30],
    [1, 4, 2, 6, 8, 10, 34, 13, 16, 131, 21, 22, 145, 24, 36, 130, 139, 141, 142, 145],
    [3, 4, 6, 17, 15, 9, 34, 14, 16, 37, 18, 35, 6, 23, 25, 36, 27, 28, 30, 32],
    [0, 0, 138, 0, 0, 3, 3, 17, 18, 0, 139, 3, 136, 0, 3, 0, 3, 0, 0, 28],
    [138, 144, 135, 144, 135, 134, 144, 137, 135, 136, 138, 144, 135, 133, 136, 144, 135, 138, 144, 136],
    [128, 1, 130, 132, 133, 129, 128, 131, 130, 132, 35, 129, 128, 131, 130, 133, 129, 128, 29, 130],
    [140, 140, 145, 140, 140, 140, 140, 145, 140, 140, 140, 140, 140, 145, 140, 140, 140, 140, 140, 145],
    [144, 141, 134, 129, 145, 144, 145, 144, 141, 134, 129, 145, 144, 145, 144, 141, 129, 145, 144, 145],
    [134, 144, 136, 138, 144, 129, 135, 136, 140, 128, 133, 137, 144, 134, 132, 131, 138, 28, 136, 144],
    [0, 0, 135, 138, 134, 140, 134, 132, 136, 140, 135, 138, 134, 136, 142, 135, 138, 134, 140, 136],
];

/// `CLIMATE_TABLE`: the climate family's [in-rect night, wild day, wild night] tables.
pub fn climate_table(climate: f64) -> Option<[i64; 3]> {
    match climate as i64 {
        _ if climate.fract() != 0.0 => None,
        224 | 225 => Some([20, 21, 22]),
        226 => Some([23, 24, 25]),
        227 => Some([26, 27, 28]),
        229 => Some([29, 30, 31]),
        228 | 230 | 231 => Some([32, 33, 34]),
        232 => Some([35, 36, 37]),
        _ => None,
    }
}

/// `BUILDING_TABLE`: a building type's table, 39 for any other.
pub fn building_table(t: f64) -> i64 {
    match t as i64 {
        _ if t.fract() != 0.0 => 39,
        11 => 40,
        14 => 41,
        16 | 17 => 42,
        18 => 43,
        19 => 44,
        _ => 39,
    }
}

pub const MIN_DUNGEON_SPAWN_DISTANCE: f64 = 8.0;
pub const MIN_LOCATION_SPAWN_DISTANCE: f64 = 10.0;
pub const MIN_WILDERNESS_SPAWN_DISTANCE: f64 = 10.0;

/// A spawner's arguments: CreateFoeSpawner's distances and its line-of-sight flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnerArm {
    pub min_distance: f64,
    pub max_distance: f64,
    pub line_of_sight_check: bool,
}
pub const ARM_LOCATION_NIGHT: SpawnerArm =
    SpawnerArm { min_distance: 10.0, max_distance: 20.0, line_of_sight_check: true };
pub const ARM_WILDERNESS: SpawnerArm = SpawnerArm { min_distance: 10.0, max_distance: 20.0, line_of_sight_check: true };
pub const ARM_DUNGEON_REST: SpawnerArm =
    SpawnerArm { min_distance: 8.0, max_distance: 20.0, line_of_sight_check: false };
pub const ARM_CITY_GUARDS: SpawnerArm =
    SpawnerArm { min_distance: 12.8, max_distance: 51.2, line_of_sight_check: true };

/// `timeForSpawn(gameMinutes)`: twelve minutes in every 144.
pub fn time_for_spawn(game_minutes: f64) -> bool {
    (game_minutes / 12.0).trunc() % 12.0 == 0.0
}

pub fn roll_location_night(roll01: f64) -> f64 {
    (roll01 * 24.0).floor()
}
pub fn roll_wilderness_day(roll01: f64) -> f64 {
    (roll01 * 36.0).floor()
}
pub fn roll_wilderness_night(roll01: f64) -> f64 {
    (roll01 * 24.0).floor()
}
/// `rollDungeon(enemyAlertActive, roll01)`: rolls only under an alert.
pub fn roll_dungeon(alert: bool, roll01: f64) -> f64 {
    if alert {
        (roll01 * 36.0).floor()
    } else {
        1.0
    }
}

/// A roll's place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EncounterCtx {
    pub underwater: bool,
    pub dungeon_type: Option<f64>,
    pub building_type: Option<f64>,
    pub climate_index: Option<f64>,
    /// TESA-BIOME: past the Bay a pixel's own biome's band, before its climate's.
    pub fauna: Option<[i64; 3]>,
    pub in_location_rect: bool,
    pub is_day: bool,
    pub player_level: Option<f64>,
    /// A table the caller hands in (the camps' one table).
    pub table: Option<Vec<i64>>,
    pub inside: bool,
    pub in_dungeon: bool,
    pub is_resting: bool,
    pub enemy_alert_active: bool,
    pub game_minutes: f64,
    pub sky_minutes: Option<f64>,
    pub prevent_enemy_spawns: bool,
    pub rest_asks: Option<f64>,
}

/// `resolveEncounterTableIndex(ctx)`: a table index, or `None` (a town by day, an unknown climate).
pub fn resolve_encounter_table_index(ctx: &EncounterCtx) -> Option<i64> {
    if ctx.underwater {
        return Some(19);
    }
    if let Some(d) = ctx.dungeon_type {
        return Some(d as i64);
    }
    if let Some(b) = ctx.building_type {
        return Some(building_table(b));
    }
    let band = ctx.fauna.or_else(|| ctx.climate_index.and_then(climate_table))?;
    if ctx.in_location_rect {
        return if ctx.is_day { None } else { Some(band[0]) };
    }
    Some(if ctx.is_day { band[1] } else { band[2] })
}

/// `chooseRandomEnemy(ctx, rolls)`: a mobile id, or -1 where the place has no encounters.
pub fn choose_random_enemy(ctx: &EncounterCtx, rolls: &mut dyn FnMut() -> f64) -> i64 {
    let Some(idx) = resolve_encounter_table_index(ctx) else { return -1 };
    let table: Option<&[i64]> = match &ctx.table {
        Some(t) => Some(t),
        None => usize::try_from(idx).ok().and_then(|i| ENCOUNTER_TABLES.get(i)).map(|t| &t[..]),
    };
    let roll = (rolls() * 100.0).floor() + 1.0;
    let level = ctx.player_level.unwrap_or(1.0);
    let (mut min, mut max);
    if roll > 80.0 {
        if roll > 95.0 {
            if level <= 5.0 {
                min = 0.0;
                max = level + 2.0;
            } else {
                min = 0.0;
                max = 19.0;
            }
        } else {
            min = 0.0;
            max = level + 1.0;
        }
    } else {
        min = level - 3.0;
        max = level + 3.0;
    }
    if min < 0.0 {
        min = 0.0;
        max = 5.0;
    }
    if max > 19.0 {
        min = 14.0;
        max = 19.0;
    }
    let Some(table) = table else { return -1 };
    if max + 1.0 > table.len() as f64 {
        max = table.len() as f64 - 1.0;
        min = if max >= 5.0 { max - 5.0 } else { (rolls() * max).floor() };
    }
    let i = min + (rolls() * (max + 1.0 - min)).floor();
    if i >= 0.0 {
        table.get(i as usize).copied().unwrap_or(-1)
    } else {
        -1
    }
}

/// `quietNights`: while a party member's night is carried, the rest rolls no ambush. Re-entrant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuietNights(u32);

impl QuietNights {
    pub fn quiet<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.0 += 1;
        let out = f(self);
        self.0 -= 1;
        out
    }
    pub fn is_quiet(&self) -> bool {
        self.0 > 0
    }
}

/// A spawn the minute owes: the mobile and the spawner's arm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spawn {
    pub mobile_type: i64,
    pub arm: SpawnerArm,
}

/// `intermittentEnemySpawn(ctx, rolls)` for one caught-up minute, the GPS's reading the host's (`playerReading`).
/// A rough rest asks `restAsks` times; the first spawn is taken.
pub fn intermittent_enemy_spawn(
    ctx: &EncounterCtx,
    quiet: &QuietNights,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Spawn> {
    if quiet.is_quiet() {
        return None;
    }
    let asks = match ctx.rest_asks {
        Some(a) if a.is_finite() => jsmath::max(1.0, a.trunc()),
        _ => 1.0,
    };
    let mut i = 0.0;
    while i < asks {
        if let Some(s) = spawn_once(ctx, rolls) {
            return Some(s);
        }
        i += 1.0;
    }
    None
}

fn spawn_once(ctx: &EncounterCtx, rolls: &mut dyn FnMut() -> f64) -> Option<Spawn> {
    if !time_for_spawn(ctx.game_minutes) || ctx.prevent_enemy_spawns {
        return None;
    }
    let clock = match ctx.sky_minutes {
        Some(m) if m.is_finite() => m,
        _ => ctx.game_minutes,
    };
    let tod = ((clock % 1440.0) + 1440.0) % 1440.0;
    if !ctx.inside {
        if ctx.in_location_rect {
            #[allow(clippy::manual_range_contains)] // NaN reads as day, as the JS's two compares do
            let night = tod < 360.0 || tod > 1080.0;
            if night && roll_location_night(rolls()) == 0.0 {
                let m = choose_random_enemy(&EncounterCtx { is_day: false, ..ctx.clone() }, rolls);
                if m != -1 {
                    return Some(Spawn { mobile_type: m, arm: ARM_LOCATION_NIGHT });
                }
            }
            return None;
        }
        let day = (360.0..=1080.0).contains(&tod);
        let r = if day { roll_wilderness_day(rolls()) } else { roll_wilderness_night(rolls()) };
        if r != 0.0 {
            return None;
        }
        let m = choose_random_enemy(&EncounterCtx { is_day: day, ..ctx.clone() }, rolls);
        return (m != -1).then_some(Spawn { mobile_type: m, arm: ARM_WILDERNESS });
    }
    if ctx.in_dungeon && ctx.is_resting && roll_dungeon(ctx.enemy_alert_active, rolls()) == 0.0 {
        let m = choose_random_enemy(ctx, rolls);
        if m != -1 {
            return Some(Spawn { mobile_type: m, arm: ARM_DUNGEON_REST });
        }
    }
    None
}

pub const PASSIVE_GUARD_LEGAL_REP: f64 = -10.0;
pub const PASSIVE_GUARD_LOW_REP_CHANCE: f64 = 5.0;
pub const PASSIVE_GUARD_BANISHED_CHANCE: f64 = 10.0;
pub const SEVERE_PUNISHMENT_BANISHED: i32 = 1;
pub const SEVERE_PUNISHMENT_EXECUTED: i32 = 2;

/// `passiveGuardSpawns({ legalRep, severePunishmentFlags }, rolls)`: the watch calls one caught-up minute owes, 0 to 2.
pub fn passive_guard_spawns(legal_rep: f64, severe_flags: f64, rolls: &mut dyn FnMut() -> f64) -> u32 {
    let dice = |c: f64, r: f64| (r * 100.0).floor() < c;
    let mut n = 0;
    if legal_rep < PASSIVE_GUARD_LEGAL_REP && dice(PASSIVE_GUARD_LOW_REP_CHANCE, rolls()) {
        n += 1;
    }
    if crate::js::to_int32(severe_flags) & SEVERE_PUNISHMENT_BANISHED != 0
        && dice(PASSIVE_GUARD_BANISHED_CHANCE, rolls())
    {
        n += 1;
    }
    n
}

/// The enemy alert's eight-hour decay.
pub const ALERT_DECAY_MINUTES: f64 = 480.0;

/// The alert as the entity carries it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnemyAlert {
    pub active: bool,
    pub last_time: Option<f64>,
}

impl EnemyAlert {
    /// `setEnemyAlert(entity, alert, gameMinutes)`.
    pub fn set(&mut self, alert: bool, game_minutes: f64) {
        self.active = alert;
        if alert {
            self.last_time = Some(game_minutes);
        }
    }
    /// `decayEnemyAlert(entity, gameMinutes)`.
    pub fn decay(&mut self, game_minutes: f64) {
        if self.active && game_minutes - self.last_time.unwrap_or(0.0) > ALERT_DECAY_MINUTES {
            self.set(false, 0.0);
        }
    }
}

/// The resting test's shorter distance.
pub const RESTING_DISTANCE: f64 = 12.0;
/// `src/world/meshReader.js` GLOBAL_SCALE and the classic spawn band's exterior reach.
pub const GLOBAL_SCALE: f64 = 0.025;
pub const CLASSIC_SPAWN_DESPAWN_EXTERIOR: f64 = 4096.0 * GLOBAL_SCALE;

fn ai(f: &Value) -> Option<&Value> {
    f.get("ai").filter(|a| truthy(a))
}
fn on(v: Option<&Value>) -> bool {
    v.is_some_and(truthy)
}

/// `foeHostile(f)`: a live foe, unpacified (`isHostile ?? true`), not of the player's team.
pub fn foe_hostile(f: &Value) -> bool {
    let Some(a) = ai(f).filter(|_| truthy(f) && !on(f.get("dead"))) else { return false };
    let hostile = a.get("isHostile").filter(|v| !v.is_null()).is_none_or(truthy);
    let e = f.get("entity");
    let team = e
        .and_then(|e| e.get("mobileTeam"))
        .filter(|v| !v.is_null())
        .or_else(|| e.and_then(|e| e.get("basics")).and_then(|b| b.get("team")).filter(|v| !v.is_null()));
    hostile && team.and_then(Value::as_str) != Some("PlayerAlly")
}

/// `foeAlerted(f)`: hostile, its target me, and seeing me or still hunting me blind.
pub fn foe_alerted(f: &Value) -> bool {
    foe_hostile(f)
        && ai(f).is_some_and(|a| {
            a.get("targetIsLocalPlayer") == Some(&Value::Bool(true))
                && (on(a.get("detected")) || a.get("giveUpTimer").and_then(Value::as_f64).unwrap_or(0.0) > 0.0)
        })
}

/// `areEnemiesNearby(foes, { resting, includingPacified })`.
pub fn are_enemies_nearby(foes: &[Value], resting: bool, including_pacified: bool) -> bool {
    for f in foes {
        if !truthy(f) || on(f.get("dead")) {
            continue;
        }
        let Some(a) = ai(f) else { continue };
        if on(a.get("unreachable")) {
            continue;
        }
        let can_see =
            on(a.get("detected")) && on(a.get("inSight")) && a.get("targetIsLocalPlayer") != Some(&Value::Bool(false));
        let dist = a
            .get("_distLocal")
            .filter(|v| !v.is_null())
            .or_else(|| a.get("_dist").filter(|v| !v.is_null()))
            .map_or(f64::INFINITY, |v| v.as_f64().unwrap_or(f64::NAN));
        if resting && !can_see && dist > RESTING_DISTANCE {
            continue;
        }
        if !(can_see || on(a.get("wouldBeSpawned"))) {
            continue;
        }
        if including_pacified || foe_hostile(f) {
            return true;
        }
    }
    false
}

/// `src/characters/enemy/enemyMotor.js` wouldBeSpawnedInClassic for the open world (no Y test outdoors), not yet spawned.
pub fn would_be_spawned_outdoors(distance: f64, y_diff: f64) -> bool {
    if distance >= 1094.0 * GLOBAL_SCALE {
        return false;
    }
    let y = y_diff.abs();
    let xz = jsmath::sqrt(jsmath::max(0.0, distance * distance - y * y));
    xz <= CLASSIC_SPAWN_DESPAWN_EXTERIOR
}

/// `fightNear(foes, feet)`: AreEnemiesNearby, or a hostile foe within the classic spawn band of my feet.
pub fn fight_near(foes: &[Value], feet: Option<[f64; 3]>) -> bool {
    if are_enemies_nearby(foes, false, false) {
        return true;
    }
    let Some(feet) = feet else { return false };
    for f in foes {
        if !foe_hostile(f) {
            continue;
        }
        let Some(a) = ai(f) else { continue };
        if on(a.get("unreachable")) {
            continue;
        }
        let Some(p) = a.get("feet").filter(|v| truthy(v)) else { continue };
        let c = |i: usize| p.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        let (dx, dy, dz) = (c(0) - feet[0], c(1) - feet[1], c(2) - feet[2]);
        if would_be_spawned_outdoors(jsmath::hypot3(dx, dy, dz), dy) {
            return true;
        }
    }
    false
}
