//! The union floor, in time (`src/net/eliteGates/egFloor.js`): whether a new blow, with the landings already pending on a
//! member, would leave the member no floor to stand on; the fight's zones and the place's hazards as landings of that
//! set; and how near a point stands to a blow. The relay holds the blows; the page that hosts a fight runs the same
//! search, and Watchfire's warning reads `eg_blow_near`.
//!
//! A pending landing is the JSON the fight keeps (`{ s, at, sp, ch, o, i, y?, on? }`).

use serde_json::{json, Map, Value};

use dfo_events::elite::floor::{eg_bears, eg_by_height};
use dfo_events::elite::frag::{eg_hazard, eg_hazard_parts, Hazard};
use dfo_events::elite::law::{eg_vent_at, Vent, EG_VENT_FIRE_MS};
use dfo_events::elite::shape::{eg_in_blow, eg_in_shape, seg_dist, Blow, Shape, EG_ESCAPE_MPS, EG_REACT_S};
use dfo_motor::jsmath;

use crate::net::v::{arr, n, num};

/// `EG_UNION_HOLD_TICKS`.
pub const EG_UNION_HOLD_TICKS: f64 = 4.0;
/// `EG_UNION_CELL` (m).
pub const EG_UNION_CELL: f64 = 1.0;
/// `EG_UNION_R` (m).
pub const EG_UNION_R: f64 = 30.0;
/// `EG_PLACE_STEP_MS`.
pub const EG_PLACE_STEP_MS: f64 = 100.0;

/// A point's fight floor.
pub type OnFloor<'a> = &'a dyn Fn(f64, f64) -> bool;

fn truthy(v: Option<&Value>) -> bool {
    crate::js::truthy(v)
}

/// `egHavenCheck`: a CHECK every stamp of which is 'h', naming no member.
pub fn eg_haven_check(b: Option<&Value>) -> bool {
    let Some(b) = b.filter(|b| truthy(Some(b))) else { return false };
    truthy(b.get("ch"))
        && !truthy(b.get("on"))
        && arr(b.get("s"))
            .is_some_and(|s| !s.is_empty() && s.iter().all(|x| x.get(0).and_then(Value::as_str) == Some("h")))
}

fn shape(v: Option<&Value>) -> Option<Shape> {
    v.and_then(Shape::from_json)
}

fn emptied(list: &[Value], px: f64, pz: f64, now: f64, on_floor: OnFloor, burns: &[Value]) -> bool {
    let mut blows: Vec<&Value> = list
        .iter()
        .filter(|b| {
            truthy(Some(b))
                && (!truthy(b.get("ch")) || eg_haven_check(Some(b)))
                && n(b.get("at")).is_some_and(|at| at > now)
        })
        .collect();
    if blows.is_empty() {
        return false;
    }
    dfo_js::sort_by(&mut blows, |a, b| {
        ({
            let (x, y) = (n(a.get("at")).unwrap_or(0.0), n(b.get("at")).unwrap_or(0.0));
            x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
        }) as i8 as f64
    });
    let c = EG_UNION_CELL;
    let r = (EG_UNION_R / c).ceil() as i64;
    let side = (2 * r + 1) as usize;
    let ix = |i: i64, j: i64| ((i + r) as usize) * side + (j + r) as usize;
    let mut floor = vec![false; side * side];
    for i in -r..=r {
        for j in -r..=r {
            if i * i + j * j <= r * r && on_floor(px + i as f64 * c, pz + j as f64 * c) {
                floor[ix(i, j)] = true;
            }
        }
    }
    let mut set = vec![false; side * side];
    set[ix(0, 0)] = true;
    let mut t = now;
    let burn_shapes: Vec<(f64, f64, Option<Shape>)> = burns
        .iter()
        .map(|z| (n(z.get("from")).unwrap_or(f64::NAN), n(z.get("until")).unwrap_or(f64::NAN), shape(z.get("s"))))
        .collect();
    for b in blows {
        let at = n(b.get("at")).unwrap_or(f64::NAN);
        let m = EG_ESCAPE_MPS * jsmath::max(0.0, (at - t) / 1000.0 - EG_REACT_S);
        let steps = jsmath::max(0.0, jsmath::floor(m / c)) as i64;
        for k in 0..steps {
            let mut nx = set.clone();
            for i in -r..=r {
                for j in -r..=r {
                    if !set[ix(i, j)] {
                        continue;
                    }
                    for di in -1..=1 {
                        for dj in -1..=1 {
                            let (a, bb) = (i + di, j + dj);
                            if a < -r || a > r || bb < -r || bb > r {
                                continue;
                            }
                            let q = ix(a, bb);
                            if floor[q] && (di == 0 || dj == 0 || k % 3 != 2) {
                                nx[q] = true;
                            }
                        }
                    }
                }
            }
            set = nx;
        }
        t = at;
        let blow = Blow::from_json(b);
        let lit: Vec<&Option<Shape>> =
            burn_shapes.iter().filter(|(from, until, _)| *from <= at && *until > at).map(|(_, _, s)| s).collect();
        let mut any = false;
        for i in -r..=r {
            for j in -r..=r {
                let q = ix(i, j);
                if !set[q] {
                    continue;
                }
                let (x, z) = (px + i as f64 * c, pz + j as f64 * c);
                if eg_in_blow(Some(&blow), x, z) || lit.iter().any(|s| eg_in_shape(s.as_ref(), x, z)) {
                    set[q] = false;
                } else {
                    any = true;
                }
            }
        }
        if !any {
            return true;
        }
    }
    false
}

/// `egUnionHolds`: whether blow `next`, with `pending`, would leave a member at (px, pz) at `now` no floor - and is
/// what empties it. `burns` the ground burning; `next_burns` the ground the new blow leaves burning.
#[allow(clippy::too_many_arguments)]
pub fn eg_union_holds(
    pending: &[Value],
    next: Option<&Value>,
    px: f64,
    pz: f64,
    now: f64,
    on_floor: OnFloor,
    burns: &[Value],
    next_burns: &[Value],
) -> bool {
    let Some(next) = next.filter(|b| truthy(Some(b))) else { return false };
    if truthy(next.get("ch")) {
        return false;
    }
    let mut with: Vec<Value> = pending.to_vec();
    with.push(next.clone());
    let all_burns: Vec<Value> = if next_burns.is_empty() { burns.to_vec() } else { [burns, next_burns].concat() };
    if !emptied(&with, px, pz, now, on_floor, &all_burns) {
        return false;
    }
    let without: Vec<Value> = if burns.is_empty() {
        pending.to_vec()
    } else {
        let mut w = pending.to_vec();
        w.push(json!({ "s": [], "at": next.get("at").cloned().unwrap_or(Value::Null) }));
        w
    };
    !emptied(&without, px, pz, now, on_floor, burns)
}

fn on_zone_floor(z: &Value, y: f64) -> bool {
    match n(z.get("y")).filter(|v| v.is_finite()) {
        None => true,
        Some(zy) => eg_bears(zy, y),
    }
}

/// `egZoneLandings`: the burning or fallen ground told that comes down in (now, until], each a pending landing at its
/// onset.
pub fn eg_zone_landings(zones: Option<&Value>, now: f64, until: f64) -> Vec<Value> {
    arr(zones)
        .into_iter()
        .flatten()
        .filter(|z| {
            let kind = z.get("kind").and_then(Value::as_str);
            let (from, till) = (n(z.get("from")).unwrap_or(f64::NAN), n(z.get("until")).unwrap_or(f64::NAN));
            matches!(kind, Some("burn" | "void")) && from > now && from <= until && till > from
        })
        .map(|z| {
            let from = n(z.get("from")).unwrap_or(f64::NAN);
            let mut m = Map::new();
            m.insert("s".into(), json!([z.get("s").cloned().unwrap_or(Value::Null)]));
            m.insert("at".into(), num(from));
            m.insert("sp".into(), num(n(z.get("until")).unwrap_or(f64::NAN) - from));
            m.insert("ch".into(), json!(0));
            m.insert("o".into(), json!(0));
            m.insert("i".into(), json!(0));
            if let Some(y) = n(z.get("y")).filter(|y| y.is_finite()) {
                m.insert("y".into(), num(y));
            }
            Value::Object(m)
        })
        .collect()
}

/// `egFloorLess`: the member's fight floor less the voids standing over (now, until] on its own floor.
pub fn eg_floor_less<'a>(
    on_floor: OnFloor<'a>,
    zones: Option<&Value>,
    now: f64,
    until: f64,
    y: f64,
) -> Box<dyn Fn(f64, f64) -> bool + 'a> {
    let gone: Vec<Option<Shape>> = arr(zones)
        .into_iter()
        .flatten()
        .filter(|z| {
            z.get("kind").and_then(Value::as_str) == Some("void")
                && n(z.get("from")).is_some_and(|f| f <= until)
                && n(z.get("until")).is_some_and(|u| u > now)
                && on_zone_floor(z, y)
        })
        .map(|z| shape(z.get("s")))
        .collect();
    Box::new(move |x, z| on_floor(x, z) && !gone.iter().any(|s| eg_in_shape(s.as_ref(), x, z)))
}

/// `egBurnsIn`: the burning zones standing at some instant of (now, until] on the member's floor.
pub fn eg_burns_in(zones: Option<&Value>, now: f64, until: f64, y: f64) -> Vec<Value> {
    arr(zones)
        .into_iter()
        .flatten()
        .filter(|z| {
            z.get("kind").and_then(Value::as_str) == Some("burn")
                && n(z.get("from")).is_some_and(|f| f <= until)
                && n(z.get("until")).is_some_and(|u| u > now)
                && on_zone_floor(z, y)
        })
        .cloned()
        .collect()
}

fn vent_of(v: &Value) -> Vent {
    let g = |k: &str| n(v.get(k)).unwrap_or(f64::NAN);
    Vent { x: g("x"), z: g("z"), d: g("d"), half_w: g("halfW"), cycle: g("cycle"), phase: g("phase") }
}

/// `egPlaceLandings`: the place's own landings on hall `spec`'s fight floors in (now, until]: a Rampart vent's every
/// eruption, and each fragment hazard's live parts aimed at a fight floor.
pub fn eg_place_landings(spec: Option<&Value>, woke_at: f64, now: f64, until: f64) -> Vec<Value> {
    let mut out = Vec::new();
    let Some(spec) = spec.filter(|s| truthy(Some(s))) else { return out };
    if !(until > now) {
        return out;
    }
    if woke_at > 0.0 {
        for vj in arr(spec.get("vents")).into_iter().flatten() {
            let v = vent_of(vj);
            if !(v.cycle > 0.0) {
                continue;
            }
            let first = woke_at - v.phase + v.cycle - EG_VENT_FIRE_MS;
            let mut k = jsmath::max(0.0, jsmath::ceil((now - first) / v.cycle));
            loop {
                let at = first + k * v.cycle;
                if at > until || at.is_nan() {
                    break;
                }
                if at > now && at >= woke_at && eg_vent_at(&v, woke_at, at).st == "fire" {
                    let stamp = json!(["l", num(v.x - v.half_w), num(v.z), num(v.x + v.half_w), num(v.z), num(v.d)]);
                    out.push(json!({ "s": [stamp], "at": num(at), "sp": EG_VENT_FIRE_MS, "ch": 0, "o": 0, "i": 0 }));
                }
                k += 1.0;
            }
        }
    }
    let law = n(spec.get("law")).or_else(|| n(spec.get("v"))).unwrap_or(0.0);
    let by_height = eg_by_height(law);
    for hj in arr(spec.get("hazards")).into_iter().flatten() {
        let hz = Hazard::from_json(hj);
        let Some(l) = eg_hazard(&hz.kind) else { continue };
        if l.aim != "fight" || hz.kind == "wisp" {
            continue;
        }
        let mut seen: Vec<String> = Vec::new();
        let mut t = now + EG_PLACE_STEP_MS;
        while t <= until {
            for p in eg_hazard_parts(&hz, t / 1000.0) {
                if p.st != "live" || seen.contains(&p.key) || matches!(p.sh, Shape::All) {
                    continue;
                }
                seen.push(p.key.clone());
                let mut m = Map::new();
                m.insert("s".into(), json!([p.sh.to_json()]));
                m.insert("at".into(), num(t));
                m.insert("sp".into(), num(l.live));
                m.insert("ch".into(), json!(if matches!(p.sh, Shape::Out(_)) { 1 } else { 0 }));
                m.insert("o".into(), json!(0));
                m.insert("i".into(), json!(0));
                if by_height {
                    m.insert("y".into(), num(hz.y.unwrap_or(0.0)));
                }
                out.push(Value::Object(m));
            }
            t += EG_PLACE_STEP_MS;
        }
    }
    out
}

/// `egStampDist`: the least distance from (x, z) to a stamp's ground (0 inside it).
pub fn eg_stamp_dist(s: Option<&Value>, x: f64, z: f64) -> f64 {
    let Some(a) = s.and_then(Value::as_array) else { return f64::INFINITY };
    let g = |i: usize| a.get(i).map_or(f64::NAN, |v| crate::js::to_number(Some(v)));
    match a.first().and_then(Value::as_str) {
        Some("d") => jsmath::max(0.0, jsmath::hypot2(x - g(1), z - g(2)) - g(3)),
        Some("l") => jsmath::max(0.0, seg_dist(x, z, g(1), g(2), g(3), g(4)) - g(5) / 2.0),
        Some("c") => jsmath::max(0.0, jsmath::hypot2(x - g(1), z - g(2)) - g(4)),
        Some("r") => {
            let d = jsmath::hypot2(x - g(1), z - g(2));
            if d < g(3) {
                g(3) - d
            } else {
                jsmath::max(0.0, d - g(4))
            }
        }
        Some("a" | "h") => 0.0,
        _ => f64::INFINITY,
    }
}

/// `egBlowNear`: the least distance from (x, z) to any of a blow's stamps.
pub fn eg_blow_near(blow: Option<&Value>, x: f64, z: f64) -> f64 {
    arr(blow.and_then(|b| b.get("s")))
        .into_iter()
        .flatten()
        .map(|s| eg_stamp_dist(Some(s), x, z))
        .fold(f64::INFINITY, jsmath::min)
}
