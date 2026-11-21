//! The nearby objects (src/systems/nearbyObjects.js, DFU PlayerGPS): the town test the rest law reads, each thing's
//! flags, the scan a Detect spell reads, and its 0.33 s rebuild.

use crate::js::jsmath;
use dfo_combat::damage::rules::enemy_entity_group;

/// `NEARBY` (PlayerGPS.NearbyObjectFlags).
pub mod flag {
    pub const NONE: u32 = 0;
    pub const ENEMY: u32 = 1;
    pub const TREASURE: u32 = 2;
    pub const MAGIC: u32 = 4;
    pub const UNDEAD: u32 = 8;
    pub const DAEDRA: u32 = 16;
    pub const HUMANOID: u32 = 32;
    pub const ANIMAL: u32 = 64;
}

/// The rebuild's interval (seconds).
pub const REFRESH_NEARBY_OBJECTS_INTERVAL: f64 = 0.33;
/// The scan's range by default.
pub const NEARBY_DEFAULT_MAX_RANGE: f64 = 14.0;
/// The seven town types (LOCATION_TYPES TownCity, TownHamlet, TownVillage, HomeFarms, HomeWealthy, Tavern,
/// ReligionTemple).
pub const TOWN_LOCATION_TYPES: [f64; 7] = [0.0, 1.0, 2.0, 3.0, 8.0, 6.0, 5.0];

/// `isPlayerInTown(locationType, opts)` (PlayerGPS.IsPlayerInTown): `must_be_outside` is false the moment the player
/// steps through a door.
pub fn is_player_in_town(
    location_type: f64,
    must_be_in_location_rect: bool,
    must_be_outside: bool,
    in_location_rect: bool,
    inside: bool,
) -> bool {
    TOWN_LOCATION_TYPES.contains(&location_type)
        && !(must_be_in_location_rect && !in_location_rect)
        && !(must_be_outside && inside)
}

/// `enemyCareerIndex(id)` for the classic table: a class's id - 128, a monster's its id (a mod's enemy is not ported).
pub fn enemy_career_index(id: f64) -> f64 {
    if (128.0..=146.0).contains(&id) && id.fract() == 0.0 {
        id - 128.0
    } else {
        id
    }
}

/// `enemyGroupOf(mobileType)`: the group's flag of its career (class enemies collide into the monster careers).
pub fn enemy_group_of(mobile_type: f64) -> u32 {
    match enemy_entity_group(enemy_career_index(mobile_type)) as i64 {
        0 => flag::UNDEAD,
        1 => flag::DAEDRA,
        2 => flag::HUMANOID,
        3 => flag::ANIMAL,
        _ => flag::NONE,
    }
}

/// A thing a scan measures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NearbyRec {
    pub pos: [f64; 3],
    pub mobile_type: f64,
    pub civilian: bool,
    /// Live effects on it (`effectCount`).
    pub effect_count: f64,
    /// Items in it (`itemCount`), for loot.
    pub item_count: f64,
    /// `active !== false`.
    pub active: bool,
}

/// `entityFlags(rec)` (GetEntityFlags): a civilian is Humanoid alone; any live effect adds Magic.
pub fn entity_flags(rec: &NearbyRec) -> u32 {
    let mut r = if rec.civilian { flag::HUMANOID } else { flag::ENEMY | enemy_group_of(rec.mobile_type) };
    if rec.effect_count > 0.0 {
        r |= flag::MAGIC;
    }
    r
}

/// `lootFlags(rec)` (GetLootFlags): non-empty containers only.
pub fn loot_flags(rec: &NearbyRec) -> u32 {
    if rec.item_count > 0.0 {
        flag::TREASURE
    } else {
        flag::NONE
    }
}

/// One nearby object: which input it came from (`index` into entities, then loot), where, how far, its flags.
#[derive(Clone, Debug, PartialEq)]
pub struct NearbyObject {
    pub index: usize,
    pub pos: [f64; 3],
    pub distance: f64,
    pub flags: u32,
    pub active: bool,
}

/// `updateNearbyObjects(playerPos, { entities, loot })`: entities first, then loot, measured from the player now.
pub fn update_nearby_objects(player: [f64; 3], entities: &[NearbyRec], loot: &[NearbyRec]) -> Vec<NearbyObject> {
    let one = |i: usize, r: &NearbyRec, flags: u32| NearbyObject {
        index: i,
        pos: r.pos,
        distance: jsmath::hypot3(player[0] - r.pos[0], player[1] - r.pos[1], player[2] - r.pos[2]),
        flags,
        active: r.active,
    };
    let mut out: Vec<NearbyObject> = entities.iter().enumerate().map(|(i, r)| one(i, r, entity_flags(r))).collect();
    out.extend(loot.iter().enumerate().map(|(i, r)| one(entities.len() + i, r, loot_flags(r))));
    out
}

/// `getNearbyObjects(list, flags, maxRange, active)`: None for a None query; every bit wanted, strictly in range.
pub fn get_nearby_objects(
    list: &[NearbyObject],
    flags: u32,
    max_range: f64,
    active: bool,
) -> Option<Vec<&NearbyObject>> {
    if flags == flag::NONE {
        return None;
    }
    Some(list.iter().filter(|o| o.flags & flags == flags && o.distance < max_range && o.active == active).collect())
}

/// `createNearbyScan(rebuild)`: the 0.33 s rebuild; the timer resets to 0 on fire.
#[derive(Clone, Debug, Default)]
pub struct NearbyScan {
    timer: f64,
    /// The last rebuild's list.
    pub list: Vec<NearbyObject>,
}

impl NearbyScan {
    /// `tick(dt)`: `rebuild` runs once the interval has passed.
    pub fn tick(&mut self, dt: f64, rebuild: impl FnOnce() -> Vec<NearbyObject>) -> &[NearbyObject] {
        self.timer += dt;
        if self.timer > REFRESH_NEARBY_OBJECTS_INTERVAL {
            self.list = rebuild();
            self.timer = 0.0;
        }
        &self.list
    }
    /// `reset()`: a scene change carries none of the last scene's objects.
    pub fn reset(&mut self) {
        self.timer = 0.0;
        self.list.clear();
    }
}

/// `DETECT_KIND_FLAG[kind]`: the flag each Detect effect scans with.
pub fn detect_kind_flag(kind: &str) -> Option<u32> {
    match kind {
        "detectMagic" => Some(flag::MAGIC),
        "detectEnemy" => Some(flag::ENEMY),
        "detectTreasure" => Some(flag::TREASURE),
        _ => None,
    }
}

/// `detectedMarkers(entity, list)`: each live Detect's matches as [x, z], an object two Detects match emitted twice.
/// `effects` are the entity's active effects, `(kind, ended)`.
pub fn detected_markers(effects: &[(&str, bool)], list: &[NearbyObject]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for &(kind, ended) in effects {
        let Some(f) = detect_kind_flag(kind).filter(|_| !ended) else { continue };
        for o in get_nearby_objects(list, f, NEARBY_DEFAULT_MAX_RANGE, true).unwrap_or_default() {
            out.push([o.pos[0], o.pos[2]]);
        }
    }
    out
}

/// `hasLiveDetector(entity)`.
pub fn has_live_detector(effects: &[(&str, bool)]) -> bool {
    effects.iter().any(|&(k, ended)| !ended && detect_kind_flag(k).is_some())
}
