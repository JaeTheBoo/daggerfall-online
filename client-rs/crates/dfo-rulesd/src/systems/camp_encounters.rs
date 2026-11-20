//! `src/systems/campEncounters.js`: the wilderness's camps and packs - a group of one faction come across 100-150 m
//! off the player's sight line. The rolls (chance, kind, size, members) and the anchor's place.
//!
//! The host's parts stay outside: the GPS reading (`playerReading`, a world read) and the table door's mod selectors
//! (`encounterTable`) come in as `table_of`; its default is the classic tables. `amGroupRollOwner` is dfo-sea's.
//! The client decides here (CLIENT-DECIDES): which foes come and how many, on the page's own die.

use dfo_motor::jsmath::{cos, floor, sin};
use dfo_sysa::encounters::{choose_random_enemy, resolve_encounter_table_index, EncounterCtx, ENCOUNTER_TABLES};

const MAX_SEED_ATTEMPTS: usize = 4;
pub const MIN_CAMP_SPAWN_DISTANCE: f64 = 100.0;
pub const MAX_CAMP_SPAWN_DISTANCE: f64 = 150.0;
pub const CAMP_SIGHT_RADIUS: f64 = 60.0;
pub const CAMP_SIZE: [f64; 2] = [3.0, 5.0];
pub const PACK_SIZE: [f64; 2] = [2.0, 4.0];
pub const CAMP_SPACING: f64 = 3.0;
pub const PACK_SPACING: f64 = 6.0;
pub const CAMP_ALERT_RADIUS: f64 = CAMP_SPACING * 3.0;
pub const PACK_ALERT_RADIUS: f64 = PACK_SPACING * 2.0;
pub const CAMP_WINDOW_REAL_MINUTES: f64 = 15.0;
/// `src/systems/worldTick.js` CLASSIC_MINUTES_PER_SECOND.
pub const CLASSIC_MINUTES_PER_SECOND: f64 = 12.0 / 60.0;
pub const CAMP_CHANCE: f64 = 0.05;
pub const CAMP_CHANCE_ON_CHUNK_LOAD: f64 = 0.5;
pub const CAMP_GROUPS_ON_CHUNK_LOAD: usize = 3;
pub const CAMP_GROUP_BEARINGS: [f64; 3] = [0.0, 90.0, 270.0];
pub const GROUP_ROLL_RADIUS: f64 = 100.0;

/// `CAMP_WINDOW_MINUTES`: a camp may come once in this many game minutes.
pub fn camp_window_minutes() -> f64 {
    CAMP_WINDOW_REAL_MINUTES * 60.0 * CLASSIC_MINUTES_PER_SECOND
}

/// `src/characters/mobile/mobileFactions.js` FACTIONS: the faction each mobile id groups with (SOLITARY_TYPES have none).
const FACTIONS: [(&str, &[i64]); 8] = [
    ("BEASTPACK", &[0, 4, 5]),
    ("VERMIN", &[3, 6, 20]),
    ("ORC", &[7, 12, 21, 24]),
    ("FAE", &[8, 13, 22]),
    ("WEREBEAST", &[9, 14]),
    ("AQUATIC", &[11]),
    ("UNDEAD", &[15, 17, 18, 23, 28]),
    ("BANDIT", &[128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145]),
];
/// `NIGHT_ONLY_FACTIONS`.
pub const NIGHT_ONLY_FACTIONS: [&str; 2] = ["UNDEAD", "WEREBEAST"];

/// `factionOf(id)`: the faction a mobile id groups with, None for a solitary or unknown one.
pub fn faction_of(id: i64) -> Option<&'static str> {
    if dfo_sysb::nr::road_encounters::solitary(id as f64) {
        return None;
    }
    FACTIONS.iter().find(|(_, ids)| ids.contains(&id)).map(|(f, _)| *f)
}

/// `campAnchorSpot`: where a group stands - off the player's sight line (or on `bearing_degrees`, NaN for none),
/// `min..max` m out, on the ground there (None off the built ground).
#[allow(clippy::too_many_arguments)]
pub fn camp_anchor_spot(
    feet: [f64; 3],
    yaw_rad: f64,
    fov_degrees: f64,
    ground_at: &dyn Fn(f64, f64) -> f64,
    min_distance: f64,
    max_distance: f64,
    rolls: &mut dyn FnMut() -> f64,
    bearing_degrees: f64,
) -> Option<[f64; 3]> {
    let yaw_degrees = if bearing_degrees.is_finite() {
        bearing_degrees + rolls() * 4.0 - 2.0
    } else {
        let side = fov_degrees + rolls() * 4.0;
        if rolls() > 0.5 {
            -side
        } else {
            side
        }
    };
    let yaw = yaw_rad + (yaw_degrees * std::f64::consts::PI) / 180.0;
    let dist = min_distance + rolls() * (max_distance - min_distance);
    let x = feet[0] + sin(yaw) * dist;
    let z = feet[2] + cos(yaw) * dist;
    let y = ground_at(x, z);
    y.is_finite().then_some([x, y, z])
}

/// `campWindowOpen(gameMinutes)`.
pub fn camp_window_open(game_minutes: f64) -> bool {
    floor(game_minutes) % camp_window_minutes() == 0.0
}
pub fn roll_camp_chance(roll01: f64) -> bool {
    roll01 < CAMP_CHANCE
}
pub fn roll_camp_kind(roll01: f64) -> &'static str {
    if roll01 < 0.5 {
        "camp"
    } else {
        "pack"
    }
}
pub fn roll_camp_chance_on_chunk_load(roll01: f64) -> bool {
    roll01 < CAMP_CHANCE_ON_CHUNK_LOAD
}

/// `campGroupBearings(fov, n)`: front, right, left - or `n` spread round.
pub fn camp_group_bearings(n: usize) -> Vec<f64> {
    if n <= CAMP_GROUP_BEARINGS.len() {
        return CAMP_GROUP_BEARINGS[..n.max(1)].to_vec();
    }
    (0..n).map(|k| (k as f64 * 360.0) / n as f64).collect()
}

/// A group to stand.
#[derive(Debug, Clone, PartialEq)]
pub struct CampGroup {
    pub kind: &'static str,
    pub mobile_types: Vec<i64>,
    pub spacing: f64,
    pub alert_radius: f64,
    pub min_distance: f64,
    pub max_distance: f64,
    /// Set by the chunk load's several groups.
    pub bearing_degrees: Option<f64>,
}

/// The classic table at `index` (the table door with no mod selector).
pub fn classic_table(index: i64) -> Option<Vec<i64>> {
    usize::try_from(index).ok().and_then(|i| ENCOUNTER_TABLES.get(i)).map(|t| t.to_vec())
}

/// `rollGroupComposition(ctx, rolls)`: the group's kind, size and members, one faction's; None where nothing spawns.
/// `size` a caller's fixed size (None: rolled); `table_of` the table door.
pub fn roll_group_composition(
    ctx: &EncounterCtx,
    size: Option<f64>,
    table_of: &dyn Fn(i64) -> Option<Vec<i64>>,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<CampGroup> {
    let m = ctx.sky_minutes.filter(|v| v.is_finite()).unwrap_or(ctx.game_minutes);
    let time_of_day = ((m % 1440.0) + 1440.0) % 1440.0;
    let is_day = (360.0..=1080.0).contains(&time_of_day);
    let mut roll_ctx = EncounterCtx { is_day, ..ctx.clone() };
    let idx = resolve_encounter_table_index(&roll_ctx);
    roll_ctx.table = match idx {
        Some(i) => ctx.table.clone().or_else(|| table_of(i)),
        None => None,
    };
    let sized = size.filter(|s| s.fract() == 0.0 && *s >= 1.0);
    let lone = sized == Some(1.0);
    let mut seed = -1;
    for _ in 0..MAX_SEED_ATTEMPTS {
        let m = choose_random_enemy(&roll_ctx, rolls);
        if m == -1 {
            return None;
        }
        if dfo_sysb::nr::road_encounters::solitary(m as f64) && !lone {
            continue;
        }
        if is_day && faction_of(m).is_some_and(|f| NIGHT_ONLY_FACTIONS.contains(&f)) {
            continue;
        }
        seed = m;
        break;
    }
    if seed == -1 {
        return None;
    }
    let kind = roll_camp_kind(rolls());
    let [lo, hi] = if kind == "camp" { CAMP_SIZE } else { PACK_SIZE };
    let rolled = lo + floor(rolls() * (hi - lo + 1.0));
    let n = sized.unwrap_or(rolled);
    let mut mobile_types = vec![seed];
    let theme = faction_of(seed);
    let pool: Vec<i64> = match (theme, &roll_ctx.table) {
        (Some(t), Some(table)) => table.iter().copied().filter(|&id| faction_of(id) == Some(t)).collect(),
        _ => Vec::new(),
    };
    let mut i = 1.0;
    while i < n {
        mobile_types.push(if pool.is_empty() { seed } else { pool[floor(rolls() * pool.len() as f64) as usize] });
        i += 1.0;
    }
    let camp = kind == "camp";
    Some(CampGroup {
        kind,
        mobile_types,
        spacing: if camp { CAMP_SPACING } else { PACK_SPACING },
        alert_radius: if camp { CAMP_ALERT_RADIUS } else { PACK_ALERT_RADIUS },
        min_distance: MIN_CAMP_SPAWN_DISTANCE,
        max_distance: MAX_CAMP_SPAWN_DISTANCE,
        bearing_degrees: None,
    })
}

fn gate_ok(ctx: &EncounterCtx) -> bool {
    !(ctx.inside || ctx.in_location_rect || ctx.prevent_enemy_spawns)
}

/// `rollCampEncounter(ctx, rolls)`: on the window's minute, a group (ctx read as the player's own).
pub fn roll_camp_encounter(
    ctx: &EncounterCtx,
    table_of: &dyn Fn(i64) -> Option<Vec<i64>>,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<CampGroup> {
    if !gate_ok(ctx) || !camp_window_open(ctx.game_minutes) {
        return None;
    }
    roll_group_composition(ctx, None, table_of, rolls)
}

/// `rollCampEncounterOnChunkLoad(ctx, rolls)`: on a new chunk, half the time a group.
pub fn roll_camp_encounter_on_chunk_load(
    ctx: &EncounterCtx,
    table_of: &dyn Fn(i64) -> Option<Vec<i64>>,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<CampGroup> {
    if !gate_ok(ctx) || !roll_camp_chance_on_chunk_load(rolls()) {
        return None;
    }
    roll_group_composition(ctx, None, table_of, rolls)
}

/// `rollCampEncountersOnChunkLoad(ctx, rolls, { groups })`: on a new chunk, half the time up to `groups` groups,
/// each on its own bearing; None for none.
pub fn roll_camp_encounters_on_chunk_load(
    ctx: &EncounterCtx,
    table_of: &dyn Fn(i64) -> Option<Vec<i64>>,
    rolls: &mut dyn FnMut() -> f64,
    groups: usize,
) -> Option<Vec<CampGroup>> {
    if !gate_ok(ctx) || !roll_camp_chance_on_chunk_load(rolls()) {
        return None;
    }
    let bearings = camp_group_bearings(groups);
    let mut out = Vec::new();
    for g in 0..groups {
        if let Some(mut hit) = roll_group_composition(ctx, None, table_of, rolls) {
            hit.bearing_degrees = Some(bearings.get(g).copied().unwrap_or(f64::NAN));
            out.push(hit);
        }
    }
    (!out.is_empty()).then_some(out)
}
