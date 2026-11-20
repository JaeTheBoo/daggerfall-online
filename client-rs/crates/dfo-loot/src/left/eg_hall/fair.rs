//! The fair trail's support readers (`src/net/eliteGates/egFair.js`): the Collapsing Tube's fallen edge, a fall over
//! the void zones, and what holds a body's feet.

use dfo_events::elite::law::eg_wall_fallen_z;
use dfo_events::elite::shape::{eg_poly_in, poly_of, seg_dist};
use serde_json::Value;

use super::span::{
    eg_bridge_of, eg_on_bridge, eg_piece_at, eg_span_pairs_of, Routing, SStep, EG_BODY_R, EG_SET_MARGIN,
};
use super::span::{EG_SPAN_RUN_MPS, EG_WAIT_MAX};
use super::{list, nan, num, text};
use crate::shared::jsmath;

/// A Drop's most (cm).
const EG_DROP_CM: f64 = 450.0;
/// The support's capsule pad (m).
pub const EG_SUPPORT_PAD: f64 = EG_BODY_R;
/// A platform's travel taken this far either side (s).
pub const EG_SUPPORT_LAG_S: f64 = 0.15;
/// Feet stand on a top this far over it (m).
pub const EG_SUPPORT_UP_M: f64 = 0.6;
/// ...and this far under it (m).
pub const EG_SUPPORT_DOWN_M: f64 = 1.0;
/// A climb's hold stands within this of a floor in plan (m).
pub const EG_CLIMB_NEAR_M: f64 = 3.0;
/// A sinking flight's depth (m).
const EG_SINK_GONE_M: f64 = 3.0;
/// The tube's mouth (m).
pub const EG_TUBE_MOUTH_M: f64 = 3.0;
/// How long after the company reaches it a routed hall's tube begins to fall (s).
pub const EG_TUBE_MOUTH_S: f64 = EG_WAIT_MAX + (EG_SET_MARGIN * EG_TUBE_MOUTH_M) / EG_SPAN_RUN_MPS;
/// A fall past a void zone is the void's this far under the floor left (m).
pub const EG_VOID_DROP_M: f64 = EG_DROP_CM / 100.0 + 0.25;
/// What holds a body: nothing.
pub const EG_HOLD_NONE: u8 = 0;
/// An island (still ground but the end plate).
pub const EG_HOLD_ISLAND: u8 = 1;
/// Still ground (the end plate, an alcove).
pub const EG_HOLD_STILL: u8 = 2;
/// A piece.
pub const EG_HOLD_PIECE: u8 = 3;

fn y_on(y: f64, fy: f64) -> bool {
    y <= fy + EG_SUPPORT_UP_M && y >= fy - EG_SUPPORT_DOWN_M
}

/// `egTubeEdge`: THE COLLAPSING TUBE's fallen edge `ms` after its wake.
pub fn eg_tube_edge(tube: &Value, since_wake_ms: f64) -> f64 {
    let start = nan(tube, "start");
    if since_wake_ms < start * 1000.0 {
        return f64::NEG_INFINITY;
    }
    nan(tube, "z0") + nan(tube, "mps") * (since_wake_ms / 1000.0 - start)
}

fn tube_of(spec: &Value) -> Option<&Value> {
    spec.get("tube").filter(|t| crate::shared::js::truthy(Some(t)))
}

/// `egTubeEdgeIn`: the tube's fallen edge (m) at shared ms `t_ms` - a routed hall's from the company at its mouth `tm`,
/// the laws before from the hall's wake `hw`.
pub fn eg_tube_edge_in(spec: &Value, hw: f64, tm: f64, t_ms: f64) -> f64 {
    eg_tube_edge_in_with(spec, hw, tm, t_ms, Routing::of(spec).routed)
}

fn eg_tube_edge_in_with(spec: &Value, hw: f64, tm: f64, t_ms: f64, routed: bool) -> f64 {
    let Some(t) = tube_of(spec) else { return f64::NEG_INFINITY };
    if routed {
        return if tm > 0.0 {
            eg_tube_edge(t, t_ms - tm - (EG_TUBE_MOUTH_S - nan(t, "start")) * 1000.0)
        } else {
            f64::NEG_INFINITY
        };
    }
    if hw > 0.0 {
        eg_tube_edge(t, t_ms - hw)
    } else {
        f64::NEG_INFINITY
    }
}

/// `egStepOffReach`: how far out a body run off an edge carries while it falls `dy` metres.
pub fn eg_step_off_reach(dy: f64) -> f64 {
    EG_SPAN_RUN_MPS * ((2.0 * jsmath::max(0.0, dy)) / 20.0).sqrt() + EG_BODY_R
}

/// `egVoidCrossed`: the void zone a falling stretch from `a` to `b` passes (its index in `spec.voids`), or None.
pub fn eg_void_crossed(spec: &Value, from_y: f64, a: [f64; 3], b: [f64; 3]) -> Option<usize> {
    let v = list(spec, "voids");
    if v.is_empty() || !from_y.is_finite() || !(b[1] < a[1]) {
        return None;
    }
    for (i, q) in v.iter().enumerate() {
        let (y0, y1) = (nan(q, "y0"), nan(q, "y1"));
        if !(from_y > y0 && b[1] <= y1 && a[1] >= y0) {
            continue;
        }
        let pad = eg_step_off_reach(from_y - y0);
        let along = |y: f64| {
            let k = (a[1] - y) / (a[1] - b[1]);
            [a[0] + (b[0] - a[0]) * k, a[2] + (b[2] - a[2]) * k]
        };
        let (y_top, y_foot) = (jsmath::min(a[1], y1), jsmath::max(b[1], y0));
        let poly = poly_of(q.get("poly"));
        for [x, z] in [along(y_top), along(y_foot), [b[0], b[2]]] {
            if eg_poly_in(&poly, x, z, pad) {
                return Some(i);
            }
        }
    }
    None
}

/// `egVoidStep`: one step of a fall over the void zones; `p` the fall's memory (the zone passed). Answers the zone the
/// feet fell into, or None.
pub fn eg_void_step(
    p: &mut Option<usize>,
    spec: &Value,
    from_y: f64,
    a: Option<[f64; 3]>,
    b: [f64; 3],
    held: bool,
) -> Option<usize> {
    if p.is_none() {
        if let Some(a) = a {
            *p = eg_void_crossed(spec, from_y, a, b);
        }
    }
    let hit = if p.is_some() && from_y - b[1] >= EG_VOID_DROP_M { *p } else { None };
    if held || hit.is_some() {
        *p = None;
    }
    hit
}

/// A Spirebridge the room raised: its hall, its gap, from and until (relay ms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Raised {
    /// The hall.
    pub h: f64,
    /// The gap.
    pub g: f64,
    /// From (ms).
    pub from: f64,
    /// Until (ms).
    pub until: f64,
}

fn band_fallen(spec: &Value, b: &Value, z: f64, hw: f64, t_ms: f64, tm: f64, routed: bool) -> bool {
    if !(hw > 0.0) {
        return false;
    }
    let role = text(b, "role");
    let walk_z0 = spec.get("walk").filter(|w| crate::shared::js::truthy(Some(w))).map(|w| nan(w, "z0"));
    (role == "walk" && z < eg_wall_fallen_z(spec.get("variant").and_then(Value::as_str), walk_z0, hw, t_ms))
        || (role == "tube" && tube_of(spec).is_some() && z < eg_tube_edge_in_with(spec, hw, tm, t_ms, routed))
}

/// `egBridgeHolds`: a body on a Spirebridge of this hall standing at relay ms `t_ms`.
pub fn eg_bridge_holds(
    spec: &Value,
    bridges: &[Raised],
    x: f64,
    y: f64,
    z: f64,
    t_ms: f64,
    up: f64,
    down: f64,
    pad: f64,
) -> bool {
    let mut pairs = None;
    for q in bridges {
        if q.h != nan(spec, "h") || !(t_ms >= q.from && t_ms < q.until) {
            continue;
        }
        if !(q.g >= 0.0 && q.g.trunc() == q.g) {
            continue;
        }
        let p = pairs.get_or_insert_with(|| eg_span_pairs_of(spec));
        if eg_on_bridge(eg_bridge_of(spec, q.g as usize, p).as_ref(), x, y, z, up, down, pad) {
            return true;
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn ground_at(spec: &Value, x: f64, y: f64, z: f64, t_s: f64, plan: bool, hw: f64, tm: f64, routed: bool) -> bool {
    let p = EG_SUPPORT_PAD + if plan { EG_CLIMB_NEAR_M } else { 0.0 };
    let on = |fy: Option<f64>| plan || y_on(y, fy.unwrap_or(0.0));
    for d in list(spec, "discs") {
        if jsmath::hypot2(x - nan(d, "x"), z - nan(d, "z")) <= nan(d, "r") + p && on(num(d, "y")) {
            return true;
        }
    }
    for b in list(spec, "bands") {
        if z >= nan(b, "z0") - p
            && z <= nan(b, "z1") + p
            && (x - nan(b, "x")).abs() <= nan(b, "halfW") + p
            && on(num(b, "y"))
            && !band_fallen(spec, b, z, hw, t_s * 1000.0, tm, routed)
        {
            return true;
        }
    }
    for l in list(spec, "lanes") {
        if seg_dist(x, z, nan(l, "ax"), nan(l, "az"), nan(l, "bx"), nan(l, "bz")) <= nan(l, "hw") + p && on(num(l, "y"))
        {
            return true;
        }
    }
    for r in list(spec, "ramps") {
        let (ax, az, bx, bz) = (nan(r, "ax"), nan(r, "az"), nan(r, "bx"), nan(r, "bz"));
        let (dx, dz) = (bx - ax, bz - az);
        let l2 = dx * dx + dz * dz;
        let u = if l2 > 0.0 { jsmath::max(0.0, jsmath::min(1.0, ((x - ax) * dx + (z - az) * dz) / l2)) } else { 0.0 };
        let (y0, y1) = (nan(r, "y0"), nan(r, "y1"));
        if seg_dist(x, z, ax, az, bx, bz) <= nan(r, "hw") + p && on(Some(y0 + (y1 - y0) * u)) {
            return true;
        }
    }
    for hero in list(spec, "heroes") {
        for f in list(hero, "floors") {
            if on(num(f, "y")) && eg_poly_in(&poly_of(f.get("poly")), x, z, p) {
                return true;
            }
        }
    }
    false
}

fn ground_is_end(spec: &Value, x: f64, y: f64, z: f64, plan: bool) -> bool {
    let p = EG_SUPPORT_PAD + if plan { EG_CLIMB_NEAR_M } else { 0.0 };
    let on = |fy: Option<f64>| plan || y_on(y, fy.unwrap_or(0.0));
    for d in list(spec, "discs") {
        if jsmath::hypot2(x - nan(d, "x"), z - nan(d, "z")) <= nan(d, "r") + p && on(num(d, "y")) {
            return text(d, "role") == "end";
        }
    }
    false
}

/// `egSupportAt`: what holds a body's feet at (x, y, z) at shared second `t_s` (EG_HOLD_*).
#[allow(clippy::too_many_arguments)]
pub fn eg_support_at(
    spec: &Value,
    x: f64,
    y: f64,
    z: f64,
    t_s: f64,
    plan: bool,
    hw: f64,
    bridges: &[Raised],
    tm: f64,
) -> u8 {
    let routed = Routing::of(spec).routed;
    if ground_at(spec, x, y, z, t_s, plan, hw, tm, routed) {
        return if ground_is_end(spec, x, y, z, plan) { EG_HOLD_STILL } else { EG_HOLD_ISLAND };
    }
    let p = EG_SUPPORT_PAD + if plan { EG_CLIMB_NEAR_M } else { 0.0 };
    let on = |fy: Option<f64>| plan || y_on(y, fy.unwrap_or(0.0));
    let (up, down) = if plan { (f64::INFINITY, f64::INFINITY) } else { (EG_SUPPORT_UP_M, EG_SUPPORT_DOWN_M) };
    if eg_bridge_holds(spec, bridges, x, y, z, t_s * 1000.0, up, down, p) {
        return EG_HOLD_PIECE;
    }
    for sv in list(spec, "steps") {
        let s = SStep::from_json(sv);
        let fy = num(sv, "y").unwrap_or(0.0);
        let under = if s.kind == "sink" { EG_SINK_GONE_M } else { EG_SUPPORT_DOWN_M };
        if !plan && !(y <= fy + EG_SUPPORT_UP_M && y >= fy - under) {
            continue;
        }
        for t in [t_s - EG_SUPPORT_LAG_S, t_s, t_s + EG_SUPPORT_LAG_S] {
            let q = eg_piece_at(&s, t);
            if !q.solid && !plan {
                continue;
            }
            if (x - (s.x + q.dx)).abs() <= s.w / 2.0 + p && (z - (s.z + q.dz)).abs() <= s.d / 2.0 + p {
                return EG_HOLD_PIECE;
            }
        }
    }
    for a in list(spec, "alcoves") {
        if jsmath::hypot2(x - nan(a, "x"), z - nan(a, "z")) <= 1.8 + p && on(num(a, "y")) {
            return EG_HOLD_STILL;
        }
    }
    EG_HOLD_NONE
}
