//! The sea's word between the players of a cell (`src/systems/naval/navalWire.js`): the `nv` key of a player's foes
//! frame, and the directed `hit` frame's `nv`.
//!
//! CLIENT-DECIDES: the ships in `s` are stood by one client of the group (`src/scenes/naval/navalHost.js`), which
//! sails them, fights them and lands every blow on them; [`claim_beats`] is how two clients settle who stands one.
//! The relay reads nothing inside a foes frame. This port keeps the wire as it is today; see the crate's report.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::js::{int_in, int_val, num, round, to_int32, to_uint32};
use crate::tables::*;

/// The most ships one word says (`s` and `h` together).
pub const NAVAL_WIRE_SHIPS: usize = 8;
pub const NAVAL_WIRE_VOLLEYS: usize = 12;
pub const NAVAL_WIRE_BARRELS: usize = 8;
pub const NAVAL_WIRE_CASKS: usize = 12;
pub const NAVAL_WIRE_SPENT: usize = 8;
pub const NAVAL_WIRE_GONE: usize = 8;
/// The class rows an older build's door reads in `s`, `f` and `w`; a later row's ship rides `h`, its cask `j`.
pub const NAVAL_WIRE_OLD_CLASSES: usize = 15;
/// The radius within which players stand one sea between them (m).
pub const NAVAL_SHARE_RADIUS: f64 = 1200.0;
/// How long a volley stays in the word (ms).
pub const NAVAL_VOLLEY_KEEP_MS: f64 = 1500.0;
/// The Ships at sea a word says nothing of.
pub const TRAFFIC_DEFAULT: &str = "some";
/// One blow frame's ceiling on each damage.
pub const NAVAL_HIT_MAX: f64 = 400.0;
/// A ship's handover count's ceiling.
pub const NAVAL_GEN_MAX: f64 = 255.0;
/// The states on the wire, by code.
pub const WIRE_STATES: [&str; 6] = ["afloat", "struck", "sinking", "sunk", "prize", "boarded"];
pub const SIDE_CODES: [&str; 4] = ["starboard", "port", "bow", "stern"];
/// A captain's modes on the wire, by code (one not listed is said as `cruise`).
pub const MODE_CODES: [&str; 8] = ["cruise", "engage", "board", "flee", "answer", "struck", "prize", "boarded"];
const U32: f64 = 4294967295.0;

/// Of two players saying the same ship, whether the first holds her (`navalHost.js` `claimBeats`): the greater
/// handover count, on a tie the lower id as a string.
///
/// CLIENT-DECIDES (`src/scenes/naval/navalHost.js:503`): any page may say `gen` 255 and take every ship near it. To own
/// it the relay or game server would keep each ship's stander and count, and refuse a handover that is not due.
pub fn claim_beats(gen: f64, id: &str, other_gen: f64, other_id: &str) -> bool {
    gen > other_gen || (gen == other_gen && crate::js::js_str_lt(id, other_id))
}

/// A ship the owner stands, as the view hands it to [`naval_wire_record`]. A number the JS would read as `undefined`
/// is NaN here; `Option` marks the fields the JS reads with `??` or by `Number.isInteger`.
#[derive(Debug, Clone, Default)]
pub struct ShipView {
    pub n: f64,
    pub class_id: String,
    pub variant: f64,
    pub pos: Vec<f64>,
    pub yaw: f64,
    pub speed: f64,
    pub sails: f64,
    pub hull: f64,
    pub sail: f64,
    pub crew: f64,
    pub state: String,
    pub heel: f64,
    pub seed: f64,
    pub fire: bool,
    pub run_out: f64,
    pub gen: f64,
    pub region: f64,
    pub area: f64,
    pub temper: Option<String>,
    pub mode: Option<String>,
    pub struck_to: f64,
    pub deep: bool,
}

/// A volley of the last moments.
#[derive(Debug, Clone, Default)]
pub struct VolleyView {
    pub id: f64,
    pub shooter: f64,
    pub hull: f64,
    pub side: String,
    pub pos: Option<Vec<f64>>,
    pub yaw: f64,
    pub vel: Option<Vec<Option<f64>>>,
    pub elevation: f64,
    pub seed: f64,
    pub skill: Option<f64>,
    pub age: Option<f64>,
    pub shot: Option<String>,
}

/// A fire barrel dropped.
#[derive(Debug, Clone, Default)]
pub struct BarrelView {
    pub id: f64,
    pub pos: Vec<f64>,
    pub shooter: f64,
}

/// A cask (or the wreckage) afloat in the owner's sea.
#[derive(Debug, Clone, Default)]
pub struct CaskView {
    pub id: f64,
    pub pos: Option<Vec<f64>>,
    pub from: String,
    pub lot: String,
    pub deep: bool,
}

/// The owner's own boat at sea.
#[derive(Debug, Clone, Default)]
pub struct MeView {
    pub hull: f64,
    pub crippled: bool,
    /// Only `Some(false)` says the player keeps pirates off their deck.
    pub boarders: Option<bool>,
    pub crew: f64,
    pub battle: bool,
    pub boat_hull: f64,
}

/// What the owner says: everything [`naval_wire_record`] reads.
#[derive(Debug, Clone, Default)]
pub struct NavalView {
    pub ships: Vec<ShipView>,
    pub volleys: Vec<VolleyView>,
    pub barrels: Vec<BarrelView>,
    pub me: Option<MeView>,
    /// The notoriety by crown name.
    pub law: Vec<(String, f64)>,
    pub traffic: Option<String>,
    pub casks: Vec<CaskView>,
    pub spent: Vec<f64>,
    pub gone: Vec<f64>,
    pub laid: Vec<String>,
}

fn r2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}
fn r4(v: f64) -> f64 {
    round(v * 10000.0) / 10000.0
}
fn pct(v: f64) -> f64 {
    // Math.max(0, Math.min(100, NaN)) is NaN
    let r = round(v * 100.0);
    if r.is_nan() {
        r
    } else {
        r.clamp(0.0, 100.0)
    }
}
fn at(p: &[f64], i: usize) -> f64 {
    p.get(i).copied().unwrap_or(f64::NAN)
}
fn place<F: Fn([f64; 3]) -> [f64; 3]>(to_wire: &F, p: &[f64]) -> [f64; 3] {
    to_wire([at(p, 0), at(p, 1), at(p, 2)])
}
fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|&x| num(x)).collect())
}

/// The past-the-Bay naming `r` says of a ship: `[region, area]`, each -1 where it is no province's, or `None` for a
/// ship named on the Bay (`pastBayNaming`).
pub fn past_bay_naming(region: f64, area: f64) -> Option<[f64; 2]> {
    let region = if int_in(region, BAY_REGION_COUNT, CYRODIIL_REGION) { region } else { -1.0 };
    let area = if int_in(area, BAY_AREA_COUNT, AREA_COUNT - 1.0) { area } else { -1.0 };
    (region >= 0.0 || area >= 0.0).then_some([region, area])
}

/// The owner's word (`navalWireRecord`): `None` when there is nothing to say. `to_wire` takes a scene point to the
/// wire frame.
pub fn naval_wire_record<F: Fn([f64; 3]) -> [f64; 3]>(view: &NavalView, to_wire: F) -> Option<Value> {
    let (mut s, mut v, mut b, mut k, mut d, mut e, mut o, mut r, mut h) =
        (vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
    for sh in &view.ships {
        if s.len() + h.len() >= NAVAL_WIRE_SHIPS {
            break;
        }
        let Some(cls) = class_row(&sh.class_id) else { continue };
        if !sh.pos.iter().all(|x| x.is_finite()) {
            continue;
        }
        let p = place(&to_wire, &sh.pos);
        let state = WIRE_STATES.iter().position(|w| *w == sh.state).unwrap_or(0);
        let gen = (to_int32(sh.gen) as f64).clamp(0.0, NAVAL_GEN_MAX);
        let region = if int_in(sh.region, 0.0, BAY_REGION_COUNT - 1.0) { sh.region } else { -1.0 };
        let entry = nums(&[
            to_int32(sh.n) as f64,
            cls as f64,
            to_int32(sh.variant) as f64,
            r2(p[0]),
            r2(p[1]),
            r2(p[2]),
            r4(sh.yaw),
            r2(sh.speed),
            r2(sh.sails),
            pct(sh.hull),
            pct(sh.sail),
            pct(sh.crew),
            state as f64,
            round(sh.heel * 10.0) / 10.0,
            to_uint32(sh.seed) as f64,
            if sh.fire { 1.0 } else { 0.0 },
            (to_int32(sh.run_out) & 15) as f64,
            gen,
            region,
        ]);
        if cls < NAVAL_WIRE_OLD_CLASSES {
            s.push(entry)
        } else {
            h.push(entry)
        }
        if let Some(temper) = sh.temper.as_deref().and_then(|t| row_of(&TEMPERS, t)) {
            let mode = sh.mode.as_deref().and_then(|m| row_of(&MODE_CODES, m)).unwrap_or(0);
            let struck = if int_in(sh.struck_to, 0.0, 65535.0) { sh.struck_to } else { -1.0 };
            k.push(nums(&[to_int32(sh.n) as f64, temper as f64, mode as f64, struck]));
        }
        if sh.deep {
            d.push(num(to_int32(sh.n) as f64));
        }
        if let Some([rg, ar]) = past_bay_naming(sh.region, sh.area) {
            r.push(nums(&[to_int32(sh.n) as f64, rg, ar]));
        }
    }
    for vo in &view.volleys {
        if v.len() >= NAVAL_WIRE_VOLLEYS {
            break;
        }
        let Some(side) = row_of(&SIDE_CODES, &vo.side) else { continue };
        let Some(pos) = &vo.pos else { continue };
        let p = place(&to_wire, pos);
        let vel = |i: usize| vo.vel.as_ref().and_then(|w| w.get(i).copied().flatten()).unwrap_or(0.0);
        let age = round(vo.age.unwrap_or(0.0));
        v.push(nums(&[
            to_uint32(vo.id) as f64,
            to_int32(vo.shooter) as f64,
            to_int32(vo.hull) as f64,
            side as f64,
            r2(p[0]),
            r2(p[1]),
            r2(p[2]),
            r4(vo.yaw),
            r2(vel(0)),
            r2(vel(2)),
            r4(vo.elevation),
            to_uint32(vo.seed) as f64,
            r2(vo.skill.unwrap_or(0.5)),
            if age.is_nan() { age } else { age.clamp(0.0, NAVAL_VOLLEY_KEEP_MS) },
        ]));
        if let Some(code) = vo.shot.as_deref().and_then(|s| row_of(&SHOT_ORDER, s)) {
            o.push(nums(&[to_uint32(vo.id) as f64, code as f64]));
        }
    }
    for ba in &view.barrels {
        if b.len() >= NAVAL_WIRE_BARRELS {
            break;
        }
        let p = place(&to_wire, &ba.pos);
        let shooter = if int_in(ba.shooter, 0.0, 65535.0) { ba.shooter } else { -1.0 };
        b.push(nums(&[to_uint32(ba.id) as f64, r2(p[0]), r2(p[1]), r2(p[2]), shooter]));
    }
    let mut out = Map::new();
    let (s_n, h_n, v_n, b_n) = (s.len(), h.len(), v.len(), b.len());
    out.insert("s".into(), Value::Array(s));
    out.insert("v".into(), Value::Array(v));
    out.insert("b".into(), Value::Array(b));
    let (mut f, mut w, mut j) = (vec![], vec![], vec![]);
    // each of `j`'s entries: whether it is the wreckage's (five fields)
    let mut j_salvage: Vec<bool> = vec![];
    for c in &view.casks {
        let salvage = c.lot == SALVAGE_LOT;
        let kind_in_j = j_salvage.iter().filter(|&&x| x == salvage).count();
        if (if salvage { w.len() } else { f.len() }) + kind_in_j >= NAVAL_WIRE_CASKS {
            continue;
        }
        let cls = class_row(&c.from);
        let lot = row_of(&LOT_KEYS, &c.lot);
        let (Some(cls), Some(pos)) = (cls, &c.pos) else { continue };
        if !salvage && lot.is_none() {
            continue;
        }
        let half: Vec<f64> = pos.iter().map(|&x| round(x * 2.0) / 2.0).collect();
        let p = place(&to_wire, &half);
        let old = cls < NAVAL_WIRE_OLD_CLASSES;
        let id = to_uint32(c.id) as f64;
        if salvage {
            let entry = nums(&[id, r2(p[0]), r2(p[1]), r2(p[2]), cls as f64]);
            if old {
                w.push(entry)
            } else {
                j.push(entry);
                j_salvage.push(true);
            }
        } else {
            let entry = nums(&[id, r2(p[0]), r2(p[1]), r2(p[2]), cls as f64, lot.unwrap_or(0) as f64]);
            if old {
                f.push(entry)
            } else {
                j.push(entry);
                j_salvage.push(false);
            }
            if c.deep {
                e.push(num(id));
            }
        }
    }
    for (key, list) in [("f", f), ("w", w), ("h", h), ("j", j), ("d", d), ("e", e), ("o", o), ("r", r)] {
        if !list.is_empty() {
            out.insert(key.into(), Value::Array(list));
        }
    }
    if let Some(me) = &view.me {
        let boarders = if me.boarders == Some(false) { 0 } else { 1 };
        out.insert("p".into(), json!([num(pct(me.hull)), if me.crippled { 1 } else { 0 }, boarders]));
    }
    let laid = view.laid.iter().fold(0u32, |m, side| row_of(&SIDE_CODES, side).map_or(m, |i| m | (1 << i)));
    if laid != 0 {
        out.insert("g".into(), json!(laid));
    }
    if !k.is_empty() {
        out.insert("k".into(), Value::Array(k));
    }
    if let Some(me) = &view.me {
        if int_in(me.crew, 0.0, 65535.0) && int_in(me.boat_hull, 0.0, (HULL_NAMES.len() - 1) as f64) {
            out.insert("m".into(), json!([num(me.crew), if me.battle { 1 } else { 0 }, num(me.boat_hull)]));
        }
    }
    let mut law = vec![];
    for (i, crown) in CROWNS.iter().enumerate() {
        // view.law[c.name] ?? 0 - the last entry of a name, as an object keeps it
        let raw = view.law.iter().rev().find(|(n, _)| n == crown).map_or(0.0, |x| x.1);
        let n = round(raw);
        if n > 0.0 {
            law.push(json!([i, num(n.min(NOTORIETY_MAX))]));
        }
    }
    let n_some = !law.is_empty();
    if n_some {
        out.insert("n".into(), Value::Array(law));
    }
    let t = view.traffic.as_deref().and_then(|t| row_of(&DENSITY_KEYS, t));
    let t_some = t.is_some() && view.traffic.as_deref() != Some(TRAFFIC_DEFAULT);
    if t_some {
        out.insert("t".into(), json!(t));
    }
    let tail = |xs: &[f64], max: usize| -> Vec<Value> {
        let ok: Vec<f64> = xs.iter().copied().filter(|&x| int_in(x, 0.0, U32)).collect();
        ok[ok.len().saturating_sub(max)..].iter().map(|&x| num(x)).collect()
    };
    let l = tail(&view.spent, NAVAL_WIRE_SPENT);
    let q = tail(&view.gone, NAVAL_WIRE_GONE);
    if !l.is_empty() {
        out.insert("l".into(), Value::Array(l));
    }
    if !q.is_empty() {
        out.insert("q".into(), Value::Array(q));
    }
    let says = s_n + h_n + v_n + b_n > 0
        || view.me.is_some()
        || n_some
        || t_some
        || ["f", "w", "j", "l", "g", "q"].iter().any(|key| out.contains_key(*key));
    says.then_some(Value::Object(out))
}

/// A ship of a peer's word, through the door.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ship {
    pub n: i64,
    pub class_id: &'static str,
    pub hull: usize,
    pub variant: i64,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub speed: f64,
    pub sails: f64,
    pub hull100: i64,
    pub sail100: i64,
    pub crew100: i64,
    pub state: &'static str,
    pub heel: f64,
    pub seed: i64,
    pub fire: bool,
    pub run_out: i64,
    pub gen: i64,
    pub region: i64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub deep: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<i64>,
}

/// A volley of a peer's word: every receiver flies its balls from it, hitting nothing.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Volley {
    pub id: i64,
    pub shooter: i64,
    pub hull: i64,
    pub side: &'static str,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub vel: [f64; 3],
    pub elevation: f64,
    pub seed: i64,
    pub skill: f64,
    pub age: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot: Option<&'static str>,
}

/// A fire barrel of a peer's word.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Barrel {
    pub id: i64,
    pub pos: [f64; 3],
    pub shooter: i64,
}

/// A cask (or the wreckage) of a peer's sea.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cask {
    pub id: i64,
    pub pos: [f64; 3],
    pub from: &'static str,
    pub lot: &'static str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub deep: bool,
}

/// The peer's own boat as `p` says it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Me {
    pub hull: f64,
    pub crippled: bool,
    pub boarders: bool,
}

/// A ship's captain as `k` says it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Captain {
    pub temper: &'static str,
    pub mode: &'static str,
    pub struck_to: i64,
}

/// The peer's own boat as `m` says it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Boat {
    pub crew: i64,
    pub battle: bool,
    pub hull: i64,
}

/// A peer's word, read whole (`validNavalRecord`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NavalRecord {
    pub ships: Vec<Ship>,
    pub volleys: Vec<Volley>,
    pub barrels: Vec<Barrel>,
    pub me: Option<Me>,
    pub law: BTreeMap<&'static str, i64>,
    pub traffic: &'static str,
    pub casks: Vec<Cask>,
    /// By ship number, in the word's order (a number said twice keeps its first place and its last captain).
    pub captains: Vec<(i64, Captain)>,
    pub boat: Option<Boat>,
    pub spent: Vec<i64>,
    pub gone: Vec<i64>,
    pub laid: Vec<&'static str>,
}

/// `raw.x ?? fallback` reads null as absent; `raw.x !== undefined` does not.
fn present(raw: &Map<String, Value>, key: &str) -> Option<Value> {
    raw.get(key).filter(|v| !v.is_null()).cloned()
}
fn finite_list(w: &Value) -> Option<Vec<f64>> {
    w.as_array()?.iter().map(Value::as_f64).collect()
}
fn ints_list(v: &Value, max: usize, hi: f64) -> Option<Vec<i64>> {
    let a = v.as_array()?;
    if a.len() > max || !a.iter().all(|x| int_val(Some(x), 0.0, hi)) {
        return None;
    }
    Some(a.iter().map(|x| x.as_f64().unwrap_or(0.0) as i64).collect())
}
fn put<T>(list: &mut Vec<(i64, T)>, key: i64, value: T) {
    match list.iter_mut().find(|e| e.0 == key) {
        Some(e) => e.1 = value,
        None => list.push((key, value)),
    }
}

fn ship_of(w: &Value) -> Option<Ship> {
    let w = finite_list(w)?;
    if ![16, 17, 19].contains(&w.len()) {
        return None;
    }
    if !int_in(w[0], 0.0, 65535.0) || !int_in(w[1], 0.0, (SHIP_CLASSES.len() - 1) as f64) {
        return None;
    }
    let (class_id, hull) = SHIP_CLASSES[w[1] as usize];
    let variants = HULL_VARIANT_COUNTS[hull] as f64;
    if !int_in(w[2], 0.0, (variants - 1.0).max(0.0)) {
        return None;
    }
    let pos = [w[3], w[4], w[5]];
    if !in_bounds(&pos) || w[6].abs() > 7.0 || w[7] < 0.0 || w[7] > 40.0 || w[8] < 0.0 || w[8] > 1.0 {
        return None;
    }
    if !int_in(w[9], 0.0, 100.0)
        || !int_in(w[10], 0.0, 100.0)
        || !int_in(w[11], 0.0, 100.0)
        || !int_in(w[12], 0.0, (WIRE_STATES.len() - 1) as f64)
    {
        return None;
    }
    if w[13].abs() > 90.0
        || !int_in(w[14], 0.0, U32)
        || (w[15] != 0.0 && w[15] != 1.0)
        || (w.len() >= 17 && !int_in(w[16], 0.0, 15.0))
    {
        return None;
    }
    if w.len() == 19 && (!int_in(w[17], 0.0, NAVAL_GEN_MAX) || !int_in(w[18], -1.0, BAY_REGION_COUNT - 1.0)) {
        return None;
    }
    Some(Ship {
        n: w[0] as i64,
        class_id,
        hull,
        variant: w[2] as i64,
        pos,
        yaw: w[6],
        speed: w[7],
        sails: w[8],
        hull100: w[9] as i64,
        sail100: w[10] as i64,
        crew100: w[11] as i64,
        state: WIRE_STATES[w[12] as usize],
        heel: w[13],
        seed: w[14] as i64,
        fire: w[15] == 1.0,
        run_out: w.get(16).map_or(0, |&x| x as i64),
        gen: w.get(17).map_or(0, |&x| x as i64),
        region: w.get(18).map_or(-1, |&x| x as i64),
        deep: false,
        area: None,
    })
}

fn cask_of(w: &Value) -> Option<Cask> {
    let w = finite_list(w)?;
    if (w.len() != 5 && w.len() != 6) || !int_in(w[0], 0.0, U32) {
        return None;
    }
    let pos = [w[1], w[2], w[3]];
    if !in_bounds(&pos)
        || !int_in(w[4], 0.0, (SHIP_CLASSES.len() - 1) as f64)
        || (w.len() == 6 && !int_in(w[5], 0.0, (LOT_KEYS.len() - 1) as f64))
    {
        return None;
    }
    Some(Cask {
        id: w[0] as i64,
        pos,
        from: SHIP_CLASSES[w[4] as usize].0,
        lot: if w.len() == 6 { LOT_KEYS[w[5] as usize] } else { SALVAGE_LOT },
        deep: false,
    })
}

fn volley_of(w: &Value) -> Option<Volley> {
    let w = finite_list(w)?;
    if w.len() != 13 && w.len() != 14 {
        return None;
    }
    if !int_in(w[0], 0.0, U32)
        || !int_in(w[1], -1.0, 65535.0)
        || !int_in(w[2], 0.0, (HULL_NAMES.len() - 1) as f64)
        || !int_in(w[3], 0.0, (SIDE_CODES.len() - 1) as f64)
    {
        return None;
    }
    let pos = [w[4], w[5], w[6]];
    if !in_bounds(&pos)
        || w[7].abs() > 7.0
        || w[8].abs() > 40.0
        || w[9].abs() > 40.0
        || w[10].abs() > 1.6
        || !int_in(w[11], 0.0, U32)
        || w[12] < 0.0
        || w[12] > 1.0
    {
        return None;
    }
    if w.len() == 14 && !int_in(w[13], 0.0, NAVAL_VOLLEY_KEEP_MS) {
        return None;
    }
    Some(Volley {
        id: w[0] as i64,
        shooter: w[1] as i64,
        hull: w[2] as i64,
        side: SIDE_CODES[w[3] as usize],
        pos,
        yaw: w[7],
        vel: [w[8], 0.0, w[9]],
        elevation: w[10],
        seed: w[11] as i64,
        skill: w[12],
        age: w.get(13).map_or(0, |&x| x as i64),
        shot: None,
    })
}

fn barrel_of(w: &Value) -> Option<Barrel> {
    let w = finite_list(w)?;
    if (w.len() != 4 && w.len() != 5) || !int_in(w[0], 0.0, U32) {
        return None;
    }
    let pos = [w[1], w[2], w[3]];
    if !in_bounds(&pos) || (w.len() == 5 && !int_in(w[4], -1.0, 65535.0)) {
        return None;
    }
    Some(Barrel { id: w[0] as i64, pos, shooter: w.get(4).map_or(-1, |&x| x as i64) })
}

fn captains_of(raw: Option<&Value>) -> Option<Vec<(i64, Captain)>> {
    let mut out = vec![];
    let Some(raw) = raw else { return Some(out) };
    let a = raw.as_array()?;
    if a.len() > NAVAL_WIRE_SHIPS {
        return None;
    }
    for w in a {
        let x = w.as_array()?;
        let g = |i: usize| x.get(i);
        if !int_val(g(0), 0.0, 65535.0)
            || !int_val(g(1), 0.0, (TEMPERS.len() - 1) as f64)
            || !int_val(g(2), 0.0, (MODE_CODES.len() - 1) as f64)
            || !int_val(g(3), -1.0, 65535.0)
        {
            return None;
        }
        let v = |i: usize| x[i].as_f64().unwrap_or(0.0) as i64;
        let captain = Captain { temper: TEMPERS[v(1) as usize], mode: MODE_CODES[v(2) as usize], struck_to: v(3) };
        put(&mut out, v(0), captain);
    }
    Some(out)
}

fn naming_of(raw: Option<&Value>) -> Option<Vec<(i64, (i64, i64))>> {
    let mut out = vec![];
    let Some(raw) = raw else { return Some(out) };
    let a = raw.as_array()?;
    if a.len() > NAVAL_WIRE_SHIPS {
        return None;
    }
    for w in a {
        let x = w.as_array()?;
        let region_ok = |v: &Value| v.as_f64() == Some(-1.0) || int_val(Some(v), BAY_REGION_COUNT, CYRODIIL_REGION);
        let area_ok = |v: &Value| v.as_f64() == Some(-1.0) || int_val(Some(v), BAY_AREA_COUNT, AREA_COUNT - 1.0);
        if x.len() != 3 || !int_val(x.first(), 0.0, 65535.0) || !region_ok(&x[1]) || !area_ok(&x[2]) {
            return None;
        }
        let v = |i: usize| x[i].as_f64().unwrap_or(0.0) as i64;
        if v(1) == -1 && v(2) == -1 {
            return None;
        }
        put(&mut out, v(0), (v(1), v(2)));
    }
    Some(out)
}

/// A peer's word through the door (`validNavalRecord`): the whole word, or `None`.
pub fn valid_naval_record(raw: &Value) -> Option<NavalRecord> {
    let raw = raw.as_object()?;
    let list = |key: &str| -> Option<Vec<Value>> {
        match present(raw, key) {
            None => Some(vec![]),
            Some(v) => v.as_array().cloned(),
        }
    };
    let (s, v, b, later) = (list("s")?, list("v")?, list("b")?, list("h")?);
    if s.len() + later.len() > NAVAL_WIRE_SHIPS || v.len() > NAVAL_WIRE_VOLLEYS || b.len() > NAVAL_WIRE_BARRELS {
        return None;
    }
    let mut ships = s.iter().chain(later.iter()).map(ship_of).collect::<Option<Vec<_>>>()?;
    let mut volleys = v.iter().map(volley_of).collect::<Option<Vec<_>>>()?;
    let barrels = b.iter().map(barrel_of).collect::<Option<Vec<_>>>()?;
    let me = match raw.get("p") {
        None => None,
        Some(p) => {
            let p = p.as_array()?;
            if p.len() != 3
                || !int_val(p.first(), 0.0, 100.0)
                || !int_val(p.get(1), 0.0, 1.0)
                || !int_val(p.get(2), 0.0, 1.0)
            {
                return None;
            }
            let x = |i: usize| p[i].as_f64().unwrap_or(0.0);
            Some(Me { hull: x(0) / 100.0, crippled: x(1) == 1.0, boarders: x(2) == 1.0 })
        }
    };
    let mut law = BTreeMap::new();
    if let Some(n) = raw.get("n") {
        let n = n.as_array()?;
        if n.len() > CROWNS.len() {
            return None;
        }
        for w in n {
            let x = w.as_array()?;
            if x.len() != 2
                || !int_val(x.first(), 0.0, (CROWNS.len() - 1) as f64)
                || !int_val(x.get(1), 0.0, NOTORIETY_MAX)
            {
                return None;
            }
            law.insert(CROWNS[x[0].as_f64().unwrap_or(0.0) as usize], x[1].as_f64().unwrap_or(0.0) as i64);
        }
    }
    if let Some(t) = raw.get("t") {
        if !int_val(Some(t), 0.0, (DENSITY_KEYS.len() - 1) as f64) {
            return None;
        }
    }
    let (lots, wrecks, later2) = (list("f")?, list("w")?, list("j")?);
    let len_is = |w: &Value, n: usize| {
        w.as_array().is_some_and(|a| a.len() == n) || w.as_str().is_some_and(|s| crate::js::js_len(s) == n)
    };
    if !lots.iter().all(|w| len_is(w, 6)) || !wrecks.iter().all(|w| len_is(w, 5)) {
        return None;
    }
    let words: Vec<&Value> = lots.iter().chain(wrecks.iter()).chain(later2.iter()).collect();
    let six = words.iter().filter(|w| len_is(w, 6)).count();
    if six > NAVAL_WIRE_CASKS || words.len() - six > NAVAL_WIRE_CASKS {
        return None;
    }
    let mut casks = words.iter().map(|w| cask_of(w)).collect::<Option<Vec<_>>>()?;
    let captains = captains_of(raw.get("k"))?;
    let boat = match raw.get("m") {
        None => None,
        Some(m) => {
            let m = m.as_array()?;
            if !int_val(m.first(), 0.0, 65535.0)
                || !int_val(m.get(1), 0.0, 1.0)
                || !int_val(m.get(2), 0.0, (HULL_NAMES.len() - 1) as f64)
            {
                return None;
            }
            let x = |i: usize| m[i].as_f64().unwrap_or(0.0) as i64;
            Some(Boat { crew: x(0), battle: x(1) == 1, hull: x(2) })
        }
    };
    let ids = |key: &str, max: usize, hi: f64| match present(raw, key) {
        None => Some(vec![]),
        Some(v) => ints_list(&v, max, hi),
    };
    let spent = ids("l", NAVAL_WIRE_SPENT, U32)?;
    let gone = ids("q", NAVAL_WIRE_GONE, U32)?;
    let g = match raw.get("g") {
        None => 0,
        Some(g) if int_val(Some(g), 0.0, 15.0) => g.as_f64().unwrap_or(0.0) as u32,
        Some(_) => return None,
    };
    let laid = SIDE_CODES.iter().enumerate().filter(|(i, _)| g & (1 << i) != 0).map(|(_, s)| *s).collect();
    let deep_ships = ids("d", NAVAL_WIRE_SHIPS, 65535.0)?;
    let deep_casks = ids("e", NAVAL_WIRE_CASKS, U32)?;
    for sh in &mut ships {
        if deep_ships.contains(&sh.n) {
            sh.deep = true;
        }
    }
    let naming = naming_of(raw.get("r"))?;
    for sh in &mut ships {
        if let Some((_, (region, area))) = naming.iter().find(|e| e.0 == sh.n) {
            if sh.region < 0 && *region >= 0 {
                sh.region = *region;
            }
            sh.area = Some(*area);
        }
    }
    for c in &mut casks {
        if c.lot != SALVAGE_LOT && deep_casks.contains(&c.id) {
            c.deep = true;
        }
    }
    let loaded = list("o")?;
    if loaded.len() > NAVAL_WIRE_VOLLEYS {
        return None;
    }
    let mut loads = vec![];
    for w in &loaded {
        let x = w.as_array()?;
        if x.len() != 2 || !int_val(x.first(), 0.0, U32) || !int_val(x.get(1), 0.0, (SHOT_ORDER.len() - 1) as f64) {
            return None;
        }
        loads.push((x[0].as_f64().unwrap_or(0.0) as i64, x[1].as_f64().unwrap_or(0.0) as usize));
    }
    for vo in &mut volleys {
        if let Some((_, shot)) = loads.iter().find(|l| l.0 == vo.id) {
            vo.shot = Some(SHOT_ORDER[*shot]);
        }
    }
    let traffic = match raw.get("t") {
        None => TRAFFIC_DEFAULT,
        Some(t) => DENSITY_KEYS[t.as_f64().unwrap_or(0.0) as usize],
    };
    Some(NavalRecord { ships, volleys, barrels, me, law, traffic, casks, captains, boat, spent, gone, laid })
}

/// A blow's fire: none, a ball's, or a barrel's (it burns longer and hotter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fire {
    #[default]
    None,
    Ball,
    Barrel,
}

impl Serialize for Fire {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Fire::None => s.serialize_bool(false),
            Fire::Ball => s.serialize_bool(true),
            Fire::Barrel => s.serialize_str("barrel"),
        }
    }
}

/// A blow on a ship, a grapple, or a cask's claim or its answer, as its striker says it (`navalHitData`'s blow). The
/// JS's defaults: no hurt, no fire, the `hull` zone.
#[derive(Debug, Clone, Default)]
pub struct Blow {
    pub n: f64,
    pub hull: f64,
    pub sail: f64,
    pub crew: f64,
    pub fire: Fire,
    /// `hull`, `rig` or `holed`; any other reads as the hull's.
    pub zone: String,
    pub grapple: bool,
    pub cask: Option<f64>,
    pub answer: bool,
    pub ram: bool,
}

/// The directed `hit` frame's body (`navalHitData`): `{ to, nv }`.
///
/// CLIENT-DECIDES (`src/systems/naval/navalWire.js:603`): the striker's client works out the hurt, and the stander's
/// client lands it (`validNavalHit` caps it at one broadside's worth). The game server would need the ships and the
/// guns to roll these.
pub fn naval_hit_data(to: &str, blow: &Blow) -> Value {
    let mut nv = Map::new();
    nv.insert("n".into(), json!(to_int32(blow.n)));
    nv.insert("h".into(), num(round(blow.hull)));
    nv.insert("s".into(), num(round(blow.sail)));
    nv.insert("c".into(), json!(to_int32(blow.crew)));
    nv.insert("f".into(), json!(blow.fire as u8));
    nv.insert(
        "z".into(),
        json!(match blow.zone.as_str() {
            "rig" => 1,
            "holed" => 2,
            _ => 0,
        }),
    );
    if blow.ram && !blow.grapple && blow.cask.is_none() {
        nv.insert("r".into(), json!(1));
    }
    if blow.grapple {
        nv.insert("g".into(), json!(1));
    }
    if let Some(cask) = blow.cask {
        nv.insert("k".into(), json!(to_uint32(cask)));
        if blow.answer {
            nv.insert("a".into(), json!(1));
        }
    }
    json!({ "to": to, "nv": nv })
}

/// A blow through the door (`validNavalHit`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub n: i64,
    pub hull: i64,
    pub sail: i64,
    pub crew: i64,
    pub fire: Fire,
    pub zone: &'static str,
    pub grapple: bool,
    pub cask: Option<i64>,
    pub answer: bool,
    pub ram: bool,
}

/// A blow on a ship I stand, through the door: bounded hurt and a known zone, or a hurtless grapple, cask claim or
/// answer. `None` for anything else.
pub fn valid_naval_hit(data: &Value) -> Option<Hit> {
    let nv = data.get("nv")?.as_object()?;
    let g = |k: &str| nv.get(k);
    if !int_val(g("n"), 0.0, 65535.0)
        || !int_val(g("h"), 0.0, NAVAL_HIT_MAX)
        || !int_val(g("s"), 0.0, NAVAL_HIT_MAX)
        || !int_val(g("c"), 0.0, 60.0)
    {
        return None;
    }
    if !int_val(g("f"), 0.0, 2.0) || !int_val(g("z"), 0.0, 2.0) {
        return None;
    }
    let x = |k: &str| g(k).and_then(Value::as_f64).unwrap_or(0.0);
    let hurt = x("h") != 0.0 || x("s") != 0.0 || x("c") != 0.0 || x("f") != 0.0;
    let is_one = |k: &str| g(k).and_then(Value::as_f64) == Some(1.0);
    if g("g").is_some() && (!is_one("g") || hurt) {
        return None;
    }
    if g("k").is_some() && (!int_val(g("k"), 0.0, U32) || g("g").is_some() || hurt) {
        return None;
    }
    if g("a").is_some() && (!is_one("a") || g("k").is_none()) {
        return None;
    }
    if g("r").is_some() && (!is_one("r") || g("g").is_some() || g("k").is_some()) {
        return None;
    }
    Some(Hit {
        n: x("n") as i64,
        hull: x("h") as i64,
        sail: x("s") as i64,
        crew: x("c") as i64,
        fire: match x("f") as u8 {
            2 => Fire::Barrel,
            1 => Fire::Ball,
            _ => Fire::None,
        },
        zone: ["hull", "rig", "holed"][x("z") as usize],
        grapple: is_one("g"),
        cask: g("k").map(|_| x("k") as i64),
        answer: is_one("a"),
        ram: is_one("r"),
    })
}

/// Past this share of NAVAL_SHARE_RADIUS a launcher keeps launching (`navalHost.js` SHARE_HYSTERESIS).
pub const SHARE_HYSTERESIS: f64 = 1.25;
/// The players within twice this of a harbour stand its moored ships between them (`navalHost.js` HARBOUR_STAND).
pub const HARBOUR_STAND: f64 = 1200.0;

/// A peer this client can place: their id and their feet (x, y, z).
#[derive(Debug, Clone, PartialEq)]
pub struct PeerFeet {
    pub id: String,
    pub feet: [f64; 3],
}

/// Whether this client rolls for the group it stands in (`campEncounters.js` amGroupRollOwner): greedy by id, the
/// lowest rolls and each next id rolls unless a roller already chosen stands within `radius` of it.
///
/// CLIENT-DECIDES (`src/scenes/naval/navalHost.js:2225` launchesTraffic, `:1980`, `:2235` the harbour's ships): the
/// sea's ships are launched and stood by the client this elects. To own it the game server would launch the ships of a
/// sea its players share and say them, as it does the land's foes.
pub fn am_group_roll_owner(my_id: Option<&str>, my_feet: Option<[f64; 3]>, peers: &[PeerFeet], radius: f64) -> bool {
    let (Some(me), Some(feet)) = (my_id, my_feet) else { return true };
    if peers.is_empty() {
        return true;
    }
    let r2 = radius * radius;
    let near = |a: &[f64; 3], b: &[f64; 3]| {
        let dx = a[0] - b[0];
        let dz = a[2] - b[2];
        dx * dx + dz * dz <= r2
    };
    let mut all: Vec<(&str, [f64; 3])> = vec![(me, feet)];
    all.extend(peers.iter().filter(|p| p.id != me).map(|p| (p.id.as_str(), p.feet)));
    // a stable sort by id as JS strings compare
    all.sort_by(|a, b| {
        if crate::js::js_str_lt(a.0, b.0) {
            std::cmp::Ordering::Less
        } else if crate::js::js_str_lt(b.0, a.0) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let mut rollers: Vec<[f64; 3]> = vec![];
    for (id, f) in all {
        let taken = rollers.iter().any(|r| near(r, &f));
        if id == me {
            return !taken;
        }
        if !taken {
            rollers.push(f);
        }
    }
    true
}
