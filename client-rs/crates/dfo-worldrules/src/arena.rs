//! The arena's world rules. src/world/arena/arenaUndercroft.js: the fighters' hall under the colosseum - who stands at its
//! markers (the pit master, the keeper of the Hall of Champions, the fighters and keepers at rest, the chained beasts),
//! where the deep cellars' foes stand again past the hall's reach, the training pit's ring and the beasts' chain tag.
//! And src/world/arena/arenaFloor.js's location record and the stands' rail.
//!
//! Left out: src/world/arena/arenaFloor.js's block, ground, banners, exit doors and crowd seats (dfo-scene's `arena::floor`), and the
//! chain tag's hooks (`hurt`, `floor`, `intrude`: the host's callbacks).

#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's `!(a > b)` reads NaN as false; kept as written

use dfo_motor::jsmath;
use serde_json::{json, Value};

use crate::js::round;

/// The People of Daggerfall (FACTION.TXT): the hall's people talk as the city's do.
pub const UNDERCROFT_FACTION: f64 = 518.0;
/// The training pit's ring, metres.
pub const PIT_RING_R: f64 = 6.0;
/// Editor markers: archive 199, record 10 the start, 15 a random foe, 16 a fixed one.
const EDITOR: f64 = 199.0;
const START: f64 = 10.0;
const RANDOM: f64 = 15.0;
const FIXED: f64 = 16.0;

/// A person of the hall: their office, their picture, and StaticNPC's female flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HallPerson {
    pub role: &'static str,
    pub archive: f64,
    pub record: f64,
    pub female: bool,
}
const fn person(role: &'static str, archive: f64, record: f64, female: bool) -> HallPerson {
    HallPerson { role, archive, record, female }
}
/// The two with a post, then the hall's people in the order they take the markers out from the stair.
pub const PIT_MASTER: HallPerson = person("pitMaster", 357.0, 3.0, false);
pub const HALL_KEEPER: HallPerson = person("hallKeeper", 183.0, 12.0, false);
pub const UNDERCROFT_PEOPLE: [HallPerson; 9] = [
    person("fighter", 357.0, 10.0, false),
    person("armourer", 334.0, 14.0, false),
    person("fighter", 357.0, 11.0, false),
    person("keeper", 184.0, 16.0, false),
    person("fighter", 357.0, 7.0, false),
    person("fighter", 334.0, 11.0, false),
    person("keeper", 334.0, 7.0, false),
    person("keeper", 334.0, 17.0, false),
    person("keeper", 334.0, 18.0, true),
];
/// The beast tier's chained beasts (mobile types: Grizzly Bear, Sabertooth Tiger, Giant Scorpion, Grizzly Bear).
pub const UNDERCROFT_BEASTS: [f64; 4] = [4.0, 5.0, 20.0, 4.0];
/// The training pit's dummy; the Hall of Champions' trophies; a beast's chain; the braziers.
pub const PIT_DUMMY: [f64; 2] = [211.0, 20.0];
pub const HALL_TROPHIES: [[f64; 2]; 5] = [[200.0, 1.0], [207.0, 8.0], [200.0, 5.0], [207.0, 12.0], [207.0, 2.0]];
pub const BEAST_CHAIN: [f64; 2] = [211.0, 5.0];
pub const HALL_BRAZIER: [f64; 2] = [210.0, 19.0];
/// The reach of the light every lit place of the hall gives, metres.
pub const HALL_LIGHT_M: f64 = 7.0;
/// How far from the stair and from every place of the hall a marker must stand to hold a foe, metres (an RDB block).
pub const UNDERCROFT_DEEP_M: f64 = 51.2;
/// The undercroft's flats' identities, clear of any RDB object's.
const SEED: f64 = 1_430_454_272.0; // 0x55430000
/// The chained beasts' load ids, clear of any RDB marker's.
const CHAINED_LOAD_ID: f64 = 1_430_454_528.0; // 0x55430100
/// How far past the pit's ring the game server still finds a fighter of its bout, metres.
pub const PIT_RING_SLACK_M: f64 = 2.0;

/// A layout's editor marker: its archive (None reads as the editor's), record and place in its block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub archive: Option<f64>,
    pub record: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// A laid-out block: its markers and its origin in the dungeon's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct LaidBlock {
    pub markers: Vec<Marker>,
    pub origin_x: f64,
    pub origin_z: f64,
}

/// A flat the hall adds to its block (the block's frame): its picture, place, identity, and whether it is a person
/// (their office, faction and flags). Its action is always none.
#[derive(Clone, Debug, PartialEq)]
pub struct HallFlat {
    pub block: usize,
    pub archive: f64,
    pub record: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub position: f64,
    pub npc: bool,
    pub role: Option<&'static str>,
    pub faction_id: f64,
    pub flags: f64,
    pub raw_x: f64,
    pub raw_y: f64,
    pub raw_z: f64,
}

/// A lamp of the hall (the dungeon's frame) and its range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HallLight {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub range: f64,
}

/// A chained beast (the dungeon's frame) and its mobile type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HallBeast {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub mobile_type: f64,
}

/// `undercroftPopulation`'s answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndercroftHall {
    pub flats: Vec<HallFlat>,
    pub beasts: Vec<HallBeast>,
    pub lights: Vec<HallLight>,
    /// The training pit's centre and its passage's way back to the stair ([x, z]).
    pub pit: Option<[f64; 3]>,
    pub pit_axis: Option<[f64; 2]>,
    /// The Hall of Champions' centre.
    pub hall: Option<[f64; 3]>,
    /// How many markers stand empty.
    pub quiet: usize,
    /// The markers past the hall's reach where the layout's own foe stands.
    pub deep: Vec<[f64; 3]>,
    /// The hall's places (the stair and every marker it took) that reach is measured from.
    pub near: Vec<[f64; 3]>,
}

#[derive(Clone, Copy)]
struct Mark {
    x: f64,
    y: f64,
    z: f64,
    block: usize,
    k: usize,
}

/// `hypot || 1`.
fn len_or_one(x: f64, z: f64) -> f64 {
    let l = jsmath::hypot2(x, z);
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}

/// `undercroftPopulation`: the hall's population over a laid-out undercroft. The markers nearest the stair down take
/// the pit, then the Hall of Champions, then the people, then the beasts; the rest hold the layout's own foe again
/// past the hall's reach, or stand empty.
pub fn undercroft_population(blocks: &[LaidBlock]) -> UndercroftHall {
    let mut marks: Vec<Mark> = Vec::new();
    let mut start: Option<Mark> = None;
    for (block, b) in blocks.iter().enumerate() {
        for m in &b.markers {
            if m.archive.unwrap_or(EDITOR) != EDITOR {
                continue;
            }
            let at = Mark { x: m.x + b.origin_x, y: m.y, z: m.z + b.origin_z, block, k: marks.len() };
            if m.record == START && start.is_none() {
                start = Some(at);
            } else if m.record == RANDOM || m.record == FIXED {
                marks.push(at);
            }
        }
    }
    let mut out = UndercroftHall::default();
    if marks.is_empty() {
        return out;
    }
    let s = start.unwrap_or(marks[0]);
    let d = |m: &Mark| jsmath::hypot3(m.x - s.x, m.y - s.y, m.z - s.z);
    let mut order = marks.clone();
    dfo_js::sort_by(&mut order, |a, b| {
        let c = d(a) - d(b);
        if c != 0.0 && !c.is_nan() {
            c
        } else {
            a.k as f64 - b.k as f64
        }
    });
    let mut seed = 0.0;
    let mut flat = |out: &mut UndercroftHall,
                    m: &Mark,
                    archive: f64,
                    record: f64,
                    side: f64,
                    along: f64,
                    p: Option<&HallPerson>| {
        let (hx, hz) = (s.x - m.x, s.z - m.z);
        let hl = len_or_one(hx, hz);
        let (ux, uz) = (hx / hl, hz / hl);
        let (px, pz) = (-uz, ux);
        let b = &blocks[m.block];
        let x = m.x + px * side + ux * along - b.origin_x;
        let z = m.z + pz * side + uz * along - b.origin_z;
        let position = SEED + seed;
        seed += 1.0;
        out.flats.push(HallFlat {
            block: m.block,
            archive,
            record,
            x,
            y: m.y,
            z,
            position,
            npc: p.is_some(),
            role: p.map(|p| p.role),
            faction_id: if p.is_some() { UNDERCROFT_FACTION } else { 0.0 },
            flags: if p.is_some_and(|p| p.female) { 32.0 } else { 0.0 },
            raw_x: round(x / 0.025),
            raw_y: round(-m.y / 0.025),
            raw_z: round(z / 0.025),
        });
    };
    let lit = |out: &mut UndercroftHall, m: &Mark, range: f64| {
        out.lights.push(HallLight { x: m.x, y: m.y + 1.2, z: m.z, range });
    };
    let mut i = 0;
    // the training pit: its master, its dummy
    let pit = order[i];
    i += 1;
    flat(&mut out, &pit, PIT_MASTER.archive, PIT_MASTER.record, 0.0, 0.0, Some(&PIT_MASTER));
    flat(&mut out, &pit, PIT_DUMMY[0], PIT_DUMMY[1], 1.8, 0.0, None);
    flat(&mut out, &pit, HALL_BRAZIER[0], HALL_BRAZIER[1], -2.2, 0.0, None);
    out.pit = Some([pit.x, pit.y, pit.z]);
    let (hx, hz) = (s.x - pit.x, s.z - pit.z);
    let hl = len_or_one(hx, hz);
    out.pit_axis = Some([hx / hl, hz / hl]);
    lit(&mut out, &pit, HALL_LIGHT_M);
    // the Hall of Champions: its keeper, its trophies in a row beside her
    if i < order.len() {
        let hall = order[i];
        i += 1;
        flat(&mut out, &hall, HALL_KEEPER.archive, HALL_KEEPER.record, 0.0, 0.0, Some(&HALL_KEEPER));
        for (t, [a, r]) in HALL_TROPHIES.iter().enumerate() {
            let side = (if t % 2 == 1 { -1.0 } else { 1.0 }) * (1.1 + 0.45 * (t / 2) as f64);
            flat(&mut out, &hall, *a, *r, side, -0.3, None);
        }
        flat(&mut out, &hall, HALL_BRAZIER[0], HALL_BRAZIER[1], 0.0, 1.6, None);
        out.hall = Some([hall.x, hall.y, hall.z]);
        lit(&mut out, &hall, HALL_LIGHT_M);
    }
    for p in &UNDERCROFT_PEOPLE {
        if i >= order.len() {
            break;
        }
        let m = order[i];
        i += 1;
        flat(&mut out, &m, p.archive, p.record, 0.0, 0.0, Some(p));
        lit(&mut out, &m, HALL_LIGHT_M * 0.7);
    }
    for &mobile_type in &UNDERCROFT_BEASTS {
        if i >= order.len() {
            break;
        }
        let m = order[i];
        i += 1;
        out.beasts.push(HallBeast { x: m.x, y: m.y, z: m.z, mobile_type });
        flat(&mut out, &m, BEAST_CHAIN[0], BEAST_CHAIN[1], 1.2, 0.0, None);
        flat(&mut out, &m, BEAST_CHAIN[0], BEAST_CHAIN[1], -1.2, 0.0, None);
    }
    // past the hall's reach, the deep cellars hold the keep's own foes again
    out.near = std::iter::once([s.x, s.y, s.z]).chain(order[..i].iter().map(|m| [m.x, m.y, m.z])).collect();
    for m in &order[i..] {
        if !undercroft_hall_near(&out.near, Some([m.x, m.y, m.z])) {
            out.deep.push([m.x, m.y, m.z]);
        }
    }
    out.quiet = order.len() - i - out.deep.len();
    out
}

/// The same place as the JS's `${x}|${y}|${z}` key reads it (NaN its own, -0 and +0 one).
fn same_place(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(&b).all(|(p, q)| p == q || (p.is_nan() && q.is_nan()))
}

/// `deepFoesOf`: the layout's own foes (`place` reads each one's [x, y, z]) that stand at a `deep` marker.
pub fn deep_foes_of<'a, T>(layout: &'a [T], place: impl Fn(&T) -> [f64; 3], deep: &[[f64; 3]]) -> Vec<&'a T> {
    layout.iter().filter(|e| deep.iter().any(|m| same_place(place(e), *m))).collect()
}

/// A chained beast's foe record: passive, fixed, numbered by `arena_chained`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainedFoe {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub mobile_type: f64,
    pub fixed: bool,
    pub reaction: &'static str,
    pub gender: &'static str,
    pub spawn_distance_type: f64,
    pub load_id: f64,
    pub block_index: f64,
    pub arena_chained: usize,
}

/// `undercroftFoes`: the chained beasts at their markers, then the layout's foes at the deep markers. The page's build
/// and the game server's stand this one list.
pub fn undercroft_foes<'a, T>(
    hall: &UndercroftHall,
    layout: &'a [T],
    place: impl Fn(&T) -> [f64; 3],
) -> (Vec<ChainedFoe>, Vec<&'a T>) {
    let beasts = hall
        .beasts
        .iter()
        .enumerate()
        .map(|(i, b)| ChainedFoe {
            x: b.x,
            y: b.y,
            z: b.z,
            mobile_type: b.mobile_type,
            fixed: true,
            reaction: "passive",
            gender: "unspecified",
            spawn_distance_type: 0.0,
            load_id: CHAINED_LOAD_ID + i as f64,
            block_index: -1.0,
            arena_chained: i,
        })
        .collect();
    (beasts, deep_foes_of(layout, place, &hall.deep))
}

/// `inPitRing`: whether `feet` (the dungeon's frame) stand in the training pit's ring, a step's slack allowed.
pub fn in_pit_ring(pit: Option<[f64; 3]>, feet: Option<[f64; 3]>) -> bool {
    let (Some(p), Some(feet)) = (pit, feet) else { return false };
    jsmath::hypot2(feet[0] - p[0], feet[2] - p[2]) <= PIT_RING_R + PIT_RING_SLACK_M
        && (feet[1] - p[1]).abs() <= PIT_RING_R
}

/// `undercroftHallNear`: whether `feet` stand within UNDERCROFT_DEEP_M of any of the hall's places (`near`).
pub fn undercroft_hall_near(near: &[[f64; 3]], feet: Option<[f64; 3]>) -> bool {
    let Some(f) = feet else { return false };
    near.iter().any(|p| jsmath::hypot3(f[0] - p[0], f[1] - p[1], f[2] - p[2]) < UNDERCROFT_DEEP_M)
}

/// A beast's chain: the bout team's tag no other body carries, always held.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainTag {
    pub id: String,
    pub side: f64,
    pub out: bool,
    pub hold: bool,
    pub chained: bool,
}

/// `chainTag`: beast `n`'s chain (its hooks are the host's).
pub fn chain_tag(n: f64) -> ChainTag {
    ChainTag {
        id: format!("undercroft:chain:{}", crate::gate::js_num_str(n)),
        side: 0.0,
        out: false,
        hold: true,
        chained: true,
    }
}

/// src/world/arena/arenaFloor.js: the made location's id, the sand's radius, the ring the motor keeps a fighter in, and how far over
/// the sand a watcher stands before the rail keeps them off it.
pub const ARENA_FLOOR_LOCATION_ID: f64 = 2_147_479_808.0; // 0x7ffff100
pub const ARENA_FLOOR_BLOCK: &str = "ARENAFLR.RDB";
pub const SAND_R: f64 = 19.2;
pub const RING_R: f64 = 14.0;
pub const STANDS_RAIL_UP: f64 = 2.0;

/// `arenaFloorLocation`: the made location for a bout of `kind` ('ladder', 'rival' or 'watch') at the city (its
/// region and climate; the Daggerfall's by default), with the relay's bout when it has one. The record the dungeon
/// loader reads, as the JS builds it.
pub fn arena_floor_location(kind: &str, city: Option<&Value>, bout: Option<&str>) -> Value {
    let pick = |path: &str, d: Value| city.and_then(|c| c.pointer(path)).filter(|v| !v.is_null()).cloned().unwrap_or(d);
    let mut loc = json!({
        "name": "The Arena of Daggerfall",
        "regionIndex": pick("/regionIndex", json!(17)),
        "regionName": pick("/regionName", json!("Daggerfall")),
        "locationIndex": -1,
        "hasDungeon": true,
        "climate": {
            "worldClimate": pick("/climate/worldClimate", json!(227)),
            "climateType": pick("/climate/climateType", json!(2)),
        },
        "mapTableData": { "mapId": 0, "locationType": -1, "dungeonType": 0, "longitude": 0, "latitude": 0 },
        "exterior": { "exteriorData": { "locationId": ARENA_FLOOR_LOCATION_ID } },
        "dungeon": {
            "recordElement": { "header": { "locationId": ARENA_FLOOR_LOCATION_ID, "unknown": 0 } },
            "blocks": [{
                "x": 0, "z": 0, "blockName": ARENA_FLOOR_BLOCK, "isStartingBlock": true, "blockIndex": 0,
                "blockNumber": 0, "blockNumberStartIndexBitfield": 0,
            }],
        },
        "arenaFloor": kind,
    });
    if let Some(b) = bout.filter(|b| !b.is_empty()) {
        loc["arenaBout"] = json!(b);
    }
    loc
}

/// `isArenaFloor`: is this location the floor's instance?
pub fn is_arena_floor(loc: &Value) -> bool {
    loc.get("arenaFloor").is_some_and(Value::is_string)
        && loc.pointer("/dungeon/recordElement/header/locationId").and_then(Value::as_f64)
            == Some(ARENA_FLOOR_LOCATION_ID)
}

/// `arenaRing`: the ring the motor keeps a fighter inside, about the floor's centre `c`.
pub fn arena_ring(c: [f64; 3]) -> ([f64; 3], f64) {
    (c, RING_R)
}

/// The stands' rail: the sand's circle a watcher up on the terrace is kept out of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandsRail {
    pub centre: [f64; 3],
    pub radius: f64,
}

impl StandsRail {
    /// The motor's clamp: where a body at `pos` of radius `rad` inside the circle is put back to ([x, z]), or None.
    pub fn clamp(&self, pos: [f64; 3], rad: f64) -> Option<[f64; 2]> {
        let c = self.centre;
        let (dx, dz) = (pos[0] - c[0], pos[2] - c[2]);
        let d = jsmath::hypot2(dx, dz);
        let r = SAND_R + rad;
        if d >= r {
            return None;
        }
        Some(if d > 1e-6 { [c[0] + (dx / d) * r, c[2] + (dz / d) * r] } else { [c[0], c[2] - r] })
    }
}

/// `standsRail`: the rail for a watcher whose feet stand more than STANDS_RAIL_UP over the sand (`centre`'s y); None
/// for one on the sand already, for `free` (the session's host), or with no sand.
pub fn stands_rail(centre: Option<[f64; 3]>, feet_y: f64, free: bool) -> Option<StandsRail> {
    let centre = centre?;
    if free || !(feet_y > centre[1] + STANDS_RAIL_UP) {
        return None;
    }
    Some(StandsRail { centre, radius: SAND_R })
}
