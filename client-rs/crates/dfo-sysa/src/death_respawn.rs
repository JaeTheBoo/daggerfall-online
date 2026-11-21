//! `src/systems/deathRespawn.js`: online (and Project Legacy's offline rise) a death wakes the player at the nearest
//! temple, town or graveyard with half their health, and the revival ends what would kill them again at once: the fast
//! drains, the holds a foe had on them, the exposure that carried the death across it.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's `!(a > b)` reads NaN as false; kept as written

use serde_json::Value;

use crate::js::jsmath;

/// `LOCATION_TYPES` and `DUNGEON_TYPES` as the safe kinds read them.
pub const LT_TOWN_CITY: f64 = 0.0;
pub const LT_TOWN_HAMLET: f64 = 1.0;
pub const LT_TOWN_VILLAGE: f64 = 2.0;
pub const LT_RELIGION_TEMPLE: f64 = 5.0;
pub const LT_GRAVEYARD: f64 = 12.0;
pub const DT_CEMETERY: f64 = 18.0;

/// The safe kind a place is, in SAFE_KINDS' order: temple, city, graveyard.
pub fn safe_kind(location_type: Option<f64>, dungeon_type: Option<f64>) -> Option<&'static str> {
    let t = location_type?;
    if t == LT_RELIGION_TEMPLE {
        Some("temple")
    } else if t == LT_TOWN_CITY || t == LT_TOWN_HAMLET || t == LT_TOWN_VILLAGE {
        Some("city")
    } else if t == LT_GRAVEYARD && dungeon_type == Some(DT_CEMETERY) {
        Some("graveyard")
    } else {
        None
    }
}

/// `longitudeLatitudeToMapPixel(longitude, latitude)`: BAY-OWN: MAPS.BSA's own frame, 0..499 rows of the Bay's data.
pub fn longitude_latitude_to_map_pixel(longitude: f64, latitude: f64) -> [f64; 2] {
    [(longitude / 128.0).trunc(), 499.0 - (latitude / 128.0).trunc()]
}

/// A safe place found.
#[derive(Clone, Debug, PartialEq)]
pub struct SafeHit {
    pub kind: &'static str,
    /// The region's row, or -1 for a place no region's table holds.
    pub location_index: i64,
    pub map_pixel: [f64; 2],
}

/// A region's map table row as the search reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapRow {
    pub location_type: Option<f64>,
    pub dungeon_type: Option<f64>,
    pub longitude: f64,
    pub latitude: f64,
}

/// `nearestSafeLocation(mapTable, pixel, accept)`: the nearest of the three kinds over one region's table (`None` rows
/// are holes); `accept` may turn a hit down.
pub fn nearest_safe_location(
    table: &[Option<MapRow>],
    at: [f64; 2],
    accept: Option<&dyn Fn(&SafeHit) -> bool>,
) -> Option<SafeHit> {
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for (i, e) in table.iter().enumerate() {
        let Some(e) = e else { continue };
        let Some(kind) = safe_kind(e.location_type, e.dungeon_type) else { continue };
        let px = longitude_latitude_to_map_pixel(e.longitude, e.latitude);
        let (dx, dz) = (px[0] - at[0], px[1] - at[1]);
        let d2 = dx * dx + dz * dz;
        if d2 >= best_d {
            continue;
        }
        let hit = SafeHit { kind, location_index: i as i64, map_pixel: px };
        if accept.is_some_and(|a| !a(&hit)) {
            continue;
        }
        best_d = d2;
        best = Some(hit);
    }
    best
}

/// `nearestSafeLocationAnywhere(maps, pixel, accept)` over every region's table, in region order.
pub fn nearest_safe_location_anywhere(
    regions: &[Vec<Option<MapRow>>],
    at: [f64; 2],
    accept: Option<&dyn Fn(&SafeHit) -> bool>,
) -> Option<SafeHit> {
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for table in regions {
        let Some(hit) = nearest_safe_location(table, at, accept) else { continue };
        let (dx, dz) = (hit.map_pixel[0] - at[0], hit.map_pixel[1] - at[1]);
        let d2 = dx * dx + dz * dz;
        if d2 < best_d {
            best_d = d2;
            best = Some(hit);
        }
    }
    best
}

/// A place of the world's registry: `type` (or `locationType`), `dungeonType` and its pixel. TAMRIEL-WIDE: any pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub location_type: Option<f64>,
    pub dungeon_type: Option<f64>,
    pub px: f64,
    pub py: f64,
}

/// `nearestSafePlace(lists, pixel, accept)`: the nearest safe place over places no region's table holds; answers the
/// hit and which list and place it was.
pub fn nearest_safe_place(
    lists: &[Vec<Place>],
    at: [f64; 2],
    accept: Option<&dyn Fn(&SafeHit) -> bool>,
) -> Option<(SafeHit, usize, usize)> {
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for (l, list) in lists.iter().enumerate() {
        for (k, p) in list.iter().enumerate() {
            let Some(kind) = safe_kind(p.location_type, p.dungeon_type) else { continue };
            let (dx, dz) = (p.px - at[0], p.py - at[1]);
            let d2 = dx * dx + dz * dz;
            if d2 >= best_d {
                continue;
            }
            let hit = SafeHit { kind, location_index: -1, map_pixel: [p.px, p.py] };
            if accept.is_some_and(|a| !a(&hit)) {
                continue;
            }
            best_d = d2;
            best = Some((hit, l, k));
        }
    }
    best
}

/// `src/world/superDungeon/sdRealm.js` SD_REALM_TEXT.died: the Shattered Hour's own waking.
pub const SD_REALM_DIED: &str = "The Shattered Hour casts you out. You wake before the Abyss Dungeon's door.";

fn flavor(kind: &str) -> &'static [&'static str] {
    match kind {
        "temple" => &[
            "The temple priests found you at death\u{2019}s door and pulled you back through it. You wake on cool stone, a healer\u{2019}s hand still warm on your chest.",
            "The Divines were not ready for you yet. You wake on the temple steps, the chanting still fading from your ears.",
        ],
        "graveyard" => &[
            "You claw your way up through loose earth. It was not your grave. Not yet.",
            "You wake among the headstones, cold and very much alive, brushing the dirt from your clothes.",
        ],
        "dungeon" => &[
            "You wake in the open air, the dungeon door standing behind you and no memory of the walk out.",
            "Something dragged you out before the dark could keep you. You come to just outside the entrance.",
        ],
        "hour" => &[SD_REALM_DIED],
        _ => &[
            "You wake in an alley just outside the gates, alive against the odds and with no idea how you got here.",
            "A passing guard found you and dragged you to the city gate. You come to just outside the walls, owing him one.",
        ],
    }
}

/// `respawnFlavorText(kind, roll)`: one line for the kind that took the player back; an unknown kind reads as a city.
pub fn respawn_flavor_text(kind: &str, roll: f64) -> Option<&'static str> {
    let pool = flavor(kind);
    let i = jsmath::min((pool.len() - 1) as f64, (roll * pool.len() as f64).floor());
    if i >= 0.0 {
        pool.get(i as usize).copied()
    } else {
        None
    }
}

/// How much of the health a respawn gives back.
pub const RESPAWN_HEALTH_FRACTION: f64 = 0.5;

/// `respawnHealth(maxHealth)`: a living number for any input, at least 1.
pub fn respawn_health(max_health: f64) -> f64 {
    let m = if max_health.is_finite() { max_health } else { 0.0 };
    jsmath::max(1.0, (m * RESPAWN_HEALTH_FRACTION).floor())
}

/// `undergroundWakeSpot(mapTable, pixel)`: where an online load lands a character saved underground.
pub fn underground_wake_spot(table: &[Option<MapRow>], at: [f64; 2]) -> (&'static str, [f64; 2]) {
    match nearest_safe_location(table, at, None) {
        Some(h) => (h.kind, h.map_pixel),
        None => ("dungeon", at),
    }
}

/// `undergroundWakeText(kind)`: an unknown kind reads as the city's.
pub fn underground_wake_text(kind: &str) -> &'static str {
    match kind {
        "temple" => "You fell asleep underground and wake on the temple steps. Someone carried you out while you were away.",
        "graveyard" => "You fell asleep underground and wake among the headstones. Someone carried you out while you were away.",
        "dungeon" => "You fell asleep underground and wake outside the dungeon door. Someone carried you out while you were away.",
        _ => "You fell asleep underground and wake just outside the city gate. Someone carried you out while you were away.",
    }
}

/// The drains that empty a half bar in seconds: ended by every revival.
pub const LETHAL_DRAINS: [&str; 3] = ["poison", "continuousDamage", "transferHealth"];
/// What a foe holds the player by: ended by a revival from death.
pub const DEATH_HOLDS: [&str; 4] = ["paralyze", "silenced", "continuousDamageFatigue", "continuousDamageSpellPoints"];

/// `cureAllOfKind(target, kind)`: every effect of the kind removed.
fn cure_all_of_kind(entity: &mut Value, kind: &str) {
    if let Some(list) = entity.get_mut("activeEffects").and_then(Value::as_array_mut) {
        list.retain(|a| a.get("kind").and_then(Value::as_str) != Some(kind));
    }
}

fn end_kinds(entity: &mut Value, kinds: &[&'static str]) -> Vec<&'static str> {
    let had: Vec<String> = entity
        .get("activeEffects")
        .and_then(Value::as_array)
        .map(|l| l.iter().filter_map(|a| a.get("kind").and_then(Value::as_str).map(str::to_string)).collect())
        .unwrap_or_default();
    let ended: Vec<&'static str> = kinds.iter().copied().filter(|k| had.iter().any(|h| h == k)).collect();
    for k in &ended {
        cure_all_of_kind(entity, k);
    }
    ended
}

/// `endLethalDrains(entity)`: answers the kinds it removed.
pub fn end_lethal_drains(entity: &mut Value) -> Vec<&'static str> {
    end_kinds(entity, &LETHAL_DRAINS)
}

/// `endDeathHolds(entity)`: answers the kinds it ended.
pub fn end_death_holds(entity: &mut Value) -> Vec<&'static str> {
    end_kinds(entity, &DEATH_HOLDS)
}

/// `endLethalExposure(entity)`: the survival fields that carry a death across the revival (`exposure`, `wet`) cleared;
/// answers the fields it reset.
pub fn end_lethal_exposure(entity: &mut Value) -> Vec<&'static str> {
    let Some(s) = entity.get_mut("survival").and_then(Value::as_object_mut) else { return Vec::new() };
    let mut cleared = Vec::new();
    for k in ["exposure", "wet"] {
        let v = s.get(k).cloned().unwrap_or(Value::Null);
        // `(s[k] ?? 0) !== 0`: a strict test, so only the number 0 (or nothing) is already clear
        let clear = v.is_null() || v.as_f64() == Some(0.0);
        if !clear {
            s.insert(k.into(), Value::from(0));
            cleared.push(k);
        }
    }
    cleared
}

/// What `reviveForPlay` did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Revival {
    pub revived: bool,
    pub cleared: Vec<&'static str>,
    pub exposure: Vec<&'static str>,
    pub lifted: Vec<String>,
    pub skipped: bool,
    pub released: Vec<&'static str>,
}

/// What the revival reads that lives in other systems: the stats lifted off zero (`liftZeroedStats`), the fatigue pool's
/// ceiling (`maxFatigue`), and the dead minutes skipped on the shared clock (`skipDeadMinutes`).
pub struct ReviveDeps<'a> {
    pub lift_zeroed_stats: &'a mut dyn FnMut(&mut Value) -> Vec<String>,
    pub max_fatigue: &'a dyn Fn(&Value) -> f64,
    pub skip_dead_minutes: &'a mut dyn FnMut(&mut Value) -> bool,
}

/// `reviveForPlay(entity, { force })`: the health back to the respawn fraction (dead, or `force`), the drains, the
/// exposure and the holds ended, the zeroed stats lifted, then the fatigue floor, then the dead minutes skipped.
pub fn revive_for_play(entity: &mut Value, force: bool, deps: ReviveDeps) -> Revival {
    let health = entity.get("health").and_then(Value::as_f64).unwrap_or(f64::NAN);
    let dead = !(health > 0.0);
    let num = |e: &Value, k: &str| e.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    if dead || force {
        let h = respawn_health(num(entity, "maxHealth"));
        if let Some(m) = entity.as_object_mut() {
            m.insert("health".into(), Value::from(h));
        }
    }
    let cleared = end_lethal_drains(entity);
    let exposure = end_lethal_exposure(entity);
    let released = if dead || force { end_death_holds(entity) } else { Vec::new() };
    let lifted = (deps.lift_zeroed_stats)(entity);
    if dead || force {
        let fatigue = num(entity, "fatigue");
        let floor = respawn_health((deps.max_fatigue)(entity));
        if let Some(m) = entity.as_object_mut() {
            m.insert("fatigue".into(), Value::from(jsmath::max(if fatigue > 0.0 { fatigue } else { 0.0 }, floor)));
        }
    }
    let skipped = (dead || force) && (deps.skip_dead_minutes)(entity);
    Revival { revived: dead || force, cleared, exposure, lifted, skipped, released }
}
