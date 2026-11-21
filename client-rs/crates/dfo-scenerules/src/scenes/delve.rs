//! The rules of `src/scenes/delve/*.js` the client shows and sends: a crystal's number, where a Hold's foes stand,
//! which way a vault chest faces, the plan word a delve's planner sends, a phase's length and the site view the HUD
//! reads off the room's word. The delves' laws are dfo-events `delve`.

pub mod delve_host;
pub mod delve_vault_served;

use dfo_events::delve::law::{
    gather_ms, hold_gates, litany_count, litany_show_ms, seal_window_ms, DelveSite, Spot, DELVE_KIND_NAMES,
    HOLD_BREATH_MS, HOLD_CAPTAIN_MAX_MS, HOLD_WAVE_MAX_MS, SEAL_SINK_MS, SPRING_MAX_MS, VIGIL_LIGHT, WEIGHTS,
};
use serde_json::{json, Map, Value};

use crate::js::{is_safe_integer, jsmath, truthy};

/// `DELVE_CRYSTAL_C0` (src/scenes/delve/delveBodies.js): the first crystal's number; a site's crystals follow, 16 a site.
pub const DELVE_CRYSTAL_C0: f64 = 1000.0;

/// src/scenes/delve/delveBodies.js `delveCrystalC`: crystal `j` of site `i`'s number.
pub fn delve_crystal_c(i: f64, j: f64) -> f64 {
    DELVE_CRYSTAL_C0 + i * 16.0 + j
}

/// src/scenes/delve/delveBodies.js `delveCrystalOf`: a crystal number's site and crystal, or None.
pub fn delve_crystal_of(c: f64) -> Option<(f64, f64)> {
    if !(c.is_finite() && c.fract() == 0.0) || !(DELVE_CRYSTAL_C0..DELVE_CRYSTAL_C0 + 256.0).contains(&c) {
        return None;
    }
    Some((((c - DELVE_CRYSTAL_C0) / 16.0).floor(), (c - DELVE_CRYSTAL_C0) % 16.0))
}

/// `HOLD_RANK_STEP_M` (src/scenes/delve/delveHold.js): how far each rank of a Hold's wave stands in from its gate.
pub const HOLD_RANK_STEP_M: f64 = 0.9;

/// src/scenes/delve/delveHold.js `holdStandPlaces`: where a Hold's `n` foes stand: round its gates, each rank a step nearer the heart.
pub fn hold_stand_places(site: &DelveSite, n: usize) -> Vec<Spot> {
    let gates = hold_gates(site);
    if gates.is_empty() {
        return Vec::new();
    }
    (0..n)
        .map(|j| {
            let g = gates[j % gates.len()];
            let rank = (j / gates.len()) as f64;
            let (dx, dz) = (site.x - g[0], site.z - g[2]);
            let d = jsmath::hypot2(dx, dz);
            let d = if d == 0.0 || d.is_nan() { 1.0 } else { d };
            [g[0] + (dx / d) * rank * HOLD_RANK_STEP_M, site.y, g[2] + (dz / d) * rank * HOLD_RANK_STEP_M]
        })
        .collect()
}

/// src/scenes/delve/delveHost.js `chestYaw`: the vault chest's facing, degrees, toward the site's heart (its own spot without a vault).
pub fn chest_yaw(site: &DelveSite) -> f64 {
    let v = site.vault.unwrap_or([site.x, site.y, site.z]);
    (jsmath::atan2(site.x - v[0], site.z - v[2]) * 180.0) / std::f64::consts::PI
}

/// src/scenes/delve/delveOnline.js `delvePlanWire`: the plan word (`k: 'pl'`) a delve's planner sends the room.
pub fn delve_plan_wire(sites: &[DelveSite], hash: &Value, tier: &str) -> Value {
    let s: Vec<Value> = sites
        .iter()
        .map(|s| {
            let kind = DELVE_KIND_NAMES.iter().position(|k| *k == s.kind).map_or(0, |p| p + 1);
            let v = s.vault.unwrap_or([f64::NAN; 3]);
            json!([s.i, kind, s.x, s.y, s.z, s.r, v[0], v[1], v[2]])
        })
        .collect();
    json!({ "k": "pl", "h": hash, "e": u8::from(tier == "elite"), "s": s })
}

/// src/scenes/delve/delveOnline.js `phaseMs`: phase `p`'s full length for site kind `kind` (`k` its count), -1 for an open one.
pub fn phase_ms(kind: &str, p: f64, k: f64) -> f64 {
    match p as i64 {
        _ if p.fract() != 0.0 => -1.0,
        1 => gather_ms(kind),
        2 => HOLD_WAVE_MAX_MS,
        3 => HOLD_BREATH_MS,
        4 => HOLD_CAPTAIN_MAX_MS,
        5 => litany_show_ms(k),
        8 => SPRING_MAX_MS,
        6 if kind == "seals" => seal_window_ms(k),
        9 => SEAL_SINK_MS,
        _ => -1.0,
    }
}

/// `VIEW_ME` / `VIEW_PEER` (src/scenes/delve/delveOnline.js): who holds a carried thing in the view.
pub const VIEW_ME: &str = "me";
pub const VIEW_PEER: &str = "peer";
const FLAME_HEART: f64 = 0.0;
const FLAME_CARRIED: f64 = 1.0;
const WEIGHT_CARRIED: f64 = 1.0;

/// src/scenes/delve/delveOnline.js `delveView`: the HUD's view of site `site` from the room's word `st` (`prev` the last view), or None
/// while the site is idle. JSON with the JS's keys but `inAt`, which comes back beside it as a number (-Infinity,
/// never in, has no JSON form); `prev_in_at` is the last view's (`prev?.inAt`).
/// Where the JS throws (a `wt` that is neither nullish nor an array, or a `wt` row that is not iterable), this
/// reads no weights, or a row of nulls, instead of failing.
pub fn delve_view(site: &DelveSite, st: &Value, prev: Option<&Value>, prev_in_at: Option<f64>) -> Option<(Value, f64)> {
    let p = st.get("p").and_then(Value::as_f64);
    if !truthy(Some(st)) || p == Some(0.0) {
        return None;
    }
    let get = |k: &str| st.get(k).cloned().unwrap_or(Value::Null);
    let or = |k: &str, d: Value| match st.get(k) {
        None | Some(Value::Null) => d,
        Some(v) => v.clone(),
    };
    let kind = site.kind.as_str();
    let k = match st.get("n") {
        Some(v) if !v.is_null() => v.as_f64().unwrap_or(f64::NAN),
        _ => match kind {
            "litany" => litany_count(&site.tier),
            "weighing" => WEIGHTS,
            _ => 0.0,
        },
    };
    let pv = p.unwrap_or(f64::NAN);
    let len = phase_ms(kind, pv, k);
    let wl = st.get("wl").and_then(Value::as_f64).unwrap_or(f64::NAN);
    let prev_p = prev.and_then(|v| v.get("p")).and_then(Value::as_f64);
    let ec = if len >= 0.0 && wl >= 0.0 {
        jsmath::max(0.0, len - wl)
    } else if prev.is_some() && prev_p == p {
        prev.and_then(|v| v.get("ec")).and_then(Value::as_f64).unwrap_or(f64::NAN)
    } else {
        0.0
    };
    let empty = Value::Object(Map::new());
    let me = st.get("me").filter(|v| !v.is_null()).unwrap_or(&empty);
    let me_n = |k: &str| me.get(k).and_then(Value::as_f64);
    let fl = st.get("fl").and_then(Value::as_f64);
    let arr_copy = |v: Option<&Value>| v.and_then(Value::as_array).cloned();
    let fx = match st.get("fx").and_then(Value::as_array) {
        Some(a) if a.len() == 3 => Value::Array(a.clone()),
        _ => json!([0, 0, 0]),
    };
    let wt: Vec<Value> = st
        .get("wt")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .enumerate()
                .map(|(j, r)| {
                    let g = |i: usize| r.get(i).cloned().unwrap_or(Value::Null);
                    let by = if me_n("hd") == Some(j as f64) {
                        VIEW_ME
                    } else if g(0).as_f64() == Some(WEIGHT_CARRIED) {
                        VIEW_PEER
                    } else {
                        ""
                    };
                    json!({ "s": g(0), "p": g(1), "x": g(2), "y": site.y, "z": g(3), "by": by })
                })
                .collect()
        })
        .unwrap_or_default();
    let hd = st.get("hd").and_then(Value::as_f64);
    let shows_prev = prev.and_then(|v| v.get("shows")).and_then(Value::as_f64).unwrap_or(0.0);
    let order = arr_copy(st.get("or"))
        .map(Value::Array)
        .or_else(|| prev.and_then(|v| v.get("order")).filter(|v| !v.is_null()).cloned())
        .unwrap_or_else(|| json!([]));
    let in_at = prev_in_at.unwrap_or(f64::NEG_INFINITY);
    let mut v = json!({
        "kind": kind, "s": site.i, "tier": site.tier, "p": get("p"), "w": get("w"), "wz": get("wz"),
        "sw": if kind == "seals" { seal_window_ms(k) } else { 0.0 },
        "kn": get("kn"), "next": get("nx"), "k": k, "ec": ec,
        "gs": 0, "ws": 0, "bs": 0, "cs": 0, "sh": 0, "ss": 0, "su": 0,
        "hp": arr_copy(st.get("h")).unwrap_or_default(),
        "hx": or("hx", json!(0)), "lt": or("lt", json!(VIGIL_LIGHT)), "lb": or("lb", json!(0)),
        "fl": or("fl", json!(FLAME_HEART)), "fx": fx,
        "fc": if me_n("hd") == Some(-1.0) { VIEW_ME } else if fl == Some(FLAME_CARRIED) { VIEW_PEER } else { "" },
        "wt": wt,
        "hs": if hd.is_some_and(|h| is_safe_integer(h) && h >= 0.0) { 0 } else { -1 },
        "order": order,
        "shows": shows_prev + if p == Some(5.0) && prev_p != Some(5.0) { 1.0 } else { 0.0 },
        "fo": if truthy(st.get("fo")) { if truthy(me.get("fm")) { VIEW_ME } else { VIEW_PEER } } else { "" },
        "earned": [], "a": {},
    });
    // a field the word leaves out is left out, as the JS's undefined is
    for (out, src) in [("p", "p"), ("w", "w"), ("wz", "wz"), ("kn", "kn"), ("next", "nx")] {
        if st.get(src).is_none() {
            v.as_object_mut().map(|o| o.remove(out));
        }
    }
    Some((v, in_at))
}
