//! The Spire's lights (`src/world/eliteGates/egLights.js`): the floor under a point in a hall, and the lights a breach
//! stands now (the door's beam and the closing's ring, the gather's ring, the Redoubt's beacon, the recall's pillars,
//! the pings and the witness's sight). The light pass is the drawing thread's (dfo-render `elite`).

use serde_json::Value;

use super::eg_hall_rules::{list, n, or0};
use crate::js::jsmath::hypot2;
use dfo_events::elite::law::EG_DOOR_REACH_M;
use dfo_events::elite::link::eg_gather_of;
use dfo_loot::left::eg_hall::hall_of::eg_hall_of;
use dfo_loot::left::eg_link::eg_body_place;
use dfo_netrest::elite::hall::eg_to_dungeon;

/// The law a hall is laid by when none is named (`EG_SPEC`).
const EG_SPEC: f64 = dfo_events::elite::law::EG_SPEC;

pub const KIND_BEAM: u8 = 0;
pub const KIND_PILLAR: u8 = 1;
pub const KIND_RING: u8 = 2;
pub const KIND_GLYPH: u8 = 3;
pub const GLYPH_HERE: f64 = 0.0;
pub const GLYPH_DANGER: f64 = 1.0;
pub const GLYPH_MINE: f64 = 2.0;
pub const GLYPH_EYE: f64 = 3.0;
/// Battlemage blue: "yours".
pub const EG_LIGHT_BLUE: [f64; 3] = [0.435, 0.616, 1.0];
/// The Standard danger palette's safety gold (src/ui/eliteGates/egAccess.js).
pub const SAFETY_GOLD: [f64; 3] = [1.0, 0.82, 0.38];
pub const EG_LIGHTS_MAX: usize = 48;
pub const EG_FLOOR_NEAR_UP: f64 = 0.5;
const DOOR_BEAM: (f64, f64, f64) = (48.0, 1.4, 0.6); // h, w, rise
const RING_W: f64 = 0.22;
const RING_LIFT: f64 = 0.04;
const BEACON: [f64; 6] = [1.5, 1.2, 90.0, 2.4, 0.8, 1.6]; // at, climb, h, w, flare, flareK
const RECALL: [f64; 5] = [6.0, 1.1, 3.0, 0.4, 0.6]; // h, w, s, rise, fade
const PING: [f64; 6] = [6.0, 0.5, 5.0, 1.0, 0.25, 0.9]; // h, w, s, fade, rise, glyph
const SIGHT: [f64; 4] = [1.2, 0.14, 0.7, 2.2]; // r, w, glyph, up
/// src/net/eliteGates/egBodies.js EG_ROLE.add, EG_FL.dormant; src/net/eliteGates/egLegion.js EG_KIND.lurker.
const ROLE_ADD: f64 = 1.0;
const FL_DORMANT: i64 = 4;
const KIND_LURKER: f64 = 6.0;

fn clamp01(v: f64) -> f64 {
    crate::js::max(0.0, crate::js::min(1.0, v))
}

fn lane_dist(x: f64, z: f64, l: &Value) -> f64 {
    let (dx, dz) = (n(l, "bx") - n(l, "ax"), n(l, "bz") - n(l, "az"));
    let l2 = dx * dx + dz * dz;
    let t = if l2 > 0.0 { clamp01(((x - n(l, "ax")) * dx + (z - n(l, "az")) * dz) / l2) } else { 0.0 };
    hypot2(x - (n(l, "ax") + dx * t), z - (n(l, "az") + dz * t))
}

/// `egFloorUnder(spec, x, z, near)`: the highest disc, band or lane under (x, z) - with `near`, the highest at most
/// EG_FLOOR_NEAR_UP over it - else the arrival plate's height.
pub fn eg_floor_under(spec: &Value, x: f64, z: f64, near: Option<f64>) -> f64 {
    let (mut top, mut best) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let near = near.filter(|v| v.is_finite());
    let mut take = |y: f64| {
        if y > top {
            top = y;
        }
        if let Some(nr) = near {
            if y <= nr + EG_FLOOR_NEAR_UP && y > best {
                best = y;
            }
        }
    };
    for d in list(spec, "discs") {
        if hypot2(x - n(d, "x"), z - n(d, "z")) <= n(d, "r") {
            take(or0(d, "y"));
        }
    }
    for b in list(spec, "bands") {
        let (z0, z1) = (n(b, "z0"), n(b, "z1"));
        if (x - n(b, "x")).abs() <= n(b, "halfW") && z >= crate::js::min(z0, z1) && z <= crate::js::max(z0, z1) {
            take(or0(b, "y"));
        }
    }
    for l in list(spec, "lanes") {
        if lane_dist(x, z, l) <= n(l, "hw") {
            take(or0(l, "y"));
        }
    }
    if best > f64::NEG_INFINITY {
        return best;
    }
    if top > f64::NEG_INFINITY {
        return top;
    }
    spec.get("arrive").map_or(0.0, |a| or0(a, "y"))
}

/// One light: its kind, its foot, height, width, radius, colour, strength, and a ring's lit arc or a glyph's shape.
#[derive(Debug, Clone, PartialEq)]
pub struct EgLight {
    pub k: u8,
    pub p: [f64; 3],
    pub h: f64,
    pub w: f64,
    pub r: f64,
    pub c: [f64; 3],
    pub a: f64,
    pub f: f64,
}

/// What the screen asks the lights with.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpireAsk {
    pub witness: bool,
    pub still: bool,
    /// The danger palette's safety colour (the Standard gold when None).
    pub safety: Option<[f64; 3]>,
}

/// `egSpireLights(E, now, opts)`: the breach's lights now, in the scene's frame, at most EG_LIGHTS_MAX. `ys` is each
/// pinger's own height (by account), for the floor it pinged from.
pub fn eg_spire_lights(e: &Value, now: f64, ask: SpireAsk, ys: &dyn Fn(&Value) -> Option<f64>) -> Vec<EgLight> {
    let h = n(e, "h");
    if !crate::js::truthy(e.get("b")) || h.is_nan() || h <= 0.0 || crate::js::truthy(e.get("end")) {
        return vec![];
    }
    let sg = e.get("sg").and_then(Value::as_str).unwrap_or("");
    let rises = list(e, "rises");
    let pings = list(e, "pings");
    if sg != "closing" && sg != "rest" && sg != "arrive" && !ask.witness && rises.is_empty() && pings.is_empty() {
        return vec![];
    }
    let seed = crate::js::to_uint32(n(e, "seed"));
    let geo = or0(e, "geo") as i32;
    let Some(spec) = eg_hall_of(seed, h, geo, EG_SPEC) else { return vec![] };
    let gold = ask.safety.unwrap_or(SAFETY_GOLD);
    let blue = EG_LIGHT_BLUE;
    let at = |s: &Value, x: f64, y: f64, z: f64| eg_to_dungeon(s, x, y, z);
    let light = |k, p: [f64; 3], h, w, r, c, a, f| EgLight { k, p, h, w, r, c, a, f };
    let mut out = Vec::new();
    // a JS `x || now`: 0, NaN and a missing field read now
    let or_now = |v: f64| if v == 0.0 || v.is_nan() { now } else { v };
    let or_zero = |v: f64| if v.is_nan() { 0.0 } else { v };
    if sg == "closing" {
        if let Some(end) = spec.get("end").filter(|v| crate::js::truthy(Some(v))) {
            let p = at(&spec, n(end, "x"), or0(end, "y"), n(end, "z"));
            let sa = or_now(n(e, "sa"));
            let up = if ask.still { 1.0 } else { clamp01((now - sa) / 1000.0 / DOOR_BEAM.2) };
            out.push(light(KIND_BEAM, p, DOOR_BEAM.0 * up, DOOR_BEAM.1, 0.0, gold, 1.0, 0.0));
            let (su, sa0) = (or_zero(n(e, "su")), or_zero(n(e, "sa")));
            let span = su - sa0;
            let f = if span > 0.0 { clamp01((n(e, "su") - now) / span) } else { 0.0 };
            out.push(light(KIND_RING, [p[0], p[1] + RING_LIFT, p[2]], 0.0, RING_W, EG_DOOR_REACH_M, gold, 1.0, f));
        }
    }
    if sg == "arrive" {
        if let Some(arr) = spec.get("arrive").filter(|v| crate::js::truthy(Some(v))) {
            let (here, count) = eg_gather_of(e);
            if count > 1 {
                let p = at(&spec, n(arr, "x"), or0(arr, "y"), n(arr, "z"));
                let f = here as f64 / count as f64;
                out.push(light(KIND_RING, [p[0], p[1] + RING_LIFT, p[2]], 0.0, RING_W, n(arr, "r"), gold, 1.0, f));
            }
        }
    }
    if let Some(r) = e.get("redoubt").filter(|v| crate::js::truthy(Some(v))) {
        let ring = spec.get("ring").filter(|v| crate::js::truthy(Some(v)));
        if crate::js::strict_eq(r.get("h"), e.get("h")) && sg == "rest" {
            if let Some(ring) = ring {
                let r_at = r.get("at").filter(|v| !v.is_null()).and_then(Value::as_f64).unwrap_or(now);
                let s = (now - r_at) / 1000.0 - BEACON[0];
                if s >= 0.0 {
                    let f = spec.get("fight").filter(|v| !v.is_null()).or_else(|| spec.get("end"));
                    let fy = f.filter(|v| !v.is_null()).map_or(0.0, |f| or0(f, "y"));
                    let p = at(&spec, n(ring, "x"), fy, n(ring, "z"));
                    let flare = rises.iter().any(|q| {
                        let qa = n(q, "at");
                        crate::js::strict_eq(q.get("h"), e.get("h")) && now >= qa && now - qa < BEACON[4] * 1000.0
                    });
                    let k = if flare { BEACON[5] } else { 1.0 };
                    let up = if ask.still { 1.0 } else { clamp01(s / BEACON[1]) };
                    out.push(light(KIND_BEAM, p, BEACON[2] * up, BEACON[3] * k, 0.0, gold, k, 0.0));
                }
            }
        }
    }
    for q in rises {
        let s = (now - n(q, "at")) / 1000.0;
        let qh = n(q, "h");
        if !(0.0..RECALL[2]).contains(&s) || qh.is_nan() || qh <= 0.0 {
            continue;
        }
        let Some(hs) = eg_hall_of(seed, qh, geo, EG_SPEC) else { continue };
        let (x, z) = (n(q, "x"), n(q, "z"));
        let p = at(&hs, x, eg_floor_under(&hs, x, z, None), z);
        let up = if ask.still { 1.0 } else { clamp01(s / RECALL[3]) };
        out.push(light(
            KIND_PILLAR,
            p,
            RECALL[0] * up,
            RECALL[1],
            0.0,
            blue,
            clamp01((RECALL[2] - s) / RECALL[4]),
            0.0,
        ));
    }
    for q in pings {
        let s = (now - n(q, "at")) / 1000.0;
        if !(0.0..PING[2]).contains(&s) {
            continue;
        }
        let (x, z) = (n(q, "x"), n(q, "z"));
        let near = ys(q.get("s").unwrap_or(&Value::Null));
        let p = at(&spec, x, eg_floor_under(&spec, x, z, near), z);
        let g = match q.get("w").and_then(Value::as_f64) {
            Some(1.0) => GLYPH_DANGER,
            Some(2.0) => GLYPH_MINE,
            _ => GLYPH_HERE,
        };
        let ph = PING[0] * if ask.still { 1.0 } else { clamp01(s / PING[4]) };
        let a = clamp01((PING[2] - s) / PING[3]);
        out.push(light(KIND_PILLAR, p, ph, PING[1], 0.0, blue, a, 0.0));
        out.push(light(KIND_GLYPH, [p[0], p[1] + ph + PING[5] * 0.75, p[2]], 0.0, PING[5], 0.0, blue, a, g));
    }
    if ask.witness {
        let mut mark = |x: f64, z: f64, g: f64, y: Option<f64>| {
            let fy = y.filter(|v| v.is_finite()).unwrap_or_else(|| eg_floor_under(&spec, x, z, None));
            let p = at(&spec, x, fy, z);
            out.push(light(KIND_RING, [p[0], p[1] + RING_LIFT, p[2]], 0.0, SIGHT[1], SIGHT[0], blue, 1.0, 1.0));
            out.push(light(KIND_GLYPH, [p[0], p[1] + SIGHT[3], p[2]], 0.0, SIGHT[2], 0.0, blue, 1.0, g));
        };
        if let Some(fight) = e.get("fight").filter(|f| crate::js::strict_eq(f.get("h"), e.get("h"))) {
            for b in list(fight, "bodies") {
                let fl = crate::js::to_int32(n(b, "fl")) as i64;
                if n(b, "role") == ROLE_ADD && n(b, "k") == KIND_LURKER && fl & FL_DORMANT != 0 && n(b, "hp") > 0.0 {
                    let [x, z] = eg_body_place(b, now);
                    mark(x, z, GLYPH_EYE, None);
                }
            }
        }
        for q in list(&spec, "alcoves") {
            mark(n(q, "x"), n(q, "z"), GLYPH_MINE, q.get("y").and_then(Value::as_f64));
        }
    }
    out.truncate(EG_LIGHTS_MAX);
    out
}
