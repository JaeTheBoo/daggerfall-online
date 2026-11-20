//! THE ROUTE'S PROOFS, the links' law, ported from `src/net/eliteGates/egRouteProof.js`: a routed hall's road as its
//! legs, each leg's refusal and its seconds at a build, the climbs' pitches and the grip's proof.
//!
//! The relay proves the halls it lays; the client reads the same law to time a crossing (the fair trail's ride) and to
//! say why a way is no way. The climbing motor's numbers are restated here, as the JS restates them.

use serde_json::Value;

use super::route::{num, Compiled};
use crate::js::{jsmath, to_fixed, to_int32, truthy, value_str};

/// `EG_ROUTE_PROOF_LAW`: from this spec law a hall with a route is proven over THE ROUTE.
pub const EG_ROUTE_PROOF_LAW: f64 = 9.0;
/// `EG_CLIMB_MPS`: THE SPAN BUILD's free climb (m/s).
pub const EG_CLIMB_MPS: f64 = ((10.0 + 150.0 - 0.5 * (100.0 - 30.0)) / 39.5 / 3.0) * 0.7;
/// `EG_CLIMB_HANG_M`: a pitch's wall is climbed for its height less this (m).
pub const EG_CLIMB_HANG_M: f64 = 1.8 + 0.04;
/// `EG_CLIMB_START_S`: Forward held against the face this long starts the free climb (s).
pub const EG_CLIMB_START_S: f64 = 0.6;
/// `EG_GRIP_S`: THE GRIP at Climbing 0 with fatigue spent (s).
pub const EG_GRIP_S: f64 = 6.0 * 0.35;
/// `EG_GRIP_REGEN_S`: a whole grip comes back in this with the feet on a floor (s).
pub const EG_GRIP_REGEN_S: f64 = 2.5;
/// `EG_GRIP_SLACK_S`: the proof's margin on the grip (s).
pub const EG_GRIP_SLACK_S: f64 = 0.1;
/// `EG_CLIMB_LEDGE_MIN_M`: a rest ledge stands a body this deep (m).
pub const EG_CLIMB_LEDGE_MIN_M: f64 = 0.8;
/// `EG_FAST_CLIMB_X`: THE FAST BUILD's climb over its run.
pub const EG_FAST_CLIMB_X: f64 = (2.0 * 1.4 * 1.3) / 3.0;
/// `EG_ROUTE_FALL_MAX_M`: a Drop on a proven road falls at most this (m).
pub const EG_ROUTE_FALL_MAX_M: f64 = 5.0;
/// `EG_ROUTE_STAIR_MAX`: a stair rises at most this a metre of plan.
pub const EG_ROUTE_STAIR_MAX: f64 = 1.0;
/// `EG_STAIR_DOWN_X`: THE FAST BUILD runs down a stair at most this many times its run in plan.
pub const EG_STAIR_DOWN_X: f64 = 1.5;
/// `EG_ROUTE_COURSE_SIDE_M`: a span link's pieces stand within this of its line across (m).
pub const EG_ROUTE_COURSE_SIDE_M: f64 = 4.0;
/// `EG_ROUTE_COURSE_RISE_M`: ... and this under and over its ends (m).
pub const EG_ROUTE_COURSE_RISE_M: f64 = 5.0;
/// `EG_ROUTE_CLIMB_NEAR_M`: a climb link's face stands within this of its foot in plan (m).
pub const EG_ROUTE_CLIMB_NEAR_M: f64 = 3.0;
/// `EG_ROUTE_CLIMB_Y_M`: its foot's and lip's heights within this of the link's ends (m).
pub const EG_ROUTE_CLIMB_Y_M: f64 = 0.6;

/// `src/net/eliteGates/egSpanLaw.js EG_FAST_RUN_MPS`: THE FAST BUILD's run (m/s).
pub const EG_FAST_RUN_MPS: f64 = ((100.0 + 150.0) / 39.5) * (1.35 + 100.0 / 200.0) * 1.1;
/// `src/net/eliteGates/egSpanLaw.js EG_JUMP_G`: the law's gravity (m/s/s).
pub const EG_JUMP_G: f64 = 20.0;

fn fin(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}
fn max0(v: f64) -> f64 {
    if v > 0.0 {
        v
    } else {
        0.0
    }
}

/// `egMantleS(rise, skill)`: THE MANTLE's seconds.
pub fn eg_mantle_s(rise: f64, skill: f64) -> f64 {
    (0.25 + 0.22 * jsmath::max(0.0, rise)) * (1.3 - 0.5 * jsmath::min(1.0, jsmath::max(0.0, skill / 100.0)))
}

/// A build the legs are timed at (`B`): its run, its climb, the climb's start, whether it rests on a ledge, its run
/// down a stair over its run, its gravity, and its mantle.
#[derive(Debug, Clone, Copy)]
pub struct Build {
    /// Run (m/s).
    pub run: f64,
    /// Free climb (m/s).
    pub climb: f64,
    /// The free climb's start (s).
    pub start: f64,
    /// Rests on each ledge until the grip is back.
    pub rest: bool,
    /// A stair's run down over the run.
    pub down: f64,
    /// Gravity (m/s/s).
    pub g: f64,
    /// The mantle's seconds over a pitch of so many metres.
    pub mantle: fn(f64) -> f64,
}

fn span_mantle(h: f64) -> f64 {
    eg_mantle_s(jsmath::min(h, EG_CLIMB_HANG_M), 0.0)
}
fn fast_mantle(_: f64) -> f64 {
    eg_mantle_s(0.0, 100.0)
}

/// `src/net/eliteGates/egSpanLaw.js ROUTE_SPAN`: THE SPAN BUILD on the route's links.
pub const ROUTE_SPAN: Build = Build {
    run: dfo_events::elite::span::EG_SPAN_RUN_MPS,
    climb: EG_CLIMB_MPS,
    start: EG_CLIMB_START_S,
    rest: true,
    down: 1.0,
    g: EG_JUMP_G,
    mantle: span_mantle,
};
/// `src/net/eliteGates/egSpanLaw.js ROUTE_FAST`: THE FAST BUILD on them, never slower than a body can be.
pub const ROUTE_FAST: Build = Build {
    run: EG_FAST_RUN_MPS,
    climb: EG_FAST_RUN_MPS * EG_FAST_CLIMB_X,
    start: 0.0,
    rest: false,
    down: EG_STAIR_DOWN_X,
    g: EG_JUMP_G,
    mantle: fast_mantle,
};

/// `egRouted(spec)`: is the hall proven over its route (law 9 on, with a route THE ROUTE reads)?
pub fn eg_routed(spec: &Value, c: &Compiled) -> bool {
    let law = ["law", "v"].iter().find_map(|k| spec.get(*k).filter(|v| !v.is_null())).map_or(0.0, |v| num(Some(v)));
    law >= EG_ROUTE_PROOF_LAW && !c.line
}

/// `segD2`: the squared distance in plan from (x, z) to a segment.
fn seg_d2(x: f64, z: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (dx, dz) = (bx - ax, bz - az);
    let l2 = dx * dx + dz * dz;
    let u = if l2 > 0.0 { jsmath::max(0.0, jsmath::min(1.0, ((x - ax) * dx + (z - az) * dz) / l2)) } else { 0.0 };
    let (ex, ez) = (x - (ax + dx * u), z - (az + dz * u));
    ex * ex + ez * ez
}

fn arr(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// `egRouteClimbOf(spec, link, lo, hi)`: a climb link's climb, the one it names or the nearest face that fits.
pub fn eg_route_climb_of<'a>(spec: &'a Value, link: &Value, lo: [f64; 3], hi: [f64; 3]) -> Option<&'a Value> {
    let all = arr(spec.get("climbs"));
    if let Some(i) = link.get("climb").and_then(Value::as_f64).filter(|i| i.trunc() == *i) {
        if i >= 0.0 && (i as usize) < all.len() && truthy(all.get(i as usize)) {
            return all.get(i as usize);
        }
    }
    let (mut best, mut bd) = (None, EG_ROUTE_CLIMB_NEAR_M * EG_ROUTE_CLIMB_NEAR_M);
    for c in all {
        if !truthy(Some(c)) {
            continue;
        }
        let (Some(y0), Some(y1)) = (fin(c.get("y0")), fin(c.get("y1"))) else { continue };
        if (y0 - lo[1]).abs() > EG_ROUTE_CLIMB_Y_M || (y1 - hi[1]).abs() > EG_ROUTE_CLIMB_Y_M {
            continue;
        }
        let d = seg_d2(lo[0], lo[2], num(c.get("x0")), num(c.get("z0")), num(c.get("x1")), num(c.get("z1")));
        if d <= bd {
            bd = d;
            best = Some(c);
        }
    }
    best
}

/// `egClimbPitches(c)`: a climb's pitches (m, foot to lip) between its foot, its rest ledges and its lip.
pub fn eg_climb_pitches(c: &Value) -> Vec<f64> {
    let (y0, y1) = (num(c.get("y0")), num(c.get("y1")));
    let shallow = fin(c.get("d")).is_some_and(|d| d < EG_CLIMB_LEDGE_MIN_M);
    let mut rests: Vec<f64> = Vec::new();
    if !shallow {
        for y in arr(c.get("ledges")).iter().filter_map(|y| fin(Some(y))) {
            if y > y0 && y < y1 && !rests.contains(&y) {
                rests.push(y);
            }
        }
    }
    dfo_js::sort_by(&mut rests, |a, b| a - b);
    let mut ys = vec![y0];
    ys.extend(rests);
    ys.push(y1);
    ys.windows(2).map(|w| w[1] - w[0]).collect()
}

/// `egPitchWallS(H, climb)`: a pitch's time on the wall (s).
pub fn eg_pitch_wall_s(h: f64, climb: f64) -> f64 {
    max0(h - EG_CLIMB_HANG_M) / climb
}

/// `egClimbGrip(c)`: '' when every pitch is climbed on a fresh grip at Climbing 0 with fatigue spent, else why not.
pub fn eg_climb_grip(c: Option<&Value>) -> String {
    let Some(c) = c.filter(|c| truthy(Some(c))) else { return "a climb with no face to climb".into() };
    if !(num(c.get("y1")) > num(c.get("y0"))) {
        return format!("a climb from {} m to {} m", value_str(c.get("y0")), value_str(c.get("y1")));
    }
    for h in eg_climb_pitches(c) {
        let wall = eg_pitch_wall_s(h, EG_CLIMB_MPS);
        if wall > EG_GRIP_S - EG_GRIP_SLACK_S {
            return format!(
                "a pitch of {} m holds the wall {} s, past the grip at Climbing 0 with fatigue spent ({} s less 0.1)",
                to_fixed(h, 2),
                to_fixed(wall, 2),
                to_fixed(EG_GRIP_S, 1)
            );
        }
    }
    String::new()
}

/// `egRouteSpanSteps(spec, A, B, road)`: the steps a span link crosses, in the hall's count.
pub fn eg_route_span_steps(spec: &Value, a: [f64; 3], b: [f64; 3], road: f64) -> Vec<&Value> {
    let (z0, z1) = (jsmath::min(a[2], b[2]), jsmath::max(a[2], b[2]));
    let y0 = jsmath::min(a[1], b[1]) - EG_ROUTE_COURSE_RISE_M;
    let y1 = jsmath::max(a[1], b[1]) + EG_ROUTE_COURSE_RISE_M;
    let (dz, dx) = (b[2] - a[2], b[0] - a[0]);
    let road_of = |s: &Value| match s.get("road") {
        None | Some(Value::Null) => Some(0.0),
        Some(v) => v.as_f64(),
    };
    let steps = arr(spec.get("steps")).iter().filter(|s| s.is_object());
    let n = |s: &Value, k: &str| num(s.get(k));
    if dz == 0.0 && dx != 0.0 {
        let (x0, x1) = (jsmath::min(a[0], b[0]), jsmath::max(a[0], b[0]));
        return steps
            .filter(|s| {
                road_of(s) == Some(road)
                    && n(s, "hd") % 2.0 == 1.0
                    && n(s, "x") >= x0
                    && n(s, "x") <= x1
                    && n(s, "y") >= y0
                    && n(s, "y") <= y1
                    && (n(s, "z") - a[2]).abs() <= EG_ROUTE_COURSE_SIDE_M
            })
            .collect();
    }
    steps
        .filter(|s| {
            let sz = n(s, "z");
            if road_of(s) != Some(road)
                || n(s, "hd") % 2.0 == 1.0
                || sz < z0
                || sz > z1
                || n(s, "y") < y0
                || n(s, "y") > y1
            {
                return false;
            }
            let x = if dz != 0.0 { a[0] + ((b[0] - a[0]) * (sz - a[2])) / dz } else { a[0] };
            (n(s, "x") - x).abs() <= EG_ROUTE_COURSE_SIDE_M
        })
        .collect()
}

/// A road's leg (`Leg`): one link of its path, taken from the node it is reached at to the next.
#[derive(Debug, Clone)]
pub struct Leg {
    /// The link's number.
    pub i: usize,
    /// Its kind.
    pub kind: String,
    /// Its road (0..2).
    pub road: u8,
    /// Its end as walked from.
    pub from: [f64; 3],
    /// Its end as walked to.
    pub to: [f64; 3],
    /// Its rise (m).
    pub rise: f64,
    /// Its plan (m).
    pub plan: f64,
    /// Its walked length (m).
    pub len: f64,
    /// A climb link's climb.
    pub climb: Option<Value>,
    /// A span link's pieces.
    pub steps: Vec<Value>,
    /// The z it enters its course at.
    pub z0: f64,
    /// The z it leaves it at.
    pub z1: f64,
}

/// `egRouteLegs(spec, road)`: a routed hall's road as its legs. `c` the spec's compiled route.
pub fn eg_route_legs(spec: &Value, c: &Compiled, road: f64) -> Vec<Leg> {
    let r = usize::from(road == 1.0);
    let raw_links = arr(spec.get("route").and_then(|r| r.get("links")));
    c.ways[r]
        .iter()
        .enumerate()
        .map(|(k, &i)| {
            let l = &c.route.links[i];
            let (from, to) = (c.route.nodes[c.paths[r][k]], c.route.nodes[c.paths[r][k + 1]]);
            let (dx, dy, dz) = (to[0] - from[0], to[1] - from[1], to[2] - from[2]);
            let plan = jsmath::sqrt(dx * dx + dz * dz);
            let len = match l.len {
                Some(x) if x >= 0.0 => x,
                _ => jsmath::sqrt(dx * dx + dy * dy + dz * dz),
            };
            let lr = to_int32(l.road.0.unwrap_or(0.0)).clamp(0, 2) as u8;
            let (lo, hi) = if dy >= 0.0 { (from, to) } else { (to, from) };
            let raw = raw_links.get(i).unwrap_or(&Value::Null);
            Leg {
                i,
                kind: l.kind.clone(),
                road: lr,
                from,
                to,
                rise: dy,
                plan,
                len,
                climb: if l.kind == "climb" { eg_route_climb_of(spec, raw, lo, hi).cloned() } else { None },
                steps: if l.kind == "span" {
                    eg_route_span_steps(spec, from, to, f64::from(lr)).into_iter().cloned().collect()
                } else {
                    Vec::new()
                },
                z0: jsmath::min(from[2], to[2]),
                z1: jsmath::max(from[2], to[2]),
            }
        })
        .collect()
}

/// `egRouteRoads(spec)`: the roads a routed hall proves: the main way, and THE FORK's other where it lays its own.
pub fn eg_route_roads(spec: &Value, c: &Compiled) -> Vec<u8> {
    if eg_route_legs(spec, c, 1.0).iter().any(|g| g.road == 1) {
        vec![0, 1]
    } else {
        vec![0]
    }
}

/// `egLegRefusal(g)`: why a leg is no way on a proven road ('' - it is).
pub fn eg_leg_refusal(g: &Leg) -> String {
    let h = g.rise.abs();
    match g.kind.as_str() {
        "walk" | "bridge" | "span" => String::new(),
        "stair" => {
            let plan = jsmath::sqrt(max0(g.len * g.len - h * h));
            if h > EG_ROUTE_STAIR_MAX * plan + 1e-9 {
                format!("a stair of {} m over {} m, steeper than the motor walks", to_fixed(h, 2), to_fixed(plan, 2))
            } else {
                String::new()
            }
        }
        "drop" => {
            if g.rise > 1e-9 {
                "a Drop taken upward".into()
            } else if h > EG_ROUTE_FALL_MAX_M {
                format!("a Drop of {} m, past the 5 m a fall is billed at", to_fixed(h, 2))
            } else {
                String::new()
            }
        }
        "climb" => {
            if g.rise < -1e-9 {
                "a climb taken downward".into()
            } else {
                eg_climb_grip(g.climb.as_ref())
            }
        }
        k => format!("a link of kind '{k}'"),
    }
}

fn pitches_of(g: &Leg) -> Vec<f64> {
    match &g.climb {
        Some(c) => eg_climb_pitches(c),
        None => vec![max0(g.rise)],
    }
}

/// `egClimbSeconds(g, B)`: a climb's seconds at build `b`.
pub fn eg_climb_seconds(g: &Leg, b: &Build) -> f64 {
    let p = pitches_of(g);
    let mut s = g.plan / b.run;
    for (k, &h) in p.iter().enumerate() {
        if k > 0 && b.rest {
            s += (eg_pitch_wall_s(p[k - 1], EG_CLIMB_MPS) / EG_GRIP_S) * EG_GRIP_REGEN_S;
        }
        s += b.start + max0(h - EG_CLIMB_HANG_M) / b.climb + (b.mantle)(h);
    }
    s
}

/// `egLegGripOwed(g)`: the grip a climb's last pitch leaves spent, as the seconds it takes to come back.
pub fn eg_leg_grip_owed(g: &Leg) -> f64 {
    if g.kind != "climb" {
        return 0.0;
    }
    let p = pitches_of(g);
    let last = p.last().copied().unwrap_or(f64::NAN);
    (eg_pitch_wall_s(last, EG_CLIMB_MPS) / EG_GRIP_S) * EG_GRIP_REGEN_S
}

/// `egLegSeconds(g, B)`: a leg's seconds at build `b` by its kind's law.
pub fn eg_leg_seconds(g: &Leg, b: &Build) -> f64 {
    let h = g.rise.abs();
    let fall = jsmath::sqrt((2.0 * h) / b.g);
    match g.kind.as_str() {
        "stair" => {
            let plan = jsmath::sqrt(max0(g.len * g.len - h * h));
            if g.rise >= 0.0 {
                if plan > 0.0 {
                    (plan * plan + h * h) / (plan * b.run)
                } else {
                    f64::INFINITY
                }
            } else {
                jsmath::max(plan / (b.run * b.down), fall)
            }
        }
        "drop" => jsmath::max(g.plan / b.run, fall),
        "climb" => eg_climb_seconds(g, b),
        _ => g.len / b.run,
    }
}
