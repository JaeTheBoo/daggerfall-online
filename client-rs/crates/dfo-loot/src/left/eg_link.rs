//! The Elite Gate's link folds (`src/net/eliteGates/egLink.js` `foldEg`, `foldFight`, `egBodyOf`, `egBodyPlace`,
//! `egBodyHeight`) and the pure state of its link (`createEgLink`).
//!
//! The state is JSON in the JS's shape: the call, the breach (its hall and stage, the Count, the company, the
//! Redoubts, the decrees, the runs, the Mementos, the end), the hall's fight (bodies, blows, zones, tethers, marks,
//! progress, gusts, darkness, the beats, the told blows, the Spirebridges) and what is the member's alone. The words
//! are `validEgOut` projections (dfo-wire's `valid_eg_out`); the socket stays out.

use dfo_events::elite::link::{eg_live_held, EG_FALLS_KEPT, EG_GONE_KEPT, EG_SAYS_KEPT};
use dfo_events::elite::lords::{EG_ROLE_LORD, EG_ROLE_OBJ};
use serde_json::{json, Map, Value};

use super::gate_link::{arr, jn, num, obj, or, put};
use crate::shared::js::{strict_eq, truthy};
use crate::shared::jsmath::hypot2;

/// `EG_FL.fell`: a lord fallen.
const FL_FELL: i64 = 512;

/// `EG_FIGHT_EMPTY`: a fight before anything is heard.
pub fn eg_fight_empty() -> Value {
    json!({
        "h": 0, "wk": 0, "bodies": [], "blows": [], "zones": [], "tx": [], "mk": [], "pg": {}, "gust": null, "dark": 0,
        "rail": 0, "says": [], "fells": [], "gone": [], "phases": [], "told": [],
    })
}
/// `EG_STATE_EMPTY`: the state before anything is heard.
pub fn eg_state_empty() -> Value {
    let mut a = json!({
        "call": null, "b": null, "seed": 0, "egv": 0, "op": 0, "wk": 0, "h": 0, "sg": "wait", "sa": 0, "su": 0,
        "cl": 0, "ca": 0, "hw": 0, "dn": 0, "tm": 0, "co": [], "rd": 0, "rh": 0, "dg": 0, "end": null, "dc": [],
        "nx": [], "pr": "", "wg": [], "td": "", "sr": [],
    });
    let b = json!({
        "geo": 0, "ms": [], "ca2": "", "mm": [], "rp": 0, "sp": 0, "as": [], "fight": eg_fight_empty(), "offer": null,
        "tally": {}, "asked": {}, "got": [], "rises": [], "pings": [], "heals": [], "pz": null, "falls": [],
        "redoubt": null, "no": null, "heardAt": 0, "site": null, "ds": [], "chart": null,
    });
    if let (Some(m), Value::Object(b)) = (a.as_object_mut(), b) {
        m.extend(b);
    }
    a
}

fn idx(t: &Value, i: usize) -> Option<&Value> {
    t.get(i)
}
fn nullish(v: Option<&Value>) -> bool {
    v.is_none_or(Value::is_null)
}
/// `a ?? b` on two optional values.
fn coalesce<'a>(a: Option<&'a Value>, b: Option<&'a Value>) -> Option<&'a Value> {
    if nullish(a) {
        b
    } else {
        a
    }
}
fn fin(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}

/// `egBodyOf`: a body as the state keeps it, from its wire row `[i, role, k, pt, x, z, hp, max, fl, tx, tz, v, at, y,
/// ty, st, sa, sz, yw]`, over the body this screen already holds (`had`); `born` when it rose; `r` its radius (NaN
/// none heard).
pub fn eg_body_of(t: &Value, now: f64, had: Option<&Value>, born: f64, r: f64) -> Value {
    let i = |k: usize| or(idx(t, k), Value::Null);
    let y = or(idx(t, 13), json!(0));
    let mut b = Map::new();
    for (k, j) in [("i", 0), ("role", 1), ("k", 2), ("pt", 3), ("x", 4), ("z", 5)] {
        put(&mut b, k, idx(t, j));
    }
    b.insert("y".into(), y.clone());
    for (k, j) in [("hp", 6), ("max", 7), ("fl", 8)] {
        put(&mut b, k, idx(t, j));
    }
    let mv = if num(idx(t, 11)) > 0.0 {
        let ty = coalesce(idx(t, 14), idx(t, 13)).cloned().unwrap_or(json!(0));
        let ty = if ty.is_null() { json!(0) } else { ty };
        json!({ "x": i(4), "z": i(5), "tx": i(9), "tz": i(10), "v": i(11), "at": i(12), "y": y, "ty": ty })
    } else {
        Value::Null
    };
    b.insert("mv".into(), mv);
    match had {
        Some(h) => put(&mut b, "born", h.get("born")),
        None => {
            b.insert("born".into(), jn(born));
        }
    }
    let yaw = match fin(idx(t, 18)) {
        Some(_) => i(18),
        None => had.and_then(|h| h.get("yaw")).filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)),
    };
    b.insert("yaw".into(), yaw);
    let role = idx(t, 1).and_then(Value::as_f64);
    if role == Some(EG_ROLE_OBJ) {
        b.insert("st".into(), or(idx(t, 15), json!(0)));
        b.insert("stAt".into(), or(idx(t, 16), json!(0)));
    } else if role == Some(EG_ROLE_LORD) {
        b.insert("ph".into(), or(idx(t, 15), json!(0)));
        let sz = num(idx(t, 17));
        b.insert("sz".into(), if sz > 0.0 { jn(sz / 1000.0) } else { json!(1) });
        if fl_of(idx(t, 8)) & FL_FELL != 0 {
            let f = if truthy(idx(t, 16)) {
                i(16)
            } else if let Some(v) = had.and_then(|h| h.get("fellAt")).filter(|v| truthy(Some(v))) {
                v.clone()
            } else {
                jn(now)
            };
            b.insert("fellAt".into(), f);
        }
    }
    if r.is_finite() {
        b.insert("r".into(), jn(r));
    }
    for k in ["hurtAt", "mineAt"] {
        if let Some(v) = had.and_then(|h| h.get(k)).filter(|v| !v.is_null()) {
            b.insert(k.into(), v.clone());
        }
    }
    Value::Object(b)
}
/// `fl & x` as the JS's 32-bit `&` reads a flag word.
fn fl_of(v: Option<&Value>) -> i64 {
    i64::from(crate::shared::js::to_int32(num(v)))
}
/// `egBodyPlace`: where a body stands at `now`, its walk carried from its word.
pub fn eg_body_place(b: &Value, now: f64) -> [f64; 2] {
    let m = b.get("mv").filter(|m| truthy(Some(m)));
    let Some(m) = m.filter(|m| num(m.get("v")) > 0.0) else { return [num(b.get("x")), num(b.get("z"))] };
    let f = |k: &str| num(m.get(k));
    let len = hypot2(f("tx") - f("x"), f("tz") - f("z"));
    if len < 1e-6 {
        return [f("tx"), f("tz")];
    }
    let along = len.min((0f64.max(now - f("at")) / 1000.0) * f("v"));
    [f("x") + ((f("tx") - f("x")) / len) * along, f("z") + ((f("tz") - f("z")) / len) * along]
}
/// `egWalkY` (src/net/eliteGates/egBodies.js): a walk's height at `now`, from its start's to its end's along the walk.
pub fn eg_walk_y(m: &Value, now: f64) -> f64 {
    let f = |k: &str| num(m.get(k));
    let len = hypot2(f("tx") - f("x"), f("tz") - f("z"));
    let y0 = m.get("y").filter(|v| !v.is_null()).map_or(0.0, |v| num(Some(v)));
    let y1 = m.get("ty").filter(|v| !v.is_null()).map_or(y0, |v| num(Some(v)));
    if f("v").is_nan() || f("v") <= 0.0 || len < 1e-6 {
        return y1;
    }
    y0 + (y1 - y0) * 1f64.min(((0f64.max(now - f("at")) / 1000.0) * f("v")) / len)
}
/// `egBodyHeight`: a body's feet at `now` - its walk's height carried, else where it stands.
pub fn eg_body_height(b: &Value, now: f64) -> f64 {
    match b.get("mv").filter(|m| truthy(Some(m))) {
        Some(m) => eg_walk_y(m, now),
        None => b.get("y").filter(|v| !v.is_null()).map_or(0.0, |v| num(Some(v))),
    }
}

/// `[...list, item].slice(-n)`.
fn keep_last(list: Option<&Value>, item: Value, n: usize) -> Value {
    let mut v = arr(list).to_vec();
    v.push(item);
    let cut = v.len().saturating_sub(n);
    Value::Array(v.split_off(cut))
}
/// The last `n` of a list.
fn last_n(mut v: Vec<Value>, n: usize) -> Value {
    let cut = v.len().saturating_sub(n);
    Value::Array(v.split_off(cut))
}
/// `{ ...w, [k]: x }`.
fn with(w: &Value, k: &str, x: Value) -> Value {
    let mut m = obj(w);
    m.insert(k.into(), x);
    Value::Object(m)
}
/// The last row of a list whose first item is `i` (a JS Map built from the list keeps the last).
fn by_first<'a>(list: &'a [Value], i: Option<&Value>) -> Option<&'a Value> {
    list.iter().rev().find(|t| strict_eq(t.get(0), i))
}
fn includes(list: &[Value], v: Option<&Value>) -> bool {
    list.iter().any(|x| strict_eq(Some(x), v))
}
/// `fellOf`: a lord's fall as its flags say it, in place.
fn fell_of(b: &mut Map<String, Value>, now: f64) {
    if b.get("role").and_then(Value::as_f64) != Some(EG_ROLE_LORD) {
        return;
    }
    if fl_of(b.get("fl")) & FL_FELL != 0 {
        if nullish(b.get("fellAt")) {
            b.insert("fellAt".into(), jn(now));
        }
    } else {
        b.remove("fellAt");
    }
}

/// `foldFight`: one fight word folded.
fn fold_fight(f: &Value, w: &Value, now: f64) -> Value {
    let mut out = obj(f);
    let bodies = arr(f.get("bodies"));
    let map_bodies = |g: &dyn Fn(&Value) -> Option<Value>| -> Value {
        Value::Array(bodies.iter().map(|b| g(b).unwrap_or_else(|| b.clone())).collect())
    };
    let wi = w.get("i");
    match w.get("k").and_then(Value::as_str).unwrap_or("") {
        "efs" => {
            let same = strict_eq(f.get("h"), w.get("h"));
            let rs = w.get("r");
            let next: Vec<Value> = arr(w.get("b"))
                .iter()
                .enumerate()
                .map(|(j, t)| {
                    let had = if same { bodies.iter().rev().find(|b| strict_eq(b.get("i"), t.get(0))) } else { None };
                    let r = rs.and_then(|r| r.get(j)).and_then(Value::as_f64).unwrap_or(f64::NAN);
                    eg_body_of(t, now, had, 0.0, r)
                })
                .collect();
            let mut m = obj(&eg_fight_empty());
            put(&mut m, "h", w.get("h"));
            put(&mut m, "wk", w.get("wk"));
            m.insert("bodies".into(), Value::Array(next));
            for (k, wk) in [("blows", "bl"), ("tx", "tx"), ("mk", "mk"), ("pg", "pg")] {
                put(&mut m, k, w.get(wk));
            }
            let kept = |k: &str| if same { f.get(k).cloned() } else { Some(json!([])) };
            match w.get("zs").filter(|v| !v.is_null()) {
                Some(z) => {
                    m.insert("zones".into(), z.clone());
                }
                None => put(&mut m, "zones", kept("zones").as_ref()),
            }
            for k in ["says", "gone", "fells", "phases"] {
                put(&mut m, k, kept(k).as_ref());
            }
            m.insert("told".into(), if same { or(f.get("told"), json!([])) } else { json!([]) });
            put(&mut m, "gust", f.get("gust"));
            put(&mut m, "dark", f.get("dark"));
            put(&mut m, "rail", f.get("rail"));
            let br: Vec<Value> =
                arr(f.get("bridges")).iter().filter(|q| strict_eq(q.get("h"), w.get("h"))).cloned().collect();
            m.insert("bridges".into(), Value::Array(br));
            return Value::Object(m);
        }
        "ead" => {
            let rs = w.get("r");
            let mut next = bodies.to_vec();
            for (j, t) in arr(w.get("a")).iter().enumerate() {
                if bodies.iter().any(|b| strict_eq(b.get("i"), t.get(0))) {
                    continue;
                }
                let r = rs.and_then(|r| r.get(j)).and_then(Value::as_f64).unwrap_or(f64::NAN);
                next.push(eg_body_of(t, now, None, now, r));
            }
            out.insert("bodies".into(), Value::Array(next));
        }
        "emv" => {
            let wm = arr(w.get("m"));
            out.insert(
                "bodies".into(),
                map_bodies(&|b| {
                    let t = by_first(wm, b.get("i"))?;
                    let mut m = obj(b);
                    let y = if nullish(t.get(7)) { or(b.get("y"), Value::Null) } else { t[7].clone() };
                    let keep_y = !nullish(t.get(7)) || b.get("y").is_some();
                    put(&mut m, "x", t.get(1));
                    put(&mut m, "z", t.get(2));
                    if keep_y {
                        m.insert("y".into(), y.clone());
                    } else {
                        m.remove("y");
                    }
                    if fin(t.get(9)).is_some() {
                        put(&mut m, "yaw", t.get(9));
                    }
                    let mv = if num(t.get(5)) > 0.0 {
                        let ty = coalesce(t.get(8), t.get(7)).cloned().unwrap_or_else(|| y.clone());
                        let ty = if ty.is_null() { y.clone() } else { ty };
                        let mut mv = Map::new();
                        for (k, j) in [("x", 1), ("z", 2), ("tx", 3), ("tz", 4), ("v", 5), ("at", 6)] {
                            put(&mut mv, k, t.get(j));
                        }
                        if keep_y {
                            mv.insert("y".into(), y);
                        }
                        if keep_y || !nullish(t.get(8)) {
                            mv.insert("ty".into(), ty);
                        }
                        Value::Object(mv)
                    } else {
                        Value::Null
                    };
                    m.insert("mv".into(), mv);
                    Some(Value::Object(m))
                }),
            );
        }
        "ehp" => {
            let wh = arr(w.get("h"));
            out.insert(
                "bodies".into(),
                map_bodies(&|b| {
                    let t = by_first(wh, b.get("i"))?;
                    let mut m = obj(b);
                    let hp = t.get(1);
                    let lower = matches!((hp.and_then(Value::as_f64), b.get("hp").and_then(Value::as_f64)), (Some(x), Some(y)) if x < y);
                    put(&mut m, "hp", hp);
                    if lower {
                        m.insert("hurtAt".into(), jn(now));
                    }
                    Some(Value::Object(m))
                }),
            );
        }
        "edie" => {
            let is = arr(w.get("is"));
            let mut gone = arr(f.get("gone")).to_vec();
            let mut keep = Vec::new();
            for b in bodies {
                if includes(is, b.get("i")) {
                    let mut g = obj(b);
                    put(&mut g, "goneAt", w.get("at"));
                    put(&mut g, "w", w.get("w"));
                    put(&mut g, "n", w.get("n"));
                    gone.push(Value::Object(g));
                } else {
                    keep.push(b.clone());
                }
            }
            out.insert("bodies".into(), Value::Array(keep));
            out.insert("gone".into(), last_n(gone, EG_GONE_KEPT));
            let tx: Vec<Value> = arr(f.get("tx"))
                .iter()
                .filter(|t| !includes(is, t.get(0)) && !includes(is, t.get(1)))
                .cloned()
                .collect();
            out.insert("tx".into(), Value::Array(tx));
        }
        "efl" => {
            out.insert(
                "bodies".into(),
                map_bodies(&|b| {
                    if !strict_eq(b.get("i"), wi) {
                        return None;
                    }
                    let mut m = obj(b);
                    put(&mut m, "fl", w.get("fl"));
                    fell_of(&mut m, now);
                    Some(Value::Object(m))
                }),
            );
        }
        "eb" => {
            let mut blows: Vec<Value> = arr(f.get("blows"))
                .iter()
                .filter(|b| !strict_eq(b.get("i"), wi) && now <= num(b.get("at")) + 1f64.max(num(b.get("sp"))) + 1500.0)
                .cloned()
                .collect();
            blows.push(with(w, "heard", jn(now)));
            out.insert("blows".into(), last_n(blows, 40));
            let told: Vec<Value> = arr(f.get("told")).iter().filter(|b| !strict_eq(b.get("i"), wi)).cloned().collect();
            out.insert("told".into(), Value::Array(told));
        }
        "tell" => {
            let mut told: Vec<Value> = arr(f.get("told"))
                .iter()
                .filter(|b| !strict_eq(b.get("i"), wi) && now <= num(b.get("at")) + 1500.0)
                .cloned()
                .collect();
            told.push(with(w, "heard", jn(now)));
            out.insert("told".into(), last_n(told, 16));
        }
        "untell" => {
            let told: Vec<Value> = arr(f.get("told")).iter().filter(|b| !strict_eq(b.get("i"), wi)).cloned().collect();
            out.insert("told".into(), Value::Array(told));
        }
        "ecut" => {
            let cut = fin(w.get("at")).map_or(now, |at| now.min(at));
            let blows: Vec<Value> = arr(f.get("blows"))
                .iter()
                .map(|b| if strict_eq(b.get("i"), wi) { with(b, "cut", jn(cut)) } else { b.clone() })
                .collect();
            out.insert("blows".into(), Value::Array(blows));
        }
        "etx" => put(&mut out, "tx", w.get("t")),
        "emk" => put(&mut out, "mk", w.get("m")),
        "eph" => {
            out.insert(
                "bodies".into(),
                map_bodies(&|b| strict_eq(b.get("i"), wi).then(|| with(b, "ph", or(w.get("ph"), Value::Null)))),
            );
            if num(w.get("ph")) > 1.0 {
                let p = json!({ "i": or(wi, Value::Null), "ph": or(w.get("ph"), Value::Null), "at": jn(now) });
                out.insert("phases".into(), keep_last(f.get("phases"), p, 6));
            }
        }
        "efell" => {
            out.insert(
                "bodies".into(),
                map_bodies(&|b| {
                    strict_eq(b.get("i"), wi).then(|| {
                        let mut m = obj(b);
                        put(&mut m, "fellAt", w.get("at"));
                        m.insert("hp".into(), json!(0));
                        Value::Object(m)
                    })
                }),
            );
            let mut one = Map::new();
            put(&mut one, "i", wi);
            put(&mut one, "at", w.get("at"));
            put(&mut one, "n", w.get("n"));
            out.insert("fells".into(), keep_last(f.get("fells"), Value::Object(one), 6));
        }
        "eob" => {
            out.insert(
                "bodies".into(),
                map_bodies(&|b| {
                    strict_eq(b.get("i"), wi).then(|| {
                        let mut m = obj(b);
                        put(&mut m, "st", w.get("st"));
                        put(&mut m, "stAt", w.get("at"));
                        Value::Object(m)
                    })
                }),
            );
        }
        "ez" => {
            let mut zones: Vec<Value> = arr(f.get("zones"))
                .iter()
                .filter(|z| !strict_eq(z.get("i"), wi) && num(z.get("until")) > now - 2000.0)
                .cloned()
                .collect();
            zones.push(w.clone());
            out.insert("zones".into(), last_n(zones, 32));
        }
        "esay" => {
            out.insert("says".into(), keep_last(f.get("says"), with(w, "at", jn(now)), EG_SAYS_KEPT));
        }
        "egust" => {
            out.insert("gust".into(), w.clone());
        }
        "edark" => put(&mut out, "dark", w.get("until")),
        "erail" => put(&mut out, "rail", w.get("until")),
        "ebridge" => {
            let mut br: Vec<Value> = arr(f.get("bridges"))
                .iter()
                .filter(|q| strict_eq(q.get("h"), w.get("h")) && num(q.get("until")) > now - 1000.0)
                .cloned()
                .collect();
            let mut one = Map::new();
            for k in ["h", "g", "at", "until", "s", "n"] {
                put(&mut one, k, w.get(k));
            }
            br.push(Value::Object(one));
            out.insert("bridges".into(), last_n(br, 8));
        }
        _ => return f.clone(),
    }
    Value::Object(out)
}
/// The fight words (`FIGHT_WORDS`).
const FIGHT_WORDS: [&str; 21] = [
    "efs", "ead", "emv", "ehp", "edie", "efl", "eb", "ecut", "etx", "emk", "eph", "efell", "eob", "ez", "esay",
    "egust", "edark", "erail", "tell", "untell", "ebridge",
];

/// `stageOf`: a stage's word as the state keeps it.
fn stage_into(m: &mut Map<String, Value>, w: &Value) {
    for k in ["h", "sg", "sa", "su", "cl", "ca", "hw", "dn"] {
        put(m, k, w.get(k));
    }
    m.insert("tm".into(), or(w.get("tm"), json!(0)));
}

/// `foldEg`: one word folded into the breach's state. A call starts a breach's state over (but never the breach this
/// screen stands in); a room's `st` replaces it; a word of another hall's fight starts its fight anew.
pub fn fold_eg(s: &Value, w: &Value, now: f64) -> Value {
    if !truthy(Some(w)) {
        return s.clone();
    }
    let k = w.get("k").and_then(Value::as_str).unwrap_or("");
    let mut out = obj(s);
    let fight = s.get("fight").cloned().unwrap_or_else(eg_fight_empty);
    if FIGHT_WORDS.contains(&k) {
        let fh = fight.get("h");
        let other = k != "efs" && k != "esay" && truthy(fh) && !strict_eq(fh, s.get("h"));
        let base = if other { eg_fight_empty() } else { fight };
        out.insert("fight".into(), fold_fight(&base, w, now));
        out.insert("heardAt".into(), jn(now));
        return Value::Object(out);
    }
    match k {
        "call" => {
            if strict_eq(s.get("b"), w.get("b")) || eg_live_held(s) {
                out.insert("call".into(), w.clone());
            } else {
                out = obj(&eg_state_empty());
                out.insert("call".into(), w.clone());
                for k in ["b", "seed", "op", "rh"] {
                    put(&mut out, k, w.get(k));
                }
            }
        }
        "st" => {
            let same = strict_eq(s.get("b"), w.get("b"));
            if !same {
                out = obj(&eg_state_empty());
            }
            out.insert("call".into(), if same { or(s.get("call"), Value::Null) } else { Value::Null });
            for k in ["b", "seed", "egv", "op", "wk"] {
                put(&mut out, k, w.get(k));
            }
            stage_into(&mut out, w);
            for k in ["co", "rd", "rh", "dg", "end", "dc"] {
                put(&mut out, k, w.get(k));
            }
            out.insert("nx".into(), or(w.get("nx"), json!([])));
            for k in ["pr", "wg", "td", "sr", "geo", "ms", "ca2", "mm", "rp", "sp", "as"] {
                put(&mut out, k, w.get(k));
            }
            let site = match w.get("site") {
                Some(v) if !v.is_null() => v.clone(),
                _ if same => or(s.get("site"), Value::Null),
                _ => Value::Null,
            };
            out.insert("site".into(), site);
            out.insert("ds".into(), or(w.get("ds"), json!([])));
            let keep_fight = same && strict_eq(fight.get("h"), w.get("h"));
            out.insert("fight".into(), if keep_fight { fight } else { eg_fight_empty() });
        }
        "sg" => {
            stage_into(&mut out, w);
            if !strict_eq(w.get("h"), s.get("h")) {
                out.insert("dg".into(), json!(0));
            }
            let keep_fight = strict_eq(w.get("h"), fight.get("h"));
            out.insert("fight".into(), if keep_fight { fight } else { eg_fight_empty() });
            let offer = if w.get("sg").and_then(Value::as_str) == Some("rest") {
                or(s.get("offer"), Value::Null)
            } else {
                Value::Null
            };
            out.insert("offer".into(), offer);
        }
        "co" => put(&mut out, "co", w.get("co")),
        "fall" => {
            let mut one = Map::new();
            for k in ["s", "n", "at", "fin"] {
                put(&mut one, k, w.get(k));
            }
            out.insert("falls".into(), keep_last(s.get("falls"), Value::Object(one), EG_FALLS_KEPT));
        }
        "rd" => {
            put(&mut out, "rd", w.get("w"));
            let mut r = Map::new();
            for k in ["w", "h", "at", "cl", "g", "v", "cov"] {
                put(&mut r, k, w.get(k));
            }
            out.insert("redoubt".into(), Value::Object(r));
            if truthy(w.get("dm")) {
                let mut c = Map::new();
                for k in ["at", "h", "dm"] {
                    put(&mut c, k, w.get(k));
                }
                out.insert("chart".into(), Value::Object(c));
            }
        }
        "end" => {
            put(&mut out, "end", w.get("why"));
            out.insert("sg".into(), json!("end"));
            out.insert("offer".into(), Value::Null);
            out.insert("as".into(), json!([]));
            if !arr(w.get("ds")).is_empty() {
                put(&mut out, "ds", w.get("ds"));
            }
            if truthy(w.get("dm")) {
                let mut c = Map::new();
                put(&mut c, "at", w.get("at"));
                put(&mut c, "h", s.get("h"));
                put(&mut c, "dm", w.get("dm"));
                out.insert("chart".into(), Value::Object(c));
            }
        }
        "no" => put(&mut out, "no", w.get("m")),
        "offer" => {
            let v = arr(w.get("v"));
            let offer = if !v.is_empty() && num(w.get("n")) > 0.0 {
                let mut o = Map::new();
                put(&mut o, "v", w.get("v"));
                put(&mut o, "n", w.get("n"));
                o.insert("at".into(), jn(now));
                Value::Object(o)
            } else {
                Value::Null
            };
            out.insert("offer".into(), offer);
        }
        "ask" => {
            let mut a: Vec<Value> =
                arr(s.get("as")).iter().filter(|a| !strict_eq(a.get(0), w.get("q"))).cloned().collect();
            a.push(json!([or(w.get("q"), Value::Null), or(w.get("o"), Value::Null), or(w.get("until"), Value::Null)]));
            out.insert("as".into(), Value::Array(a));
        }
        "asked" => {
            let a: Vec<Value> = arr(s.get("as")).iter().filter(|a| !strict_eq(a.get(0), w.get("q"))).cloned().collect();
            out.insert("as".into(), Value::Array(a));
            let mut asked = s.get("asked").map(obj).unwrap_or_default();
            asked.insert(crate::left::gate_link::js_text(w.get("q")), or(w.get("r"), Value::Null));
            out.insert("asked".into(), Value::Object(asked));
        }
        "tally" => {
            let mut t = s.get("tally").map(obj).unwrap_or_default();
            t.insert(crate::left::gate_link::js_text(w.get("q")), or(w.get("v"), Value::Null));
            out.insert("tally".into(), Value::Object(t));
        }
        "egot" => {
            let mut one = Map::new();
            put(&mut one, "w", w.get("w"));
            one.insert("at".into(), jn(now));
            out.insert("got".into(), keep_last(s.get("got"), Value::Object(one), 8));
        }
        "run" => {
            let r0 = w.get("r").and_then(|r| r.get(0));
            let mut ms: Vec<Value> = arr(s.get("ms")).iter().filter(|r| !strict_eq(r.get(0), r0)).cloned().collect();
            ms.push(or(w.get("r"), Value::Null));
            out.insert("ms".into(), Value::Array(ms));
        }
        "rise" => {
            out.insert("rises".into(), keep_last(s.get("rises"), with(w, "at", jn(now)), 4));
        }
        "eping" => {
            let kept: Vec<Value> =
                arr(s.get("pings")).iter().filter(|p| now - num(p.get("at")) < 6000.0).cloned().collect();
            out.insert("pings".into(), keep_last(Some(&Value::Array(kept)), with(w, "at", jn(now)), 16));
        }
        "eheal" => {
            let mut one = Map::new();
            put(&mut one, "p", w.get("p"));
            put(&mut one, "why", w.get("why"));
            one.insert("at".into(), jn(now));
            out.insert("heals".into(), keep_last(s.get("heals"), Value::Object(one), 6));
        }
        "pz" => {
            out.insert("pz".into(), with(w, "at", jn(now)));
            let mut fm = obj(&fight);
            let mut pg = fight.get("pg").map(obj).unwrap_or_default();
            for k in ["st", "f", "lit"] {
                put(&mut pg, k, w.get(k));
            }
            fm.insert("pg".into(), Value::Object(pg));
            out.insert("fight".into(), Value::Object(fm));
        }
        _ => return s.clone(),
    }
    out.insert("heardAt".into(), jn(now));
    Value::Object(out)
}

/// What one word asks of the link's caller.
#[derive(Debug, Clone, PartialEq)]
pub enum EgLinkSays {
    /// `onReceipt(r)`: a receipt to hand on.
    Receipt(String),
    /// `say(text)`: a refusal in words, once (the caller's `onRefused` did not word it itself).
    Say(String),
}

/// `createEgLink`'s state: the breach's state and the breach whose welcome said the game server rolls my blows.
#[derive(Debug, Clone)]
pub struct EgLink {
    s: Value,
    served_b: Option<Value>,
}

impl Default for EgLink {
    fn default() -> Self {
        Self::new()
    }
}

impl EgLink {
    /// A link before anything is heard.
    pub fn new() -> Self {
        Self { s: eg_state_empty(), served_b: None }
    }
    /// `word(w)` at `now`: a receipt handed on, any other word folded; a refusal is passed to `on_refused` (answering
    /// true when it said the refusal its own way) and else said once in its words.
    pub fn word(&mut self, w: &Value, now: f64, on_refused: &mut dyn FnMut(&str) -> bool) -> Vec<EgLinkSays> {
        let mut says = Vec::new();
        if !truthy(Some(w)) {
            return says;
        }
        let k = w.get("k").and_then(Value::as_str).unwrap_or("");
        if k == "rcpt" {
            says.push(EgLinkSays::Receipt(crate::left::gate_link::js_text(w.get("r"))));
            return says;
        }
        self.s = fold_eg(&self.s, w, now);
        if k == "st" && w.get("bb").and_then(Value::as_f64) == Some(1.0) {
            self.served_b = Some(or(w.get("b"), Value::Null));
        }
        if k == "no" {
            let m = crate::left::gate_link::js_text(w.get("m"));
            if !on_refused(&m) {
                let mut c = m.chars();
                let text = match c.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str() + ".",
                    None => ".".into(),
                };
                says.push(EgLinkSays::Say(text));
            }
        }
        says
    }
    /// The breach's state now.
    pub fn state(&self) -> &Value {
        &self.s
    }
    /// Whether the game server rolls my blows in this breach.
    pub fn served(&self) -> bool {
        self.served_b.as_ref().is_some_and(|b| strict_eq(self.s.get("b"), Some(b)))
    }
    /// Out of the breach: everything but a call still standing forgotten.
    pub fn clear(&mut self) {
        self.served_b = None;
        self.s = match self.s.get("call").filter(|c| truthy(Some(c))) {
            Some(call) => {
                let mut m = obj(&eg_state_empty());
                m.insert("call".into(), call.clone());
                for k in ["b", "seed", "op", "rh"] {
                    put(&mut m, k, call.get(k));
                }
                Value::Object(m)
            }
            None => eg_state_empty(),
        };
    }
    /// The call forgotten too.
    pub fn forget(&mut self) {
        self.served_b = None;
        self.s = eg_state_empty();
    }
}
