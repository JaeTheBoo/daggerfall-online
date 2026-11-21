//! The places the port makes as dungeons, their rule parts: src/world/gate/gateArena.js (the Burning Court's location and
//! block records, its lines, the way home's fade and door, the way in's step, the floor the motor keeps a fighter on,
//! where the way home lands) and src/world/ketch/ketchShip.js (the Sky-Ketch's location and block records).
//!
//! Left to the drawing crates: the court's meshes, spires, braziers and lights (buildCourtModel, courtLights,
//! withCourtLights, walkSlabs' matrices), dfo-scene's gate/arena.rs; the ketch's look numbers, dfo-scene's ketch.

use dfo_events::gate::brain::{self, FloorPlan};
use dfo_events::gate::law::{gate_portents_of, gate_yaw};
use dfo_events::gate::mods::Word;
use dfo_events::ketch::{deck, law as ketch_law, words};
use dfo_motor::jsmath::{cos, max, min, sin};
use serde_json::{json, Value};

/// The court's made block's name and index, and the made location's id.
pub const GATE_ARENA_BLOCK: &str = "GATECOURT.RDB";
pub const GATE_ARENA_BLOCK_INDEX: u32 = 900000;
pub const GATE_ARENA_LOCATION_ID: u32 = 0x7fff_f000;
/// The Sky-Ketch's made block's name and index, and the made location's id.
pub const KT_SHIP_BLOCK: &str = "SKYKETCH.RDB";
pub const KT_SHIP_BLOCK_INDEX: u32 = 900400;
pub const KT_SHIP_LOCATION_ID: u32 = 0x7fff_f400;
/// Classic units a metre.
const UNITS_PER_M: f64 = 40.0;

/// Where the players arrive, metres in from the root floor's south edge, and where the way in burns.
pub const ARRIVE_Z: f64 = brain::COURT_R - 4.0;
pub const WAY_IN_Z: f64 = brain::COURT_R - 0.6;
/// The way home's door: its half-width and height.
pub const EXIT_HALF_W: f64 = 2.2;
pub const EXIT_H: f64 = 4.6;
/// The way home's press box: this deep either side of its plane.
pub const COURT_DOOR_DEPTH: f64 = 0.3;
/// The way home rises this long after the warden falls, over this long, and closes over the last of the court.
pub const PORTAL_AFTER_MS: f64 = 2600.0;
pub const PORTAL_RISE_MS: f64 = 1500.0;
pub const PORTAL_CLOSE_MS: f64 = 1500.0;
/// The way in stands open this long after a fighter steps out, opens over this long, and counts a fighter this near.
pub const WAY_IN_HOLD_MS: f64 = 3000.0;
pub const WAY_IN_OPEN_MS: f64 = 600.0;
pub const WAY_IN_NEAR_M: f64 = 6.0;
/// A court silent this long casts its fighters out; a refusing door counts as a word for this long; a frame this long
/// after the last counts no silence.
pub const COURT_SILENT_MS: f64 = 20000.0;
pub const COURT_DOOR_WAIT_MS: f64 = 60000.0;
pub const COURT_FRAME_GAP_MS: f64 = 2000.0;
/// The portal's foot: the gate's arch starts at the ground (src/world/gate/gateModel.js ARCH_Y0).
pub const PORTAL_DROP: f64 = 0.0;
/// How far before the gate the way home lands, metres.
pub const GATE_LANDING_M: f64 = 10.0;

/// The court's lines, by key.
pub const COURT_TEXT: [(&str, &str); 11] = [
    ("wayHome", "The way back to Tamriel"),
    ("noRest", "You cannot rest in the Deadlands."),
    ("noSave", "You cannot save in the Deadlands."),
    ("noMap", "You cannot map the Deadlands."),
    ("noMark", "You cannot set a Mark in the Deadlands."),
    ("noCompanions", "Your companions cannot follow you into the Deadlands."),
    ("castOut", "You are cast out of the Burning Court."),
    ("collapse", "The Burning Court collapses."),
    ("lost", "The way to the Burning Court is lost."),
    ("noUnstuck", "You cannot find a way free in the Deadlands."),
    ("portal", "The way home tears open where he fell."),
];

/// A court line by key ('' for an unknown key).
pub fn court_text(key: &str) -> &'static str {
    COURT_TEXT.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| v)
}

/// A point in the court's frame, in the dungeon's.
pub fn court_to_dungeon(x: f64, y: f64, z: f64) -> [f64; 3] {
    let c = brain::COURT_CENTRE;
    [c[0] + x, c[1] + y, c[2] + z]
}

fn is_safe_integer(x: f64) -> bool {
    x.is_finite() && x == x.trunc() && x.abs() <= 9007199254740991.0
}

/// The night's plan for a day (`planOfDay`): its portents' floors and walkways; a plain night for no day.
pub fn plan_of_day(day: Option<f64>) -> FloorPlan {
    match day.filter(|&d| is_safe_integer(d)) {
        None => brain::plan_plain().clone(),
        Some(d) => match gate_portents_of(d) {
            None => brain::night_plan(None),
            Some(pt) => {
                let w: Vec<Word> = pt.iter().map(|s| Word::Str(s)).collect();
                brain::night_plan(Some(Some(&w)))
            }
        },
    }
}

/// Where a night's fighters arrive (`at`) and where its way in burns (`way_in`), the court's frame.
pub fn arrival_of(plan: &FloorPlan) -> ([f64; 2], [f64; 2]) {
    let [x, z] = brain::COURTS.get(plan.root).copied().unwrap_or(brain::COURTS[0]);
    ([x, z + ARRIVE_Z], [x, z + WAY_IN_Z])
}

/// How far the way home stands at `t` (0 none .. 1 whole): risen after the fall, closed by the court's end.
pub fn portal_fade(t: f64, fell_at: f64, end_at: f64) -> f64 {
    let rise = min(1.0, max(0.0, (t - fell_at - PORTAL_AFTER_MS) / PORTAL_RISE_MS));
    let close = min(1.0, max(0.0, (end_at - t) / PORTAL_CLOSE_MS));
    min(rise, close)
}

/// One step of the way in's fire: opening while `held`, closing once not.
pub fn way_in_step(open: f64, dt_ms: f64, held: bool) -> f64 {
    let o = max(0.0, min(1.0, if open.is_finite() { open } else { 0.0 }));
    let dt = max(0.0, if dt_ms.is_finite() { dt_ms } else { 0.0 });
    if held {
        min(1.0, o + dt / WAY_IN_OPEN_MS)
    } else {
        max(0.0, o - dt / PORTAL_CLOSE_MS)
    }
}

/// The way home's door where the warden fell (`at`, the court's frame): its matrix, centre, size and normal, as an
/// exit door record.
pub fn portal_door(at: [f64; 2]) -> Value {
    let [x, y, z] = court_to_dungeon(at[0], 0.0, at[1]);
    json!({
        "matrix": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1],
        "centre": { "x": 0, "y": EXIT_H / 2.0, "z": 0 },
        "size": { "x": EXIT_HALF_W * 2.0, "y": EXIT_H, "z": 1 },
        "normal": { "x": 0, "y": 0, "z": 1 },
        "court": true,
    })
}

/// The way home's press box: the opening's width and height, `COURT_DOOR_DEPTH` either side of its plane.
/// `pos` is the door matrix's translation plus its centre; `normal` its facing `(x, z)`.
pub fn court_door_aabb(pos: [f64; 3], normal: (f64, f64)) -> ([f64; 3], [f64; 3]) {
    let face_z = normal.1.abs() >= normal.0.abs();
    let (hx, hz) = if face_z { (EXIT_HALF_W, COURT_DOOR_DEPTH) } else { (COURT_DOOR_DEPTH, EXIT_HALF_W) };
    let hy = EXIT_H / 2.0;
    ([pos[0] - hx, pos[1] - hy, pos[2] - hz], [pos[0] + hx, pos[1] + hy, pos[2] + hz])
}

/// The floor the motor keeps a fighter on: the nearest point of the floor as far as it is laid at `now` (the fight's
/// crossings `xa`), in the dungeon's frame, or `None` where the body at `pos` already stands on it.
pub fn court_clamp(pos: [f64; 3], xa: &[f64], now: f64, day: Option<f64>, inset: f64) -> Option<[f64; 2]> {
    let [cx, _, cz] = brain::COURT_CENTRE;
    let to = brain::clamp_to_floor(pos[0] - cx, pos[2] - cz, xa, now, inset, &plan_of_day(day))?;
    Some([to[0] + cx, to[1] + cz])
}

/// The gate or arch the way home lands before: a gate's day turns it, an arch says its own yaw.
#[derive(Clone, Debug, PartialEq)]
pub struct LandingAt {
    pub day: Option<f64>,
    pub yaw: Option<f64>,
    pub px: f64,
    pub py: f64,
    pub spot: [f64; 2],
}

/// Where the way home lands: `out` metres before the gate on the side its fire faces, turned away from it - the
/// position and the normal, in the scene's frame now; `None` off the built ground or with no way to turn it.
pub fn gate_landing_for(
    g: &LandingAt,
    pixel_translation: &dyn Fn(f64, f64) -> [f64; 3],
    height_at: &dyn Fn(f64, f64) -> f64,
    out: f64,
) -> Option<([f64; 3], [f64; 3])> {
    let yaw = match (g.day.filter(|&d| is_safe_integer(d)), g.yaw.filter(|y| y.is_finite())) {
        (Some(d), _) => gate_yaw(d),
        (None, Some(y)) => y,
        _ => return None,
    };
    let t = pixel_translation(g.px, g.py);
    let (dx, dz) = (sin(yaw), cos(yaw));
    let x = t[0] + g.spot[0] + dx * out;
    let z = t[2] + g.spot[1] + dz * out;
    let y = height_at(x, z);
    y.is_finite().then_some(([x, y, z], [dx, 0.0, dz]))
}

/// A made location as the dungeon host reads one: a name, a region, a climate, a map row with map id 0, the
/// dungeon's record and its one block.
fn made_location(
    name: &str,
    location_id: u32,
    block: &str,
    region_index: f64,
    region_name: &str,
    climate: (f64, f64),
) -> Value {
    json!({
        "name": name, "regionIndex": region_index, "regionName": region_name, "locationIndex": -1, "hasDungeon": true,
        "climate": { "worldClimate": climate.0, "climateType": climate.1 },
        "mapTableData": { "mapId": 0, "locationType": -1, "dungeonType": 0, "longitude": 0, "latitude": 0 },
        "exterior": { "exteriorData": { "locationId": location_id } },
        "dungeon": {
            "recordElement": { "header": { "locationId": location_id, "unknown": 0 } },
            "blocks": [{ "x": 0, "z": 0, "blockName": block, "isStartingBlock": true, "blockIndex": 0, "blockNumber": 0,
                "blockNumberStartIndexBitfield": 0 }],
        },
    })
}

/// A made block: an RDB block holding its start marker at `(x, z)` (the dungeon's metres) and nothing else; its flat
/// names no water and no castle.
fn made_block(name: &str, x: f64, z: f64) -> Value {
    let marker = json!({
        "type": 3, "position": 1, "index": 0,
        "xPos": crate::js::round(x * UNITS_PER_M), "yPos": 0, "zPos": crate::js::round(z * UNITS_PER_M),
        "resources": { "flatResource": { "textureArchive": 199, "textureRecord": 10, "flags": 0, "magnitude": 0,
            "soundIndex": 0, "factionOrMobileId": 0, "nextObjectOffset": -1, "action": 0, "position": 0 } },
    });
    json!({ "name": name, "position": 0,
        "rdbBlock": { "modelReferenceList": [], "objectRootList": [{ "rdbObjects": [marker] }] } })
}

/// The Burning Court's made location for a night: `gate` the day, `gateNear` the place near the gate, `gateAt` where
/// the way home lands (a landing record, or null).
pub fn gate_arena_location(
    day: f64,
    near: &str,
    region_index: f64,
    region_name: &str,
    climate: (f64, f64),
    landing: Value,
) -> Value {
    let mut v = made_location(
        "The Burning Court",
        GATE_ARENA_LOCATION_ID,
        GATE_ARENA_BLOCK,
        region_index,
        region_name,
        climate,
    );
    v["gate"] = json!(day);
    v["gateNear"] = json!(near);
    v["gateAt"] = landing;
    v
}

/// The court's made block: its start marker where the night's fighters arrive.
pub fn gate_arena_block(day: Option<f64>) -> Value {
    let (at, _) = arrival_of(&plan_of_day(day));
    let [x, _, z] = court_to_dungeon(at[0], 0.0, at[1]);
    made_block(GATE_ARENA_BLOCK, x, z)
}

/// A crew's ship's made location: its voyage `n`, its captain's digest `owner`, and its room's key (`ketch` null when
/// they cannot be keyed).
pub fn ketch_ship_location(n: f64, owner: &str, region_index: f64, region_name: &str, climate: (f64, f64)) -> Value {
    let mut v =
        made_location(words::kt_word("name"), KT_SHIP_LOCATION_ID, KT_SHIP_BLOCK, region_index, region_name, climate);
    v["ketch"] = match ketch_law::ketch_room_key(n, owner) {
        Some(key) => json!({ "n": n, "owner": owner, "key": key }),
        None => Value::Null,
    };
    v
}

/// The ship's made block: its start marker where the anchor-lift sets a crew down.
pub fn ketch_ship_block() -> Value {
    let a = deck::KT_ARRIVE;
    let [x, _, z] = deck::deck_to_dungeon(a.x, 0.0, a.z);
    made_block(KT_SHIP_BLOCK, x, z)
}

/// The made block file answers its own name with its index; every other name is the real file's (`None` here).
pub fn made_block_index(name: &str) -> Option<u32> {
    match name {
        GATE_ARENA_BLOCK => Some(GATE_ARENA_BLOCK_INDEX),
        KT_SHIP_BLOCK => Some(KT_SHIP_BLOCK_INDEX),
        _ => None,
    }
}
