//! The rules of `src/scenes/eliteGates/*.js` the client shows and predicts: a kept breach's record, a rest's share of
//! the vitals, a witness's smoothed pose, a blow's told place, a plate's height, the Touched weight, a chain's mates,
//! a lord's phase card and presence, an errand's numerals' place, the shield's census input and Lifeline's best value.
//! The fight's outcomes are the room's (dfo-events `elite`).

pub mod eg_arch;
pub mod eg_call;

use dfo_events::elite::law::{eg_lord, EG_CHAMPIONS};
use dfo_events::elite::link::eg_run_of_member;
use dfo_events::elite::lords::{eg_lord_phase, EG_BOSS_KEYS, EG_MARK_FIRE, EG_MARK_FROST, EG_ROLE_LORD, EG_TOUCH_X};
use dfo_events::elite::vestige::eg_v_of;
use dfo_loot::left::eg_link::{eg_body_height, eg_body_place};
use serde_json::{json, Map, Value};

use dfo_events::js::is_safe_integer;

use crate::js::{jsmath, round, to_uint32};

/// A breach a player was in when the page closed (src/scenes/eliteGates/egClient.js `egBackOf`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub struct EgBack {
    pub b: String,
    pub seed: u32,
    pub op: f64,
    pub geo: f64,
    pub ew: f64,
    pub rh: u8,
    pub h: f64,
    pub inside: u8,
    pub li: Option<[f64; 4]>,
    pub wf: f64,
}

/// src/scenes/eliteGates/egClient.js `egBackOf`: a kept breach record (a value or its JSON text), or None where it is not one or is over.
pub fn eg_back_of(v: &Value) -> Option<EgBack> {
    let parsed;
    let r = match v {
        Value::String(s) => {
            parsed = serde_json::from_str::<Value>(s).ok()?;
            &parsed
        }
        _ => v,
    };
    let o = r.as_object()?;
    let b = o.get("b")?.as_str()?;
    if b.len() != 16 || !b.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) {
        return None;
    }
    if o.get("x").and_then(Value::as_f64) == Some(1.0) {
        return None;
    }
    let n = |k: &str| o.get(k).and_then(Value::as_f64).filter(|&x| is_safe_integer(x) && x >= 0.0).unwrap_or(0.0);
    let one = |k: &str| u8::from(o.get(k).and_then(Value::as_f64) == Some(1.0));
    let li = o.get("li").and_then(Value::as_array).and_then(|a| {
        let xs: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
        (a.len() == 4
            && xs.len() == 4
            && is_safe_integer(xs[0])
            && xs[0] > 0.0
            && xs[1..].iter().all(|x| x.is_finite()))
        .then(|| [xs[0], xs[1], xs[2], xs[3]])
    });
    Some(EgBack {
        b: b.to_string(),
        seed: to_uint32(n("seed")),
        op: o.get("op").and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(0.0),
        geo: n("geo"),
        ew: n("ew"),
        rh: one("rh"),
        h: n("h"),
        inside: one("in"),
        li,
        wf: n("wf"),
    })
}

/// src/scenes/eliteGates/egClient.js `egRestVitals`: a rest's share `p` of the pools laid back on magicka and fatigue (each to its most);
/// answers the new (magicka, fatigue). CLIENT-DECIDES: the client restores its own vitals.
pub fn eg_rest_vitals(magicka: f64, max_magicka: f64, fatigue: f64, max_fatigue: f64, p: f64) -> (f64, f64) {
    if !(p > 0.0) {
        return (magicka, fatigue);
    }
    let m = if max_magicka > 0.0 { jsmath::min(max_magicka, magicka + round(p * max_magicka)) } else { magicka };
    let f = if max_fatigue > 0.0 { jsmath::min(max_fatigue, fatigue + round(p * max_fatigue)) } else { fatigue };
    (m, f)
}

/// `EG_WITNESS_DAMP_S` / `EG_WITNESS_SNAP_M` (src/scenes/eliteGates/egClient.js): a witness's smoothing time and the jump that snaps it.
pub const EG_WITNESS_DAMP_S: f64 = 0.35;
pub const EG_WITNESS_SNAP_M: f64 = 8.0;

/// A witnessed body's smoothed pose (place and velocity) and whom it follows.
#[derive(Clone, Debug, PartialEq)]
pub struct EgWitness {
    pub p: [f64; 3],
    pub v: [f64; 3],
    pub who: String,
}

/// src/scenes/eliteGates/egClient.js `egWitnessDamp`: the pose `cur` brought `dt` seconds toward `want` (a critically damped spring); a
/// first pose, a pause or a jump past `EG_WITNESS_SNAP_M` snaps to it.
#[allow(clippy::needless_range_loop)] // three axes, as the JS walks them
pub fn eg_witness_damp(cur: Option<EgWitness>, want: [f64; 3], dt: f64, who: &str) -> EgWitness {
    let had = cur.is_some();
    let mut e = cur.unwrap_or(EgWitness { p: want, v: [0.0; 3], who: who.to_string() });
    e.who = who.to_string();
    if !had || !(dt > 0.0) || jsmath::hypot3(want[0] - e.p[0], want[1] - e.p[1], want[2] - e.p[2]) > EG_WITNESS_SNAP_M {
        e.p = want;
        e.v = [0.0; 3];
        return e;
    }
    let w = 2.0 / EG_WITNESS_DAMP_S;
    let x = w * dt;
    let f = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
    for a in 0..3 {
        let ch = e.p[a] - want[a];
        let tmp = (e.v[a] + w * ch) * dt;
        e.v[a] = (e.v[a] - w * tmp) * f;
        e.p[a] = want[a] + (ch + tmp) * f;
    }
    e
}

/// A run's Vestiges (`vs`, `[id, rank]` pairs) as dfo-events reads them.
fn held_of(vs: &Value) -> Vec<(f64, f64)> {
    let num = |v: Option<&Value>| v.and_then(Value::as_f64).unwrap_or(f64::NAN);
    vs.as_array().map_or_else(Vec::new, |a| a.iter().map(|p| (num(p.get(0)), num(p.get(1)))).collect())
}

/// src/scenes/eliteGates/egClient.js `egLifelineOf`: the best Lifeline any other member of the company holds (`subs` the members).
pub fn eg_lifeline_of(e: &Value, me: &str, subs: &[&str]) -> f64 {
    let mut v = 0.0;
    for &s in subs {
        if s != me {
            v = jsmath::max(v, eg_v_of(&held_of(&eg_run_of_member(e, s)["vs"]), "lifeline"));
        }
    }
    v
}

/// src/scenes/eliteGates/egFight.js `egToldAt`: where a blow word `bl` was told (its first placed step: a dash, leap, charge or rush), else
/// the feet given, else None.
pub fn eg_told_at(bl: &Value, feet: Option<[f64; 2]>) -> Option<[f64; 2]> {
    for s in bl.get("s").and_then(Value::as_array).into_iter().flatten() {
        // a string step's characters are never finite numbers, so only an array step is told
        let Some(a) = s.as_array() else { continue };
        let kind = a.first().and_then(Value::as_str);
        let x = a.get(1).and_then(Value::as_f64).filter(|x| x.is_finite());
        let z = a.get(2).and_then(Value::as_f64).filter(|x| x.is_finite());
        if matches!(kind, Some("d" | "l" | "c" | "r")) {
            if let (Some(x), Some(z)) = (x, z) {
                return Some([x, z]);
            }
        }
    }
    feet
}

/// src/scenes/eliteGates/egFight.js `egPlateY`: the height a pressure plate (`q.plate`) stands at in hall spec `spec`: a pillar's top it lies
/// on, a ramp's height along its run, else the floor.
pub fn eg_plate_y(spec: &Value, plate: [f64; 2]) -> f64 {
    let [x, z] = plate;
    let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    for d in spec.get("discs").and_then(Value::as_array).into_iter().flatten() {
        if d.get("role").and_then(Value::as_str) == Some("pillar")
            && jsmath::hypot2(x - n(d, "x"), z - n(d, "z")) <= n(d, "r")
        {
            return match d.get("y") {
                None | Some(Value::Null) => 0.0,
                Some(y) => y.as_f64().unwrap_or(f64::NAN),
            };
        }
    }
    for r in spec.get("ramps").and_then(Value::as_array).into_iter().flatten() {
        let (dx, dz) = (n(r, "bx") - n(r, "ax"), n(r, "bz") - n(r, "az"));
        let den = dx * dx + dz * dz;
        let den = if den == 0.0 || den.is_nan() { 1.0 } else { den };
        let u = ((x - n(r, "ax")) * dx + (z - n(r, "az")) * dz) / den;
        if (0.0..=1.0).contains(&u) && jsmath::hypot2(x - n(r, "ax") - u * dx, z - n(r, "az") - u * dz) <= n(r, "hw") {
            return n(r, "y0") + (n(r, "y1") - n(r, "y0")) * u;
        }
    }
    0.0
}

/// `EG_LORD_PRESENCE` (src/world/eliteGates/egKit.js): how much larger than life a lord, a Valkynaz and a champion stand.
pub const EG_PRESENCE_LORD: f64 = 1.6;
pub const EG_PRESENCE_VALKYNAZ: f64 = 1.8;
pub const EG_PRESENCE_CHAMPION: f64 = 1.4;

/// src/scenes/eliteGates/egFight.js `egPresenceOf`: a boss's presence by its key.
pub fn eg_presence_of(key: &str) -> f64 {
    if EG_CHAMPIONS.iter().any(|c| c.key == key) {
        EG_PRESENCE_CHAMPION
    } else if eg_lord(key).is_some_and(|l| l.valk) {
        EG_PRESENCE_VALKYNAZ
    } else {
        EG_PRESENCE_LORD
    }
}

/// `EG_GIVEN_*` (src/scenes/eliteGates/egFight.js): an errand's numerals over a drawn head, over a lord's feet, over any other's.
pub const EG_GIVEN_OVER_HEAD_M: f64 = 0.6;
pub const EG_GIVEN_UP_LORD_M: f64 = 5.0;
pub const EG_GIVEN_UP_M: f64 = 2.4;

/// src/scenes/eliteGates/egFight.js `egGivenAt`: where an errand's numerals stand over body `b` at `t` (the hall's `centre` frame): over its
/// drawn head `top` when finite, else the law's height over its feet.
pub fn eg_given_at(b: &Value, centre: [f64; 3], t: f64, top: f64) -> [f64; 3] {
    let [x, z] = eg_body_place(b, t);
    let y = if top.is_finite() {
        top + EG_GIVEN_OVER_HEAD_M
    } else {
        let lord = b.get("role").and_then(Value::as_f64) == Some(EG_ROLE_LORD);
        centre[1] + eg_body_height(b, t) + if lord { EG_GIVEN_UP_LORD_M } else { EG_GIVEN_UP_M }
    };
    [centre[0] + x, y, centre[2] + z]
}

/// src/scenes/eliteGates/egFight.js `egShieldBreach`: the census's view of the company for a shield's read: the hour `h`, and each member's
/// standing and Vestiges (mine with my Lifeline `ll`); `hy` passed through where given.
pub fn eg_shield_breach(e: &Value, me: Option<&str>, ll: &Value, hy: Option<&Value>) -> Value {
    let rows = |k: &str| e.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let (co, ms) = (rows("co"), rows("ms"));
    // `x[0] === sub` over the rows; None is JS undefined (a row with no first cell).
    let find = |list: &[Value], sub: Option<&Value>| {
        list.iter().find(|x| strict_eq(x.as_array().and_then(|a| a.first()), sub)).and_then(Value::as_array).cloned()
    };
    let me_v = me.map_or(Value::Null, |m| Value::String(m.into()));
    let mut mem = Map::new();
    for c in &co {
        let Some(c) = c.as_array() else { continue };
        let sub = c.first();
        let mut row = Map::new();
        if let Some(t) = find(&co, sub) {
            for (k, i) in [("alive", 3), ("home", 4), ("in", 5)] {
                row.insert(k.into(), json!(t.get(i).and_then(Value::as_f64) == Some(1.0)));
            }
        }
        match find(&ms, sub) {
            // a cell the row does not carry is undefined (dropped); a null one is kept
            Some(r) => {
                for (k, i) in [("vs", 6), ("mast", 7)] {
                    if let Some(v) = r.get(i) {
                        row.insert(k.into(), v.clone());
                    }
                }
            }
            None => {
                row.insert("vs".into(), json!([]));
                row.insert("mast".into(), json!(-1));
            }
        }
        if strict_eq(sub, Some(&me_v)) {
            row.insert("ll".into(), ll.clone());
        }
        mem.insert(key_of(sub), Value::Object(row));
    }
    let h = match e.get("h") {
        None | Some(Value::Null) => json!(0),
        Some(v) => v.clone(),
    };
    let mut out = json!({ "h": h, "mem": mem });
    if let Some(hy) = hy.filter(|v| crate::js::truthy(Some(v))) {
        out["hy"] = hy.clone();
    }
    out
}

/// JS `===` between two values (None: undefined); objects and arrays never match, being distinct here.
fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Null), Some(Value::Null)) => true,
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        _ => false,
    }
}
/// A value as a JS object key (`String(v)`).
fn key_of(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(a)) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { key_of(Some(x)) }).collect::<Vec<_>>().join(",")
        }
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// src/scenes/eliteGates/egFight.js `egTouchedX`: the weight my blow on the twins' lord takes while I bear its own clan's mark (Touched), else 1.
pub fn eg_touched_x(f: &Value, bl: &Value, me: Option<&str>, t: f64) -> f64 {
    let Some(me) = me.filter(|m| !m.is_empty()) else { return 1.0 };
    let Some(o) = bl.get("o").and_then(Value::as_f64).filter(|o| o.fract() == 0.0 && o.is_finite()) else {
        return 1.0;
    };
    let Some(l) = f
        .get("bodies")
        .and_then(Value::as_array)
        .and_then(|bs| bs.iter().find(|b| b.get("i").and_then(Value::as_f64) == Some(o)))
    else {
        return 1.0;
    };
    // `EG_BOSS_KEYS[L.k]`: a property read, so a whole number or its canonical string ("1", never "01") is an index
    let k = match l.get("k") {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => {
            let n = crate::js::string_to_number(s);
            (crate::js::number_to_string(n) == *s).then_some(n)
        }
        _ => None,
    };
    let k = k.filter(|k| k.fract() == 0.0 && *k >= 0.0);
    let key = k.and_then(|k| EG_BOSS_KEYS.get(k as usize)).copied();
    if l.get("role").and_then(Value::as_f64) != Some(EG_ROLE_LORD) || key != Some("twins") {
        return 1.0;
    }
    let mark = if l.get("pt").and_then(Value::as_f64) == Some(1.0) { EG_MARK_FROST } else { EG_MARK_FIRE };
    let marked = f.get("mk").and_then(Value::as_array).into_iter().flatten().any(|m| {
        m.get(0).and_then(Value::as_str) == Some(me)
            && m.get(1).and_then(Value::as_f64) == Some(mark)
            && m.get(2).and_then(Value::as_f64).is_some_and(|u| u > t)
    });
    if marked {
        EG_TOUCH_X
    } else {
        1.0
    }
}

/// src/scenes/eliteGates/egFight.js `egChainMates`: the members chained to me through the tether rows `tx` (`[a, b, kind]`, kind 2 a chain),
/// in the order the chain reaches them.
pub fn eg_chain_mates(tx: &Value, me: &str) -> Vec<String> {
    let mut out = Vec::new();
    let rows = tx.as_array().map(Vec::as_slice).unwrap_or(&[]);
    if me.is_empty() || rows.is_empty() {
        return out;
    }
    let mut seen = vec![me.to_string()];
    let mut grew = true;
    while grew {
        grew = false;
        for t in rows {
            if t.get(2).and_then(Value::as_f64) != Some(2.0) {
                continue;
            }
            let (Some(a), Some(b)) = (t.get(0).and_then(Value::as_str), t.get(1).and_then(Value::as_str)) else {
                continue;
            };
            let (ha, hb) = (seen.iter().any(|s| s == a), seen.iter().any(|s| s == b));
            if ha != hb {
                let n = if ha { b } else { a }.to_string();
                seen.push(n.clone());
                out.push(n);
                grew = true;
            }
        }
    }
    out
}

/// src/scenes/gate/gateCourt.js `PHASE_NUMERALS`: a phase card's numerals.
pub const PHASE_NUMERALS: [&str; 3] = ["I", "II", "III"];

/// A phase card: its numeral (None past the third), the phase's name and its order.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseCard {
    pub kicker: Option<&'static str>,
    pub main: &'static str,
    pub sub: &'static str,
}

/// src/scenes/eliteGates/egFight.js `egPhaseCard`: lord `key`'s phase `ph` card (`c` the hour, for Garoth's sign), or None.
pub fn eg_phase_card(key: &str, ph: f64, c: f64) -> Option<PhaseCard> {
    let (main, sub) = eg_lord_phase(key, ph, c)?;
    let i = ph - 1.0;
    let kicker = (i >= 0.0 && i.fract() == 0.0).then(|| PHASE_NUMERALS.get(i as usize).copied()).flatten();
    Some(PhaseCard { kicker, main, sub })
}
