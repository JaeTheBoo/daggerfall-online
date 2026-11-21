//! src/systems/travel/travelDungeons.js: the dungeons the Overworld marks about the traveller (found first, then the nearest),
//! the found spawns past the stream, the find within a kilometre, and where a walk to a spawn's door ends.
//!
//! Full paths of the JS this module ports: `src/systems/travel/travelDungeons.js`.

use serde_json::Value;

use crate::js::jsmath::hypot2;
use crate::js::{max, min, truthy, value_to_string};

use super::far_places::{key_pixel, PixelLoc, TV_FAR_RANGE};

/// The dungeons the Overworld speaks for: DungeonLabyrinth, DungeonKeep, DungeonRuin, Graveyard, Coven.
pub const TV_DUNGEON_TYPES: [f64; 5] = [4.0, 7.0, 10.0, 12.0, 13.0];
/// The most dungeons marked at once.
pub const TV_DUNGEON_MAX: usize = 12;
/// How near an undiscovered dungeon's middle the traveller comes to find it (m).
pub const TV_DUNGEON_FIND_M: f64 = 1000.0;
/// Native world units a metre.
pub const NATIVE_PER_M: f64 = 32768.0 / 819.2;
/// Where a place journey stops short of its rect (src/systems/travel/travelAutopilot.js ARRIVAL_BUFFER, native).
pub const ARRIVAL_BUFFER: f64 = 800.0;
/// The world's grid's half-span (src/world/worldWide/worldGrid.js WORLD_PIXEL_SPAN).
const SPAN: f64 = dfo_intent::WORLD_PIXEL_SPAN as f64;

/// `dungeonFoundText(name)`.
pub fn dungeon_found_text(name: &str) -> String {
    format!("You have found {name}.")
}

/// A map row and its pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct DungeonRow {
    pub x: f64,
    pub y: f64,
    pub row: Value,
}

/// `dungeonRows(mapDict)`: every row of TV_DUNGEON_TYPES. BAY-OWN: a row's id is MapsFile's `y * 1000 + x`.
pub fn dungeon_rows(rows: &[Value]) -> Vec<DungeonRow> {
    let mut out = Vec::new();
    for row in rows {
        let t = row.get("locationType").and_then(Value::as_f64);
        if !t.is_some_and(|t| TV_DUNGEON_TYPES.contains(&t)) {
            continue;
        }
        let id = crate::js::to_number(row.get("id"));
        let x = id % 1000.0;
        out.push(DungeonRow { x, y: (id - x) / 1000.0, row: row.clone() });
    }
    out
}

/// `spawnedPixels(index)`: the spawned dungeons standing in the live pixel index now.
pub fn spawned_pixels(index: &[(String, Value)]) -> Vec<PixelLoc> {
    index
        .iter()
        .filter(|(_, loc)| truthy(loc.get("spawned")))
        .map(|(key, loc)| {
            let (x, y) = key_pixel(key);
            PixelLoc { x, y, loc: loc.clone() }
        })
        .collect()
}

/// A dungeon the Overworld marks.
#[derive(Clone, Debug, PartialEq)]
pub struct NearDungeon {
    pub key: String,
    pub x: f64,
    pub y: f64,
    pub loc: Value,
    pub row: Value,
    pub d: f64,
    pub found: bool,
    pub spawn: bool,
}

/// What `nearDungeons` asks the host.
pub struct NearAsk<'a> {
    pub at: (f64, f64),
    pub dungeons: &'a [DungeonRow],
    /// The named place the live index holds at a pixel.
    pub loc_at: &'a dyn Fn(f64, f64) -> Value,
    pub is_found: &'a dyn Fn(f64, f64) -> bool,
    pub spawns: &'a [PixelLoc],
    pub spawn_known: &'a dyn Fn(&PixelLoc) -> bool,
    pub spawn_found: &'a dyn Fn(&PixelLoc) -> bool,
    pub spawn_gone: &'a dyn Fn(&PixelLoc) -> bool,
    /// The view's grid (Chebyshev), -1 none.
    pub grid: f64,
    pub range: f64,
    pub max: usize,
}

fn nearer(a: &NearDungeon, b: &NearDungeon) -> std::cmp::Ordering {
    let k = (a.d - b.d).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal);
    k.then((a.x - b.x).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal))
        .then((a.y - b.y).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal))
}

/// `nearDungeons(q)`: the dungeons within range, filtered then capped - the found first, then the rest nearest - an
/// unfound one within the grid spending no slot; handed back nearest first.
pub fn near_dungeons(q: &NearAsk) -> Vec<NearDungeon> {
    let at = q.at;
    let cheb = |x: f64, y: f64| max((x - at.0).abs(), (y - at.1).abs());
    let mut out = Vec::new();
    for g in q.dungeons {
        let d = hypot2(g.x - at.0, g.y - at.1);
        if d > q.range {
            continue;
        }
        let loc = (q.loc_at)(g.x, g.y);
        if !truthy(loc.get("name")) || truthy(loc.get("spawned")) {
            continue;
        }
        let found = (q.is_found)(g.x, g.y);
        if found && cheb(g.x, g.y) <= q.grid {
            continue;
        }
        let key = format!("dng:{}", g.row.get("mapID").map_or("undefined".into(), value_to_string));
        out.push(NearDungeon { key, x: g.x, y: g.y, loc, row: g.row.clone(), d, found, spawn: false });
    }
    for s in q.spawns {
        let d = hypot2(s.x - at.0, s.y - at.1);
        if d > q.range || !truthy(s.loc.get("name")) || !(q.spawn_known)(s) || (q.spawn_gone)(s) {
            continue;
        }
        let id = s.loc.get("mapTableData").and_then(|m| m.get("mapId"));
        let key = format!("spawn:{}", id.map_or("undefined".into(), value_to_string));
        let found = (q.spawn_found)(s);
        out.push(NearDungeon { key, x: s.x, y: s.y, loc: s.loc.clone(), row: Value::Null, d, found, spawn: true });
    }
    let in_grid = |g: &NearDungeon| (!g.found || g.spawn) && cheb(g.x, g.y) <= q.grid;
    let (mut keep, mut rest): (Vec<_>, Vec<_>) = out.into_iter().partition(in_grid);
    dfo_js::sort_by(&mut rest, |a, b| b.found.cmp(&a.found).then(nearer(a, b)) as i8 as f64);
    rest.truncate(q.max);
    keep.extend(rest);
    dfo_js::sort_by(&mut keep, |a, b| nearer(a, b) as i8 as f64);
    keep
}

/// `filedSpawns({ at, rolls, filed, indexed, stand, range })`: each pixel within range on the world's grid whose
/// roll holds a spawn, filed and not already indexed, with what stands there.
pub fn filed_spawns(
    at: (f64, f64),
    rolls: &dyn Fn(f64, f64) -> bool,
    filed: &dyn Fn(f64, f64) -> bool,
    indexed: &dyn Fn(f64, f64) -> bool,
    stand: &dyn Fn(f64, f64) -> Option<Value>,
    range: f64,
) -> Vec<PixelLoc> {
    let mut out = Vec::new();
    let r = range.floor();
    if !r.is_finite() {
        return out;
    }
    let mut y = max(1.0 - SPAN, at.1 - r);
    while y <= min(SPAN - 1.0, at.1 + r) {
        let mut x = max(1.0 - SPAN, at.0 - r);
        while x <= min(SPAN - 1.0, at.0 + r) {
            if !(hypot2(x - at.0, y - at.1) > range || !rolls(x, y) || !filed(x, y) || indexed(x, y)) {
                if let Some(loc) = stand(x, y).filter(|l| truthy(Some(l))) {
                    out.push(PixelLoc { x, y, loc });
                }
            }
            x += 1.0;
        }
        y += 1.0;
    }
    out
}

/// A leg of a journey: its pixel, and its own aim when it joins a road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegAim {
    pub x: f64,
    pub y: f64,
    pub at: Option<(f64, f64)>,
}

/// `lastLegStart(legs, feet, centre)`: where a journey's last leg starts.
pub fn last_leg_start(legs: &[LegAim], feet: (f64, f64), centre: &dyn Fn(&LegAim) -> (f64, f64)) -> (f64, f64) {
    if legs.len() <= 1 {
        return feet;
    }
    let prev = &legs[legs.len() - 2];
    prev.at.unwrap_or_else(|| centre(prev))
}

/// A native rect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
}

/// `dungeonApproach(rect, feet, grow, within)`: the nearest point to the feet of the rect grown by `grow`, held to
/// `within` when given.
pub fn dungeon_approach(rect: Rect, feet: (f64, f64), grow: f64, within: Option<Rect>) -> (f64, f64) {
    let x = min(max(feet.0, rect.min_x - grow), rect.max_x + grow);
    let z = min(max(feet.1, rect.min_z - grow), rect.max_z + grow);
    match within {
        None => (x, z),
        Some(w) => (min(max(x, w.min_x), w.max_x), min(max(z, w.min_z), w.max_z)),
    }
}

/// `pixelBox(px, py, inset)`: a map pixel's own box (native), `inset` in from each edge. BAY-OWN: MapsFile's 499 - y.
pub fn pixel_box(px: f64, py: f64, inset: f64) -> Rect {
    let (x0, z0) = (px * 32768.0, (499.0 - py) * 32768.0);
    Rect { min_x: x0 + inset, max_x: x0 + 32768.0 - inset, min_z: z0 + inset, max_z: z0 + 32768.0 - inset }
}

/// `dungeonToFind({ feet, list, mid })`: the undiscovered dungeon (never a spawn) whose middle lies within
/// TV_DUNGEON_FIND_M of the feet, the nearest (the last of equals).
pub fn dungeon_to_find<'a>(
    feet: (f64, f64),
    list: &'a [NearDungeon],
    mid: &dyn Fn(&NearDungeon) -> Option<(f64, f64)>,
) -> Option<&'a NearDungeon> {
    let mut best = None;
    let mut best_d = TV_DUNGEON_FIND_M * NATIVE_PER_M;
    for g in list {
        if g.found || g.spawn {
            continue;
        }
        let Some(m) = mid(g) else { continue };
        let d = hypot2(m.0 - feet.0, m.1 - feet.1);
        if d <= best_d {
            best = Some(g);
            best_d = d;
        }
    }
    best
}

/// The far range `nearDungeons` and `filedSpawns` default to.
pub const TV_DUNGEON_RANGE: f64 = TV_FAR_RANGE;
