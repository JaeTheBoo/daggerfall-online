//! src/world/spawnedDungeons.js: the spawned dungeons' pure law - the roll that puts one on a pixel, its kind, its map id,
//! the template it clones, the clearance gate, the sight line, and the ledger of its two clocks that the client keeps
//! and tells its cell (`wire_row`).
//!
//! Left to the hosts that own the ground (they need the terrain's data, dfo-terrain's): `pathFreePixel`,
//! `spawnPlateauFloor`, `plateauDry`, `spawnGroundDry`, `createSpawnGround`, `spawnedLocationCentreLocal`. And
//! `synthesizeDungeonLocation` (a clone of a location object with the pixel's longitude and latitude; the scene owns
//! the location records).

use serde_json::{json, Value};

use crate::js::{hash32, num_text};

/// The chance a pixel holds a normal spawned dungeon.
pub const SPAWN_CHANCE: f64 = 0.30;
/// The chance a pixel holds an elite spawned dungeon, on top of `SPAWN_CHANCE` and never the same pixel.
pub const ELITE_CHANCE: f64 = 0.10;
/// Either kind: the band a pixel's roll may fall in, before the thinning keep.
pub const ANY_SPAWN_CHANCE: f64 = SPAWN_CHANCE + ELITE_CHANCE;
/// The share of the band's pixels the second roll keeps.
pub const SPAWN_KEEP: f64 = 0.75;
/// Foes per enemy marker in an elite dungeon.
pub const ELITE_FOE_MULTIPLIER: f64 = 3.0;
/// Health multiplier for an elite dungeon's foes.
pub const ELITE_HEALTH_SCALE: f64 = 2.0;
/// Damage multiplier for an elite dungeon's foes.
pub const ELITE_DAMAGE_SCALE: f64 = 2.0;
/// An elite dungeon's item drop chance multiplier.
pub const ELITE_LOOT_DROP_MULT: f64 = 1.2;
/// An elite dungeon's rarity odds multiplier.
pub const ELITE_LOOT_QUALITY_MULT: f64 = 1.2;
/// The name prefix an elite spawn carries.
pub const ELITE_NAME_PREFIX: &str = "Elite ";
/// The largest salt: it fills a map id's high 12 bits.
pub const SALT_MAX: f64 = 4095.0;
/// The one salt every client rolls with.
pub const WORLD_SALT: f64 = 1.0;
/// getMapPixelID's ceiling (the Bay's 1000 x 500 pixels).
const PIXEL_ID_MAX: f64 = 500.0 * 1000.0;

/// A map pixel's side in metres (src/world/terrain/terrainSampler.js TERRAIN_SIZE).
pub const TERRAIN_SIZE: f64 = 819.2;
/// A block's side in metres: eight to a pixel.
pub const BLOCK_M: f64 = TERRAIN_SIZE / 8.0;
/// The least distance a player entering the pixel may be from the spawn's exterior.
pub const SPAWN_CLEARANCE_M: f64 = 300.0;

/// The game clock's minutes in a day (src/systems/gameDate.js).
pub const MINUTES_PER_DAY: f64 = 1440.0;
/// Emptied and left alone this many days: gone.
pub const CLEARED_TTL_DAYS: f64 = 2.0;
/// Never more than this many days from first entry, cleared or not.
pub const GENERAL_TTL_DAYS: f64 = 7.0;
pub const CLEARED_TTL_MINUTES: f64 = CLEARED_TTL_DAYS * MINUTES_PER_DAY;
pub const GENERAL_TTL_MINUTES: f64 = GENERAL_TTL_DAYS * MINUTES_PER_DAY;
/// A dead spawn's pixel stands empty this many days, then the same dungeon stands again on fresh clocks.
pub const REBIRTH_TTL_DAYS: f64 = 12.0;
pub const REBIRTH_TTL_MINUTES: f64 = REBIRTH_TTL_DAYS * MINUTES_PER_DAY;

/// The world lane a spawn past the Bay is named in (src/world/worldWide/worldLanes.js SPAWN_WORLD_LANE).
pub const SPAWN_WORLD_LANE: u32 = 0x380;
/// A map pixel lies within this of the Bay's corner, either way (src/world/worldWide/worldGrid.js WORLD_PIXEL_SPAN).
pub const WORLD_PIXEL_SPAN: f64 = 8192.0;

/// src/world/tamriel/tamrielFrame.js inBay: the Bay's own 1000 x 500 pixels.
pub fn in_bay(x: f64, y: f64) -> bool {
    x >= 0.0 && y >= 0.0 && x < 1000.0 && y < 500.0 // BAY-OWN: inBay itself
}

/// src/world/worldWide/worldGrid.js inWorldGrid: whole numbers within the world's span on both axes.
pub fn in_world_grid(px: f64, py: f64) -> bool {
    let whole = |v: f64| v.is_finite() && v == v.trunc();
    whole(px) && whole(py) && px.abs() < WORLD_PIXEL_SPAN && py.abs() < WORLD_PIXEL_SPAN
}

/// src/world/worldWide/worldLanes.js worldLaneMapId for the spawn lane: the lane plus the key's top bits in the high 12, a
/// flag, and the key's low 19 bits. `None` off the world's grid.
pub fn spawn_world_map_id(px: f64, py: f64) -> Option<u32> {
    if !in_world_grid(px, py) {
        return None;
    }
    let key = dfo_intent::world_pixel_key(px as i32, py as i32);
    Some(((SPAWN_WORLD_LANE + (key >> 19)) << 20) | 0x80000 | (key & 0x7ffff))
}

/// The pixel's spawn roll in [0, 1), the same on every client.
pub fn spawn_roll(salt: f64, px: f64, py: f64) -> f64 {
    f64::from(hash32(&[salt, px, py, 1.0])) / 4294967296.0
}

/// Does the keep roll (its own hash lane) spare this pixel?
pub fn spawn_kept(salt: f64, px: f64, py: f64, keep: f64) -> bool {
    f64::from(hash32(&[salt, px, py, 3.0])) / 4294967296.0 < keep
}

/// Does this pixel hold a spawned dungeon of either kind? A `chance` other than `ANY_SPAWN_CHANCE` probes that band
/// alone and is not thinned.
pub fn spawns_dungeon(salt: f64, px: f64, py: f64, chance: f64) -> bool {
    // NaN never lands in a band: the JS's `!(roll < chance)`.
    if spawn_roll(salt, px, py).partial_cmp(&chance) != Some(std::cmp::Ordering::Less) {
        return false;
    }
    if chance != ANY_SPAWN_CHANCE {
        return true;
    }
    spawn_kept(salt, px, py, SPAWN_KEEP)
}

/// Is this pixel's spawned dungeon elite: the slice of the roll just above the normal share, thinned like the rest
/// when the bands are the world's own.
pub fn is_elite_spawn(salt: f64, px: f64, py: f64, normal: f64, elite: f64) -> bool {
    let r = spawn_roll(salt, px, py);
    if !(r >= normal && r < normal + elite) {
        return false;
    }
    if normal != SPAWN_CHANCE || elite != ELITE_CHANCE {
        return true;
    }
    spawn_kept(salt, px, py, SPAWN_KEEP)
}

/// The spawned dungeon's map id: the salt in the high 12 bits and the Bay pixel's id in the low 20; past the Bay the
/// world's spawn lane over the pixel's world key. `None` where the JS throws (a bad salt or pixel).
pub fn spawned_map_id(salt: f64, px: f64, py: f64) -> Option<u32> {
    if !(salt.is_finite() && salt == salt.trunc()) || !(1.0..=SALT_MAX).contains(&salt) {
        return None;
    }
    if !in_bay(px, py) {
        if salt != WORLD_SALT || !in_world_grid(px, py) {
            return None;
        }
        return spawn_world_map_id(px, py);
    }
    let id = py * 1000.0 + px; // BAY-OWN: a Bay pixel's MapsFile id, the low 20 bits of a Bay spawn's map id
    if !(id.is_finite() && id == id.trunc()) || !(0.0..=999.0).contains(&px) || py < 0.0 || id >= PIXEL_ID_MAX {
        return None;
    }
    Some(((salt as u32) << 20) | id as u32)
}

/// Which of `len` templates this pixel clones; `None` for an empty list.
pub fn pick_template(len: usize, salt: f64, px: f64, py: f64) -> Option<usize> {
    (len > 0).then(|| hash32(&[salt, px, py, 2.0]) as usize % len)
}

/// Metres from a pixel's edge to the nearest edge of a centred `width` x `height` block exterior (the tighter axis).
pub fn spawn_clearance(width: f64, height: f64) -> f64 {
    let w = f64::from(crate::js::to_i32(width));
    let h = f64::from(crate::js::to_i32(height));
    (TERRAIN_SIZE - w.max(h) * BLOCK_M) / 2.0
}

/// The real locations a spawn may clone, as indices into `locations`: a dungeon with blocks and an exterior, never
/// a main-story one (`is_main`, by map id), a spawn, an isle's or an Arena place, nor one a player could cross into
/// inside `SPAWN_CLEARANCE_M`; the one-block exteriors when any exist.
pub fn spawn_templates(locations: &[Value], is_main: &dyn Fn(&Value) -> bool) -> Vec<usize> {
    let truthy = |v: Option<&Value>| match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    };
    let num = |v: Option<&Value>| match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::Null) | None => f64::NAN,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::String(s)) => s.trim().parse().unwrap_or(if s.trim().is_empty() { 0.0 } else { f64::NAN }),
        Some(_) => f64::NAN,
    };
    let ext = |l: &Value| l.pointer("/exterior/exteriorData").cloned();
    let dungeons: Vec<usize> = (0..locations.len())
        .filter(|&i| {
            let l = &locations[i];
            let blocks = l.pointer("/dungeon/blocks").and_then(Value::as_array).is_some_and(|b| !b.is_empty());
            let map_id = l.pointer("/mapTableData/mapId").cloned().unwrap_or(Value::Null);
            truthy(l.get("hasDungeon"))
                && !truthy(l.get("country"))
                && blocks
                && truthy(l.pointer("/exterior/exteriorData"))
                && !is_main(&map_id)
                && !truthy(l.get("spawned"))
                && !truthy(l.get("ether"))
                && !truthy(l.get("arena"))
                && ext(l)
                    .is_some_and(|e| spawn_clearance(num(e.get("width")), num(e.get("height"))) >= SPAWN_CLEARANCE_M)
        })
        .collect();
    let small: Vec<usize> = dungeons
        .iter()
        .copied()
        .filter(|&i| ext(&locations[i]).is_some_and(|e| num(e.get("width")) * num(e.get("height")) == 1.0))
        .collect();
    if small.is_empty() {
        dungeons
    } else {
        small
    }
}

/// The line a player reads when a spawn comes into sight: the tier's words, the distance and the compass word.
pub fn dungeon_sight_line(metres: f64, direction: &str, tier: &str) -> String {
    let what = match tier {
        "super" => "an Abyss Dungeon",
        "elite" => "an Elite Dungeon",
        _ => "a Dungeon",
    };
    sight_line_of(what, metres, direction)
}

/// The sight line for any thing seen: the distance to the nearest ten metres, never under ten.
pub fn sight_line_of(what: &str, metres: f64, direction: &str) -> String {
    let m = dfo_motor::jsmath::max(10.0, crate::js::round(metres / 10.0) * 10.0);
    format!("You see {what} {} meters to the {direction}!", num_text(m))
}

/// A spawn's clocks in classic minutes: when it was first entered (`seen`) and first emptied (`cleared`). NaN is a
/// clock that has not run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnRow {
    pub seen: f64,
    pub cleared: f64,
}

impl SpawnRow {
    /// The row as the JS object reads: `{ seen }` or `{ seen, cleared }`.
    pub fn to_json(&self) -> Value {
        if self.cleared.is_finite() {
            json!({ "seen": self.seen, "cleared": self.cleared })
        } else {
            json!({ "seen": self.seen })
        }
    }
}

/// When a spawn's life ends: the earlier of two days from its first clearing and seven from its first entry. NaN
/// for no row or a row no clock has started.
pub fn spawn_death(rec: Option<&SpawnRow>) -> f64 {
    let Some(r) = rec else { return f64::NAN };
    let a = if r.cleared.is_finite() { r.cleared + CLEARED_TTL_MINUTES } else { f64::INFINITY };
    let b = if r.seen.is_finite() { r.seen + GENERAL_TTL_MINUTES } else { f64::INFINITY };
    let d = dfo_motor::jsmath::min(a, b);
    if d.is_finite() {
        d
    } else {
        f64::NAN
    }
}

/// Has this row's spawn died and stood again by `now`?
pub fn spawn_reborn(rec: Option<&SpawnRow>, now: f64) -> bool {
    let d = spawn_death(rec);
    d.is_finite() && now.is_finite() && now - d >= REBIRTH_TTL_MINUTES
}

/// Has this spawn's time run out by `now` and not yet come round again? A clock wound back is never expiry.
pub fn spawn_expired(rec: Option<&SpawnRow>, now: f64) -> bool {
    let d = spawn_death(rec);
    d.is_finite() && now.is_finite() && now >= d && now - d < REBIRTH_TTL_MINUTES
}

/// One client's memory of the spawns it has met, keyed by the pixel's "px,py". The cell's ledger min-merges what its
/// players say (`merge`), and this client says its own row (`wire_row`) when it first enters or clears a spawn.
/// Rows keep the order they were first made, as the JS Map does, so the save lists them the same way.
#[derive(Clone, Debug, Default)]
pub struct SpawnLedger {
    rows: Vec<(String, SpawnRow)>,
    /// The clock the last call carried: what the save judges a life over by.
    last: Option<f64>,
}

impl SpawnLedger {
    pub fn new() -> Self {
        Self::default()
    }

    fn at(&mut self, now: f64) -> f64 {
        if now.is_finite() {
            self.last = Some(now);
        }
        now
    }

    fn get(&self, key: &str) -> Option<&SpawnRow> {
        self.rows.iter().find(|(k, _)| k == key).map(|(_, r)| r)
    }

    fn get_mut(&mut self, key: &str) -> Option<&mut SpawnRow> {
        self.rows.iter_mut().find(|(k, _)| k == key).map(|(_, r)| r)
    }

    fn set(&mut self, key: &str, row: SpawnRow) {
        match self.get_mut(key) {
            Some(r) => *r = row,
            None => self.rows.push((key.to_string(), row)),
        }
    }

    fn live(&self, key: &str, now: f64) -> Option<SpawnRow> {
        self.get(key).copied().filter(|r| !spawn_reborn(Some(r), now))
    }

    /// First entry starts the long clock; later entries do not restart it, unless the spawn died and stood again.
    pub fn note(&mut self, key: &str, now: f64) -> Option<SpawnRow> {
        if key.is_empty() || !self.at(now).is_finite() {
            return None;
        }
        if let Some(r) = self.live(key, now) {
            return Some(r);
        }
        let r = SpawnRow { seen: now, cleared: f64::NAN };
        self.set(key, r);
        Some(r)
    }

    /// Emptied: the first clearing starts the short clock; walking back in does not buy more time.
    pub fn clear(&mut self, key: &str, now: f64) -> Option<SpawnRow> {
        if key.is_empty() || !now.is_finite() {
            return None;
        }
        self.note(key, now)?;
        let r = self.get_mut(key)?;
        if !r.cleared.is_finite() {
            r.cleared = now;
        }
        Some(*r)
    }

    /// Has this key's spawn run out by `now`?
    pub fn expired(&mut self, key: &str, now: f64) -> bool {
        let now = self.at(now);
        spawn_expired(self.get(key), now)
    }

    /// Does this ledger hold a row of the spawn's current life at `now`?
    pub fn has(&mut self, key: &str, now: f64) -> bool {
        let now = self.at(now);
        self.live(key, now).is_some()
    }

    /// A row heard from the cell, min-merged in: the earlier entry and the earlier clear win. A heard row whose spawn
    /// has stood again is none; a held row of a life gone by is replaced. Answers whether anything changed.
    pub fn merge(&mut self, key: &str, seen: f64, cleared: f64, now: f64) -> bool {
        if key.is_empty() || !seen.is_finite() {
            return false;
        }
        let heard = SpawnRow { seen, cleared: if cleared.is_finite() { cleared } else { f64::NAN } };
        let at = self.at(now);
        if spawn_reborn(Some(&heard), at) {
            return false;
        }
        if self.live(key, now).is_none() {
            self.set(key, heard);
            return true;
        }
        let Some(r) = self.get_mut(key) else { return false };
        let mut moved = false;
        if seen < r.seen {
            r.seen = seen;
            moved = true;
        }
        if heard.cleared.is_finite() && !(r.cleared.is_finite() && r.cleared <= heard.cleared) {
            r.cleared = heard.cleared;
            moved = true;
        }
        moved
    }

    /// A key's row as the cell's `dg` word says it: `[px, py, seen]` or `[px, py, seen, cleared]`; `None` without
    /// a row, or for a key that is not a world pixel's one spelling "px,py".
    pub fn wire_row(&self, key: &str) -> Option<Vec<f64>> {
        let r = self.get(key)?;
        let (px, py) = pixel_of_key(key)?;
        if !in_world_grid(px, py) || format!("{},{}", num_text(px), num_text(py)) != key {
            return None;
        }
        let mut row = vec![px, py, r.seen];
        if r.cleared.is_finite() {
            row.push(r.cleared);
        }
        Some(row)
    }

    /// Gone for good. Answers whether a row was held.
    pub fn forget(&mut self, key: &str) -> bool {
        let n = self.rows.len();
        self.rows.retain(|(k, _)| k != key);
        self.rows.len() != n
    }

    pub fn size(&self) -> usize {
        self.rows.len()
    }

    /// The ledger as the save carries it, less the rows whose spawn has stood again by the last clock asked.
    pub fn to_json(&self) -> Value {
        let last = self.last.unwrap_or(f64::NAN);
        Value::Array(
            self.rows
                .iter()
                .filter(|(_, r)| !spawn_reborn(Some(r), last))
                .map(|(k, r)| {
                    let mut a = vec![json!(k), json!(r.seen)];
                    if r.cleared.is_finite() {
                        a.push(json!(r.cleared));
                    }
                    Value::Array(a)
                })
                .collect(),
        )
    }

    /// Loads a save's rows (`[[key, seen, cleared?], ...]`), skipping any that are not a string key and a number.
    pub fn load(&mut self, rows_in: &Value) -> usize {
        self.rows.clear();
        self.last = None;
        for row in rows_in.as_array().map(Vec::as_slice).unwrap_or_default() {
            let at = |i: usize| row.get(i).and_then(|v| v.as_f64()).filter(|x| x.is_finite());
            let (Some(k), Some(seen)) = (row.get(0).and_then(Value::as_str), at(1)) else { continue };
            self.set(k, SpawnRow { seen, cleared: at(2).unwrap_or(f64::NAN) });
        }
        self.rows.len()
    }
}

/// `/^(-?\d{1,4}),(-?\d{1,4})$/` read to two numbers.
fn pixel_of_key(key: &str) -> Option<(f64, f64)> {
    let part = |s: &str| -> Option<f64> {
        let d = s.strip_prefix('-').unwrap_or(s);
        if d.is_empty() || d.len() > 4 || !d.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let v: f64 = d.parse().ok()?;
        Some(if s.starts_with('-') { -v } else { v })
    };
    let (a, b) = key.split_once(',')?;
    Some((part(a)?, part(b)?))
}
