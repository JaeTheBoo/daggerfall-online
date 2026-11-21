//! The Gate's fight as the page holds it, and the floor its court lays from it: the relay's gate words (`onGate`,
//! src/net/wire.js validGateOut's projection) folded into one state as `src/net/gate/gateLink.js` folds them (`foldGate`,
//! `foldHost`, `foldSunder`, `hostOfState`), and the court's telegraph floor at a moment as the court host builds it
//! each frame (src/scenes/gate/gateCourt.js frame: his mark and his blow, the Captive's dress over it; src/scenes/gate/gateHost.js
//! hostShapes; src/scenes/gate/gateFlame.js frame: the Flame's mark and blow; src/scenes/gate/gateCaptive.js captiveChains).
//!
//! The state is the JS's own object as JSON (`GateState`, key for key), so `conformance/net9gate.fixture.mjs` holds it
//! to the real fold word by word. Where it departs from the JS:
//! - a host body's `rose` of `-Infinity` (risen before this screen came) is JSON `null`: JSON has no infinity, and
//!   nothing the floor draws reads it;
//! - the link's own books (the falls and receipts by day, the court the book seats me in, the watcher's and the served
//!   flags, the words said) are not kept: `go` empties the state as the link does, and `no`, `rcpt`, `cf`, the hub's
//!   `fell` (one naming its day) and `bd` (the page's boss count) leave the state alone;
//! - the floor leaves out his burning ground (src/scenes/gate/gateCourt.js `pools`): the court gathers it from the landings it saw,
//!   frame by frame, and no state holds it;
//! - his host's blows are laid in their order in the state, never sorted nearest my feet first (src/scenes/gate/gateHost.js `mine`):
//!   the sort only matters past HOST_SHAPES_MAX blows at once, and my feet are not on the wire;
//! - a mark's `end` stays at the court's origin, as the court's refilled mark keeps it (markShape([0, 0]) moved).
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

use dfo_events::gate::brain::{
    attack, floor, half, host, host_at, host_blow, host_blow_under, live_floors, nearest_court, night_plan, profile_of,
    ward_takes, AtkWord, Captive, Move, Profile, COURTS, COURT_CENTRE, COURT_R, SUNDER_PAIR_MS,
};
use dfo_events::gate::link::{boss_at, captive_of_state, cross_laid, HOST_GONE_KEPT};
use dfo_events::gate::mods::Word;
use dfo_events::gate::strike::{host_telegraph_at, HostAtk};
use dfo_hosts::events::gate_boss::{attack_color, boss_act, boss_place, Act, BossView, WARD_COLOR};
use dfo_hosts::events::gate_court::{ember_color, mark_color_of, TELEGRAPH_EDGE};
use dfo_hosts::events::gate_flame::{flame_of, CourtState, FlameBody, Sunder};
use dfo_hosts::events::gate_telegraph::{
    kind, mark_shape, pool, style, telegraph_shape, TelegraphShape, TELEGRAPH_EDGE_SAFE, TELEGRAPH_FLASH_MS,
};
use dfo_hosts::gate::captive::{
    captive_chains, captive_shown, CourtView, CAPTIVE_AT, CAPTIVE_CHAIN_ALPHA, CAPTIVE_CHAIN_HALF_W, CHAIN_COLOR,
};
use dfo_hosts::gate::host::{
    HOST_LANE_CLOCK_MS, HOST_PATH_ALPHA, HOST_PATH_HALF_W, HOST_SHAPES_MAX, HOST_TETHER_ALPHA,
};
use dfo_scene::makers::js::atan2;
use serde_json::{json, Map, Value};

use crate::js::{js_max, num, truthy};

/// src/world/gate/gateBoss.js HOST_BITE_COLOR and HOST_PULSE_FIRE: a host blow's disc, and a pulse's under the Burning.
pub const HOST_BITE_COLOR: [f64; 3] = [1.0, 0.4, 0.16];
pub const HOST_PULSE_FIRE: [f64; 3] = [1.0, 0.5, 0.12];

/// `GATE_STATE_EMPTY`: nothing heard yet.
pub fn gate_state_empty() -> Value {
    json!({
        "day": null, "boss": null, "phase": 1, "hp": 0, "max": 0, "x": 0, "z": 0, "yaw": 0, "move": null, "atk": null,
        "shieldUntil": 0, "wrathAt": null, "fighters": 0, "fell": null, "wrath": null, "heardAt": 0, "md": null,
        "fed": null, "xa": [], "cx": null, "stunUntil": 0, "stunAt": 0, "rk": 0, "lg": null, "openUntil": 0, "pt": null,
        "vg": null, "vgw": null, "sd": null, "tithe": null, "cp": null,
    })
}

// ── reading the JSON as the JS reads its object ──

/// A field as a number (`undefined`, `null` or anything else NaN).
fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn at(v: &Value, i: usize) -> f64 {
    v.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
/// `v != null`.
fn some(v: Option<&Value>) -> bool {
    v.is_some_and(|v| !v.is_null())
}
fn tr(v: Option<&Value>) -> bool {
    v.is_some_and(truthy)
}
/// `a === b` for two fields (numbers by value; `undefined` only equals `undefined`).
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}
fn arr(v: Option<&Value>) -> Vec<Value> {
    v.and_then(Value::as_array).cloned().unwrap_or_default()
}
/// `{...s, k: v, ...}`.
fn with(s: &Value, kv: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    let mut m = s.as_object().cloned().unwrap_or_default();
    for (k, v) in kv {
        m.insert(k.into(), v);
    }
    Value::Object(m)
}
fn xz(p: [f64; 2]) -> [(&'static str, Value); 2] {
    [("x", num(p[0])), ("z", num(p[1]))]
}
/// A list of crossings as numbers, a hole NaN.
fn xa_of(v: Option<&Value>) -> Vec<f64> {
    arr(v).iter().map(|t| t.as_f64().unwrap_or(f64::NAN)).collect()
}
fn xa_value(xa: &[f64]) -> Value {
    Value::Array(xa.iter().map(|&t| if t.is_finite() { num(t) } else { Value::Null }).collect())
}
/// The night's portents as the plan reads them: `null` none, an array its words, anything else not an array.
fn with_pt<T>(pt: Option<&Value>, go: impl FnOnce(Option<Option<&[Word]>>) -> T) -> T {
    match pt {
        None | Some(Value::Null) => go(None),
        Some(Value::Array(a)) => {
            let words: Vec<Word> = a.iter().map(|w| w.as_str().map_or(Word::Other, Word::Str)).collect();
            go(Some(Some(&words)))
        }
        Some(_) => go(Some(None)),
    }
}
fn move_of(v: Option<&Value>) -> Option<Move> {
    let m = v.filter(|m| m.is_object())?;
    Some(Move { x: f(m, "x"), z: f(m, "z"), tx: f(m, "tx"), tz: f(m, "tz"), v: f(m, "v"), at: f(m, "at") })
}
fn atk_of(v: Option<&Value>) -> Option<AtkWord> {
    let a = v.filter(|a| a.is_object())?;
    Some(AtkWord {
        i: f(a, "i"),
        a: f(a, "a"),
        at: f(a, "at"),
        x: f(a, "x"),
        z: f(a, "z"),
        yw: f(a, "yw"),
        tg: arr(a.get("tg")).iter().map(|p| [at(p, 0), at(p, 1)]).collect(),
        pk: a
            .get("pk")
            .and_then(Value::as_array)
            .map(|v| v.iter().filter_map(|x| x.as_str().map(String::from)).collect()),
    })
}
fn captive_of(s: &Value) -> Option<Captive> {
    let c = s.get("cp").filter(|c| c.is_object())?;
    Some(Captive { at: f(c, "at"), n: f(c, "n"), f: f(c, "f"), w: f(c, "w"), s: f(c, "s") })
}
fn md_of(s: &Value) -> Option<Vec<&str>> {
    s.get("md").and_then(Value::as_array).map(|v| v.iter().filter_map(Value::as_str).collect())
}

// ── the fold (src/net/gate/gateLink.js) ──

/// A host body's facing as it rises: into the court it stands in.
fn facing_in(x: f64, z: f64) -> f64 {
    let c = COURTS[nearest_court(x, z)];
    atan2(c[0] - x, c[1] - z)
}
fn yaw_of(mv: &Value, or: Value) -> Value {
    if mv.is_null() {
        or
    } else {
        num(atan2(f(mv, "tx") - f(mv, "x"), f(mv, "tz") - f(mv, "z")))
    }
}
/// The court's bossPlace on the state (the link's `place`): down a charge's lane, through a leap's air, else his walk.
fn place(s: &Value, now: f64) -> [f64; 2] {
    boss_place(&view_of(s), now)
}

/// `hostOfState`: his host as a state says it, folded over what this screen held of the same fight.
fn host_of_state(lg: Option<&Value>, prev: Option<&Value>) -> Value {
    if !tr(lg) {
        return Value::Null;
    }
    let prev = prev.filter(|p| p.is_object());
    let prev_ads = prev.map(|p| arr(p.get("ads"))).unwrap_or_default();
    let ads: Vec<Value> = arr(lg)
        .iter()
        .map(|t| {
            let had = prev_ads.iter().find(|a| same(a.get("i"), t.get(0)));
            let mv = if at(t, 8) > 0.0 {
                json!({"x": t[4], "z": t[5], "tx": t[6], "tz": t[7], "v": t[8], "at": t[9]})
            } else {
                Value::Null
            };
            let atk = if tr(t.get(10)) { json!({"at": t[10], "x": t[11], "z": t[12]}) } else { Value::Null };
            let yaw = yaw_of(&mv, had.map_or_else(|| num(facing_in(at(t, 4), at(t, 5))), |h| h["yaw"].clone()));
            json!({
                "i": t[0], "k": t[1], "h": t[2], "m": t[3], "x": t[4], "z": t[5], "mv": mv, "atk": atk,
                "rose": had.map_or(Value::Null, |h| h["rose"].clone()), "yaw": yaw,
            })
        })
        .collect();
    let ward = prev.and_then(|p| p.get("ward")).filter(|w| some(Some(w))).filter(|w| {
        let is = arr(w.get("is"));
        ads.iter().any(|a| f(a, "k") == host::BEARER as f64 && is.iter().any(|i| same(Some(i), a.get("i"))))
    });
    let mut out = Map::new();
    out.insert("ads".into(), Value::Array(ads));
    out.insert("gone".into(), prev.and_then(|p| p.get("gone")).cloned().unwrap_or(json!([])));
    if let Some(w) = ward {
        out.insert("ward".into(), w.clone());
    }
    Value::Object(out)
}

/// The last of the tuples a list keys by `i` (a `new Map` of them: the last one wins).
fn by_id<'a>(list: &'a [Value], i: Option<&Value>) -> Option<&'a Value> {
    list.iter().rev().find(|t| same(t.get(0), i))
}

/// `foldHost`: one word of his host folded into the state's `lg`.
fn fold_host(s: &Value, g: &Value, now: f64) -> Value {
    let h = s.get("lg").filter(|l| some(Some(l))).cloned().unwrap_or_else(|| json!({"ads": [], "gone": []}));
    let ads = arr(h.get("ads"));
    let heard = ("heardAt", num(now));
    let lg = |ads: Vec<Value>| with(&h, [("ads", Value::Array(ads))]);
    match g.get("k").and_then(Value::as_str).unwrap_or("") {
        "ad" => {
            let risen = arr(g.get("a"));
            let mut next: Vec<Value> =
                ads.into_iter().filter(|a| !risen.iter().any(|q| same(q.get(0), a.get("i")))).collect();
            for q in &risen {
                let (x, z) = (at(q, 1), at(q, 2));
                next.push(json!({
                    "i": q[0], "k": g["w"], "h": g["m"], "m": g["m"], "x": q[1], "z": q[2], "mv": null, "atk": null,
                    "rose": g["at"], "yaw": num(facing_in(x, z)),
                }));
            }
            let mut l = lg(next);
            if f(g, "w") == host::BEARER as f64 {
                let is: Vec<Value> = risen.iter().map(|q| q[0].clone()).collect();
                l = with(&l, [("ward", json!({"n": risen.len(), "at": g["at"], "is": is}))]);
            }
            with(s, [("lg", l), heard])
        }
        "amv" => {
            let m = arr(g.get("m"));
            let next = ads
                .iter()
                .map(|a| {
                    let Some(t) = by_id(&m, a.get("i")) else { return a.clone() };
                    let mv = if at(t, 5) > 0.0 {
                        json!({"x": t[1], "z": t[2], "tx": t[3], "tz": t[4], "v": t[5], "at": t[6]})
                    } else {
                        Value::Null
                    };
                    let yaw = yaw_of(&mv, a["yaw"].clone());
                    with(a, [("x", t[1].clone()), ("z", t[2].clone()), ("mv", mv), ("yaw", yaw)])
                })
                .collect();
            with(s, [("lg", lg(next)), heard])
        }
        "aatk" => {
            let l = arr(g.get("a"));
            let next = ads
                .iter()
                .map(|a| match by_id(&l, a.get("i")) {
                    Some(t) => with(a, [("atk", json!({"at": t[1], "x": t[2], "z": t[3]}))]),
                    None => a.clone(),
                })
                .collect();
            with(s, [("lg", lg(next)), heard])
        }
        "ah" => {
            let l = arr(g.get("h"));
            let next = ads
                .iter()
                .map(|a| match by_id(&l, a.get("i")) {
                    Some(t) => with(a, [("h", t[1].clone())]),
                    None => a.clone(),
                })
                .collect();
            with(s, [("lg", lg(next)), heard])
        }
        "adie" => {
            let is = arr(g.get("is"));
            let (mut out, mut kept) = (Vec::new(), Vec::new());
            for a in ads {
                if !is.iter().any(|i| same(Some(i), a.get("i"))) {
                    kept.push(a);
                    continue;
                }
                let [x, z] = host_at(f(&a, "x"), f(&a, "z"), move_of(a.get("mv")).as_ref(), f(g, "at"));
                out.push(json!({
                    "i": a["i"], "k": a["k"], "x": num(x), "z": num(z), "w": g["w"],
                    "n": g.get("n").cloned().unwrap_or(Value::Null), "at": g["at"],
                }));
            }
            let mut gone = arr(h.get("gone"));
            gone.extend(out);
            let from = gone.len().saturating_sub(HOST_GONE_KEPT);
            let l = with(&h, [("ads", Value::Array(kept)), ("gone", Value::Array(gone[from..].to_vec()))]);
            let mut next = with(s, [("lg", l)]);
            if some(g.get("h")) {
                next = with(&next, [("hp", g["h"].clone()), ("max", g.get("m").cloned().unwrap_or(Value::Null))]);
            }
            with(&next, [heard])
        }
        _ => s.clone(),
    }
}

/// The Wrath's word stills his Flame: its blow and its walk dropped.
fn flame_still(s: &Value) -> Option<(&'static str, Value)> {
    let sd = s.get("sd").filter(|d| some(Some(d)))?;
    let fl = with(&sd["fl"], [("atk", Value::Null), ("move", Value::Null)]);
    Some(("sd", with(sd, [("fl", fl)])))
}
/// `sunderOfState`: the halves as a state says them, the Flame's kneel moment its stun's.
fn sunder_of_state(d: Option<&Value>) -> Value {
    let Some(d) = d.filter(|d| tr(Some(d))) else { return Value::Null };
    let fl = &d["fl"];
    let sa = d["kn"].get(half::FLAME).filter(|v| truthy(v)).cloned().unwrap_or(json!(0));
    json!({
        "two": f(d, "two") == 1.0, "m": d["m"], "h": d["h"], "kn": d["kn"], "lo": d["lo"], "rj": d["rj"],
        "fl": {
            "x": fl["x"], "z": fl["z"], "yaw": fl["yw"], "move": fl["mv"], "atk": fl["atk"], "sh": fl["sh"],
            "ct": fl["ct"], "su": fl["su"], "sa": sa,
        },
    })
}
/// An attack's word as the state keeps it.
fn atk_word(g: &Value) -> Value {
    let mut a =
        json!({"i": g["i"], "a": g["a"], "at": g["at"], "x": g["x"], "z": g["z"], "yw": g["yw"], "tg": g["tg"]});
    if tr(g.get("pk")) {
        a["pk"] = g["pk"].clone();
    }
    a
}
/// `crossLaid`: the crossings a bound's word lays, if it lays any.
fn cross(s: &Value, g: &Value) -> Option<(&'static str, Value)> {
    let tg0 = g.get("tg").and_then(|t| t.get(0)).filter(|p| tr(Some(p))).map(|p| [at(p, 0), at(p, 1)]);
    let xa = xa_of(s.get("xa"));
    let laid = with_pt(s.get("pt"), |pt| cross_laid(pt, &xa, f(g, "a"), f(g, "at"), f(g, "x"), f(g, "z"), tg0))?;
    Some(("xa", xa_value(&laid)))
}

/// `foldSunder`: one word of the Sundering folded in; none before a state that names the halves.
fn fold_sunder(s: &Value, g: &Value, now: f64) -> Value {
    let Some(sd) = s.get("sd").filter(|d| some(Some(d))) else { return s.clone() };
    let fl = &sd["fl"];
    let heard = ("heardAt", num(now));
    let b = f(g, "b");
    match g.get("k").and_then(Value::as_str).unwrap_or("") {
        "mv" => {
            let mv = json!({"x": g["x"], "z": g["z"], "tx": g["tx"], "tz": g["tz"], "v": g["v"], "at": g["at"]});
            let yaw = if f(g, "v") > 0.0 { yaw_of(&mv, Value::Null) } else { fl["yaw"].clone() };
            let fl = with(
                fl,
                [("atk", Value::Null), ("move", mv), ("x", g["x"].clone()), ("z", g["z"].clone()), ("yaw", yaw)],
            );
            with(s, [("sd", with(sd, [("fl", fl)])), heard])
        }
        "atk" => {
            let fl = with(
                fl,
                [
                    ("atk", atk_word(g)),
                    ("move", Value::Null),
                    ("x", g["x"].clone()),
                    ("z", g["z"].clone()),
                    ("yaw", g["yw"].clone()),
                ],
            );
            let next = with(s, [("sd", with(sd, [("fl", fl)])), heard]);
            with(&next, cross(s, g))
        }
        "ph" => with(s, [("sd", with(sd, [("fl", with(fl, [("sh", g["until"].clone())]))])), heard]),
        "sdh" => with(s, [("sd", with(sd, [("h", g["h"].clone()), ("m", g["m"].clone())])), heard]),
        "kn" => {
            let (mut kn, mut h, mut lo) = (arr(sd.get("kn")), arr(sd.get("h")), arr(sd.get("lo")));
            let i = b as usize;
            for (v, to) in [(&mut kn, g["at"].clone()), (&mut h, json!(0)), (&mut lo, json!(0))] {
                if v.len() <= i {
                    v.resize(i + 1, Value::Null);
                }
                v[i] = to;
            }
            let halves = [("kn", Value::Array(kn)), ("h", Value::Array(h)), ("lo", Value::Array(lo))];
            if i == half::FLAME {
                let p = boss_at(f(fl, "x"), f(fl, "z"), move_of(fl.get("move")).as_ref(), f(g, "at"));
                let [x, z] = xz(p);
                let fl = with(
                    fl,
                    [
                        ("atk", Value::Null),
                        ("move", Value::Null),
                        x,
                        z,
                        ("su", num(f(g, "at") + SUNDER_PAIR_MS)),
                        ("sa", g["at"].clone()),
                    ],
                );
                let sd = with(&with(sd, halves), [("fl", fl)]);
                return with(s, [("sd", sd), heard]);
            }
            let [x, z] = xz(place(s, f(g, "at")));
            with(
                s,
                [
                    ("sd", with(sd, halves)),
                    ("atk", Value::Null),
                    ("move", Value::Null),
                    x,
                    z,
                    ("stunUntil", num(f(g, "at") + SUNDER_PAIR_MS)),
                    ("stunAt", g["at"].clone()),
                    heard,
                ],
            )
        }
        "kr" => {
            let (mut kn, mut h) = (arr(sd.get("kn")), arr(sd.get("h")));
            let i = b as usize;
            for (v, to) in [(&mut kn, json!(0)), (&mut h, g["h"].clone())] {
                if v.len() <= i {
                    v.resize(i + 1, Value::Null);
                }
                v[i] = to;
            }
            let sd2 = with(sd, [("kn", Value::Array(kn)), ("h", Value::Array(h))]);
            if i == half::FLAME {
                with(s, [("sd", with(&sd2, [("fl", with(fl, [("su", json!(0))]))])), heard])
            } else {
                with(s, [("sd", sd2), ("stunUntil", json!(0)), heard])
            }
        }
        "rj" => {
            let sd = with(
                sd,
                [
                    ("rj", g["at"].clone()),
                    ("kn", json!([0, 0])),
                    ("h", json!([0, 0])),
                    ("lo", json!([0, 0])),
                    ("fl", with(fl, [("su", json!(0))])),
                ],
            );
            with(s, [("sd", sd), ("stunUntil", json!(0)), heard])
        }
        _ => s.clone(),
    }
}

/// `foldGate`: one word folded into the court's state (the court's bossPlace its `place`). `st` replaces everything
/// it names; the rest move their own fields; nothing but a whole state starts a fight.
pub fn fold_gate(s: &Value, g: &Value, now: f64) -> Value {
    if !truthy(g) {
        return s.clone();
    }
    let k = g.get("k").and_then(Value::as_str).unwrap_or("");
    let heard = ("heardAt", num(now));
    if k == "st" {
        let same_day = same(s.get("day"), g.get("d"));
        let or_null = |v: Option<&Value>| v.filter(|v| some(Some(v))).cloned().unwrap_or(Value::Null);
        let cx = match g.get("cx").filter(|c| tr(Some(c))) {
            Some(c) => {
                let kept = s.get("cx").filter(|x| same_day && some(Some(x)) && same(x.get("i"), c.get("i")));
                json!({
                    "i": c["i"], "m": c["m"],
                    "c": arr(c.get("c")).iter().map(|q| json!([q[0], q[1], q[2]])).collect::<Vec<_>>(),
                    "broke": kept.map_or(json!([]), |x| x["broke"].clone()),
                })
            }
            None => Value::Null,
        };
        let su = g.get("su").filter(|v| some(Some(v))).cloned().unwrap_or(json!(0));
        let stun_at = if same_day && same(s.get("stunUntil"), Some(&su)) {
            s["stunAt"].clone()
        } else if tr(g.get("su")) {
            num(now)
        } else {
            json!(0)
        };
        let cp = g
            .get("cp")
            .and_then(Value::as_array)
            .map(|c| c.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect::<Vec<_>>());
        let cp = captive_of_state(cp.as_deref()).map_or(
            Value::Null,
            |c| json!({"at": num(c.at), "n": num(c.n), "f": num(c.f), "w": num(c.w), "s": num(c.s)}),
        );
        let mut out = json!({
            "day": g["d"], "boss": g["b"], "phase": g["ph"], "hp": g["h"], "max": g["m"], "x": g["x"], "z": g["z"],
            "yaw": g["yw"], "move": g["mv"], "atk": g["atk"], "shieldUntil": g["sh"], "wrathAt": g["wr"],
            "fighters": g["n"], "fell": g["fell"], "wrath": g["wrath"], "heardAt": num(now), "md": or_null(g.get("md")),
            "vg": or_null(g.get("vg")),
            "vgw": if same_day { or_null(s.get("vgw")) } else { Value::Null },
            "fed": if same_day { or_null(s.get("fed")) } else { Value::Null },
            "xa": g.get("xa").filter(|v| some(Some(v))).cloned().unwrap_or(json!([])),
            "cx": cx, "stunUntil": su, "stunAt": stun_at,
            "rk": g.get("rk").filter(|v| some(Some(v))).cloned().unwrap_or(json!(0)),
            "lg": host_of_state(g.get("lg"), if same_day { s.get("lg") } else { None }),
            "openUntil": g.get("op").filter(|v| some(Some(v))).cloned().unwrap_or(json!(0)),
            "pt": or_null(g.get("pt")),
            "sd": sunder_of_state(g.get("sd")),
            "tithe": if same_day { or_null(s.get("tithe")) } else { Value::Null },
            "cp": cp,
        });
        if let Some(kn) = g.get("sd").and_then(|d| d.get("kn")).and_then(|kn| kn.get(half::BLADE)).filter(|v| truthy(v))
        {
            out["stunAt"] = kn.clone();
        }
        return out;
    }
    if s.get("day").is_none_or(Value::is_null) {
        return s.clone();
    }
    if f(g, "b") == half::FLAME as f64 || matches!(k, "sdh" | "kn" | "kr" | "rj") {
        return fold_sunder(s, g, now);
    }
    let cx = s.get("cx").filter(|c| some(Some(c)));
    match k {
        "mv" => {
            let mv = json!({"x": g["x"], "z": g["z"], "tx": g["tx"], "tz": g["tz"], "v": g["v"], "at": g["at"]});
            let yaw = if f(g, "v") > 0.0 { yaw_of(&mv, Value::Null) } else { s["yaw"].clone() };
            with(
                s,
                [
                    ("atk", Value::Null),
                    ("move", mv),
                    ("x", g["x"].clone()),
                    ("z", g["z"].clone()),
                    ("yaw", yaw),
                    heard,
                    ("cx", Value::Null),
                ],
            )
        }
        "atk" => {
            let kept_cx = cx.filter(|c| same(c.get("i"), g.get("i"))).cloned().unwrap_or(Value::Null);
            let mut next = with(
                s,
                [
                    ("atk", atk_word(g)),
                    ("move", Value::Null),
                    ("x", g["x"].clone()),
                    ("z", g["z"].clone()),
                    ("yaw", g["yw"].clone()),
                    heard,
                    ("cx", kept_cx),
                ],
            );
            if f(g, "a") == f64::from(attack("wrath").id) {
                next = with(&next, [("stunUntil", json!(0))]);
                next = with(&next, flame_still(s));
            }
            with(&next, cross(s, g))
        }
        "hp" => with(s, [("hp", g["h"].clone()), ("max", g["m"].clone()), heard]),
        "ph" => with(s, [("phase", g["n"].clone()), ("shieldUntil", g["until"].clone()), heard]),
        "wrath" => {
            let lg = s.get("lg").filter(|l| some(Some(l))).map_or(Value::Null, |l| with(l, [("ads", json!([]))]));
            let next = with(s, [("wrath", g["at"].clone()), ("atk", Value::Null), heard, ("lg", lg)]);
            with(&next, flame_still(s))
        }
        "fed" => with(
            s,
            [("hp", g["h"].clone()), ("max", g["m"].clone()), ("fed", json!({"ns": g["ns"], "at": g["at"]})), heard],
        ),
        "cx" => {
            let c: Vec<Value> = arr(g.get("c")).iter().map(|q| json!([q[0], q[1], g["m"]])).collect();
            with(s, [("cx", json!({"i": g["i"], "m": g["m"], "c": c, "broke": []})), heard])
        }
        "cxh" => match cx.filter(|c| same(c.get("i"), g.get("i"))) {
            Some(c) => {
                let hs = arr(g.get("h"));
                let next: Vec<Value> = arr(c.get("c"))
                    .iter()
                    .enumerate()
                    .map(|(k, q)| {
                        let h = hs
                            .get(k)
                            .filter(|h| h.as_f64().is_some_and(f64::is_finite))
                            .cloned()
                            .unwrap_or(q[2].clone());
                        json!([q[0], q[1], h])
                    })
                    .collect();
                with(s, [("cx", with(c, [("c", Value::Array(next))])), heard])
            }
            None => s.clone(),
        },
        "cxb" => {
            let n = f(g, "c");
            match cx.filter(|c| same(c.get("i"), g.get("i")) && n >= 0.0 && tr(c["c"].get(n as usize))) {
                Some(c) => {
                    let next: Vec<Value> = arr(c.get("c"))
                        .iter()
                        .enumerate()
                        .map(|(k, q)| if k as f64 == n { json!([q[0], q[1], 0]) } else { q.clone() })
                        .collect();
                    let mut broke = arr(c.get("broke"));
                    broke.push(json!({"c": g["c"], "n": g["n"], "at": g["at"]}));
                    with(s, [("cx", with(c, [("c", Value::Array(next)), ("broke", Value::Array(broke))])), heard])
                }
                None => s.clone(),
            }
        }
        "vgw" => {
            let mut xa = s.get("xa").cloned().unwrap_or(Value::Null);
            if let Some(x) = g.get("x") {
                let x = x.as_f64().unwrap_or(f64::NAN);
                let mut w = arr(s.get("xa"));
                while (w.len() as f64) < x {
                    w.push(Value::Null);
                }
                let i = x as usize;
                if !w.get(i).is_some_and(|v| v.as_f64().is_some_and(f64::is_finite)) {
                    if w.len() <= i {
                        w.resize(i + 1, Value::Null);
                    }
                    w[i] = g["at"].clone();
                }
                xa = Value::Array(w);
            }
            let e = f(g, "e");
            let cleared = e == 1.0 || e == 3.0;
            let vg = json!([
                num(f(g, "s") + if cleared { 1.0 } else { 0.0 }),
                if cleared { json!(0) } else { g["w"].clone() }
            ]);
            with(
                s,
                [("vg", vg), ("xa", xa), ("vgw", json!({"e": g["e"], "s": g["s"], "w": g["w"], "at": g["at"]})), heard],
            )
        }
        "tithe" => {
            let mut t = json!({"c": g["c"], "at": g["at"]});
            if g.get("r").is_some_and(Value::is_string) {
                t["r"] = g["r"].clone();
            }
            with(s, [("tithe", t), heard])
        }
        "cpf" => match s.get("cp").filter(|c| tr(Some(c))) {
            Some(c) => {
                let fv = if tr(c.get("f")) { c["f"].clone() } else { g["at"].clone() };
                with(s, [("cp", with(c, [("f", fv)])), heard])
            }
            None => s.clone(),
        },
        "cpw" => match s.get("cp").filter(|c| tr(Some(c))) {
            Some(c) => with(s, [("cp", with(c, [("w", g["i"].clone())])), heard]),
            None => s.clone(),
        },
        "stun" => {
            let cx = cx.map_or(Value::Null, |c| {
                let zeroed: Vec<Value> = arr(c.get("c")).iter().map(|q| json!([q[0], q[1], 0])).collect();
                with(c, [("c", Value::Array(zeroed))])
            });
            with(
                s,
                [
                    ("stunUntil", g["until"].clone()),
                    ("stunAt", g["at"].clone()),
                    ("atk", Value::Null),
                    ("move", Value::Null),
                    ("cx", cx),
                    heard,
                ],
            )
        }
        "ad" | "amv" | "aatk" | "ah" | "adie" => fold_host(s, g, now),
        "fell" => {
            if g.get("d").is_some() && !same(g.get("d"), s.get("day")) {
                return s.clone();
            }
            if let Some(fell) = s.get("fell").filter(|v| tr(Some(v))) {
                return if tr(g.get("dm")) && !tr(fell.get("dm")) {
                    with(s, [("fell", with(fell, [("dm", g["dm"].clone())])), heard])
                } else {
                    with(s, [heard])
                };
            }
            let [x, z] = xz(place(s, f(g, "at")));
            let mut fell = json!({"at": g["at"], "top": g["top"], "n": g["n"]});
            if tr(g.get("dm")) {
                fell["dm"] = g["dm"].clone();
            }
            let lg = s.get("lg").filter(|l| some(Some(l))).map_or(Value::Null, |l| with(l, [("ads", json!([]))]));
            with(
                s,
                [
                    ("fell", fell),
                    x,
                    z,
                    ("hp", json!(0)),
                    ("atk", Value::Null),
                    ("move", Value::Null),
                    heard,
                    ("lg", lg),
                ],
            )
        }
        _ => s.clone(),
    }
}

// ── the floor (src/scenes/gate/gateCourt.js, src/scenes/gate/gateHost.js, src/scenes/gate/gateFlame.js, src/scenes/gate/gateCaptive.js) ──

/// One court of the night's plan: its floor index, its centre and radius (the court's frame), and whether it is floor
/// now (a walkway laid whole reaches it).
#[derive(Clone, Debug, PartialEq)]
pub struct CourtRow {
    pub k: usize,
    pub centre: [f64; 2],
    pub r: f64,
    pub live: bool,
}
/// The Gate's floor at a moment: the court frame's origin in the arena (COURT_CENTRE), the night's courts, and the
/// telegraph shapes on it in the pass's order.
#[derive(Clone, Debug, PartialEq)]
pub struct GateFloorRow {
    pub centre: [f64; 3],
    pub courts: Vec<CourtRow>,
    pub shapes: Vec<TelegraphShape>,
}

/// What the boss's look reads of the state.
fn view_of(s: &Value) -> BossView {
    let day = s.get("day").and_then(Value::as_f64);
    let fell = s.get("fell").filter(|v| some(Some(v))).map(|v| f(v, "at"));
    BossView {
        day,
        fell,
        x: f(s, "x"),
        z: f(s, "z"),
        yaw: f(s, "yaw"),
        mv: move_of(s.get("move")),
        atk: atk_of(s.get("atk")),
        phase: f(s, "phase"),
        shield_until: f(s, "shieldUntil"),
        stun_until: Some(f(s, "stunUntil")),
        stun_at: Some(f(s, "stunAt")),
        open_until: Some(f(s, "openUntil")),
        hp: f(s, "hp"),
        max: f(s, "max"),
    }
}
/// The Flame's view of the state (src/scenes/gate/gateFlame.js flameOf), while he is sundered.
fn flame_view(s: &Value, view: &BossView) -> Option<BossView> {
    let sd = s.get("sd").filter(|d| some(Some(d)))?;
    let fl = &sd["fl"];
    let pair = |k: &str| [at(&sd[k], 0), at(&sd[k], 1)];
    let cs = CourtState {
        boss: view.clone(),
        sd: Some(Sunder {
            fl: FlameBody {
                x: f(fl, "x"),
                z: f(fl, "z"),
                yaw: f(fl, "yaw"),
                mv: move_of(fl.get("move")),
                atk: atk_of(fl.get("atk")),
                sh: f(fl, "sh"),
                su: Some(f(fl, "su")),
                sa: Some(f(fl, "sa")),
            },
            h: pair("h"),
            m: f(sd, "m"),
            kn: pair("kn"),
            rj: f(sd, "rj"),
        }),
        wrath: None,
        md: None,
    };
    flame_of(&cs)
}
/// A mark as the court refills its own: made at the origin, then moved where the body stands.
fn mark_at_place(at: [f64; 2], yaw: f64, color: [f64; 3], body: f64) -> TelegraphShape {
    let mut m = mark_shape([0.0, 0.0], 0.0, color, body);
    m.origin = at;
    m.yaw = yaw;
    m.court = nearest_court(at[0], at[1]) as i32;
    m
}
/// TELEGRAPH_STYLE[el], his weight's for none.
fn style_of(el: &str) -> u8 {
    match el {
        "fire" => style::FIRE,
        "frost" => style::FROST,
        "shock" => style::SHOCK,
        "poison" => style::POISON,
        "dagon" => style::DAGON,
        _ => style::WEIGHT,
    }
}
/// src/world/gate/gateBoss.js hostPulseColor: his aspect's Nova, the Burning's own fire.
fn host_pulse_color(p: &Profile) -> [f64; 3] {
    match p.aspect.id {
        "rime" | "storm" | "venom" => attack_color(attack("nova"), p).unwrap_or(HOST_PULSE_FIRE),
        _ => HOST_PULSE_FIRE,
    }
}
fn plain(kind: u8, origin: [f64; 2], end: [f64; 2]) -> TelegraphShape {
    TelegraphShape {
        kind,
        origin,
        yaw: 0.0,
        r: 0.0,
        half_arc: 0.0,
        body: 0.0,
        end,
        half_w: 0.0,
        r0: 0.0,
        r1: 0.0,
        points: Vec::new(),
        n: 0.0,
        t: 1.0,
        flash: 0.0,
        alpha: 1.0,
        color: HOST_BITE_COLOR,
        edge: TELEGRAPH_EDGE,
        run_s: 0.0,
        pool: pool::BLOW,
        court: 0,
        style: style::WEIGHT,
        since: 0.0,
        span: 1.0,
        after: -1.0,
    }
}

/// src/scenes/gate/gateHost.js hostShapes (no `mine`): each blow of his host in flight its disc, the Ward-Bearers' tethers while his
/// ward holds, each walking Sapper's path to him; at most HOST_SHAPES_MAX.
fn host_shapes(s: &Value, view: &BossView, now: f64, p: &Profile, out: &mut Vec<TelegraphShape>) {
    let ads = arr(s.get("lg").and_then(|l| l.get("ads")));
    if ads.is_empty() || view.fell.is_some() || some(s.get("wrath")) {
        return;
    }
    let from = out.len();
    let full = |out: &Vec<TelegraphShape>| out.len() - from >= HOST_SHAPES_MAX;
    let [bx, bz] = boss_place(view, now);
    for a in ads.iter().filter(|a| some(a.get("atk")) && host_blow(f(a, "k")).is_some()) {
        if full(out) {
            break;
        }
        let k = f(a, "k");
        let b = host_blow(k).expect("filtered above");
        let w = &a["atk"];
        let atk = HostAtk { at: f(w, "at"), x: f(w, "x"), z: f(w, "z") };
        let span = js_max(b.active, 1.0);
        let Some(tel) = host_telegraph_at(Some(&atk), k, now).filter(|t| !(t.since >= span + TELEGRAPH_FLASH_MS))
        else {
            continue;
        };
        let start = atk.at - b.windup;
        let fade_out = if tel.since > span { 1.0 - (tel.since - span) / TELEGRAPH_FLASH_MS } else { 1.0 };
        let el = host_blow_under(k, p).and_then(|b| b.el);
        let landed = tel.since >= 0.0;
        out.push(TelegraphShape {
            kind: kind::DISC,
            r: b.r,
            t: tel.t,
            flash: if landed { 1.0 } else { 0.0 },
            alpha: js_max(0.0, fade_out),
            color: if el.is_some() { host_pulse_color(p) } else { HOST_BITE_COLOR },
            court: nearest_court(atk.x, atk.z) as i32,
            style: el.map_or(style::WEIGHT, style_of),
            since: js_max(0.0, (now - start) / 1000.0),
            span: b.windup / 1000.0,
            after: if landed { tel.since / 1000.0 } else { -1.0 },
            ..plain(kind::DISC, [atk.x, atk.z], [atk.x, atk.z])
        });
    }
    let seethe = (now % HOST_LANE_CLOCK_MS) / 1000.0;
    let lane = |a: &Value, color: [f64; 3], alpha: f64| {
        let at = host_at(f(a, "x"), f(a, "z"), move_of(a.get("mv")).as_ref(), now);
        TelegraphShape {
            half_w: HOST_PATH_HALF_W,
            alpha,
            color,
            court: nearest_court(at[0], at[1]) as i32,
            since: seethe,
            pool: pool::PATH,
            ..plain(kind::LANE, at, [bx, bz])
        }
    };
    if now < view.shield_until {
        for a in &ads {
            if full(out) {
                break;
            }
            if f(a, "k") == host::BEARER as f64 {
                out.push(lane(a, WARD_COLOR, HOST_TETHER_ALPHA));
            }
        }
    }
    for a in &ads {
        if full(out) {
            break;
        }
        if f(a, "k") == host::SAPPER as f64 && tr(a.get("mv")) {
            out.push(lane(a, ember_color(Some(p.aspect.id)), HOST_PATH_ALPHA));
        }
    }
}

/// The court's floor at `now` from state `s`: his mark and his blow, his host's, his Flame's, the Captive's chains,
/// and the night's courts. None before a whole state. `mark_at(k)` where this screen sees marked fighter `k`.
pub fn floor_of(s: &Value, now: f64, mark_at: &dyn Fn(usize) -> Option<[f64; 2]>) -> Option<GateFloorRow> {
    if s.get("day").is_none_or(Value::is_null) {
        return None;
    }
    let view = view_of(s);
    let md = md_of(s);
    let sundered = some(s.get("sd"));
    let p = profile_of(md.as_deref(), None, sundered);
    let wrath = some(s.get("wrath"));
    let cp = captive_of(s);
    let mut shapes = Vec::new();
    // src/scenes/gate/gateCourt.js frame: his blow (the warded Reckoning in the ward's gold), and his mark under him
    let shape = if view.fell.is_some() {
        None
    } else {
        telegraph_shape(view.atk.as_ref(), view.phase, now, &p, mark_at).map(|mut sh| {
            if ward_takes(cp.as_ref(), view.atk.as_ref()) {
                sh.color = WARD_COLOR;
                sh.edge = TELEGRAPH_EDGE_SAFE;
                sh.style = style::WEIGHT;
            }
            sh
        })
    };
    if !(view.fell.is_some() || wrath || boss_act(&view, now, f64::NEG_INFINITY).act == Act::Gone) {
        let ember = mark_color_of(ember_color(Some(p.aspect.id)));
        let color = if now < view.shield_until { WARD_COLOR } else { ember };
        shapes.push(mark_at_place(boss_place(&view, now), view.yaw, color, p.boss_r));
    }
    shapes.extend(shape);
    if some(s.get("lg")) {
        host_shapes(s, &view, now, &p, &mut shapes);
    }
    // src/scenes/gate/gateFlame.js frame: the Flame's mark, then its blow
    if let Some(fv) = flame_view(s, &view).filter(|_| view.fell.is_none() && !wrath) {
        let pf = profile_of(md.as_deref(), Some(half::FLAME as f64), true);
        let color = if now < fv.shield_until { WARD_COLOR } else { ember_color(Some(pf.aspect.id)) };
        shapes.push(mark_at_place(boss_place(&fv, now), fv.yaw, color, pf.boss_r));
        shapes.extend(telegraph_shape(fv.atk.as_ref(), fv.phase, now, &pf, mark_at));
    }
    // src/scenes/gate/gateCaptive.js frame: his chains to each gaoler standing, while he is on the floor and chained
    let cv = CourtView { cp: cp.as_ref(), atk: view.atk.as_ref(), ended: view.fell.is_some() || wrath };
    if cp.is_some() && captive_shown(&cv, now) {
        let gaolers: Vec<[f64; 2]> = arr(s.get("lg").and_then(|l| l.get("ads")))
            .iter()
            .filter(|a| f(a, "k") == host::GAOLER as f64)
            .map(|a| [f(a, "x"), f(a, "z")])
            .collect();
        for c in captive_chains(&cv, now, &gaolers, 4) {
            shapes.push(TelegraphShape {
                half_w: CAPTIVE_CHAIN_HALF_W,
                alpha: CAPTIVE_CHAIN_ALPHA,
                color: CHAIN_COLOR,
                edge: CHAIN_COLOR,
                court: floor::PEN as i32,
                since: c.since,
                pool: pool::PATH,
                ..plain(kind::LANE, c.origin, CAPTIVE_AT)
            });
        }
    }
    let xa = xa_of(s.get("xa"));
    let plan = with_pt(s.get("pt"), night_plan);
    let live = live_floors(&plan, &xa, now);
    let courts =
        plan.floors.iter().map(|&k| CourtRow { k, centre: COURTS[k], r: COURT_R, live: live.contains(&k) }).collect();
    Some(GateFloorRow { centre: COURT_CENTRE, courts, shapes })
}

/// The page's gate state, fed the relay's gate words as `src/scenes/world.js` feeds its gate link.
#[derive(Clone, Debug)]
pub struct GateBook {
    state: Value,
    // pkg-winrows-timers
    /// The hub's word of each day's kill (gateLink.js `falls`: day -> `{at, top, n}`), kept past the court.
    falls: std::collections::BTreeMap<i64, Value>,
    /// The kills heard since the last [`GateBook::take_falls`] (gateLink.js `onFell`'s), oldest first.
    fell_new: Vec<(i64, Value)>,
}
impl Default for GateBook {
    fn default() -> Self {
        GateBook { state: gate_state_empty(), falls: Default::default(), fell_new: Vec::new() }
    }
}
impl GateBook {
    /// A relay event: `onGate` (`args` the word and its room) folds into the state; any other is not this book's.
    pub fn heard(&mut self, on: &str, args: &[Value], now: f64) -> bool {
        if on != "onGate" {
            return false;
        }
        let g = args.first().unwrap_or(&Value::Null);
        if !truthy(g) {
            return true;
        }
        match g.get("k").and_then(Value::as_str).unwrap_or("") {
            "bd" | "no" | "rcpt" | "cf" => {}
            "go" => self.state = gate_state_empty(),
            // pkg-winrows-timers: gateLink.js onWord's night fall, kept by its day and said once
            "fell" if g.get("d").is_some() => self.fell_by_day(g),
            _ => self.state = fold_gate(&self.state, g, now),
        }
        true
    }
    // pkg-winrows-timers
    /// gateLink.js onWord `fell` with `d`: the night's fall, kept once for a whole-number day.
    fn fell_by_day(&mut self, g: &Value) {
        let d = g.get("d").and_then(Value::as_f64).unwrap_or(f64::NAN);
        if d.fract() != 0.0 || !d.is_finite() || d.abs() > 9_007_199_254_740_991.0 {
            return;
        }
        let day = d as i64;
        if self.falls.contains_key(&day) {
            return;
        }
        let f = serde_json::json!({ "at": g["at"], "top": g["top"], "n": g["n"] });
        self.falls.insert(day, f.clone());
        self.fell_new.push((day, f));
    }
    /// gateLink.js `fellAt(day)`: the relay's word of a day's kill, its moment.
    pub fn fell_at(&self, day: f64) -> Option<f64> {
        self.falls.get(&(day as i64)).filter(|_| day.fract() == 0.0).and_then(|f| f.get("at")).and_then(Value::as_f64)
    }
    /// Every kill heard, its day and its moment (gateLink.js `falls`), for the readers of `fellAt` on another day.
    pub fn falls(&self) -> impl Iterator<Item = (i64, f64)> + '_ {
        self.falls.iter().filter_map(|(d, f)| Some((*d, f.get("at")?.as_f64()?)))
    }
    /// The falls heard since the last take (`onFell`'s day and `{at, top, n}`), taken.
    pub fn take_falls(&mut self) -> Vec<(i64, Value)> {
        std::mem::take(&mut self.fell_new)
    }
    /// The court's state now (src/net/gate/gateLink.js GateState, as JSON).
    pub fn state(&self) -> &Value {
        &self.state
    }
    /// The floor at `now` (the relay's clock): see [`floor_of`].
    pub fn floor(&self, now: f64, mark_at: &dyn Fn(usize) -> Option<[f64; 2]>) -> Option<GateFloorRow> {
        floor_of(&self.state, now, mark_at)
    }
    /// Out of the court: its state forgotten.
    pub fn leave(&mut self) {
        self.state = gate_state_empty();
    }
}

/// The dungeon hosts' relay words, parsed and held for them to read: an Elite Breach's stage (src/net/eliteGates/egLink.js
/// foldEg, as far as src/scenes/eliteGates/egClient.js `gateOpen` reads it), the Abyss hub's record of the Super
/// dungeon (`onSd`'s `ev`/`ln`, src/net/wire.js validSdOut) and the delve room's words (`onDelve`, validDelveOut) queued
/// for the encounter host (src/net/delve/delveLink.js `attachDelveHearer`). The hosts are wired elsewhere; this only
/// reads the relay.
#[derive(Clone, Debug, Default)]
pub struct DungeonFeed {
    /// The breach's call (`b`) the stage belongs to.
    eg_b: Value,
    /// The company's hall and its stage (egLink.js stageOf `h`, `sg`).
    eg_h: f64,
    eg_sg: String,
    /// The hub's last record of the Abyss (the word as the wire passed it).
    pub abyss: Option<Value>,
    /// The delve room's words, oldest first, with their room; drained by the encounter host.
    pub delve: Vec<(Value, String)>,
}

impl DungeonFeed {
    /// A relay event: answers whether it was this feed's.
    pub fn heard(&mut self, on: &str, args: &[Value]) -> bool {
        let w = args.first().unwrap_or(&Value::Null);
        let room = args.get(1).and_then(Value::as_str).unwrap_or("").to_owned();
        match on {
            "onEg" => self.fold_eg(w),
            "onSd" => {
                if matches!(w.get("k").and_then(Value::as_str), Some("ev" | "ln")) {
                    self.abyss = Some(w.clone());
                }
            }
            "onDelve" if truthy(w) => self.delve.push((w.clone(), room)),
            "onDelve" => {}
            _ => return false,
        }
        true
    }

    // shortcut: only the stage foldEg keeps is read (`call`, `st`, `sg`, `end`); a call kept while a run is live
    // (egLiveHeld) resets it here; read the whole state once a host draws the breach from this feed.
    fn fold_eg(&mut self, w: &Value) {
        let stage = |f: &mut Self| {
            f.eg_h = crate::js::number(w.get("h"));
            f.eg_sg = w.get("sg").and_then(Value::as_str).unwrap_or("").to_owned();
        };
        match w.get("k").and_then(Value::as_str).unwrap_or("") {
            "call" if *w.get("b").unwrap_or(&Value::Null) != self.eg_b => {
                self.eg_b = w.get("b").cloned().unwrap_or(Value::Null);
                (self.eg_h, self.eg_sg) = (0.0, "wait".into());
            }
            "st" => {
                self.eg_b = w.get("b").cloned().unwrap_or(Value::Null);
                stage(self);
            }
            "sg" => stage(self),
            "end" => self.eg_sg = "end".into(),
            _ => {}
        }
    }

    /// egClient.js `gateOpen` (the host's `egGateOpen`): whether a Rampart's portcullis in hall `h` stands open.
    pub fn eg_gate_open(&self, h: f64) -> bool {
        self.eg_h > h || (self.eg_h == h && matches!(self.eg_sg.as_str(), "closing" | "rest" | "end"))
    }

    /// Out of the dungeon: the words forgotten.
    pub fn leave(&mut self) {
        *self = DungeonFeed::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(day: i64) -> Value {
        json!({"k": "st", "d": day, "b": "warden", "ph": 1, "h": 100, "m": 100, "x": 0, "z": 0, "yw": 0, "mv": null,
            "atk": null, "sh": 0, "wr": 9, "n": 1, "fell": null, "wrath": null, "md": null, "ct": 0, "xa": [], "cx": null,
            "su": 0, "rk": 0, "op": 0})
    }

    #[test]
    fn nothing_but_a_whole_state_starts_a_fight() {
        let mut b = GateBook::default();
        assert!(b.heard("onGate", &[json!({"k": "hp", "h": 5, "m": 9})], 1.0));
        assert_eq!(b.state(), &gate_state_empty());
        assert!(b.floor(1.0, &|_| None).is_none());
        assert!(!b.heard("onStar", &[st(1)], 1.0));
        b.heard("onGate", &[st(1), json!("room")], 2.0);
        assert_eq!(b.state()["day"], json!(1));
        let fl = b.floor(2.0, &|_| None).expect("a fight");
        assert_eq!(fl.centre, COURT_CENTRE);
        assert_eq!(fl.shapes.len(), 1, "his mark alone");
        assert_eq!(fl.shapes[0].kind, kind::MARK);
        assert_eq!(fl.courts.iter().filter(|c| c.live).map(|c| c.k).collect::<Vec<_>>(), vec![floor::FIRST]);
    }

    #[test]
    fn the_court_the_book_seats_me_in_forgets_this_fight() {
        let mut b = GateBook::default();
        b.heard("onGate", &[st(1)], 2.0);
        b.heard("onGate", &[json!({"k": "go", "d": 1, "c": 2})], 3.0);
        assert_eq!(b.state(), &gate_state_empty());
    }

    #[test]
    fn a_kill_freezes_him_where_he_fell_and_clears_the_floor() {
        let mut b = GateBook::default();
        b.heard("onGate", &[st(1)], 1000.0);
        b.heard("onGate", &[json!({"k": "mv", "x": 0, "z": 0, "tx": 10, "tz": 0, "v": 2, "at": 1000})], 1000.0);
        b.heard("onGate", &[json!({"k": "fell", "at": 3000, "top": [], "n": 1})], 3000.0);
        assert_eq!((b.state()["x"].as_f64(), b.state()["move"].is_null()), (Some(4.0), true));
        assert!(b.floor(3000.0, &|_| None).expect("a fight").shapes.is_empty());
    }

    #[test]
    fn the_dungeon_feed_reads_the_breach_the_abyss_and_the_delve() {
        let mut f = DungeonFeed::default();
        assert!(f.heard("onEg", &[json!({"k": "st", "b": 1, "h": 2, "sg": "fight"})]));
        assert!(f.eg_gate_open(1.0) && !f.eg_gate_open(2.0));
        f.heard("onEg", &[json!({"k": "sg", "h": 2, "sg": "rest"})]);
        assert!(f.eg_gate_open(2.0));
        f.heard("onEg", &[json!({"k": "call", "b": 3})]);
        assert!(!f.eg_gate_open(1.0), "a new breach starts at its first hall");
        f.heard("onSd", &[json!({"k": "pz"})]);
        assert!(f.abyss.is_none());
        f.heard("onSd", &[json!({"k": "ev", "s": 5})]);
        assert_eq!(f.abyss, Some(json!({"k": "ev", "s": 5})));
        f.heard("onDelve", &[json!({"k": "pl?"}), json!("r")]);
        assert_eq!(f.delve, vec![(json!({"k": "pl?"}), "r".to_string())]);
        assert!(!f.heard("onGate", &[]));
    }
}
