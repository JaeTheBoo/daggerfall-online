//! The delve folds (`src/net/delve/delveLaw.js` `foldDelveWord`, `foldDelveHit`, `foldDelveAct`) and the machine
//! they step first (`stepDelve`), on the ledger dfo-events' `new_delve_ledger` makes.
//!
//! The ledger is JSON in the JS's shape; a moment the JS holds as `-Infinity` (`nearAt`, `inAt`, an account's `inAt`,
//! `plAt`, `bqAt`) is `null` here, and every reader takes `null` for `-Infinity`. Each fold answers the events, in
//! order; it moves only the ledger it is handed.

use dfo_events::delve::law::{
    brazier_spots, braziers_for, delve_party, gather_ms, hold_captain_traits, hold_wave_size, is_wave_kind,
    litany_show_ms, plate_at, seal_count, seal_hp, seal_spots, seal_window_ms, site_heart, spring_hp, spring_spots,
    weigh_plates, weight_spots, DelveSite, Spot, DELVE_EARN_MS, DELVE_LEAVE_MS, DELVE_LET_GO_MS, DELVE_ORPHAN_MS,
    DELVE_PARTY_MAX, DELVE_PRESENT_MS, DELVE_PRESS_M, DELVE_REACH_M, FLAME_LIES_MS, FLAME_LIFE_MS, HOLD_BREATH_MS,
    HOLD_CAPTAIN_MAX_MS, HOLD_CAPTAIN_MIN_MS, HOLD_WAVES, HOLD_WAVE_MAX_MS, LITANY_WAKE, SEAL_R, SEAL_SINK_MS,
    SPRING_MAX_MS, SPRING_R, VIGIL_BLOW_LIGHT, VIGIL_BREATH_LIGHT, VIGIL_LIGHT, VIGIL_REST_MS, WEIGHTS, WEIGH_FRESH_MS,
    WEIGH_HOLD_MS,
};
use dfo_events::gate::brain::{
    dps_ref, BLOW_BODIES_MAX, BLOW_GROUP_MS, BUCKET_DEPTH_X, BUCKET_RATE_X, GATE_HIT_HZ_MAX, HIT_CAP_X, MELEE_REACH,
    POSE_SLACK,
};
use dfo_events::js::num_str;
use dfo_events::ketch::brain::kt_least_ms;
use dfo_events::starfall::law::{star_clear_floor_ms, STAR_BLOWS_BURST, STAR_BLOWS_HZ};
use serde_json::{json, Map, Value};

use super::gate_link::{arr, jn};
use crate::shared::js::{gt, strict_eq, to_int32, to_number};
use crate::shared::jsmath::hypot2;
use crate::shared::round;

/// The phases (`DP`).
const IDLE: f64 = 0.0;
const GATHER: f64 = 1.0;
const WAVE: f64 = 2.0;
const BREATH: f64 = 3.0;
const CAPTAIN: f64 = 4.0;
const SHOW: f64 = 5.0;
const WORK: f64 = 6.0;
const WON: f64 = 7.0;
const SPRING: f64 = 8.0;
const SUNK: f64 = 9.0;
/// The flame's places (`FLAME`) and the weights' (`WEIGHT`).
const F_HEART: f64 = 0.0;
const F_CARRIED: f64 = 1.0;
const F_LYING: f64 = 2.0;
const W_HOME: f64 = 0.0;
const W_CARRIED: f64 = 1.0;
const W_PLATE: f64 = 2.0;
const W_FLOOR: f64 = 3.0;
/// The events that end an attempt (`DELVE_ENDS`).
const ENDS: [&str; 2] = ["failed", "let"];
/// A melee blow (`HIT_KINDS.Melee`).
const MELEE: f64 = 0.0;

/// What a fold is told besides the word: whether the speaker is of the owning party, whether its pose stands in the
/// site's ward, the plate it stands on (`None` the JS's `undefined`), its pose, and the moment.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DelveCtx {
    pub party: bool,
    pub in_ward: bool,
    pub plate: Option<f64>,
    pub pose: Option<Vec<f64>>,
    pub now_ms: f64,
}

/// A number field; `null` and a missing field read as `-Infinity` (the moments JSON cannot hold).
fn n(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(f64::NEG_INFINITY)
}
fn set(v: &mut Value, k: &str, x: f64) {
    if let Some(m) = v.as_object_mut() {
        m.insert(k.into(), jn(x));
    }
}
fn set_v(v: &mut Value, k: &str, x: Value) {
    if let Some(m) = v.as_object_mut() {
        m.insert(k.into(), x);
    }
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn ev_k(k: &str) -> Value {
    json!({ "k": k })
}
fn nums(v: Option<&Value>) -> Vec<f64> {
    arr(v).iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
}
fn cm(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}

/// The accounts' ids (`Object.keys(led.a)`).
fn accts(led: &Value) -> Vec<String> {
    led.get("a").and_then(Value::as_object).map(|m| m.keys().cloned().collect()).unwrap_or_default()
}
fn acct<'a>(led: &'a Value, a: &str) -> Option<&'a Value> {
    led.get("a").and_then(|m| m.get(a))
}
fn acct_mut<'a>(led: &'a mut Value, a: &str) -> Option<&'a mut Value> {
    led.get_mut("a").and_then(|m| m.get_mut(a))
}
/// `delveInWard`: the accounts heard from inside the ward within DELVE_PRESENT_MS, sorted.
pub fn delve_in_ward(led: &Value, now: f64) -> Vec<String> {
    let mut v: Vec<String> = accts(led)
        .into_iter()
        .filter(|a| acct(led, a).is_some_and(|r| now - n(r, "inAt") <= DELVE_PRESENT_MS))
        .collect();
    v.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    v
}
fn levels_in_ward(led: &Value, now: f64) -> Vec<f64> {
    delve_in_ward(led, now).iter().map(|a| acct(led, a).map_or(f64::NAN, |r| n(r, "lv"))).collect()
}
/// `delveFoeOwner`: the member standing a wave's foes, while heard, or "".
pub fn delve_foe_owner(led: &Value, now: f64) -> String {
    let fo = s(led, "fo");
    if !fo.is_empty() && now - n(led, "foAt") <= DELVE_ORPHAN_MS {
        fo.to_string()
    } else {
        String::new()
    }
}

fn clock_to(led: &mut Value, now: f64) -> f64 {
    let from = n(led, "stepAt");
    let to = now.min(n(led, "nearAt") + DELVE_PRESENT_MS);
    set(led, "stepAt", from.max(now));
    if to > from {
        let ec = n(led, "ec") + (to - from);
        set(led, "ec", ec);
    }
    to
}
fn wall_at(led: &Value, at: f64, end: f64) -> f64 {
    end - (n(led, "ec") - at)
}
fn wave_starts(led: &mut Value, at: f64, end: f64, ev: &mut Vec<Value>) {
    let w = n(led, "w") + 1.0;
    set(led, "w", w);
    set(led, "p", WAVE);
    set(led, "ws", at);
    set(led, "kn", 0.0);
    let party = delve_party(delve_in_ward(led, wall_at(led, at, end)).len() as f64);
    set(led, "n", party);
    let wz = hold_wave_size(w, party);
    set(led, "wz", wz);
    ev.push(json!({ "k": "wave", "w": jn(w), "wz": jn(wz) }));
}
fn breath_starts(led: &mut Value, at: f64, ev: &mut Vec<Value>, now: f64) {
    if s(led, "kind") == "vigil" && n(led, "w") >= HOLD_WAVES {
        win(led, now, ev);
        return;
    }
    set(led, "p", BREATH);
    set(led, "bs", at);
    set(led, "kn", 0.0);
    ev.push(json!({ "k": "breath", "w": led.get("w").cloned().unwrap_or(Value::Null) }));
    if s(led, "kind") == "vigil" {
        let lt = VIGIL_LIGHT.min(n(led, "lt") + VIGIL_BREATH_LIGHT);
        set(led, "lt", lt);
    }
}
fn captain_stands(led: &mut Value, at: f64, ev: &mut Vec<Value>) {
    set(led, "p", CAPTAIN);
    set(led, "cs", at);
    set(led, "kn", 0.0);
    ev.push(json!({ "k": "captain", "traits": jn(hold_captain_traits(s(led, "tier"))) }));
}
fn springs_stand(led: &mut Value, at: f64, end: f64, ev: &mut Vec<Value>) {
    set(led, "p", SPRING);
    set(led, "ss", at);
    let hx = spring_hp(&levels_in_ward(led, wall_at(led, at, end)));
    set(led, "hx", hx);
    let k = n(led, "k").max(0.0) as usize;
    set_v(led, "hp", Value::Array(vec![jn(hx); k]));
    ev.push(json!({ "k": "spring", "n": led.get("k").cloned().unwrap_or(Value::Null), "h": jn(hx) }));
}
fn puzzle_stands(led: &mut Value, at: f64, end: f64, ev: &mut Vec<Value>) {
    let party = delve_in_ward(led, wall_at(led, at, end)).len() as f64;
    set(led, "p", WORK);
    set(led, "ws", at);
    if s(led, "kind") == "brazier" {
        let k = braziers_for(party);
        set(led, "k", k);
        set(led, "lb", 0.0);
        set(led, "fl", F_HEART);
        set_v(led, "fc", json!(""));
        ev.push(json!({ "k": "work", "n": jn(k) }));
        return;
    }
    let k = seal_count(party);
    set(led, "k", k);
    let hx = seal_hp(&levels_in_ward(led, wall_at(led, at, end)), k);
    set(led, "hx", hx);
    set_v(led, "hp", Value::Array(vec![jn(hx); k.max(0.0) as usize]));
    let sw = seal_window_ms(k);
    set(led, "sw", sw);
    ev.push(json!({ "k": "seals", "n": jn(k), "h": jn(hx), "wl": jn(sw) }));
}
fn gather_ends(led: &mut Value, at: f64, end: f64, ev: &mut Vec<Value>) {
    match s(led, "kind") {
        "wellsprings" => springs_stand(led, at, end, ev),
        "brazier" | "seals" => puzzle_stands(led, at, end, ev),
        _ => wave_starts(led, at, end, ev),
    }
}
fn home_weight() -> Value {
    json!({ "s": W_HOME, "by": "", "p": -1, "x": 0, "y": 0, "z": 0, "ta": 0, "tp": [0, 0] })
}
fn reset(led: &mut Value, why: &str, ev: &mut Vec<Value>, outlasted: bool, more: Option<Value>) {
    for k in ["p", "ec", "w", "wz", "sw", "kn", "gs", "ws", "bs", "cs", "foAt", "next", "sh"] {
        set(led, k, 0.0);
    }
    set_v(led, "fo", json!(""));
    for k in ["ss", "hx", "hb", "lb", "su"] {
        set(led, k, 0.0);
    }
    set_v(led, "hp", json!([]));
    set(led, "lt", VIGIL_LIGHT);
    set(led, "fl", F_HEART);
    set_v(led, "fc", json!(""));
    set(led, "hs", -1.0);
    let wt = arr(led.get("wt")).len();
    if wt > 0 {
        set_v(led, "wt", Value::Array(vec![home_weight(); wt]));
    }
    let mut e = Map::new();
    e.insert("k".into(), json!(why));
    if outlasted {
        e.insert("outlasted".into(), json!(true));
    }
    if let Some(Value::Object(m)) = more {
        e.extend(m);
    }
    ev.push(Value::Object(e));
}
fn win(led: &mut Value, now: f64, ev: &mut Vec<Value>) {
    set(led, "p", WON);
    set(led, "wonAt", now);
    let mut earned: Vec<String> =
        accts(led).into_iter().filter(|a| acct(led, a).is_some_and(|r| now - n(r, "inAt") <= DELVE_EARN_MS)).collect();
    earned.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    set_v(led, "earned", json!(earned));
    ev.push(json!({ "k": "won", "earned": earned }));
}
fn ended(ev: &[Value]) -> bool {
    ev.iter().any(|e| ENDS.contains(&s(e, "k")))
}

/// `stepDelve`: the machine moved on to `now` - a ledger let go by its silence, an attempt ended by the party's
/// leaving, then every transition its encounter clock has passed. Answers the events, in order.
pub fn step_delve(led: &mut Value, now: f64) -> Vec<Value> {
    let mut ev = Vec::new();
    if !now.is_finite() || n(led, "p") == WON {
        return ev;
    }
    let kind = s(led, "kind").to_string();
    if n(led, "p") == IDLE {
        if now - n(led, "nearAt").max(n(led, "bornAt")) >= DELVE_LET_GO_MS {
            reset(led, "let", &mut ev, false, None);
        }
        let st = n(led, "stepAt").max(now);
        set(led, "stepAt", st);
        return ev;
    }
    if is_wave_kind(&kind) && now - n(led, "inAt") >= DELVE_LEAVE_MS {
        reset(led, "failed", &mut ev, false, None);
        return ev;
    }
    if !is_wave_kind(&kind) && now - n(led, "nearAt") >= DELVE_LET_GO_MS {
        reset(led, "let", &mut ev, false, None);
        return ev;
    }
    let end = clock_to(led, now);
    for _ in 0..(2.0 * HOLD_WAVES + 6.0) as usize {
        let (p, ec) = (n(led, "p"), n(led, "ec"));
        if p == GATHER && ec >= n(led, "gs") + gather_ms(&kind) {
            let at = n(led, "gs") + gather_ms(&kind);
            gather_ends(led, at, end, &mut ev);
        } else if p == WAVE && ec >= n(led, "ws") + HOLD_WAVE_MAX_MS {
            let at = n(led, "ws") + HOLD_WAVE_MAX_MS;
            breath_starts(led, at, &mut ev, now);
        } else if p == BREATH && ec >= n(led, "bs") + HOLD_BREATH_MS {
            let at = n(led, "bs") + HOLD_BREATH_MS;
            if n(led, "w") >= HOLD_WAVES {
                captain_stands(led, at, &mut ev);
            } else {
                wave_starts(led, at, end, &mut ev);
            }
        } else if p == CAPTAIN && ec >= n(led, "cs") + HOLD_CAPTAIN_MAX_MS {
            reset(led, "failed", &mut ev, true, None);
            break;
        } else if p == SPRING && ec >= n(led, "ss") + SPRING_MAX_MS {
            reset(led, "failed", &mut ev, true, Some(json!({ "springs": true })));
            break;
        } else if p == SHOW && ec >= n(led, "sh") + litany_show_ms(n(led, "k")) {
            set(led, "p", WORK);
            set(led, "next", 0.0);
            ev.push(ev_k("work"));
        } else if kind == "seals" && p == WORK && ec >= n(led, "ws") + n(led, "sw") {
            set(led, "p", SUNK);
            let su = n(led, "ws") + n(led, "sw");
            set(led, "su", su);
            set_v(led, "hp", json!([]));
            ev.push(ev_k("sink"));
        } else if p == SUNK && ec >= n(led, "su") + SEAL_SINK_MS {
            let at = n(led, "su") + SEAL_SINK_MS;
            puzzle_stands(led, at, end, &mut ev);
        } else {
            break;
        }
    }
    if kind == "brazier" && n(led, "p") == WORK {
        flame_step(led, now, &mut ev);
    }
    if n(led, "p") == WORK {
        carriers_step(led, now, &mut ev);
    }
    if kind == "weighing" && n(led, "p") == WORK {
        weigh_step(led, now, &mut ev);
    }
    ev
}

/// `foldDelveWord`: one word folded in from a member of the owning party. `name` the speaker's name, `w` its word
/// (`lv`, `o`, `kw`/`kn`, `wc`, `cf`, `st`, `hb`). Answers the events, in order.
pub fn fold_delve_word(led: &mut Value, acct_id: &str, name: &Value, w: &Value, ctx: &DelveCtx) -> Vec<Value> {
    let now = ctx.now_ms;
    if n(led, "p") == WON || !ctx.party || !(w.is_object() || w.is_array()) || !now.is_finite() {
        return Vec::new();
    }
    let mut ev = step_delve(led, now);
    if n(led, "p") == WON || ended(&ev) {
        return ev;
    }
    if acct(led, acct_id).is_none() {
        if (accts(led).len() as f64) < DELVE_PARTY_MAX * 2.0 {
            if let Some(a) = led.get_mut("a").and_then(Value::as_object_mut) {
                a.insert(
                    acct_id.into(),
                    json!({ "nm": "", "lv": 0, "last": 0, "inAt": null, "pl": -1, "plAt": null, "hb": 0 }),
                );
            }
        } else {
            return ev;
        }
    }
    let lv = f64::from(to_int32(to_number(w.get("lv")))).clamp(1.0, 99.0);
    let in_ward = ctx.in_ward;
    if let Some(rec) = acct_mut(led, acct_id) {
        set_v(rec, "nm", json!(name.as_str().unwrap_or("")));
        let old = n(rec, "lv");
        set(rec, "lv", if old > 0.0 { old.min(lv) } else { lv });
        let last = n(rec, "last").max(now);
        set(rec, "last", last);
        if in_ward {
            let i = n(rec, "inAt").max(now);
            set(rec, "inAt", i);
        }
    }
    if !in_ward {
        if n(led, "p") == WORK {
            carried_out(led, acct_id, &mut ev);
        }
        return ev;
    }
    let (i, near) = (n(led, "inAt").max(now), n(led, "nearAt").max(now));
    set(led, "inAt", i);
    set(led, "nearAt", near);
    let kind = s(led, "kind").to_string();
    if n(led, "p") == IDLE {
        if kind == "litany" {
            set(led, "p", SHOW);
            let ec = n(led, "ec");
            set(led, "sh", ec);
            let shows = n(led, "shows") + 1.0;
            set(led, "shows", shows);
            ev.push(json!({ "k": "show", "order": led.get("order").cloned().unwrap_or(json!([])) }));
        } else if kind == "weighing" {
            set(led, "p", WORK);
            ev.push(json!({ "k": "work", "n": jn(WEIGHTS) }));
        } else {
            set(led, "p", GATHER);
            let ec = n(led, "ec");
            set(led, "gs", ec);
            ev.push(ev_k("gather"));
        }
    }
    foe_machine(led, acct_id, w, now);
    match kind.as_str() {
        "hold" | "vigil" | "wellsprings" => hold_word(led, acct_id, w, now, &mut ev),
        "litany" => litany_word(led, acct_id, w, ctx.plate.unwrap_or(-1.0), now, &mut ev),
        "weighing" => {
            let p = ctx.plate.filter(|p| p.is_finite() && p.fract() == 0.0).unwrap_or(-1.0);
            if let Some(rec) = acct_mut(led, acct_id) {
                if p >= 0.0 || n(rec, "pl") >= 0.0 {
                    set(rec, "pl", p);
                    set(rec, "plAt", now);
                }
            }
            if n(led, "p") == WORK {
                weigh_step(led, now, &mut ev);
            }
        }
        _ => {}
    }
    ev
}
fn foe_machine(led: &mut Value, acct_id: &str, w: &Value, now: f64) {
    let o1 = w.get("o").and_then(Value::as_f64) == Some(1.0);
    let mine = s(led, "fo") == acct_id;
    if o1 && (delve_foe_owner(led, now).is_empty() || mine) {
        set_v(led, "fo", json!(acct_id));
        set(led, "foAt", now);
    } else if !o1 && mine {
        set_v(led, "fo", json!(""));
        set(led, "foAt", 0.0);
    }
}
fn is_int(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| x.is_finite() && x.fract() == 0.0)
}
fn hold_word(led: &mut Value, acct_id: &str, w: &Value, now: f64, ev: &mut Vec<Value>) {
    if s(led, "fo") != acct_id {
        return;
    }
    let nd = delve_in_ward(led, now).len() as f64;
    if n(led, "p") == WAVE && strict_eq(w.get("kw"), led.get("w")) && gt(w.get("kn"), led.get("kn")) {
        let kn = f64::from(to_int32(to_number(w.get("kn")))).min(n(led, "wz"));
        set(led, "kn", kn);
    }
    if n(led, "p") == WAVE
        && strict_eq(w.get("wc"), led.get("w"))
        && n(led, "ec") - n(led, "ws") >= star_clear_floor_ms(n(led, "wz"), nd)
    {
        let ec = n(led, "ec");
        breath_starts(led, ec, ev, now);
    }
    if n(led, "p") == CAPTAIN
        && w.get("cf").and_then(Value::as_f64) == Some(1.0)
        && n(led, "ec") - n(led, "cs") >= HOLD_CAPTAIN_MIN_MS
    {
        win(led, now, ev);
    }
    if s(led, "kind") == "vigil" {
        relic_blows(led, acct_id, w, now, ev);
    }
}
fn relic_blows(led: &mut Value, acct_id: &str, w: &Value, now: f64, ev: &mut Vec<Value>) {
    let rec_hb = acct(led, acct_id).map_or(f64::NAN, |r| n(r, "hb"));
    let p = n(led, "p");
    let hb = w.get("hb").and_then(Value::as_f64);
    if p == WON || p == IDLE || !(is_int(w.get("hb")) && hb.is_some_and(|h| h > rec_hb)) {
        return;
    }
    let hb = hb.unwrap_or(0.0);
    let bt = STAR_BLOWS_BURST.min(n(led, "bt") + ((now - n(led, "btAt")) / 1000.0) * STAR_BLOWS_HZ);
    set(led, "bt", bt);
    set(led, "btAt", now);
    let credit = 0f64.max((hb - rec_hb).min(bt.floor()));
    if credit == 0.0 {
        return;
    }
    if let Some(rec) = acct_mut(led, acct_id) {
        set(rec, "hb", rec_hb + credit);
    }
    let lhb = n(led, "hb") + credit;
    set(led, "hb", lhb);
    set(led, "bt", bt - credit);
    let lt = 0f64.max(n(led, "lt") - credit * VIGIL_BLOW_LIGHT);
    set(led, "lt", lt);
    if lt <= 0.0 {
        reset(led, "failed", ev, false, Some(json!({ "dark": true, "rest": VIGIL_REST_MS })));
    }
}
fn litany_word(led: &mut Value, acct_id: &str, w: &Value, plate: f64, now: f64, ev: &mut Vec<Value>) {
    let k = n(led, "k");
    let st_ok = is_int(w.get("st")) && w.get("st").and_then(Value::as_f64) == Some(plate);
    let on = if st_ok && plate >= 0.0 && plate < k { plate } else { -1.0 };
    let pl = acct(led, acct_id).map_or(f64::NAN, |r| n(r, "pl"));
    let stayed = on >= 0.0 && on == pl;
    if let Some(rec) = acct_mut(led, acct_id) {
        set(rec, "pl", on);
    }
    let order = nums(led.get("order"));
    let next = n(led, "next");
    let at_next = order.get(next as usize).copied().filter(|_| next >= 0.0);
    if n(led, "p") != WORK || on < 0.0 || (stayed && Some(on) != at_next) {
        return;
    }
    if Some(plate) == at_next {
        set(led, "next", next + 1.0);
        ev.push(json!({ "k": "lit", "j": jn(plate), "next": jn(next + 1.0) }));
        if next + 1.0 >= k {
            win(led, now, ev);
        }
        return;
    }
    if order.iter().take(next.max(0.0) as usize).any(|&o| o == plate) {
        return;
    }
    set(led, "p", SHOW);
    let ec = n(led, "ec");
    set(led, "sh", ec);
    set(led, "next", 0.0);
    let shows = n(led, "shows") + 1.0;
    set(led, "shows", shows);
    ev.push(json!({ "k": "wrong", "j": jn(plate) }));
    if s(led, "tier") == "elite" {
        ev.push(json!({ "k": "wake", "n": LITANY_WAKE }));
    }
    ev.push(json!({ "k": "show", "order": led.get("order").cloned().unwrap_or(json!([])) }));
}
fn flame_step(led: &mut Value, now: f64, ev: &mut Vec<Value>) {
    let fl = n(led, "fl");
    if fl == F_HEART {
        return;
    }
    if now - n(led, "fw") >= FLAME_LIFE_MS || (fl == F_LYING && now - n(led, "ft") >= FLAME_LIES_MS) {
        flame_home(led, ev);
    }
}
fn flame_home(led: &mut Value, ev: &mut Vec<Value>) {
    set(led, "fl", F_HEART);
    set_v(led, "fc", json!(""));
    ev.push(ev_k("gutter"));
}
fn weight_home(led: &mut Value, j: usize, ev: &mut Vec<Value>) {
    if let Some(t) = led.get_mut("wt").and_then(|w| w.get_mut(j)) {
        *t = home_weight();
    }
    ev.push(json!({ "k": "back", "j": j }));
}
/// The last word of an account, or -Infinity.
fn last_of(led: &Value, a: &str) -> f64 {
    acct(led, a).map_or(f64::NEG_INFINITY, |r| r.get("last").and_then(Value::as_f64).unwrap_or(f64::NEG_INFINITY))
}
fn carriers_step(led: &mut Value, now: f64, ev: &mut Vec<Value>) {
    let kind = s(led, "kind").to_string();
    if kind == "brazier" && n(led, "fl") == F_CARRIED && now - last_of(led, s(led, "fc")) > DELVE_PRESENT_MS {
        flame_home(led, ev);
    }
    if kind == "weighing" {
        for j in 0..arr(led.get("wt")).len() {
            let t = &arr(led.get("wt"))[j];
            if n(t, "s") == W_CARRIED && now - last_of(led, s(t, "by")) > DELVE_PRESENT_MS {
                weight_home(led, j, ev);
            }
        }
    }
}
fn carried_out(led: &mut Value, acct_id: &str, ev: &mut Vec<Value>) {
    let kind = s(led, "kind").to_string();
    if kind == "brazier" && n(led, "fl") == F_CARRIED && s(led, "fc") == acct_id {
        flame_home(led, ev);
    }
    if kind == "weighing" {
        for j in 0..arr(led.get("wt")).len() {
            let t = &arr(led.get("wt"))[j];
            if n(t, "s") == W_CARRIED && s(t, "by") == acct_id {
                weight_home(led, j, ev);
            }
        }
    }
}
fn weigh_step(led: &mut Value, now: f64, ev: &mut Vec<Value>) {
    let wt = arr(led.get("wt"));
    let ids = accts(led);
    let held = [0.0, 1.0, 2.0].iter().all(|&p| {
        wt.iter().any(|t| n(t, "s") == W_PLATE && n(t, "p") == p)
            || ids.iter().any(|a| {
                acct(led, a).is_some_and(|r| {
                    n(r, "pl") == p && now - n(r, "plAt") <= WEIGH_FRESH_MS && now - n(r, "inAt") <= WEIGH_FRESH_MS
                })
            })
    });
    if !held {
        if n(led, "hs") >= 0.0 {
            set(led, "hs", -1.0);
            ev.push(ev_k("unheld"));
        }
        return;
    }
    if n(led, "hs") < 0.0 {
        let ec = n(led, "ec");
        set(led, "hs", ec);
        ev.push(ev_k("held"));
        return;
    }
    if n(led, "ec") - n(led, "hs") >= WEIGH_HOLD_MS {
        win(led, now, ev);
    }
}

/// A pose the law reads: three finite numbers.
fn posed(p: Option<&Vec<f64>>) -> Option<&[f64]> {
    p.filter(|p| p.len() >= 3 && p[..3].iter().all(|x| x.is_finite())).map(Vec::as_slice)
}
/// `within`: `pose` within `m` of `spot`, on its storey.
fn within(spot: &[f64], pose: &[f64], m: f64) -> bool {
    hypot2(pose[0] - spot[0], pose[2] - spot[2]) <= m && (pose[1] - spot[1]).abs() <= 3.0
}
/// `flatM`: the flat distance from a carry's start `[x, z]` to a spot `[x, y, z]`.
fn flat_m(from: &[f64], spot: &[f64]) -> f64 {
    let f = |i: usize| from.get(i).copied().unwrap_or(f64::NAN);
    hypot2(f(0) - spot[0], f(1) - spot[2])
}
/// `breakSpots`: the pieces a blow can break, by the ledger's count.
fn break_spots(site: &DelveSite, k: f64) -> Vec<Spot> {
    match site.kind.as_str() {
        "wellsprings" => spring_spots(site, k),
        "seals" => seal_spots(site, k),
        _ => Vec::new(),
    }
}
fn piece_of(v: Option<&Value>) -> Option<usize> {
    v.and_then(Value::as_f64).filter(|j| j.is_finite() && j.fract() == 0.0 && *j >= 0.0).map(|j| j as usize)
}

/// `spendBlow` (src/net/gate/gateBrain.js): the member's hand - one blow a token, a charged blow riding on to bodies it has not met.
fn spend_blow(p: &mut Value, now: f64, seq: &Value, who: &str) -> bool {
    let who_list = p.get("bqWho").and_then(Value::as_array);
    if !seq.is_null()
        && strict_eq(p.get("bq"), Some(seq))
        && now - n(p, "bqAt") <= BLOW_GROUP_MS
        && who_list.is_some_and(|l| (l.len() as f64) < BLOW_BODIES_MAX && !l.iter().any(|x| x.as_str() == Some(who)))
    {
        if let Some(l) = p.get_mut("bqWho").and_then(Value::as_array_mut) {
            l.push(json!(who));
        }
        return true;
    }
    let rate = GATE_HIT_HZ_MAX.min(n(p, "rate") + (0f64.max(now - n(p, "rateAt")) / 1000.0) * GATE_HIT_HZ_MAX);
    set(p, "rate", rate);
    set(p, "rateAt", now);
    if rate.is_nan() || rate < 1.0 {
        return false;
    }
    set(p, "rate", rate - 1.0);
    set_v(p, "bq", seq.clone());
    set(p, "bqAt", now);
    set_v(p, "bqWho", json!([who]));
    true
}
/// `spendPurse` (src/net/gate/gateBrain.js): a blow's damage capped by the bucket and by what is left of the body. Answers what
/// landed.
fn spend_purse(p: &mut Value, d: f64, left: f64, now: f64) -> f64 {
    let r = dps_ref(n(p, "lv"));
    let bucket =
        (BUCKET_DEPTH_X * r).min(n(p, "bucket") + (0f64.max(now - n(p, "bucketAt")) / 1000.0) * BUCKET_RATE_X * r);
    set(p, "bucketAt", now);
    let got = 0f64.max(d.min(HIT_CAP_X * r).min(bucket).min(left));
    set(p, "bucket", bucket - got);
    let clipped = n(p, "clipped") + (d - got);
    set(p, "clipped", clipped);
    let dealt = n(p, "dealt") + got;
    set(p, "dealt", dealt);
    got
}

/// `foldDelveHit`: one blow on a piece (`hit.j`, its damage `hit.d`, kind `hit.r`, sequence `hit.q`) from a member of
/// the party in the ward. The last source broken stands the captain; the last seal, the win. Answers the events.
pub fn fold_delve_hit(led: &mut Value, site: &DelveSite, acct_id: &str, hit: &Value, ctx: &DelveCtx) -> Vec<Value> {
    let now = ctx.now_ms;
    if n(led, "p") == WON || !ctx.party || !(hit.is_object() || hit.is_array()) || !now.is_finite() {
        return Vec::new();
    }
    let mut ev = step_delve(led, now);
    if n(led, "p") == WON || ended(&ev) {
        return ev;
    }
    let Some(pose) = posed(ctx.pose.as_ref()) else { return ev };
    if acct(led, acct_id).is_none() || !ctx.in_ward {
        return ev;
    }
    let p = n(led, "p");
    if !((s(led, "kind") == "wellsprings" && p == SPRING) || (s(led, "kind") == "seals" && p == WORK)) {
        return ev;
    }
    let Some(j) = piece_of(hit.get("j")) else { return ev };
    let spots = break_spots(site, n(led, "k"));
    let Some(q) = spots.get(j) else { return ev };
    let hp = nums(led.get("hp"));
    let d = hit.get("d").and_then(Value::as_f64).unwrap_or(f64::NAN);
    if !hp.get(j).is_some_and(|h| *h > 0.0) || !d.is_finite() || d <= 0.0 {
        return ev;
    }
    let body = if s(led, "kind") == "seals" { SEAL_R } else { SPRING_R };
    if hit.get("r").and_then(Value::as_f64) == Some(MELEE)
        && hypot2(pose[0] - q[0], pose[2] - q[2]) - body > MELEE_REACH + POSE_SLACK
    {
        return ev;
    }
    let Some(rec) = acct_mut(led, acct_id) else { return ev };
    if n(rec, "bucketAt").is_nan() || n(rec, "bucketAt") < 0.0 {
        let lv = n(rec, "lv");
        for (k, v) in [
            ("rate", jn(GATE_HIT_HZ_MAX)),
            ("rateAt", jn(now)),
            ("bucket", jn(BUCKET_DEPTH_X * dps_ref(lv))),
            ("bucketAt", jn(now)),
            ("clipped", json!(0)),
            ("dealt", json!(0)),
            ("bq", Value::Null),
            ("bqAt", Value::Null),
            ("bqWho", json!([])),
        ] {
            set_v(rec, k, v);
        }
    }
    let seq = match hit.get("q") {
        None | Some(Value::Null) => Value::Null,
        Some(q) => q.clone(),
    };
    if !spend_blow(rec, now, &seq, &format!("x{}", num_str(j as f64))) {
        return ev;
    }
    let got = spend_purse(rec, d, hp[j], now);
    let left = hp[j] - got;
    let mut hp_v = arr(led.get("hp")).to_vec();
    if left > 1e-6 {
        hp_v[j] = jn(left);
        set_v(led, "hp", Value::Array(hp_v));
        return ev;
    }
    hp_v[j] = json!(0);
    let all_down = hp_v.iter().all(|h| h.as_f64().is_some_and(|h| h <= 0.0));
    set_v(led, "hp", Value::Array(hp_v));
    ev.push(json!({ "k": "broke", "j": j }));
    if all_down {
        if s(led, "kind") == "wellsprings" {
            let ec = n(led, "ec");
            captain_stands(led, ec, &mut ev);
        } else {
            win(led, now, &mut ev);
        }
    }
    ev
}

/// `foldDelveAct`: one act on a carried piece (`act.a`: `take`, `light`, `drop`, `set`; `act.j` its piece) from a
/// member of the party. Answers the events.
pub fn fold_delve_act(led: &mut Value, site: &DelveSite, acct_id: &str, act: &Value, ctx: &DelveCtx) -> Vec<Value> {
    let now = ctx.now_ms;
    if n(led, "p") == WON || !ctx.party || !(act.is_object() || act.is_array()) || !now.is_finite() {
        return Vec::new();
    }
    let mut ev = step_delve(led, now);
    if n(led, "p") == WON || ended(&ev) {
        return ev;
    }
    let Some(pose) = posed(ctx.pose.as_ref()) else { return ev };
    if acct(led, acct_id).is_none() || n(led, "p") != WORK {
        return ev;
    }
    let a = act.get("a").and_then(Value::as_str).unwrap_or("");
    if !ctx.in_ward {
        if a == "drop" || a == "set" {
            carried_out(led, acct_id, &mut ev);
        }
        return ev;
    }
    match s(led, "kind") {
        "brazier" => flame_act(led, site, acct_id, a, act.get("j"), pose, now, &mut ev),
        "weighing" => weight_act(led, site, acct_id, a, act.get("j"), pose, now, &mut ev),
        _ => {}
    }
    ev
}
#[allow(clippy::too_many_arguments)]
fn flame_act(
    led: &mut Value,
    site: &DelveSite,
    acct_id: &str,
    a: &str,
    j: Option<&Value>,
    pose: &[f64],
    now: f64,
    ev: &mut Vec<Value>,
) {
    let fl = n(led, "fl");
    let mine = fl == F_CARRIED && s(led, "fc") == acct_id;
    if a == "take" && fl != F_CARRIED {
        let lying = fl == F_LYING;
        let at: Vec<f64> = if lying { nums(led.get("fx")) } else { site_heart(site).to_vec() };
        if at.len() < 3 || !within(&at, pose, DELVE_REACH_M) {
            return;
        }
        set(led, "fl", F_CARRIED);
        set_v(led, "fc", json!(acct_id));
        if !lying {
            set(led, "fw", now);
            set_v(led, "fp", json!([jn(at[0]), jn(at[2])]));
        }
        ev.push(ev_k("take"));
    } else if a == "light" && mine {
        let k = n(led, "k");
        let jj = j.and_then(Value::as_f64).filter(|j| j.is_finite() && j.fract() == 0.0 && *j >= 0.0 && *j < k);
        let Some(jj) = jj else { return };
        let spots = brazier_spots(site, k);
        let Some(b) = spots.get(jj as usize) else { return };
        let lb = n(led, "lb") as i64;
        let bit = 1i64 << (jj as i64 & 31);
        let fp = nums(led.get("fp"));
        if lb & bit != 0 || !within(b, pose, DELVE_REACH_M) || now - n(led, "fw") < kt_least_ms(flat_m(&fp, b), true) {
            return;
        }
        let lb = lb | bit;
        set(led, "lb", lb as f64);
        set(led, "fl", F_HEART);
        set_v(led, "fc", json!(""));
        ev.push(json!({ "k": "light", "j": jn(jj) }));
        if lb == (1i64 << (k as i64 & 31)) - 1 {
            win(led, now, ev);
        }
    } else if a == "drop" && mine {
        set(led, "fl", F_LYING);
        set_v(led, "fc", json!(""));
        set(led, "ft", now);
        set_v(led, "fx", json!([jn(cm(pose[0])), jn(cm(pose[1])), jn(cm(pose[2]))]));
        ev.push(ev_k("drop"));
    }
}
/// `weightAt`: where weight `t` lies now, or none while carried.
fn weight_at(site: &DelveSite, t: &Value, j: usize) -> Option<Vec<f64>> {
    let st = n(t, "s");
    if st == W_HOME {
        return weight_spots(site).get(j).map(|p| p.to_vec());
    }
    if st == W_PLATE {
        let p = n(t, "p");
        return (p >= 0.0).then(|| weigh_plates(site).get(p as usize).map(|p| p.to_vec())).flatten();
    }
    if st == W_FLOOR {
        return Some(vec![n(t, "x"), n(t, "y"), n(t, "z")]);
    }
    None
}
#[allow(clippy::too_many_arguments)]
fn weight_act(
    led: &mut Value,
    site: &DelveSite,
    acct_id: &str,
    a: &str,
    j: Option<&Value>,
    pose: &[f64],
    now: f64,
    ev: &mut Vec<Value>,
) {
    let wt = arr(led.get("wt")).to_vec();
    let mine = wt.iter().position(|t| n(t, "s") == W_CARRIED && s(t, "by") == acct_id);
    if a == "take" && mine.is_none() {
        let Some(jj) = j.and_then(Value::as_f64).filter(|j| j.is_finite() && j.fract() == 0.0) else { return };
        if jj < 0.0 {
            return;
        }
        let jj = jj as usize;
        let Some(t) = wt.get(jj) else { return };
        let Some(at) = weight_at(site, t, jj) else { return };
        if !within(&at, pose, DELVE_PRESS_M) {
            return;
        }
        if let Some(t) = led.get_mut("wt").and_then(|w| w.get_mut(jj)) {
            set(t, "s", W_CARRIED);
            set_v(t, "by", json!(acct_id));
            set(t, "p", -1.0);
            set(t, "ta", now);
            set_v(t, "tp", json!([jn(at[0]), jn(at[2])]));
        }
        ev.push(json!({ "k": "take", "j": jj }));
        weigh_step(led, now, ev);
    } else if let (true, Some(m)) = (a == "set", mine) {
        let plates = weigh_plates(site);
        let p = plate_at(&plates, pose[0], pose[1], pose[2]);
        let free = p >= 0.0 && !wt.iter().any(|o| n(o, "s") == W_PLATE && n(o, "p") == p);
        let at: Vec<f64> = if free { plates[p as usize].to_vec() } else { vec![cm(pose[0]), cm(pose[1]), cm(pose[2])] };
        let tp = nums(wt[m].get("tp"));
        if now - n(&wt[m], "ta") < kt_least_ms(flat_m(&tp, &at), true) {
            return;
        }
        if let Some(t) = led.get_mut("wt").and_then(|w| w.get_mut(m)) {
            if free {
                set(t, "s", W_PLATE);
                set_v(t, "by", json!(""));
                set(t, "p", p);
            } else {
                set(t, "s", W_FLOOR);
                set_v(t, "by", json!(""));
                set(t, "p", -1.0);
                set(t, "x", at[0]);
                set(t, "y", at[1]);
                set(t, "z", at[2]);
            }
        }
        ev.push(json!({ "k": "set", "j": m, "p": jn(if free { p } else { -1.0 }) }));
        weigh_step(led, now, ev);
    }
}
