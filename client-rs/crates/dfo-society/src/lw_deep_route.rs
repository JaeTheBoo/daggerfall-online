//! The dive's route (`src/systems/livingWorld/deepRoute.js`): where a company is inside the dungeon it went down
//! into, minute by minute, and what it leaves behind. Pure over the dungeon's markers (the host's, read from its
//! blocks while the player is in it) and the dive: every reader's company works the same rooms in the same order.

use crate::lw_day_plan::DAY_MIN;
use crate::lw_seed::{lw_rng, lw_seed, roll_int, text_seed};
use crate::lw_trips::Trip;
use crate::town_js::{hypot, text_order};
use dfo_sheet::js::{max, min, number_to_string, round};

/// The markers that are stops: the editor's random foe and random treasure (archive 199's records).
pub const STOP_FOE: f64 = 15.0;
pub const STOP_TREASURE: f64 = 19.0;
/// Minutes at a stop: a foe's (by its seed), a treasure's.
pub const DEEP_FOE_MIN: [f64; 2] = [25.0, 40.0];
pub const DEEP_TREASURE_MIN: f64 = 10.0;
/// The walk inside: the floor distance times this, at this many units a minute.
pub const DEEP_DETOUR: f64 = 1.6;
pub const DEEP_WALK_M: f64 = 30.0;
/// The share of dives that meet a fight of the deep's, and its minutes.
pub const DEEP_RISK: f64 = 0.5;
pub const DEEP_FIGHT_MIN: f64 = 20.0;
/// What a dive passed stands cleared this long after.
pub const DIVE_CLEAR_MIN: f64 = DAY_MIN;
const DEEP: f64 = 0x64656570 as f64;

/// A dungeon block's marker as the build reads it (`archive` 0 for an editor marker).
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub archive: f64,
    pub record: f64,
    pub position: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub load_id: Option<f64>,
}

/// A dungeon block: its origin, whether the dungeon is entered by it, and its markers.
#[derive(Clone, Debug, PartialEq)]
pub struct DeepBlock {
    pub origin_x: f64,
    pub origin_z: f64,
    pub is_starting_block: bool,
    pub markers: Vec<Marker>,
}

/// A stop: `key` `<block>:<marker position>`, `kind` `foe` or `treasure`, the dungeon's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub key: String,
    pub kind: &'static str,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub block: usize,
    pub load_id: f64,
}

/// A point inside (`y` its floor, where known).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeepPoint {
    pub x: f64,
    pub z: f64,
    pub y: Option<f64>,
}

/// A stop of the reach: in, out, and whether a fight is fought there.
#[derive(Clone, Debug, PartialEq)]
pub struct Leg {
    pub stop: Stop,
    pub t_in: f64,
    pub t_out: f64,
    pub fight: bool,
}

/// A dive's timeline: its reach, its entry, its way out (from, to, path) and its first minute.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub legs: Vec<Leg>,
    pub entry: DeepPoint,
    pub out_t0: f64,
    pub out_t1: f64,
    pub path: Vec<DeepPoint>,
    pub t0: f64,
}

/// `stopsOf(blocks, side, entry)`: the stops in the order a company works them.
pub fn stops_of(blocks: &[DeepBlock], side: f64, entry: Option<(f64, f64)>) -> Vec<Stop> {
    if blocks.is_empty() {
        return Vec::new();
    }
    let grid: Vec<(f64, f64)> = blocks.iter().map(|b| (round(b.origin_x / side), round(b.origin_z / side))).collect();
    let in_block: Vec<Vec<Stop>> = blocks
        .iter()
        .enumerate()
        .map(|(bi, b)| {
            b.markers
                .iter()
                .filter(|m| m.archive == 0.0 && (m.record == STOP_FOE || m.record == STOP_TREASURE))
                .map(|m| Stop {
                    key: format!("{bi}:{}", number_to_string(m.position)),
                    kind: if m.record == STOP_FOE { "foe" } else { "treasure" },
                    x: m.x + b.origin_x,
                    y: m.y,
                    z: m.z + b.origin_z,
                    block: bi,
                    load_id: m.load_id.unwrap_or(0.0),
                })
                .collect()
        })
        .collect();
    let start = blocks.iter().find(|b| b.is_starting_block).unwrap_or(&blocks[0]);
    let from = entry.unwrap_or((start.origin_x + side / 2.0, start.origin_z + side / 2.0));
    let first = blocks
        .iter()
        .position(|b| {
            from.0 >= b.origin_x && from.0 < b.origin_x + side && from.1 >= b.origin_z && from.1 < b.origin_z + side
        })
        .unwrap_or(0);
    let mut order = vec![first];
    let mut seen = vec![false; blocks.len()];
    seen[first] = true;
    let mut i = 0;
    while i < order.len() {
        let g = grid[order[i]];
        for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            if let Some(j) = (0..grid.len()).find(|&k| !seen[k] && grid[k].0 == g.0 + dx && grid[k].1 == g.1 + dz) {
                seen[j] = true;
                order.push(j);
            }
        }
        i += 1;
    }
    for (k, s) in seen.iter().enumerate() {
        if !s {
            order.push(k);
        }
    }
    let mut out = Vec::new();
    let mut at = from;
    for bi in order {
        let mut left = in_block[bi].clone();
        while !left.is_empty() {
            let mut best = 0;
            for i in 1..left.len() {
                let d = hypot(left[i].x - at.0, left[i].z - at.1) - hypot(left[best].x - at.0, left[best].z - at.1);
                if d < -1e-9 || (d.abs() <= 1e-9 && text_order(&left[i].key, &left[best].key).is_lt()) {
                    best = i;
                }
            }
            let s = left.remove(best);
            at = (s.x, s.z);
            out.push(s);
        }
    }
    out
}

/// `deepFightOf(trip)`: the deep's fight of a dive with no fated death met inside: its place among the reach's foe
/// stops (a fraction), or none.
pub fn deep_fight_of(trip: &Trip) -> Option<f64> {
    if trip.enc.as_ref().is_some_and(|e| e.inside) {
        return None;
    }
    let mut rng = lw_rng(&[f64::from(text_seed(&trip.id)), DEEP]);
    (rng.next_f64() < DEEP_RISK).then(|| rng.next_f64())
}

/// `stopDwellOf(s)`: a stop's minutes.
pub fn stop_dwell_of(s: &Stop) -> f64 {
    if s.kind == "foe" {
        roll_int(&mut lw_rng(&[f64::from(text_seed(&s.key)), DEEP]), DEEP_FOE_MIN[0], DEEP_FOE_MIN[1])
    } else {
        DEEP_TREASURE_MIN
    }
}

fn walk_min(a: (f64, f64), b: (f64, f64)) -> f64 {
    (hypot(a.0 - b.0, a.1 - b.1) * DEEP_DETOUR) / DEEP_WALK_M
}

/// `routeOf(stops, entry, trip)`: a dive's timeline over a dungeon's stops, or none for a trip that is no dive.
pub fn route_of(stops: &[Stop], entry: DeepPoint, trip: &Trip) -> Option<Route> {
    let [d0, d1] = trip.dive?;
    let mid = d0 + (d1 - d0) / 2.0;
    let fight_at = deep_fight_of(trip);
    let mut legs: Vec<Leg> = Vec::new();
    let mut t = d0;
    let mut at = (entry.x, entry.z);
    for s in stops {
        let t_in = t + walk_min(at, (s.x, s.z));
        if t_in > mid {
            break;
        }
        let t_out = t_in + stop_dwell_of(s);
        if t_out > mid {
            break;
        }
        legs.push(Leg { stop: s.clone(), t_in, t_out, fight: s.kind == "foe" });
        t = t_out;
        at = (s.x, s.z);
    }
    if let Some(f) = fight_at {
        let foes: Vec<usize> = (0..legs.len()).filter(|&i| legs[i].stop.kind == "foe").collect();
        if !foes.is_empty() {
            let pick = min(foes.len() as f64 - 1.0, (f * foes.len() as f64).floor()) as usize;
            let i = foes[pick];
            legs[i].t_out += DEEP_FIGHT_MIN;
            for l in legs.iter_mut().skip(i + 1) {
                l.t_in += DEEP_FIGHT_MIN;
                l.t_out += DEEP_FIGHT_MIN;
            }
        }
    }
    let y_of = |y: Option<f64>| y.filter(|v| v.is_finite());
    let mut path: Vec<DeepPoint> =
        legs.iter().rev().map(|l| DeepPoint { x: l.stop.x, z: l.stop.z, y: y_of(Some(l.stop.y)) }).collect();
    path.push(DeepPoint { x: entry.x, z: entry.z, y: y_of(entry.y) });
    let mut back = 0.0;
    for i in 1..path.len() {
        back += walk_min((path[i - 1].x, path[i - 1].z), (path[i].x, path[i].z));
    }
    let last = legs.last().map_or(d0, |l| l.t_out);
    let out_t0 = min(max(last, d1 - back), d1);
    Some(Route { legs, entry: DeepPoint { x: entry.x, z: entry.z, y: None }, out_t0, out_t1: d1, path, t0: d0 })
}

/// Where a company is inside: at a stop (fighting at a foe's, resting at the reach's last), walking between two
/// (`f` the share walked; the first from the entry), or on the way out.
#[derive(Clone, Debug, PartialEq)]
pub enum StopAt {
    At { stop: Option<Stop>, fighting: bool, resting: bool },
    Between { from: DeepPoint, from_stop: Option<Stop>, to: Stop, f: f64 },
    Out(DeepPoint),
}

/// `stopAt(route, t)`: where they are at minute `t`, or none (not inside).
pub fn stop_at(route: Option<&Route>, t: f64) -> Option<StopAt> {
    let route = route?;
    if t < route.t0 || t >= route.out_t1 {
        return None;
    }
    let mut prev = route.entry;
    let mut prev_stop: Option<&Stop> = None;
    let mut prev_t = route.t0;
    for l in &route.legs {
        if t < l.t_in {
            return Some(StopAt::Between {
                from: prev,
                from_stop: prev_stop.cloned(),
                to: l.stop.clone(),
                f: (t - prev_t) / max(1e-9, l.t_in - prev_t),
            });
        }
        if t < l.t_out {
            return Some(StopAt::At { stop: Some(l.stop.clone()), fighting: l.fight, resting: false });
        }
        prev = DeepPoint { x: l.stop.x, z: l.stop.z, y: Some(l.stop.y) };
        prev_stop = Some(&l.stop);
        prev_t = l.t_out;
    }
    if t < route.out_t0 {
        return Some(StopAt::At { stop: route.legs.last().map(|l| l.stop.clone()), fighting: false, resting: true });
    }
    let p = &route.path;
    let seg: Vec<f64> = (1..p.len()).map(|i| hypot(p[i].x - p[i - 1].x, p[i].z - p[i - 1].z)).collect();
    let total: f64 = seg.iter().fold(0.0, |a, d| a + d);
    let mut goal = total * ((t - route.out_t0) / max(1e-9, route.out_t1 - route.out_t0));
    for (i, d) in seg.iter().enumerate() {
        if goal <= *d {
            let f = if *d != 0.0 { goal / d } else { 0.0 };
            let y = p[i + 1].y.or(p[i].y);
            return Some(StopAt::Out(DeepPoint {
                x: p[i].x + (p[i + 1].x - p[i].x) * f,
                z: p[i].z + (p[i + 1].z - p[i].z) * f,
                y,
            }));
        }
        goal -= d;
    }
    let last = p.last()?;
    Some(StopAt::Out(*last))
}

/// `pointAt(route, t)`: a route's point at `t`, or none.
pub fn point_at(route: Option<&Route>, t: f64) -> Option<DeepPoint> {
    match stop_at(route, t)? {
        StopAt::At { stop, .. } => stop.map(|s| DeepPoint { x: s.x, z: s.z, y: Some(s.y) }),
        StopAt::Between { from, to, f, .. } => {
            Some(DeepPoint { x: from.x + (to.x - from.x) * f, z: from.z + (to.z - from.z) * f, y: Some(to.y) })
        }
        StopAt::Out(p) => Some(p),
    }
}

/// `clearedOf(routes, t)`: the stops the dives left within `DIVE_CLEAR_MIN` before `t`, in the order first left.
pub fn cleared_of(routes: &[Option<Route>], t: f64) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in routes.iter().flatten() {
        for l in &r.legs {
            if l.t_out <= t && t - l.t_out < DIVE_CLEAR_MIN && !out.contains(&l.stop.key) {
                out.push(l.stop.key.clone());
            }
        }
    }
    out
}

/// `stopOfMinute(route, t)`: the stop a dive's fated trouble at `t` falls at.
pub fn stop_of_minute(route: Option<&Route>, t: f64) -> Option<Stop> {
    let last = || route.and_then(|r| r.legs.last()).map(|l| l.stop.clone());
    let Some(s) = stop_at(route, t) else { return last() };
    match s {
        StopAt::At { stop: Some(stop), .. } => Some(stop),
        StopAt::At { stop: None, .. } => last(),
        StopAt::Between { from_stop, to, f, .. } => match from_stop {
            Some(a) if f < 0.5 => Some(a),
            _ => Some(to),
        },
        StopAt::Out(o) => {
            let legs = &route?.legs;
            let mut best = &legs.first()?.stop;
            for l in legs {
                if hypot(l.stop.x - o.x, l.stop.z - o.z) < hypot(best.x - o.x, best.z - o.z) {
                    best = &l.stop;
                }
            }
            Some(best.clone())
        }
    }
}

/// `fightBeat(id)`: a seed for a company's sound at a stop.
pub fn fight_beat(id: &str) -> f64 {
    f64::from(lw_seed(&[f64::from(text_seed(id)), DEEP]) % 1000) / 1000.0
}
