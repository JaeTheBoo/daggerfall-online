//! Come Sail Away's word (`src/systems/comeSailAway/comeSailAwayWire.js`): `sa` on a player's foes frame, the boats
//! they own as the others see them, and the way of one under way (CSA-K) that a reader leads her along.
//!
//! Each key: the boats (`b`), their way (`m`), their numbers (`u`), the cabin flag, and the marks each boat shows (her
//! name `n`, flag `f`, paint `l`, fittings `d`, name board `p` and figurehead `h`), read through their doors in
//! [`crate::marks`]. A mark the door refuses is none, never a reason to drop the word.

use std::collections::HashSet;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::js::{int_in, js_len, num, round, safe_int, to_int32};
use crate::marks::*;
use crate::tables::{in_bounds, HULL_NAMES, HULL_VARIANT_COUNTS, POSE_ABOARD_SLOTS};

/// The boats one word carries.
pub const CSA_WIRE_BOATS_MAX: usize = POSE_ABOARD_SLOTS;
/// The variants a boat can be.
pub const CSA_WIRE_VARIANTS: f64 = 10.0;
/// The sails a hull's bits can name.
pub const CSA_WIRE_SAILS_MAX: u32 = 16;
/// A way (natives a second) and a turn (degrees a second) past these are no boat's.
pub const CSA_WIRE_SPEED_MAX: f64 = 2.0 * 1024.0 * 1024.0;
pub const CSA_WIRE_TURN_MAX: f64 = 36000.0;

/// A boat as the owner's view hands it to [`csa_wire_record`]: scene units, the turn in degrees a real second.
#[derive(Debug, Clone)]
pub struct CsaBoatView {
    pub hull: f64,
    pub variant: f64,
    pub position: Option<Vec<f64>>,
    pub rotation: Option<Vec<f64>>,
    pub sails: f64,
    pub helm: bool,
    pub light: bool,
    pub velocity: Option<Vec<f64>>,
    pub turn: f64,
    pub uid: f64,
    /// Her name, as the ledger keeps it (only a string is a name).
    pub name: Option<String>,
    /// Her flag, paint, fittings and carving as her record holds them, each taken through its door.
    pub flag: Option<Value>,
    pub livery: Option<Value>,
    pub fittings: Option<Value>,
    pub figurehead: Option<Value>,
    /// Her name board shown.
    pub plaque: bool,
}

fn r2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}
fn r4(v: f64) -> f64 {
    round(v * 10000.0) / 10000.0
}
fn finite3(p: &Option<Vec<f64>>) -> Option<[f64; 3]> {
    let p = p.as_ref()?;
    (p.len() == 3 && p.iter().all(|x| x.is_finite())).then(|| [p[0], p[1], p[2]])
}

/// The owner's word (`csaWireRecord`): `None` when no boat stands.
pub fn csa_wire_record<F: Fn([f64; 3]) -> [f64; 3]>(view: &[CsaBoatView], to_wire: F) -> Option<Value> {
    let (mut b, mut m, mut u) = (vec![], vec![], vec![]);
    let (mut n, mut f, mut l, mut d, mut pl, mut h) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    let mut under_way = false;
    for v in view {
        if b.len() >= CSA_WIRE_BOATS_MAX {
            break;
        }
        let Some(position) = finite3(&v.position) else { continue };
        let Some(q) = v.rotation.as_ref().filter(|q| q.len() == 4) else { continue };
        if !int_in(v.hull, 0.0, (HULL_NAMES.len() - 1) as f64) {
            continue;
        }
        let p = to_wire(position);
        b.push(Value::Array(
            [
                v.hull,
                to_int32(v.variant) as f64,
                r2(p[0]),
                r2(p[1]),
                r2(p[2]),
                r4(q[0]),
                r4(q[1]),
                r4(q[2]),
                r4(q[3]),
                (to_int32(v.sails) & ((1 << CSA_WIRE_SAILS_MAX) - 1)) as f64,
                if v.helm { 1.0 } else { 0.0 },
                if v.light { 1.0 } else { 0.0 },
            ]
            .iter()
            .map(|&x| num(x))
            .collect(),
        ));
        let at = match finite3(&v.velocity) {
            Some(vel) => to_wire([position[0] + vel[0], position[1] + vel[1], position[2] + vel[2]]),
            None => p,
        };
        let mut way = [r2(at[0] - p[0]), r2(at[2] - p[2]), if v.turn.is_finite() { r2(v.turn) } else { 0.0 }];
        let sp = dfo_motor::jsmath::hypot(&[way[0], way[1]]);
        if sp > CSA_WIRE_SPEED_MAX {
            let k = (CSA_WIRE_SPEED_MAX * 0.999) / sp;
            way[0] = r2(way[0] * k);
            way[1] = r2(way[1] * k);
        }
        way[2] = dfo_motor::jsmath::max(-CSA_WIRE_TURN_MAX, dfo_motor::jsmath::min(CSA_WIRE_TURN_MAX, way[2]));
        if way.iter().any(|&x| x != 0.0 && !x.is_nan()) {
            under_way = true;
        }
        m.push(Value::Array(way.iter().map(|&x| num(x)).collect()));
        let uid = if int_in(v.uid, 1.0, 9007199254740991.0) { v.uid } else { 0.0 };
        u.push(uid);
        let name = v.name.as_deref().and_then(ship_name_verdict).unwrap_or_default();
        let flag = flag_code(v.flag.as_ref().unwrap_or(&Value::Null));
        f.push(flag);
        l.push(Value::from(livery_code(v.livery.as_ref().unwrap_or(&Value::Null))));
        d.push(Value::Array(fittings_code(v.fittings.as_ref().unwrap_or(&Value::Null))));
        pl.push(Value::from(i64::from(v.plaque && !name.is_empty())));
        h.push(Value::from(figurehead_of_code(v.figurehead.as_ref())));
        n.push(Value::from(name));
    }
    if b.is_empty() {
        return None;
    }
    let mut out = Map::new();
    out.insert("b".into(), Value::Array(b));
    if under_way {
        out.insert("m".into(), Value::Array(m));
    }
    if u.iter().any(|&x| x != 0.0) {
        out.insert("u".into(), Value::Array(u.iter().map(|&x| num(x)).collect()));
    }
    // each mark rides the word only while some boat shows one
    for (k, list, shows) in [
        ("n", n, (|v: &Value| v.as_str().is_some_and(|s| !s.is_empty())) as fn(&Value) -> bool),
        ("f", f, |v| v.is_array()),
        ("l", l, |v| v.as_i64().is_some_and(|x| x != 0)),
        ("d", d, |v| v.as_array().is_some_and(|a| !a.is_empty())),
        ("p", pl, |v| v.as_i64() == Some(1)),
        ("h", h, |v| v.as_i64().is_some_and(|x| x != 0)),
    ] {
        if list.iter().any(shows) {
            out.insert(k.into(), Value::Array(list));
        }
    }
    Some(Value::Object(out))
}

/// A peer's boat through the door.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CsaBoat {
    pub hull: i64,
    pub variant: i64,
    pub position: [f64; 3],
    /// Normalised.
    pub rotation: [f64; 4],
    pub sails: i64,
    pub helm: bool,
    pub light: bool,
    /// CSA-K: her way on the water (the wire frame's, a second's) and her turn, when the word says them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub velocity: Option<[f64; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flag: Option<Flag>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub livery: Option<Livery>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fittings: Vec<Fitting>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plaque: bool,
    #[serde(skip_serializing_if = "is_zero")]
    pub figurehead: i64,
}

fn is_zero(v: &i64) -> bool {
    *v == 0
}

/// A mark's list when it says one for each boat.
fn each<'a>(raw: &'a Map<String, Value>, k: &str, count: usize) -> Option<&'a Vec<Value>> {
    raw.get(k).and_then(Value::as_array).filter(|a| a.len() == count)
}

/// The name `n` gives the boat at `i` through the ledger's law, or `None` (`shipNameOf`).
fn ship_name_of(raw: &Map<String, Value>, count: usize, i: usize) -> Option<String> {
    let s = each(raw, "n", count)?.get(i)?.as_str()?;
    if js_len(s) > SHIP_NAME_MAX * 4 {
        return None;
    }
    ship_name_verdict(s).filter(|n| !n.is_empty())
}

/// A peer's word, read whole (`validCsaRecord`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CsaRecord {
    pub boats: Vec<CsaBoat>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cabin: bool,
}

/// A peer's word through the door: the whole word, or `None`.
pub fn valid_csa_record(raw: &Value) -> Option<CsaRecord> {
    let raw = raw.as_object()?;
    let b = raw.get("b")?.as_array()?;
    let cabin = raw.get("cabin");
    let cabin_one = cabin.and_then(Value::as_f64) == Some(1.0);
    if (b.is_empty() && !cabin_one) || b.len() > CSA_WIRE_BOATS_MAX {
        return None;
    }
    let mut uids = vec![];
    if let Some(u) = raw.get("u") {
        let u = u.as_array()?;
        if u.len() != b.len() {
            return None;
        }
        for x in u {
            uids.push(safe_int(Some(x)).filter(|&n| n >= 0)?);
        }
        let set: Vec<i64> = uids.iter().copied().filter(|&n| n != 0).collect();
        if set.iter().collect::<HashSet<_>>().len() != set.len() {
            return None;
        }
    }
    let mut ways = vec![];
    if let Some(m) = raw.get("m") {
        let m = m.as_array()?;
        if m.len() != b.len() {
            return None;
        }
        for way in m {
            let w: Vec<f64> = way.as_array()?.iter().map(Value::as_f64).collect::<Option<_>>()?;
            if w.len() != 3 {
                return None;
            }
            if dfo_motor::jsmath::hypot(&[w[0], w[1]]) > CSA_WIRE_SPEED_MAX || w[2].abs() > CSA_WIRE_TURN_MAX {
                return None;
            }
            ways.push([w[0], w[1], w[2]]);
        }
    }
    let mut boats = vec![];
    for (i, w) in b.iter().enumerate() {
        let w: Vec<f64> = w.as_array()?.iter().map(Value::as_f64).collect::<Option<_>>()?;
        if w.len() != 12 {
            return None;
        }
        if !int_in(w[0], 0.0, (HULL_NAMES.len() - 1) as f64) || !int_in(w[1], 0.0, CSA_WIRE_VARIANTS - 1.0) {
            return None;
        }
        let count = HULL_VARIANT_COUNTS[w[0] as usize] as f64;
        if count > 0.0 && w[1] >= count {
            return None;
        }
        let p = [w[2], w[3], w[4]];
        if !in_bounds(&p) {
            return None;
        }
        let q = [w[5], w[6], w[7], w[8]];
        let len = dfo_motor::jsmath::hypot(&q);
        if !(len > 0.5 && len < 2.0) {
            return None;
        }
        if !int_in(w[9], 0.0, ((1u32 << CSA_WIRE_SAILS_MAX) - 1) as f64) {
            return None;
        }
        if (w[10] != 0.0 && w[10] != 1.0) || (w[11] != 0.0 && w[11] != 1.0) {
            return None;
        }
        let way = ways.get(i);
        let count = b.len();
        let name = ship_name_of(raw, count, i);
        let mark = |k: &str| each(raw, k, count).and_then(|a| a.get(i));
        let plaque = name.is_some() && mark("p").and_then(Value::as_f64) == Some(1.0);
        boats.push(CsaBoat {
            hull: w[0] as i64,
            variant: w[1] as i64,
            position: p,
            rotation: [q[0] / len, q[1] / len, q[2] / len, q[3] / len],
            sails: w[9] as i64,
            helm: w[10] == 1.0,
            light: w[11] == 1.0,
            velocity: way.map(|w| [w[0], 0.0, w[1]]),
            turn: way.map(|w| w[2]),
            uid: uids.get(i).copied().filter(|&n| n != 0),
            name,
            flag: mark("f").and_then(flag_of_code),
            livery: mark("l").and_then(livery_of_code),
            fittings: mark("d").map_or(vec![], fittings_of_code),
            plaque,
            figurehead: mark("h").map_or(0, |v| figurehead_of_code(Some(v))),
        });
    }
    if cabin.is_some() && !cabin_one {
        return None;
    }
    if cabin_one
        && boats.iter().any(|b| {
            b.helm
                || b.velocity.is_some_and(|v| v.iter().any(|&x| x != 0.0))
                || b.turn.is_some_and(|t| t != 0.0 && !t.is_nan())
        })
    {
        return None;
    }
    Some(CsaRecord { boats, cabin: cabin_one })
}
