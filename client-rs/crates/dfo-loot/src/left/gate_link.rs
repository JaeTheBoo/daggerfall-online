//! The gate's link fold (`src/net/gate/gateLink.js` `foldGate`) and the pure state of its link (`createGateLink`).
//!
//! The state is JSON, the shape the JS keeps (`GateState`): the boss's health, place, walk and blow, his phase and
//! ward, the kill and the wrath, his marks, the crossings, the crystals, his host, the halves, the tithe and the
//! Captive. A host body's `rose` is `null` where the JS holds `-Infinity` (one risen before this screen came).
//! The words are `validGateOut` projections (dfo-wire's `valid_gate_out`). The link keeps the falls, receipts and
//! courts by day and answers what the JS hands its callbacks as [`GateLinkSays`]; the socket stays out.

use std::collections::{HashMap, HashSet};

use dfo_events::gate::brain::{attack, host_at, nearest_court, Move, COURTS, SUNDER_PAIR_MS};
use dfo_events::gate::law::gate_room_key;
use dfo_events::gate::link::{court_watch_text, cross_laid, gate_refusal_text, HOST_GONE_KEPT};
use dfo_events::gate::mods::Word;
use dfo_events::gate::receipt::read_receipt;
use dfo_events::js::{is_safe_integer, num_str};
use serde_json::{json, Map, Value};

use crate::shared::js::{strict_eq, truthy, value_to_string};
use crate::shared::jsmath::atan2;

/// `GATE_WALKS_MAX` (src/net/wire.js): the most walkways a gate lays.
const GATE_WALKS_MAX: u64 = 6;

/// The halves' numbers (`HALF`): the Blade's and the Flame's.
const BLADE: usize = 0;
const FLAME: usize = 1;

// ---- JSON readers the three folds share -------------------------------------------------------------------------

/// A number field as the JS reads it in arithmetic on a validated word: a number, else NaN.
pub(crate) fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}
/// A JSON number, or `null` for a number JSON cannot hold (the JS's -Infinity and NaN).
pub(crate) fn jn(x: f64) -> Value {
    if x.is_finite() {
        Value::from(x)
    } else {
        Value::Null
    }
}
/// `v ?? d`, cloned.
pub(crate) fn or(v: Option<&Value>, d: Value) -> Value {
    match v {
        None | Some(Value::Null) => d,
        Some(x) => x.clone(),
    }
}
/// `o[k] = v`, where an absent `v` is the JS's `undefined` (a key JSON leaves out).
pub(crate) fn put(m: &mut Map<String, Value>, k: &str, v: Option<&Value>) {
    match v {
        Some(x) => {
            m.insert(k.into(), x.clone());
        }
        None => {
            m.remove(k);
        }
    }
}
/// `{ ...o }`: an object's map, empty for anything else.
pub(crate) fn obj(v: &Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}
/// An array's items, none for anything else.
pub(crate) fn arr(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
/// A value as a template string writes it.
pub(crate) fn js_text(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".into(), value_to_string)
}

// ---- the state ---------------------------------------------------------------------------------------------------

/// `GATE_STATE_EMPTY`: nothing heard yet.
pub fn gate_state_empty() -> Value {
    json!({
        "day": null, "boss": null, "phase": 1, "hp": 0, "max": 0, "x": 0, "z": 0, "yaw": 0, "move": null, "atk": null,
        "shieldUntil": 0, "wrathAt": null, "fighters": 0, "fell": null, "wrath": null, "heardAt": 0, "md": null,
        "fed": null, "xa": [], "cx": null, "stunUntil": 0, "stunAt": 0, "rk": 0, "lg": null, "openUntil": 0,
        "pt": null, "vg": null, "vgw": null, "sd": null, "tithe": null, "cp": null,
    })
}

/// A walk as the brain's law reads it (`{x, z, tx, tz, v, at}`), or none.
fn move_of(m: Option<&Value>) -> Option<Move> {
    let m = m.filter(|m| m.is_object())?;
    let f = |k: &str| num(m.get(k));
    Some(Move { x: f("x"), z: f("z"), tx: f("tx"), tz: f("tz"), v: f("v"), at: f("at") })
}
/// `hostAt`/`bossAt` on a JSON body: its `x`, `z` and walk (`mk` the walk's key).
fn walker_at(b: &Value, mk: &str, now: f64) -> [f64; 2] {
    host_at(num(b.get("x")), num(b.get("z")), move_of(b.get(mk)).as_ref(), now)
}
/// `bossAt`: where the boss stands at `now`, his walk carried on from the last word.
pub fn boss_at(s: &Value, now: f64) -> [f64; 2] {
    walker_at(s, "move", now)
}
/// A body's facing as it rises: into the court it stands in.
fn facing_in(x: f64, z: f64) -> f64 {
    let c = COURTS[nearest_court(x, z)];
    atan2(c[0] - x, c[1] - z)
}
/// A walk's facing: along it.
fn walk_yaw(mv: &Value) -> f64 {
    atan2(num(mv.get("tx")) - num(mv.get("x")), num(mv.get("tz")) - num(mv.get("z")))
}
fn mv_of(x: &Value, z: &Value, tx: &Value, tz: &Value, v: &Value, at: &Value) -> Value {
    json!({ "x": x, "z": z, "tx": tx, "tz": tz, "v": v, "at": at })
}
fn idx(t: &Value, i: usize) -> &Value {
    t.get(i).unwrap_or(&Value::Null)
}
fn key<'a>(g: &'a Value, k: &str) -> &'a Value {
    g.get(k).unwrap_or(&Value::Null)
}
fn truthy_v(v: Option<&Value>) -> Option<&Value> {
    v.filter(|v| truthy(Some(v)))
}

/// `hostOfState`: his host as a state says it, over what this screen held of the same fight.
fn host_of_state(lg: Option<&Value>, prev: Option<&Value>) -> Value {
    let Some(lg) = truthy_v(lg) else { return Value::Null };
    let prev_ads = prev.map(|p| arr(p.get("ads"))).unwrap_or(&[]);
    let ads: Vec<Value> = arr(Some(lg))
        .iter()
        .map(|t| {
            let had = prev_ads.iter().find(|a| strict_eq(a.get("i"), t.get(0)));
            let mv = if num(t.get(8)) > 0.0 {
                mv_of(idx(t, 4), idx(t, 5), idx(t, 6), idx(t, 7), idx(t, 8), idx(t, 9))
            } else {
                Value::Null
            };
            let atk = if truthy(t.get(10)) {
                json!({ "at": idx(t, 10), "x": idx(t, 11), "z": idx(t, 12) })
            } else {
                Value::Null
            };
            let yaw = if !mv.is_null() {
                jn(walk_yaw(&mv))
            } else if let Some(h) = had {
                or(h.get("yaw"), Value::Null)
            } else {
                jn(facing_in(num(t.get(4)), num(t.get(5))))
            };
            json!({
                "i": idx(t, 0), "k": idx(t, 1), "h": idx(t, 2), "m": idx(t, 3), "x": idx(t, 4), "z": idx(t, 5),
                "mv": mv, "atk": atk, "rose": had.map_or(Value::Null, |h| or(h.get("rose"), Value::Null)), "yaw": yaw,
            })
        })
        .collect();
    let ward = truthy_v(prev.and_then(|p| p.get("ward"))).filter(|w| {
        let is = arr(w.get("is"));
        ads.iter().any(|a| num(a.get("k")) == 2.0 && is.iter().any(|i| strict_eq(Some(i), a.get("i"))))
    });
    let mut out = Map::new();
    out.insert("ads".into(), Value::Array(ads));
    out.insert("gone".into(), or(prev.and_then(|p| p.get("gone")), json!([])));
    if let Some(w) = ward {
        out.insert("ward".into(), w.clone());
    }
    Value::Object(out)
}

/// The last `t` of a list whose first item is `i` (a JS Map built from the list keeps the last).
fn by_first<'a>(list: &'a [Value], i: Option<&Value>) -> Option<&'a Value> {
    list.iter().rev().find(|t| strict_eq(t.get(0), i))
}

/// `foldHost`: one word of his host folded into the state's `lg`.
fn fold_host(s: &Value, g: &Value, now: f64) -> Value {
    let hv = match s.get("lg") {
        Some(v) if !v.is_null() => v.clone(),
        _ => json!({ "ads": [], "gone": [] }),
    };
    let mut h = obj(&hv);
    let ads = arr(hv.get("ads"));
    let mut out = obj(s);
    let each = |f: &dyn Fn(&Value) -> Option<Value>| -> Value {
        Value::Array(ads.iter().map(|a| f(a).unwrap_or_else(|| a.clone())).collect())
    };
    match g.get("k").and_then(Value::as_str) {
        Some("ad") => {
            let ga = arr(g.get("a"));
            let mut next: Vec<Value> =
                ads.iter().filter(|a| !ga.iter().any(|q| strict_eq(q.get(0), a.get("i")))).cloned().collect();
            for q in ga {
                let (x, z) = (idx(q, 1), idx(q, 2));
                let mut b = Map::new();
                b.insert("i".into(), idx(q, 0).clone());
                put(&mut b, "k", g.get("w"));
                put(&mut b, "h", g.get("m"));
                put(&mut b, "m", g.get("m"));
                b.insert("x".into(), x.clone());
                b.insert("z".into(), z.clone());
                b.insert("mv".into(), Value::Null);
                b.insert("atk".into(), Value::Null);
                put(&mut b, "rose", g.get("at"));
                b.insert("yaw".into(), jn(facing_in(num(Some(x)), num(Some(z)))));
                next.push(Value::Object(b));
            }
            h.insert("ads".into(), Value::Array(next));
            if g.get("w").and_then(Value::as_f64) == Some(2.0) {
                let is: Vec<Value> = ga.iter().map(|q| idx(q, 0).clone()).collect();
                let mut w = Map::new();
                w.insert("n".into(), json!(ga.len()));
                put(&mut w, "at", g.get("at"));
                w.insert("is".into(), Value::Array(is));
                h.insert("ward".into(), Value::Object(w));
            }
        }
        Some("amv") => {
            let gm = arr(g.get("m"));
            h.insert(
                "ads".into(),
                each(&|a| {
                    let t = by_first(gm, a.get("i"))?;
                    let mut b = obj(a);
                    let mv = if num(t.get(5)) > 0.0 {
                        mv_of(idx(t, 1), idx(t, 2), idx(t, 3), idx(t, 4), idx(t, 5), idx(t, 6))
                    } else {
                        Value::Null
                    };
                    b.insert("x".into(), idx(t, 1).clone());
                    b.insert("z".into(), idx(t, 2).clone());
                    if !mv.is_null() {
                        b.insert("yaw".into(), jn(walk_yaw(&mv)));
                    }
                    b.insert("mv".into(), mv);
                    Some(Value::Object(b))
                }),
            );
        }
        Some("aatk") => {
            let ga = arr(g.get("a"));
            h.insert(
                "ads".into(),
                each(&|a| {
                    let t = by_first(ga, a.get("i"))?;
                    let mut b = obj(a);
                    b.insert("atk".into(), json!({ "at": idx(t, 1), "x": idx(t, 2), "z": idx(t, 3) }));
                    Some(Value::Object(b))
                }),
            );
        }
        Some("ah") => {
            let gh = arr(g.get("h"));
            h.insert(
                "ads".into(),
                each(&|a| {
                    let t = by_first(gh, a.get("i"))?;
                    let mut b = obj(a);
                    put(&mut b, "h", t.get(1));
                    Some(Value::Object(b))
                }),
            );
        }
        Some("adie") => {
            let is = arr(g.get("is"));
            let at = num(g.get("at"));
            let (mut keep, mut gone_now) = (Vec::new(), Vec::new());
            for a in ads {
                if !is.iter().any(|i| strict_eq(Some(i), a.get("i"))) {
                    keep.push(a.clone());
                    continue;
                }
                let [x, z] = walker_at(a, "mv", at);
                let mut d = Map::new();
                put(&mut d, "i", a.get("i"));
                put(&mut d, "k", a.get("k"));
                d.insert("x".into(), jn(x));
                d.insert("z".into(), jn(z));
                put(&mut d, "w", g.get("w"));
                d.insert("n".into(), or(g.get("n"), Value::Null));
                put(&mut d, "at", g.get("at"));
                gone_now.push(Value::Object(d));
            }
            let mut gone: Vec<Value> = arr(hv.get("gone")).to_vec();
            gone.extend(gone_now);
            let cut = gone.len().saturating_sub(HOST_GONE_KEPT);
            h.insert("ads".into(), Value::Array(keep));
            h.insert("gone".into(), Value::Array(gone.split_off(cut)));
            if g.get("h").is_some_and(|v| !v.is_null()) {
                put(&mut out, "hp", g.get("h"));
                put(&mut out, "max", g.get("m"));
            }
        }
        _ => return s.clone(),
    }
    out.insert("lg".into(), Value::Object(h));
    out.insert("heardAt".into(), jn(now));
    Value::Object(out)
}

/// `flameStill`: the Wrath's word stills his Flame (its blow and walk dropped).
fn flame_still(s: &Value, out: &mut Map<String, Value>) {
    if let Some(sd) = truthy_v(s.get("sd")) {
        let mut sd = obj(sd);
        let mut fl = sd.get("fl").map(obj).unwrap_or_default();
        fl.insert("atk".into(), Value::Null);
        fl.insert("move".into(), Value::Null);
        sd.insert("fl".into(), Value::Object(fl));
        out.insert("sd".into(), Value::Object(sd));
    }
}
/// `sunderOfState`: the halves as a state says them.
fn sunder_of_state(d: Option<&Value>) -> Value {
    let Some(d) = truthy_v(d) else { return Value::Null };
    let fl = key(d, "fl");
    let mut f = Map::new();
    for (k, w) in [("x", "x"), ("z", "z"), ("yaw", "yw"), ("move", "mv"), ("atk", "atk"), ("sh", "sh")] {
        put(&mut f, k, fl.get(w));
    }
    put(&mut f, "ct", fl.get("ct"));
    put(&mut f, "su", fl.get("su"));
    let kn_f = d.get("kn").and_then(|k| k.get(FLAME));
    f.insert("sa".into(), if truthy(kn_f) { or(kn_f, Value::Null) } else { json!(0) });
    let mut o = Map::new();
    o.insert("two".into(), Value::Bool(d.get("two").and_then(Value::as_f64) == Some(1.0)));
    for k in ["m", "h", "kn", "lo", "rj"] {
        put(&mut o, k, d.get(k));
    }
    o.insert("fl".into(), Value::Object(f));
    Value::Object(o)
}
/// An attack's word as the state keeps it (`{i, a, at, x, z, yw, tg, pk?}`).
fn atk_of(g: &Value) -> Value {
    let mut a = Map::new();
    for k in ["i", "a", "at", "x", "z", "yw", "tg"] {
        put(&mut a, k, g.get(k));
    }
    if truthy(g.get("pk")) {
        put(&mut a, "pk", g.get("pk"));
    }
    Value::Object(a)
}
/// `crossLaid`: the crossings a bound's word lays, into `out` (nothing for any other word).
fn cross_into(s: &Value, g: &Value, out: &mut Map<String, Value>) {
    let words: Vec<Word> = arr(s.get("pt")).iter().map(|w| w.as_str().map_or(Word::Other, Word::Str)).collect();
    let pt = match s.get("pt") {
        None | Some(Value::Null) => None,
        Some(Value::Array(_)) => Some(Some(words.as_slice())),
        Some(_) => Some(None),
    };
    let tg0 = truthy_v(g.get("tg").and_then(|t| t.get(0))).map(|p| [num(p.get(0)), num(p.get(1))]);
    let xa: Vec<f64> = arr(s.get("xa")).iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect();
    let laid = cross_laid(pt, &xa, num(g.get("a")), num(g.get("at")), num(g.get("x")), num(g.get("z")), tg0);
    if let Some(xa) = laid {
        out.insert("xa".into(), Value::Array(xa.into_iter().map(jn).collect()));
    }
}
/// `a[b] = v` on an array field of `m`.
fn set_at(m: &mut Map<String, Value>, k: &str, b: usize, v: Value) {
    let mut a = arr(m.get(k)).to_vec();
    if a.len() <= b {
        a.resize(b + 1, Value::Null);
    }
    a[b] = v;
    m.insert(k.into(), Value::Array(a));
}

/// `foldSunder`: one word of the Sundering folded into the state.
fn fold_sunder(s: &Value, g: &Value, now: f64, place: &dyn Fn(&Value, f64) -> [f64; 2]) -> Value {
    let Some(sdv) = truthy_v(s.get("sd")) else { return s.clone() };
    let mut sd = obj(sdv);
    let fv = key(sdv, "fl").clone();
    let mut fl = obj(&fv);
    let mut out = obj(s);
    let at = g.get("at");
    let b = match g.get("b").and_then(Value::as_f64) {
        Some(b) if b == FLAME as f64 => FLAME,
        _ => BLADE,
    };
    match g.get("k").and_then(Value::as_str) {
        Some("mv") => {
            let mv = mv_of(key(g, "x"), key(g, "z"), key(g, "tx"), key(g, "tz"), key(g, "v"), key(g, "at"));
            fl.insert("atk".into(), Value::Null);
            put(&mut fl, "x", g.get("x"));
            put(&mut fl, "z", g.get("z"));
            if num(g.get("v")) > 0.0 {
                fl.insert("yaw".into(), jn(walk_yaw(&mv)));
            }
            fl.insert("move".into(), mv);
        }
        Some("atk") => {
            fl.insert("atk".into(), atk_of(g));
            fl.insert("move".into(), Value::Null);
            put(&mut fl, "x", g.get("x"));
            put(&mut fl, "z", g.get("z"));
            put(&mut fl, "yaw", g.get("yw"));
            cross_into(s, g, &mut out);
        }
        Some("ph") => put(&mut fl, "sh", g.get("until")),
        Some("sdh") => {
            put(&mut sd, "h", g.get("h"));
            put(&mut sd, "m", g.get("m"));
        }
        Some("kn") => {
            set_at(&mut sd, "kn", b, or(at, Value::Null));
            set_at(&mut sd, "h", b, json!(0));
            set_at(&mut sd, "lo", b, json!(0));
            let t = num(at);
            if b == FLAME {
                let [x, z] = walker_at(&fv, "move", t);
                fl.insert("atk".into(), Value::Null);
                fl.insert("move".into(), Value::Null);
                fl.insert("x".into(), jn(x));
                fl.insert("z".into(), jn(z));
                fl.insert("su".into(), jn(t + SUNDER_PAIR_MS));
                put(&mut fl, "sa", at);
            } else {
                let [x, z] = place(s, t);
                out.insert("atk".into(), Value::Null);
                out.insert("move".into(), Value::Null);
                out.insert("x".into(), jn(x));
                out.insert("z".into(), jn(z));
                out.insert("stunUntil".into(), jn(t + SUNDER_PAIR_MS));
                put(&mut out, "stunAt", at);
            }
        }
        Some("kr") => {
            set_at(&mut sd, "kn", b, json!(0));
            set_at(&mut sd, "h", b, or(g.get("h"), Value::Null));
            if b == FLAME {
                fl.insert("su".into(), json!(0));
            } else {
                out.insert("stunUntil".into(), json!(0));
            }
        }
        Some("rj") => {
            put(&mut sd, "rj", at);
            sd.insert("kn".into(), json!([0, 0]));
            sd.insert("h".into(), json!([0, 0]));
            sd.insert("lo".into(), json!([0, 0]));
            fl.insert("su".into(), json!(0));
            out.insert("stunUntil".into(), json!(0));
        }
        _ => return s.clone(),
    }
    sd.insert("fl".into(), Value::Object(fl));
    out.insert("sd".into(), Value::Object(sd));
    out.insert("heardAt".into(), jn(now));
    Value::Object(out)
}

/// `foldGate`: one word folded into the court's state. `st` replaces everything it names; the rest move their own
/// fields; a word before any whole state changes nothing. `place` says where the boss stands at a moment (the court's
/// own; [`boss_at`] by default).
pub fn fold_gate(s: &Value, g: &Value, now: f64, place: &dyn Fn(&Value, f64) -> [f64; 2]) -> Value {
    if !truthy(Some(g)) {
        return s.clone();
    }
    let k = g.get("k").and_then(Value::as_str).unwrap_or("");
    if k == "st" {
        return fold_whole(s, g, now);
    }
    if s.get("day").is_none_or(Value::is_null) {
        return s.clone();
    }
    if g.get("b").and_then(Value::as_f64) == Some(FLAME as f64) || matches!(k, "sdh" | "kn" | "kr" | "rj") {
        return fold_sunder(s, g, now, place);
    }
    let mut out = obj(s);
    let at = g.get("at");
    match k {
        "mv" => {
            let mv = mv_of(key(g, "x"), key(g, "z"), key(g, "tx"), key(g, "tz"), key(g, "v"), key(g, "at"));
            out.insert("atk".into(), Value::Null);
            put(&mut out, "x", g.get("x"));
            put(&mut out, "z", g.get("z"));
            if num(g.get("v")) > 0.0 {
                out.insert("yaw".into(), jn(walk_yaw(&mv)));
            }
            out.insert("move".into(), mv);
            out.insert("cx".into(), Value::Null);
        }
        "atk" => {
            out.insert("atk".into(), atk_of(g));
            out.insert("move".into(), Value::Null);
            put(&mut out, "x", g.get("x"));
            put(&mut out, "z", g.get("z"));
            put(&mut out, "yaw", g.get("yw"));
            let keep = truthy_v(s.get("cx")).is_some_and(|c| strict_eq(c.get("i"), g.get("i")));
            if !keep {
                out.insert("cx".into(), Value::Null);
            }
            if num(g.get("a")) == f64::from(attack("wrath").id) {
                out.insert("stunUntil".into(), json!(0));
                flame_still(s, &mut out);
            }
            cross_into(s, g, &mut out);
        }
        "hp" => {
            put(&mut out, "hp", g.get("h"));
            put(&mut out, "max", g.get("m"));
        }
        "ph" => {
            put(&mut out, "phase", g.get("n"));
            put(&mut out, "shieldUntil", g.get("until"));
        }
        "wrath" => {
            put(&mut out, "wrath", at);
            out.insert("atk".into(), Value::Null);
            out.insert("lg".into(), lg_cleared(s));
            flame_still(s, &mut out);
        }
        "fed" => {
            put(&mut out, "hp", g.get("h"));
            put(&mut out, "max", g.get("m"));
            let mut f = Map::new();
            put(&mut f, "ns", g.get("ns"));
            put(&mut f, "at", at);
            out.insert("fed".into(), Value::Object(f));
        }
        "cx" => {
            let m = key(g, "m");
            let c: Vec<Value> = arr(g.get("c")).iter().map(|q| json!([idx(q, 0), idx(q, 1), m])).collect();
            let mut cx = Map::new();
            put(&mut cx, "i", g.get("i"));
            put(&mut cx, "m", g.get("m"));
            cx.insert("c".into(), Value::Array(c));
            cx.insert("broke".into(), json!([]));
            out.insert("cx".into(), Value::Object(cx));
        }
        "cxh" => {
            let Some(cx) = truthy_v(s.get("cx")).filter(|c| strict_eq(c.get("i"), g.get("i"))) else {
                return s.clone();
            };
            let gh = arr(g.get("h"));
            let c: Vec<Value> = arr(cx.get("c"))
                .iter()
                .enumerate()
                .map(|(k, q)| {
                    let h = gh.get(k).filter(|h| h.as_f64().is_some_and(f64::is_finite));
                    json!([idx(q, 0), idx(q, 1), h.unwrap_or_else(|| idx(q, 2))])
                })
                .collect();
            let mut cx = obj(cx);
            cx.insert("c".into(), Value::Array(c));
            out.insert("cx".into(), Value::Object(cx));
        }
        "cxb" => {
            let j = g.get("c").and_then(Value::as_f64).filter(|c| *c >= 0.0 && c.fract() == 0.0).map(|c| c as usize);
            let Some((cx, j)) = truthy_v(s.get("cx"))
                .filter(|c| strict_eq(c.get("i"), g.get("i")))
                .zip(j)
                .filter(|(c, j)| truthy(arr(c.get("c")).get(*j)))
            else {
                return s.clone();
            };
            let c: Vec<Value> = arr(cx.get("c"))
                .iter()
                .enumerate()
                .map(|(k, q)| if k == j { json!([idx(q, 0), idx(q, 1), 0]) } else { q.clone() })
                .collect();
            let mut broke = arr(cx.get("broke")).to_vec();
            let mut one = Map::new();
            put(&mut one, "c", g.get("c"));
            put(&mut one, "n", g.get("n"));
            put(&mut one, "at", at);
            broke.push(Value::Object(one));
            let mut cx = obj(cx);
            cx.insert("c".into(), Value::Array(c));
            cx.insert("broke".into(), Value::Array(broke));
            out.insert("cx".into(), Value::Object(cx));
        }
        "vgw" => {
            // the wire passes only a whole walkway index under GATE_WALKS_MAX
            if let Some(xi) = g.get("x").and_then(Value::as_u64).filter(|&x| x < GATE_WALKS_MAX).map(|x| x as usize) {
                let mut w = arr(s.get("xa")).to_vec();
                if w.len() <= xi {
                    w.resize(xi + 1, Value::Null);
                }
                if !w[xi].as_f64().is_some_and(f64::is_finite) {
                    w[xi] = or(at, Value::Null);
                }
                out.insert("xa".into(), Value::Array(w));
            }
            let e = num(g.get("e"));
            let step = e == 1.0 || e == 3.0;
            let vg1 = if step { json!(0) } else { or(g.get("w"), Value::Null) };
            out.insert("vg".into(), json!([jn(num(g.get("s")) + if step { 1.0 } else { 0.0 }), vg1]));
            let mut v = Map::new();
            for k in ["e", "s", "w", "at"] {
                put(&mut v, k, g.get(k));
            }
            out.insert("vgw".into(), Value::Object(v));
        }
        "tithe" => {
            let mut t = Map::new();
            put(&mut t, "c", g.get("c"));
            put(&mut t, "at", at);
            if g.get("r").is_some_and(Value::is_string) {
                put(&mut t, "r", g.get("r"));
            }
            out.insert("tithe".into(), Value::Object(t));
        }
        "cpf" | "cpw" => {
            let Some(cp) = truthy_v(s.get("cp")) else { return s.clone() };
            let mut cp = obj(cp);
            if k == "cpw" {
                put(&mut cp, "w", g.get("i"));
            } else if !truthy(cp.get("f")) {
                put(&mut cp, "f", at);
            }
            out.insert("cp".into(), Value::Object(cp));
        }
        "stun" => {
            put(&mut out, "stunUntil", g.get("until"));
            put(&mut out, "stunAt", at);
            out.insert("atk".into(), Value::Null);
            out.insert("move".into(), Value::Null);
            let cx = match truthy_v(s.get("cx")) {
                Some(cx) => {
                    let c: Vec<Value> = arr(cx.get("c")).iter().map(|q| json!([idx(q, 0), idx(q, 1), 0])).collect();
                    let mut cx = obj(cx);
                    cx.insert("c".into(), Value::Array(c));
                    Value::Object(cx)
                }
                None => Value::Null,
            };
            out.insert("cx".into(), cx);
        }
        "ad" | "amv" | "aatk" | "ah" | "adie" => return fold_host(s, g, now),
        "fell" => {
            if g.get("d").is_some() && !strict_eq(g.get("d"), s.get("day")) {
                return s.clone();
            }
            if let Some(f) = truthy_v(s.get("fell")) {
                if truthy(g.get("dm")) && !truthy(f.get("dm")) {
                    let mut f = obj(f);
                    put(&mut f, "dm", g.get("dm"));
                    out.insert("fell".into(), Value::Object(f));
                }
            } else {
                let [x, z] = place(s, num(at));
                let mut f = Map::new();
                put(&mut f, "at", at);
                put(&mut f, "top", g.get("top"));
                put(&mut f, "n", g.get("n"));
                if truthy(g.get("dm")) {
                    put(&mut f, "dm", g.get("dm"));
                }
                out.insert("fell".into(), Value::Object(f));
                out.insert("x".into(), jn(x));
                out.insert("z".into(), jn(z));
                out.insert("hp".into(), json!(0));
                out.insert("atk".into(), Value::Null);
                out.insert("move".into(), Value::Null);
                out.insert("lg".into(), lg_cleared(s));
            }
        }
        _ => return s.clone(),
    }
    out.insert("heardAt".into(), jn(now));
    Value::Object(out)
}
/// His host gone with the court: `lg` kept with no one standing, or null.
fn lg_cleared(s: &Value) -> Value {
    match truthy_v(s.get("lg")) {
        Some(lg) => {
            let mut lg = obj(lg);
            lg.insert("ads".into(), json!([]));
            Value::Object(lg)
        }
        None => Value::Null,
    }
}
/// The whole state (`st`): everything it names, with what this screen already held of the same fight kept.
fn fold_whole(s: &Value, g: &Value, now: f64) -> Value {
    let same = strict_eq(s.get("day"), g.get("d"));
    let mut m = Map::new();
    for (k, w) in [("day", "d"), ("boss", "b"), ("phase", "ph"), ("hp", "h"), ("max", "m"), ("x", "x"), ("z", "z")] {
        put(&mut m, k, g.get(w));
    }
    for (k, w) in [("yaw", "yw"), ("move", "mv"), ("atk", "atk"), ("shieldUntil", "sh"), ("wrathAt", "wr")] {
        put(&mut m, k, g.get(w));
    }
    for (k, w) in [("fighters", "n"), ("fell", "fell"), ("wrath", "wrath")] {
        put(&mut m, k, g.get(w));
    }
    m.insert("heardAt".into(), jn(now));
    m.insert("md".into(), or(g.get("md"), Value::Null));
    m.insert("vg".into(), or(g.get("vg"), Value::Null));
    let kept = |k: &str| if same { or(s.get(k), Value::Null) } else { Value::Null };
    m.insert("vgw".into(), kept("vgw"));
    m.insert("fed".into(), kept("fed"));
    m.insert("xa".into(), or(g.get("xa"), json!([])));
    let cx = match truthy_v(g.get("cx")) {
        Some(c) => {
            let qs: Vec<Value> = arr(c.get("c")).iter().map(|q| json!([idx(q, 0), idx(q, 1), idx(q, 2)])).collect();
            let broke = match truthy_v(s.get("cx")) {
                Some(sc) if same && strict_eq(sc.get("i"), c.get("i")) => or(sc.get("broke"), Value::Null),
                _ => json!([]),
            };
            let mut o = Map::new();
            put(&mut o, "i", c.get("i"));
            put(&mut o, "m", c.get("m"));
            o.insert("c".into(), Value::Array(qs));
            o.insert("broke".into(), broke);
            Value::Object(o)
        }
        None => Value::Null,
    };
    m.insert("cx".into(), cx);
    let su = or(g.get("su"), json!(0));
    let stun_at = if same && strict_eq(s.get("stunUntil"), Some(&su)) {
        or(s.get("stunAt"), Value::Null)
    } else if truthy(g.get("su")) {
        jn(now)
    } else {
        json!(0)
    };
    m.insert("stunUntil".into(), su);
    m.insert("stunAt".into(), stun_at);
    m.insert("rk".into(), or(g.get("rk"), json!(0)));
    let prev = if same { s.get("lg").filter(|v| !v.is_null()) } else { None };
    m.insert("lg".into(), host_of_state(g.get("lg"), prev));
    m.insert("openUntil".into(), or(g.get("op"), json!(0)));
    m.insert("pt".into(), or(g.get("pt"), Value::Null));
    m.insert("sd".into(), sunder_of_state(g.get("sd")));
    m.insert("tithe".into(), kept("tithe"));
    m.insert("cp".into(), captive_of(g.get("cp")));
    let kn_b = g.get("sd").and_then(|d| d.get("kn")).and_then(|k| k.get(BLADE));
    if truthy(kn_b) {
        put(&mut m, "stunAt", kn_b);
    }
    Value::Object(m)
}
/// `captiveOfState` on JSON: `[at, n, f, w, s]` as `{at, n, f, w, s}`, or null.
fn captive_of(c: Option<&Value>) -> Value {
    match c.and_then(Value::as_array) {
        Some(a) if a.len() == 5 => json!({ "at": a[0], "n": a[1], "f": a[2], "w": a[3], "s": a[4] }),
        _ => Value::Null,
    }
}

// ---- the link ----------------------------------------------------------------------------------------------------

/// What one word asks of the link's caller (the JS's callbacks).
#[derive(Debug, Clone, PartialEq)]
pub enum GateLinkSays {
    /// `say(text)`: words for the player.
    Say(String),
    /// `onFell(day, fell)`: a court's kill or the night's.
    Fell(Value, Value),
    /// `onReceipt(r)`: a receipt to carry to the account service.
    Receipt(String),
    /// `onRefused(word)`: the relay refused my `in`; the host takes me out of the court.
    Refused(String),
}

/// A day as a map key: the JS Map keys numbers by value.
fn day_key(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(x) => format!("#{x}"),
        None => "#undefined".into(),
    }
}

/// `createGateLink`'s state: the court's state, the falls, receipts and courts by day, whether I watch the court and
/// whether the game server rolls my blows.
#[derive(Debug, Clone)]
pub struct GateLink {
    state: Value,
    falls: HashMap<String, Value>,
    receipts: HashMap<String, String>,
    courts: HashMap<String, Value>,
    court_falls: HashSet<String>,
    watching: bool,
    served: bool,
}

impl Default for GateLink {
    fn default() -> Self {
        Self::new()
    }
}

impl GateLink {
    /// A link before anything is heard.
    pub fn new() -> Self {
        Self {
            state: gate_state_empty(),
            falls: HashMap::new(),
            receipts: HashMap::new(),
            courts: HashMap::new(),
            court_falls: HashSet::new(),
            watching: false,
            served: false,
        }
    }

    /// `word(g)`: a word from the court's room or the hub, at `now` (the relay's clock). `watches` is whether a full
    /// court may keep me as its watcher; `place` where the boss stands at a moment. Answers what the callbacks hear.
    pub fn word(
        &mut self,
        g: &Value,
        now: f64,
        watches: bool,
        place: &dyn Fn(&Value, f64) -> [f64; 2],
    ) -> Vec<GateLinkSays> {
        let mut says = Vec::new();
        if !truthy(Some(g)) {
            return says;
        }
        let k = g.get("k").and_then(Value::as_str).unwrap_or("");
        if k == "no" && g.get("m").and_then(Value::as_str) == Some("the court is full") && watches {
            if !self.watching {
                says.push(GateLinkSays::Say(court_watch_text().into()));
            }
            self.watching = true;
            return says;
        }
        if k == "no" {
            let word = js_text(g.get("m"));
            says.push(GateLinkSays::Say(gate_refusal_text(&word).to_string()));
            says.push(GateLinkSays::Refused(word));
            return says;
        }
        if k == "st" && g.get("me").and_then(Value::as_f64) == Some(1.0) {
            self.watching = false;
            self.served = g.get("bb").and_then(Value::as_f64) == Some(1.0);
        }
        if k == "rcpt" {
            if let Some(r) = g.get("r").and_then(Value::as_str) {
                if let Some(c) = read_receipt(r) {
                    self.receipts.insert(day_key(c.get("d")), r.to_string());
                    says.push(GateLinkSays::Receipt(r.to_string()));
                }
            }
            return says;
        }
        if k == "go" {
            self.courts.insert(day_key(g.get("d")), or(g.get("c"), Value::Null));
            self.state = gate_state_empty();
            self.watching = false;
            self.served = false;
            return says;
        }
        if k == "cf" {
            if self.court_falls.insert(format!("{}.{}", js_text(g.get("d")), js_text(g.get("c")))) {
                let mut f = Map::new();
                for k in ["at", "top", "n", "c"] {
                    put(&mut f, k, g.get(k));
                }
                f.insert("cs".into(), or(g.get("cs"), json!(0)));
                says.push(GateLinkSays::Fell(or(g.get("d"), Value::Null), Value::Object(f)));
            }
            return says;
        }
        if k == "fell" && g.get("d").is_some() {
            let day = g.get("d");
            let dk = day_key(day);
            if day.and_then(Value::as_f64).is_some_and(is_safe_integer) && !self.falls.contains_key(&dk) {
                let mut f = Map::new();
                for k in ["at", "top", "n"] {
                    put(&mut f, k, g.get(k));
                }
                let f = Value::Object(f);
                self.falls.insert(dk, f.clone());
                let prefix = format!("{}.", js_text(day));
                if !self.court_falls.iter().any(|c| c.starts_with(&prefix)) {
                    says.push(GateLinkSays::Fell(or(day, Value::Null), f));
                }
            }
            return says;
        }
        self.state = fold_gate(&self.state, g, now, place);
        says
    }
    /// The court's state now.
    pub fn state(&self) -> &Value {
        &self.state
    }
    /// `fellAt(day)`: the relay's word of a day's kill, or null.
    pub fn fell_at(&self, day: &Value) -> Value {
        self.falls.get(&day_key(Some(day))).map_or(Value::Null, |f| or(f.get("at"), Value::Null))
    }
    /// `room(day)`: the room of the court I fight in on `day`.
    pub fn room(&self, day: f64) -> String {
        let c = self.courts.get(&day_key(Some(&jn(day)))).map_or(0.0, |c| c.as_f64().unwrap_or(0.0));
        gate_room_key(day, c)
    }
    /// `withCourt(gate)`: a gate with the court I stand in (`c`).
    pub fn with_court(&self, gate: &Value) -> Value {
        let mut g = obj(gate);
        g.insert("c".into(), self.courts.get(&day_key(gate.get("day"))).cloned().unwrap_or(json!(0)));
        Value::Object(g)
    }
    /// `seatFor(gate)`: a landing's court kept as mine for its day.
    pub fn seat_for(&mut self, gate: &Value) {
        if gate.get("c").and_then(Value::as_f64).is_some_and(|c| is_safe_integer(c) && c > 0.0) {
            self.courts.insert(day_key(gate.get("day")), or(gate.get("c"), Value::Null));
        }
    }
    /// `receipt(day)`: a day's receipt, or none.
    pub fn receipt(&self, day: &Value) -> Option<&str> {
        self.receipts.get(&day_key(Some(day))).map(String::as_str)
    }
    /// Whether I watch this court.
    pub fn watching(&self) -> bool {
        self.watching
    }
    /// Whether the game server rolls my blows here.
    pub fn served(&self) -> bool {
        self.served
    }
    /// Out of the court: its state forgotten, the falls and receipts kept.
    pub fn leave(&mut self) {
        self.state = gate_state_empty();
        self.watching = false;
        self.served = false;
        self.courts.clear();
    }
}
