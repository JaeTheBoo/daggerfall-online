//! THE ROUTE'S PROOFS (`src/net/eliteGates/egRouteProof.js`): a routed hall's roads as legs, each link by its kind's
//! law - a stair the motor walks, a Drop down and unbilled, a climb within the grip - and each leg's seconds.

use serde_json::Value;

use super::route::Route;
use super::{law_of, list, nan, num};
use crate::shared::js::to_fixed;

/// From this spec law a hall with a route is proven over it.
pub const EG_ROUTE_PROOF_LAW: f64 = 9.0;
/// THE SPAN BUILD's free climb (m/s).
pub const EG_CLIMB_MPS: f64 = (10.0 + 150.0 - 0.5 * (100.0 - 30.0)) / 39.5 / 3.0 * 0.7;
/// A pitch's wall is climbed for its height less this (m).
pub const EG_CLIMB_HANG_M: f64 = 1.8 + 0.04;
/// The free climb's start (s).
pub const EG_CLIMB_START_S: f64 = 0.6;
/// The grip at Climbing 0 with fatigue spent (s).
pub const EG_GRIP_S: f64 = 6.0 * 0.35;
/// How long a whole grip takes to come back (s).
pub const EG_GRIP_REGEN_S: f64 = 2.5;
/// The proof's margin on the grip (s).
pub const EG_GRIP_SLACK_S: f64 = 0.1;
/// A rest ledge stands a body this deep (m).
pub const EG_CLIMB_LEDGE_MIN_M: f64 = 0.8;
/// THE FAST BUILD's climb over its run.
pub const EG_FAST_CLIMB_X: f64 = (2.0 * 1.4 * 1.3) / 3.0;
/// A Drop on a proven road falls at most this (m).
pub const EG_ROUTE_FALL_MAX_M: f64 = 5.0;
/// A stair rises at most this a metre of plan.
pub const EG_ROUTE_STAIR_MAX: f64 = 1.0;
/// THE FAST BUILD runs down a stair at most this many times its run.
pub const EG_STAIR_DOWN_X: f64 = 1.5;
/// A span link's course: its pieces within this of its line across (m).
pub const EG_ROUTE_COURSE_SIDE_M: f64 = 4.0;
/// ...and this under and over its ends (m).
pub const EG_ROUTE_COURSE_RISE_M: f64 = 5.0;
/// A climb link's face stands within this of its foot in plan (m).
pub const EG_ROUTE_CLIMB_NEAR_M: f64 = 3.0;
/// A climb's foot and lip within this of the link's ends' heights (m).
pub const EG_ROUTE_CLIMB_Y_M: f64 = 0.6;

fn max0(v: f64) -> f64 {
    if v > 0.0 {
        v
    } else {
        0.0
    }
}

/// `egMantleS`: the mantle's seconds.
pub fn eg_mantle_s(rise: f64, skill: f64) -> f64 {
    (0.25 + 0.22 * rise.max(0.0)) * (1.3 - 0.5 * (skill / 100.0).max(0.0).min(1.0))
}

/// `egRouted`: is hall `spec` proven over its route.
pub fn eg_routed(spec: &Value) -> bool {
    law_of(spec) >= EG_ROUTE_PROOF_LAW && !Route::of(spec).line
}

/// `egRouted` with the route already compiled.
pub fn routed_with(spec: &Value, r: &Route) -> bool {
    law_of(spec) >= EG_ROUTE_PROOF_LAW && !r.line
}

fn seg_d2(x: f64, z: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (dx, dz) = (bx - ax, bz - az);
    let l2 = dx * dx + dz * dz;
    let u = if l2 > 0.0 { (((x - ax) * dx + (z - az) * dz) / l2).min(1.0).max(0.0) } else { 0.0 };
    let (ex, ez) = (x - (ax + dx * u), z - (az + dz * u));
    ex * ex + ez * ez
}

/// `egRouteClimbOf`: a climb link's climb (the one it names, else the nearest whose face its foot stands by).
pub fn eg_route_climb_of(spec: &Value, climb: Option<f64>, lo: [f64; 3], hi: [f64; 3]) -> Option<Value> {
    let all = list(spec, "climbs");
    if let Some(c) = climb {
        if c.trunc() == c && c.is_finite() && c >= 0.0 {
            if let Some(v) = all.get(c as usize).filter(|v| crate::shared::js::truthy(Some(v))) {
                return Some(v.clone());
            }
        }
    }
    let mut best = None;
    let mut bd = EG_ROUTE_CLIMB_NEAR_M * EG_ROUTE_CLIMB_NEAR_M;
    for c in all {
        if !c.is_object() {
            continue;
        }
        let (y0, y1) = (num(c, "y0"), num(c, "y1"));
        let (Some(y0), Some(y1)) = (y0, y1) else { continue };
        if !y0.is_finite() || !y1.is_finite() {
            continue;
        }
        if (y0 - lo[1]).abs() > EG_ROUTE_CLIMB_Y_M || (y1 - hi[1]).abs() > EG_ROUTE_CLIMB_Y_M {
            continue;
        }
        let d = seg_d2(lo[0], lo[2], nan(c, "x0"), nan(c, "z0"), nan(c, "x1"), nan(c, "z1"));
        if d <= bd {
            bd = d;
            best = Some(c.clone());
        }
    }
    best
}

/// `egClimbPitches`: a climb's pitches (m, foot to lip).
pub fn eg_climb_pitches(c: &Value) -> Vec<f64> {
    let (y0, y1) = (nan(c, "y0"), nan(c, "y1"));
    let d = num(c, "d");
    let mut rests: Vec<f64> = if d.is_some_and(|d| d.is_finite() && d < EG_CLIMB_LEDGE_MIN_M) {
        vec![]
    } else {
        list(c, "ledges").iter().filter_map(Value::as_f64).filter(|y| y.is_finite() && *y > y0 && *y < y1).collect()
    };
    let mut seen: Vec<f64> = Vec::new();
    rests.retain(|y| {
        if seen.contains(y) {
            false
        } else {
            seen.push(*y);
            true
        }
    });
    rests.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut ys = vec![y0];
    ys.extend(rests);
    ys.push(y1);
    ys.windows(2).map(|w| w[1] - w[0]).collect()
}

/// `egPitchWallS`: a pitch's time on the wall (s).
pub fn eg_pitch_wall_s(h: f64, climb: f64) -> f64 {
    max0(h - EG_CLIMB_HANG_M) / climb
}

/// `egClimbGrip`: '' when every pitch is climbed on a fresh grip, else why not.
pub fn eg_climb_grip(c: Option<&Value>) -> String {
    let Some(c) = c else { return "a climb with no face to climb".into() };
    let (y0, y1) = (nan(c, "y0"), nan(c, "y1"));
    if !(y1 > y0) {
        return format!(
            "a climb from {} m to {} m",
            crate::shared::js::value_to_string(c.get("y0").unwrap_or(&Value::Null)),
            crate::shared::js::value_to_string(c.get("y1").unwrap_or(&Value::Null))
        );
    }
    for h in eg_climb_pitches(c) {
        let wall = eg_pitch_wall_s(h, EG_CLIMB_MPS);
        if wall > EG_GRIP_S - EG_GRIP_SLACK_S {
            return format!(
                "a pitch of {} m holds the wall {} s, past the grip at Climbing 0 with fatigue spent ({} s less {})",
                to_fixed(h, 2),
                to_fixed(wall, 2),
                to_fixed(EG_GRIP_S, 1),
                crate::shared::js::number_to_string(EG_GRIP_SLACK_S)
            );
        }
    }
    String::new()
}

/// A road's leg: one link of its path, from the node it is reached at to the next.
#[derive(Clone, Debug)]
pub struct Leg {
    /// The link's number.
    pub i: usize,
    /// Its kind.
    pub kind: String,
    /// Its road (0..2).
    pub road: u8,
    /// Where it is entered.
    pub from: [f64; 3],
    /// Where it is left.
    pub to: [f64; 3],
    /// Its rise.
    pub rise: f64,
    /// Its plan.
    pub plan: f64,
    /// Its walked length.
    pub len: f64,
    /// A climb link's climb.
    pub climb: Option<Value>,
    /// A span link's pieces (the spec's own steps).
    pub steps: Vec<Value>,
    /// The z it enters its course at.
    pub z0: f64,
    /// The z it leaves it at.
    pub z1: f64,
}

/// `egRouteSpanSteps`: the steps a span link crosses.
pub fn eg_route_span_steps(spec: &Value, a: [f64; 3], b: [f64; 3], road: f64) -> Vec<Value> {
    let (z0, z1) = (a[2].min(b[2]), a[2].max(b[2]));
    let (y0, y1) = (a[1].min(b[1]) - EG_ROUTE_COURSE_RISE_M, a[1].max(b[1]) + EG_ROUTE_COURSE_RISE_M);
    let (dz, dx) = (b[2] - a[2], b[0] - a[0]);
    let steps = list(spec, "steps");
    let road_of = |s: &Value| num(s, "road").unwrap_or(0.0);
    let odd = |s: &Value| nan(s, "hd") % 2.0 == 1.0;
    if dz == 0.0 && dx != 0.0 {
        let (x0, x1) = (a[0].min(b[0]), a[0].max(b[0]));
        return steps
            .iter()
            .filter(|s| {
                let (sx, sy, sz) = (nan(s, "x"), nan(s, "y"), nan(s, "z"));
                road_of(s) == road
                    && odd(s)
                    && sx >= x0
                    && sx <= x1
                    && sy >= y0
                    && sy <= y1
                    && (sz - a[2]).abs() <= EG_ROUTE_COURSE_SIDE_M
            })
            .cloned()
            .collect();
    }
    steps
        .iter()
        .filter(|s| {
            let (sx, sy, sz) = (nan(s, "x"), nan(s, "y"), nan(s, "z"));
            if road_of(s) != road || odd(s) || sz < z0 || sz > z1 || sy < y0 || sy > y1 {
                return false;
            }
            let x = if dz != 0.0 { a[0] + ((b[0] - a[0]) * (sz - a[2])) / dz } else { a[0] };
            (sx - x).abs() <= EG_ROUTE_COURSE_SIDE_M
        })
        .cloned()
        .collect()
}

/// `egRouteLegs`: both roads' legs of a routed hall (`[road 0, road 1]`).
pub fn eg_route_legs(spec: &Value, r: &Route) -> [Vec<Leg>; 2] {
    let leg = |road: usize| -> Vec<Leg> {
        r.ways[road]
            .iter()
            .enumerate()
            .map(|(k, &i)| {
                let l = &r.data.links[i];
                let from = r.data.nodes[r.paths[road][k]];
                let to = r.data.nodes[r.paths[road][k + 1]];
                let (dx, dy, dz) = (to[0] - from[0], to[1] - from[1], to[2] - from[2]);
                let plan = (dx * dx + dz * dz).sqrt();
                let len = if l.len.is_finite() && l.len >= 0.0 { l.len } else { (dx * dx + dy * dy + dz * dz).sqrt() };
                let lr = crate::shared::js::to_int32(l.road).clamp(0, 2) as u8;
                let (lo, hi) = if dy >= 0.0 { (from, to) } else { (to, from) };
                Leg {
                    i,
                    kind: l.kind.clone(),
                    road: lr,
                    from,
                    to,
                    rise: dy,
                    plan,
                    len,
                    climb: if l.kind == "climb" { eg_route_climb_of(spec, l.climb, lo, hi) } else { None },
                    steps: if l.kind == "span" { eg_route_span_steps(spec, from, to, f64::from(lr)) } else { vec![] },
                    z0: from[2].min(to[2]),
                    z1: from[2].max(to[2]),
                }
            })
            .collect()
    };
    [leg(0), leg(1)]
}

/// `egRouteRoads`: the roads a routed hall proves.
pub fn eg_route_roads(legs: &[Vec<Leg>; 2]) -> Vec<u8> {
    if legs[1].iter().any(|g| g.road == 1) {
        vec![0, 1]
    } else {
        vec![0]
    }
}

/// `egLegRefusal`: why a leg is no way on a proven road ('' - it is).
pub fn eg_leg_refusal(g: &Leg) -> String {
    let h = g.rise.abs();
    match g.kind.as_str() {
        "walk" | "bridge" | "span" => String::new(),
        "stair" => {
            let plan = max0(g.len * g.len - h * h).sqrt();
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
                format!("a Drop of {} m, past the {} m a fall is billed at", to_fixed(h, 2), EG_ROUTE_FALL_MAX_M)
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

/// A build on the route's links: its run, climb, climb start, rest, run down a stair, gravity and mantle.
#[derive(Clone, Copy, Debug)]
pub struct RouteBuild {
    /// Its run (m/s).
    pub run: f64,
    /// Its free climb (m/s).
    pub climb: f64,
    /// Its climb's start (s).
    pub start: f64,
    /// Whether it rests on each ledge.
    pub rest: bool,
    /// Its run down a stair over its run.
    pub down: f64,
    /// Gravity.
    pub g: f64,
    /// Whether its mantle is THE SPAN BUILD's (from the hang's reach, Climbing 0) or the quickest.
    pub slow_mantle: bool,
}

impl RouteBuild {
    fn mantle(&self, h: f64) -> f64 {
        if self.slow_mantle {
            eg_mantle_s(h.min(EG_CLIMB_HANG_M), 0.0)
        } else {
            eg_mantle_s(0.0, 100.0)
        }
    }
}

/// `egClimbSeconds`.
pub fn eg_climb_seconds(g: &Leg, b: &RouteBuild) -> f64 {
    let p = g.climb.as_ref().map_or_else(|| vec![max0(g.rise)], eg_climb_pitches);
    let mut s = g.plan / b.run;
    for (k, &h) in p.iter().enumerate() {
        if k > 0 && b.rest {
            s += (eg_pitch_wall_s(p[k - 1], EG_CLIMB_MPS) / EG_GRIP_S) * EG_GRIP_REGEN_S;
        }
        s += b.start + max0(h - EG_CLIMB_HANG_M) / b.climb + b.mantle(h);
    }
    s
}

/// `egLegGripOwed`.
pub fn eg_leg_grip_owed(g: &Leg) -> f64 {
    if g.kind != "climb" {
        return 0.0;
    }
    let p = g.climb.as_ref().map_or_else(|| vec![max0(g.rise)], eg_climb_pitches);
    (eg_pitch_wall_s(p[p.len() - 1], EG_CLIMB_MPS) / EG_GRIP_S) * EG_GRIP_REGEN_S
}

/// `egLegSeconds`.
pub fn eg_leg_seconds(g: &Leg, b: &RouteBuild) -> f64 {
    let h = g.rise.abs();
    let fall = ((2.0 * h) / b.g).sqrt();
    match g.kind.as_str() {
        "stair" => {
            let plan = max0(g.len * g.len - h * h).sqrt();
            if g.rise >= 0.0 {
                if plan > 0.0 {
                    (plan * plan + h * h) / (plan * b.run)
                } else {
                    f64::INFINITY
                }
            } else {
                (plan / (b.run * b.down)).max(fall)
            }
        }
        "drop" => (g.plan / b.run).max(fall),
        "climb" => eg_climb_seconds(g, b),
        _ => g.len / b.run,
    }
}
