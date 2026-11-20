//! THE ASCENT (`egAscent.js`, spec law 9): a hall laid as a way through the torn academy. The hall law hands the planner
//! its own laying (`Lay`: its closures, its die a tape, its parts) and the planner lays the hall's courses where a way of
//! bridges, stairs, landings and rooms brings the company, each course measured first and taken back. Then the route's
//! sanity (`egAscentSane`) and its crossings, read off a hall's spec in metres.
//!
//! Integer centimetres throughout, as the JS: no transcendental.

use std::collections::{HashMap, HashSet};

use dfo_events::elite::law::EG_FRAG_KITS;
use serde_json::Value;

use super::frag::{EG_CHAMBER_KITS, EG_PASSAGE_KITS};
use super::lay::{polar, ChamberKit, Foe, Lay, Rift, SetTo, StepO, BRIDGE_HALF, EG_SINK_LOW_CM, ISLE_R};
use super::room::{
    eg_heading_of, eg_isqrt, eg_room_box, eg_room_build, eg_room_draw, eg_room_pairs, eg_room_turned, eg_stair_run,
    eg_turn_for, Climb, Room, Well,
};
use super::span::{eg_route_cross, EG_PEND_HALF, EG_PEND_REACH};
use super::span_gen::{die, eg_step_size, PutOpts, EG_BEAT_HALF_MS, EG_GAP_MAX_CM, EG_GAP_MIN_CM};
use super::{list, nan, num, text};
use crate::shared::round;

/// The hall's bound (cm): x within `x` of the origin, z from `z0` to `z1`, every floor's height within `y`.
pub const EG_ASCENT_BOUND_X: f64 = 15000.0;
/// The bound's near z (cm).
pub const EG_ASCENT_BOUND_Z0: f64 = -1000.0;
/// The bound's far z (cm).
pub const EG_ASCENT_BOUND_Z1: f64 = 15800.0;
/// The bound's height (cm).
pub const EG_ASCENT_BOUND_Y: f64 = 6000.0;
/// The way's whole height between its lowest and its highest (cm).
pub const EG_ASCENT_RISE_CM: [f64; 2] = [1000.0, 3000.0];
/// Every two legs but those that join stand this far apart (cm).
pub const EG_ASCENT_APART_CM: f64 = 200.0;
/// A body's headroom over a floor (cm).
pub const EG_ASCENT_HEAD_CM: f64 = 450.0;
const HANG_STEP: f64 = 2200.0;
const HANG_DISC: f64 = 600.0;
const HANG_BAND: f64 = 300.0;
/// At most this many places where the way passes over itself.
pub const EG_ASCENT_CROSSINGS_MAX: usize = 2;
/// The main way's most length (m).
pub const EG_ROUTE_LEN_MAX_M: f64 = 640.0;
/// The main way's most crossing time at the span build (s).
pub const EG_ROUTE_S_MAX: f64 = 300.0;
/// A climb link's foot and top at most this far apart in plan (m).
pub const EG_ROUTE_CLIMB_PLAN_M: f64 = 4.0;
/// The hall's fragments' cap under the ascent (rooms counted).
pub const EG_ASCENT_FRAGS_MAX: usize = 11;
/// A landing's radius (cm).
pub const EG_ASCENT_LANDING_CM: f64 = 350.0;
/// A bridge's least and most (cm).
pub const EG_ASCENT_BRIDGE_CM: [f64; 2] = [500.0, 1400.0];
/// A stair's half-width (cm).
pub const EG_ASCENT_STAIR_HW: f64 = 200.0;
/// How far short of the far bound a course ends (cm).
pub const EG_ASCENT_ROOM_ON_CM: f64 = 1600.0;
pub use super::lay::EG_BROKEN_LAW;
/// A bridge at least this long breaks (cm).
pub const EG_BROKEN_MIN_CM: f64 = 1000.0;
/// The bridge kept at either end of a break (cm).
pub const EG_BROKEN_FOOT_CM: f64 = 150.0;
/// A break's pieces: the fewest and the most drawn.
pub const EG_BROKEN_PIECES: [f64; 2] = [1.0, 3.0];
/// A piece more for every `EG_BROKEN_PER_CM` of room past this (cm).
pub const EG_BROKEN_LONG_CM: f64 = 1200.0;
/// See `EG_BROKEN_LONG_CM`.
pub const EG_BROKEN_PER_CM: f64 = 700.0;
/// A break's most pieces.
pub const EG_BROKEN_MOST: f64 = 6.0;
const EG_BROKEN_SLIDES: [f64; 5] = [0.5, 0.25, 0.75, 0.0, 1.0];
/// An approach's run laid as bridges of at most this (cm).
pub const EG_BROKEN_SPLIT_CM: f64 = 2500.0;
/// ...and of at least this where the run allows (cm).
pub const EG_BROKEN_CHUNK_CM: f64 = 1800.0;
const EG_BROKEN_CLEAR_CM: f64 = 40.0;
/// The pieces a broken bridge is crossed on, by band.
pub const EG_BROKEN_KINDS: [&[&str]; 4] = [
    &["still", "crumble", "drift", "beat"],
    &["still", "crumble", "drift", "beat"],
    &["still", "crumble", "drift", "beat", "pend"],
    &["still", "crumble", "drift", "beat", "pend", "vent"],
];
/// The pieces a bridge turned off +z breaks onto.
pub const EG_BROKEN_TURNED: [&str; 4] = ["still", "crumble", "beat", "vent"];
const FIGHT_FIRST: [&str; 4] = ["yard", "athenaeum", "scriptorium", "proving"];
const APPROACH_NOT: [&str; 3] = ["drop", "riser", "gust"];
const NO_DOOR: [&str; 1] = ["court"];
const BAG_CLIMB: [&str; 7] = ["tower", "stair", "switchback", "scarp", "gallery", "crossing", "undercroft"];
const BAG_FALL: [&str; 7] = ["tower", "stair", "switchback", "gallery", "undercroft", "crossing", "corridor"];
const BAG_LEVEL: [&str; 7] = ["cloister", "broken", "corridor", "crossing", "undercroft", "scarp", "gallery"];
/// The approach's grid: a cell (cm).
pub const EG_APPROACH_CELL: f64 = 400.0;
const AP_RUN: usize = 3;
const AP_FIRST: usize = 2;
const AP_TURN: f64 = 2.0;
const AP_OVER: f64 = 3.0;
const AP_ROUNDS: usize = 6;
const AP_POPS: usize = 40000;
/// The cells the approach runs into a course's foot along +z under the broken way's law.
pub const EG_BROKEN_RUN: usize = 5;
/// The feet a stretch weighs.
pub const EG_ASCENT_FEET: usize = 8;
/// The programs drawn at each foot.
pub const EG_ASCENT_DRAWS: usize = 6;
/// The rooms' candidates weighed at each room.
pub const EG_ASCENT_ROOM_CANDS: usize = 16;
/// A course's porch (cm): its half-width and its depth past its end.
pub const EG_ASCENT_PORCH_W: f64 = 800.0;
/// See `EG_ASCENT_PORCH_W`.
pub const EG_ASCENT_PORCH_D: f64 = 1200.0;
const DIR: [[f64; 2]; 4] = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];

fn half(v: f64) -> f64 {
    (v / 2.0).trunc()
}

// ── the record ─────────────────────────────────────────────────────────────────────────────────────────────────────

/// One course's ground (cm): its plan and its floors' heights; `broken` a broken bridge's.
#[derive(Clone, Debug, Default)]
pub struct Seg {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub y0: f64,
    pub y1: f64,
    pub broken: bool,
}

/// A leg's volume, `b` as `[x0, y0, z0, x1, y1, z1]` (cm).
#[derive(Clone, Debug, Default)]
pub struct Vol {
    pub b: [f64; 6],
}

/// One link of the way (cm).
#[derive(Clone, Debug)]
pub struct ALink {
    pub a: usize,
    pub b: usize,
    pub kind: &'static str,
    pub road: f64,
    pub len: f64,
    pub one: f64,
    pub climb: Option<f64>,
}

/// A room the way passes through: its archetype and its hero's number.
#[derive(Clone, Debug)]
pub struct ARoom {
    pub k: &'static str,
    pub hero: usize,
}

/// The plan's record (cm): the route, its courses' grounds, its volumes, climbs, voids and rooms.
#[derive(Clone, Debug, Default)]
pub struct Asc {
    pub segs: Vec<Seg>,
    pub vols: Vec<Vol>,
    pub nodes: Vec<[f64; 3]>,
    pub links: Vec<ALink>,
    pub main: Vec<usize>,
    pub climbs: Vec<Climb>,
    pub voids: Vec<Well>,
    pub rooms: Vec<ARoom>,
}

// ── volumes ────────────────────────────────────────────────────────────────────────────────────────────────────────

type B6 = [f64; 6];

/// A volume and whether it is a broken bridge's break.
#[derive(Clone, Copy, Debug)]
struct V {
    b: B6,
    brk: bool,
}

fn v(b: B6) -> V {
    V { b, brk: false }
}

/// `egAscentApart(a, b, M)`: two volumes `M` apart across x or z, or one wholly over the other.
pub fn eg_ascent_apart(a: &B6, b: &B6, m: f64) -> bool {
    a[3] + m <= b[0] || b[3] + m <= a[0] || a[5] + m <= b[2] || b[5] + m <= a[2] || a[4] <= b[1] || b[4] <= a[1]
}
fn over_plan(a: &B6, b: &B6) -> bool {
    a[0] < b[3] && b[0] < a[3] && a[2] < b[5] && b[2] < a[5]
}
fn in_bound(b: &B6) -> bool {
    b[0] >= -EG_ASCENT_BOUND_X && b[3] <= EG_ASCENT_BOUND_X && b[2] >= EG_ASCENT_BOUND_Z0 && b[5] <= EG_ASCENT_BOUND_Z1
}
fn shift(b: &B6, dx: f64, dy: f64, dz: f64) -> B6 {
    [b[0] + dx, b[1] + dy, b[2] + dz, b[3] + dx, b[4] + dy, b[5] + dz]
}
fn floor_vol(x0: f64, z0: f64, x1: f64, z1: f64, y_lo: f64, y_hi: f64, hang: f64) -> B6 {
    [x0.min(x1), y_lo - hang, z0.min(z1), x0.max(x1), y_hi + EG_ASCENT_HEAD_CM, z0.max(z1)]
}

/// The parts' counts a mark reads from (`egPartsMark`).
#[derive(Clone, Copy)]
struct Pm {
    discs: usize,
    bands: usize,
    lanes: usize,
    ramps: usize,
    caves: usize,
    deco: usize,
    heroes: usize,
}

fn parts_mark(l: &Lay) -> Pm {
    let p = &l.p;
    Pm {
        discs: p.discs.len(),
        bands: p.bands.len(),
        lanes: p.lanes.len(),
        ramps: p.ramps.len(),
        caves: p.caves.len(),
        deco: p.deco.len(),
        heroes: p.heroes.len(),
    }
}

/// `partsVols`: the parts' volumes laid since the mark, each with its floor's height.
fn parts_vols(l: &Lay, n: &Pm, i0: f64) -> Vec<(B6, f64)> {
    let p = &l.p;
    let mut out = Vec::new();
    for d in &p.discs[n.discs..] {
        out.push((floor_vol(d.x - d.r, d.z - d.r, d.x + d.r, d.z + d.r, d.y, d.y, HANG_DISC), d.y));
    }
    for q in &p.bands[n.bands..] {
        out.push((floor_vol(q.x - q.half_w, q.z0, q.x + q.half_w, q.z1, q.y, q.y, HANG_BAND), q.y));
    }
    for q in &p.lanes[n.lanes..] {
        let b = floor_vol(
            q.ax.min(q.bx) - q.hw,
            q.az.min(q.bz) - q.hw,
            q.ax.max(q.bx) + q.hw,
            q.az.max(q.bz) + q.hw,
            q.y,
            q.y,
            HANG_BAND,
        );
        out.push((b, q.y));
    }
    for q in &p.ramps[n.ramps..] {
        let b = floor_vol(
            q.ax.min(q.bx) - q.hw,
            q.az.min(q.bz) - q.hw,
            q.ax.max(q.bx) + q.hw,
            q.az.max(q.bz) + q.hw,
            q.y0,
            q.y1,
            HANG_BAND,
        );
        out.push((b, q.y0));
    }
    for q in &p.caves[n.caves..] {
        let b = [
            q.x - q.half_w - 300.0,
            q.y.min(q.y_b) - 600.0,
            q.z0,
            q.x + q.half_w + 300.0,
            q.y.max(q.y_b) + q.height.max(0.0) + 100.0,
            q.z1,
        ];
        out.push((b, q.y));
    }
    for d in &p.deco[n.deco..] {
        let d = Value::Object(d.clone());
        let t = text(&d, "t");
        let y = num(&d, "y").unwrap_or(0.0);
        let (x, z, r, h) = (nan(&d, "x"), nan(&d, "z"), nan(&d, "r"), nan(&d, "h"));
        if t == "wall" || t == "tiers" {
            out.push(([x - r, y - 100.0, z - r, x + r, y + h, z + r], y));
        } else if t == "hall" {
            let hw = nan(&d, "hw");
            out.push(([x - hw, y - 100.0, nan(&d, "z0"), x + hw, y + h, nan(&d, "z1")], y));
        } else if t == "magma" {
            out.push(([x - r, y - 100.0, z - r, x + r, y + 150.0, z + r], y));
        }
    }
    for q in &p.heroes[n.heroes..] {
        let bx = q.rec.get("box").and_then(Value::as_array);
        let k = |i: usize| bx.and_then(|a| a.get(i)).and_then(Value::as_f64).unwrap_or(f64::NAN);
        out.push(([q.x + k(0), q.y + k(1), q.z + k(2), q.x + k(3), q.y + k(4), q.z + k(5)], q.y));
    }
    for s in l.s.lay() {
        if s.i < i0 {
            continue;
        }
        let k = s.kind.as_str();
        let ax = if k == "drift" || k == "slag" {
            s.amp
        } else if k == "pend" {
            round((EG_PEND_REACH + EG_PEND_HALF) * 100.0)
        } else {
            0.0
        };
        let az = if k == "rail" || k == "drum" { s.amp } else { 0.0 };
        let b = floor_vol(
            s.x - half(s.w) - ax,
            s.z - half(s.d) - az - if k == "pend" { s.gap } else { 0.0 },
            s.x + half(s.w) + ax,
            s.z + half(s.d) + az,
            s.y - if k == "sink" { 300.0 } else { 0.0 },
            s.y,
            HANG_STEP,
        );
        out.push((b, s.y));
    }
    out
}

// ── the recipes ────────────────────────────────────────────────────────────────────────────────────────────────────

/// A course of a kind's recipe (laid by `lay_course_of`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Course {
    Yard,
    SpanFirst,
    SpanFork,
    SpanSecond,
    Proving0,
    Proving1,
    Rampart,
    Athenaeum,
    Deep0,
    Deep1,
    Brink0,
    Brink1,
    Scriptorium,
    Court,
}

/// A recipe's own state: what it drew when made, and the Proving Walk's walled court.
struct Recipe {
    two: [&'static str; 2],
    set: Option<&'static str>,
    walled: bool,
}

/// `RECIPES[kind](H)`: the kind's courses (and what the recipe draws as it is made).
fn recipe(l: &mut Lay) -> (Recipe, Vec<Course>) {
    let mut rc = Recipe { two: ["", ""], set: None, walled: false };
    let courses = match l.kind {
        "yard" => vec![Course::Yard],
        "span" => {
            let c = l.c;
            rc.two = if c <= 1.0 {
                ["drift", "beat"]
            } else {
                let n = l.pieces.len() as f64 - 1.0;
                let a = l.bt(0.0, n) as usize;
                let b = l.bt(0.0, n) as usize;
                [l.pieces[a], l.pieces[b]]
            };
            rc.set = if l.plain { None } else { l.set_piece_of(c, "span", l.bnd) };
            if c >= 2.0 && !l.plain && rc.set.is_none() {
                if l.law >= EG_BROKEN_LAW && !l.lean {
                    vec![Course::SpanFork, Course::SpanFirst]
                } else {
                    vec![Course::SpanFirst, Course::SpanFork]
                }
            } else {
                vec![Course::SpanFirst, Course::SpanSecond]
            }
        }
        "proving" => vec![Course::Proving0, Course::Proving1],
        "rampart" => vec![Course::Rampart],
        "athenaeum" => vec![Course::Athenaeum],
        "deepway" => vec![Course::Deep0, Course::Deep1],
        "brink" => {
            let n = l.pieces.len() as f64 - 1.0;
            let a = l.bt(0.0, n) as usize;
            let b = l.bt(0.0, n) as usize;
            rc.two = [l.pieces[a], l.pieces[b]];
            rc.set = if l.plain { None } else { l.set_piece_of(l.c, "brink", l.bnd) };
            vec![Course::Brink0, Course::Brink1]
        }
        "scriptorium" => vec![Course::Scriptorium],
        "court" => vec![Course::Court],
        _ => vec![],
    };
    (rc, courses)
}

/// `mixed(H, n, isle)`: an approach of two kinds, `n` pieces in two runs.
fn mixed(l: &mut Lay, n: f64, isle: bool) {
    let pool: Vec<&'static str> = l.pieces.iter().copied().filter(|k| !APPROACH_NOT.contains(k)).collect();
    let a = if l.c <= 1.0 {
        "drift"
    } else {
        let i = l.bt(0.0, pool.len() as f64 - 1.0) as usize;
        pool.get(i).copied().unwrap_or("")
    };
    let rest: Vec<&'static str> = pool.iter().copied().filter(|k| *k != a).collect();
    let b = if l.c <= 1.0 {
        "beat"
    } else {
        let i = l.bt(0.0, rest.len() as f64 - 1.0) as usize;
        rest.get(i).copied().unwrap_or("")
    };
    let n1 = 2f64.max((n / 2.0).floor());
    l.run(a, n1);
    if isle {
        l.island(None, None);
    }
    l.run(b, 2f64.max(n - n1));
}

fn set_edge(l: &mut Lay, e: f64) {
    l.set(SetTo { edge: Some(e), ..SetTo::default() });
}

/// A course laid where the hall stands (the recipe's function).
fn lay_course_of(l: &mut Lay, rc: &mut Recipe, c: Course) {
    let extra = l.gale + l.crumbling;
    let cc = l.c;
    let l10 = l.law >= EG_BROKEN_LAW;
    match c {
        Course::Yard => super::lay::yard_trial(l, true),
        Course::SpanFirst => {
            let n = if rc.set.is_some() || extra >= 2.0 {
                2.0
            } else if extra > 0.0 {
                3.0
            } else if cc <= 1.0 {
                5.0
            } else {
                l.bt(3.0, 4.0)
            };
            l.run(rc.two[0], n);
            l.crumble_two();
            l.island(None, None);
            if rc.set.is_none() && (cc <= 2.0 || l.rr() < 0.5) {
                l.cave(None, 0.0);
                let g = l.bt(200.0, 260.0);
                l.island(Some(g), None);
            }
        }
        Course::SpanFork => {
            l.fork(rc.two, extra);
            l.meet();
        }
        Course::SpanSecond => {
            if let Some(set) = rc.set {
                l.set_piece(set, extra > 0.0);
                let g = l.bt(200.0, 260.0);
                l.island(Some(g), None);
            }
            if !(rc.set.is_some() && extra > 0.0) {
                let n = if rc.set.is_some() || extra >= 2.0 {
                    2.0
                } else if extra > 0.0 {
                    3.0
                } else if cc <= 1.0 {
                    5.0
                } else {
                    l.bt(3.0, 4.0)
                };
                l.run(rc.two[1], n);
            }
            l.decree_sections();
            if l.twist == Some("vault") && l10 {
                let zi = l.island(None, None);
                let (x, y) = (l.x, l.y);
                let vx = x + 900.0;
                l.lane(x + ISLE_R - 50.0, zi, vx - 350.0, zi, BRIDGE_HALF, "side", y);
                l.disc(vx, zi, 350.0, "vault", y);
                l.spot("vault", vx, zi, serde_json::json!({}));
                return;
            }
            if l.twist == Some("vault") {
                let (x, y, e) = (l.x, l.y, l.edge);
                let (vx, vz) = (x + 900.0, e - 300.0);
                l.lane(x, e - 300.0, vx, vz, BRIDGE_HALF, "side", y);
                l.disc(vx, vz, 350.0, "vault", y);
                l.spot("vault", vx, vz, serde_json::json!({}));
            }
            l.island(None, None);
        }
        Course::Proving0 => {
            if l10 {
                let n = if extra >= 2.0 {
                    3.0
                } else if extra > 0.0 {
                    4.0
                } else {
                    l.bt(5.0, 7.0)
                };
                mixed(l, n, false);
            } else {
                let k = if cc <= 1.0 {
                    "still"
                } else {
                    let i = l.bt(0.0, 1.0) as usize;
                    l.pieces[i]
                };
                let n = if extra >= 2.0 {
                    3.0
                } else if extra > 0.0 {
                    4.0
                } else {
                    l.bt(4.0, 6.0)
                };
                l.run(k, n);
            }
            if extra > 0.0 {
                l.crumble_two();
            }
            let g = l.gap();
            let (e, y, x) = (l.edge, l.y, l.x);
            let hc = l.hero_court_at(e + g);
            let r = hc.as_ref().map_or(1400.0, |h| h.r);
            let zc = hc.as_ref().map_or(e + g + r, |h| h.zc);
            if hc.is_none() {
                l.disc(x, zc, r, "court", y);
                l.fl_d(x, zc, r, y);
            }
            if cc >= 2.0 && l.rr() * 3.0 < 1.0 {
                l.chamber_at(zc, r, ChamberKit::Draw);
                rc.walled = true;
            }
            l.p.foe = Some(Foe { x, z: zc + 400.0, y: None });
            for deg in [0.0, 120.0, 240.0] {
                let [px, pz] = polar(x, zc, 900.0, deg + 60.0);
                l.spot("standard", px, pz, serde_json::json!({}));
            }
            set_edge(l, hc.as_ref().map_or(zc + r, |h| h.z0 + h.l));
            if l.twist == Some("vault") && l10 {
                if !rc.walled && hc.is_none() {
                    let vx = x - r - 1250.0;
                    l.lane(x - r + 50.0, zc, vx + 350.0, zc, BRIDGE_HALF, "side", y);
                    l.disc(vx, zc, 350.0, "vault", y);
                    l.spot("vault", vx, zc, serde_json::json!({}));
                }
            } else if l.twist == Some("vault") {
                let (vx, vz) = (x - 900.0, zc);
                l.lane(x - r, zc, vx - 350.0, vz, BRIDGE_HALF, "side", y);
                l.disc(vx - 700.0, vz, 350.0, "vault", y);
                l.spot("vault", vx - 700.0, vz, serde_json::json!({}));
            }
        }
        Course::Proving1 => {
            if extra > 0.0 {
                l.decree_sections();
            } else if l10 {
                let n = l.bt(4.0, 6.0);
                mixed(l, n, false);
            } else {
                let k = if cc <= 1.0 {
                    "drift"
                } else {
                    let i = l.bt(0.0, 2.0) as usize;
                    l.pieces[i]
                };
                let n = l.bt(4.0, 6.0);
                l.run(k, n);
            }
            let zi = l.island(None, None);
            if l.twist == Some("vault") && l10 && rc.walled {
                let (x, y) = (l.x, l.y);
                let vx = x - 900.0;
                l.lane(x - ISLE_R + 50.0, zi, vx + 350.0, zi, BRIDGE_HALF, "side", y);
                l.disc(vx, zi, 350.0, "vault", y);
                l.spot("vault", vx, zi, serde_json::json!({}));
            }
        }
        Course::Rampart => l.rampart_walk(),
        Course::Athenaeum => {
            if l10 {
                let n = l.bt(4.0, 5.0);
                mixed(l, n, false);
            } else {
                let k = if cc <= 1.0 {
                    "still"
                } else {
                    let i = l.bt(0.0, 1.0) as usize;
                    l.pieces[i]
                };
                let n = l.bt(3.0, 4.0);
                l.run(k, n);
            }
            let (e, y, x) = (l.edge, l.y, l.x);
            let r = 1600.0;
            let zc = e + l.gap() + r;
            l.disc(x, zc, r, "court", y);
            l.fl_d(x, zc, r, y);
            l.chamber_at(zc, r, ChamberKit::None);
            l.spot("orrery", x, zc, serde_json::json!({}));
            for deg in [30.0, 90.0, 150.0, 210.0, 270.0, 330.0] {
                let [px, pz] = polar(x, zc, 1100.0, deg);
                l.spot("stone", px, pz, serde_json::json!({}));
            }
            set_edge(l, zc + r);
        }
        Course::Deep0 => {
            l.cave(None, 0.0);
            let (e, y, x) = (l.edge, l.y, l.x);
            let hc = l.hero_court_at(e + 400.0);
            let r = hc.as_ref().map_or(1600.0, |h| h.r);
            let zc = hc.as_ref().map_or(e + 400.0 + r, |h| h.zc);
            let b = l.back();
            l.band(e - b, hc.as_ref().map_or(e + 450.0, |h| h.z0), BRIDGE_HALF, "bridge", y, None);
            if hc.is_none() {
                l.disc(x, zc, r, "court", y);
                l.fl_d(x, zc, r, y);
            }
            l.chamber_at(zc, r, ChamberKit::Draw);
            let obj = l.bt(0.0, 2.0);
            l.spot("chamber", x, zc, serde_json::json!({ "obj": obj }));
            let ra = if obj == 0.0 { l.hero_rifts(3) } else { None };
            if let Some(ra) = ra {
                l.p.rifts.extend(ra);
            } else if obj == 0.0 {
                for deg in [60.0, 180.0, 300.0] {
                    let [px, pz] = polar(x, zc, r - 300.0, deg);
                    l.p.rifts.push(Rift { x: px, z: pz, y: None, a: false });
                }
            } else if obj == 1.0 {
                l.p.foe = Some(Foe { x, z: zc + 400.0, y: None });
            } else {
                l.spot("engine", x, zc, serde_json::json!({}));
            }
            l.spot("niche", x + r - 200.0, zc, serde_json::json!({}));
            set_edge(l, hc.as_ref().map_or(zc + r, |h| h.z0 + h.l));
        }
        Course::Deep1 => {
            let set = if l.plain { None } else { l.set_piece_of(cc, "deepway", l.bnd) };
            let (e, y) = (l.edge, l.y);
            let b = l.back();
            l.band(e - b, e + 300.0, BRIDGE_HALF, "bridge", y, None);
            set_edge(l, e + 300.0);
            if let Some(set) = set {
                l.set_piece(set, false);
                let g = l.bt(200.0, 260.0);
                l.island(Some(g), None);
            } else {
                l.shaft(None);
            }
            l.cave(None, 0.0);
            l.island(None, None);
        }
        Course::Brink0 => {
            l.run("still", 2.0);
            l.island(None, None);
            let kit = EG_FRAG_KITS[l.bnd.saturating_sub(1)];
            l.cave(Some(kit), 0.0);
            let g = l.bt(200.0, 260.0);
            l.island(Some(g), None);
        }
        Course::Brink1 => {
            l.run(rc.two[0], 3.0);
            l.island(None, None);
            if let Some(set) = rc.set {
                l.set_piece(set, false);
            } else {
                let kit = EG_FRAG_KITS[l.bnd];
                l.cave(Some(kit), 0.0);
            }
            if rc.set == Some("sinking") {
                let y = l.y - EG_SINK_LOW_CM;
                l.set(SetTo { y: Some(y), ..SetTo::default() });
            }
            let g = l.bt(200.0, 260.0);
            l.island(Some(g), None);
            l.run(rc.two[1], 2.0);
            l.island(None, None);
        }
        Course::Scriptorium => {
            l.run("still", 3.0);
            let (e, y, x) = (l.edge, l.y, l.x);
            let r = 1200.0;
            let zc = e + l.gap() + r;
            l.disc(x, zc, r, "court", y);
            l.chamber_at(zc, r, ChamberKit::None);
            l.spot("niche", x, zc, serde_json::json!({}));
            set_edge(l, zc + r);
        }
        Course::Court => {
            if l10 {
                let n = l.bt(5.0, 7.0);
                mixed(l, n, cc >= 6.0);
            } else {
                let k = if cc <= 1.0 {
                    "still"
                } else {
                    let i = l.bt(0.0, 1.0) as usize;
                    l.pieces[i]
                };
                let n = l.bt(3.0, 5.0);
                l.run(k, n);
            }
            let e = l.edge;
            let g = l.gap();
            set_edge(l, e + g);
            let ground = l.lord_ground();
            l.lay_ground(ground);
        }
    }
}

// ── the plan ───────────────────────────────────────────────────────────────────────────────────────────────────────

/// Where the way stands: a place and its heading (0 +z, 1 +x, 2 -z, 3 -x).
#[derive(Clone, Copy, Debug)]
struct Port {
    x: f64,
    y: f64,
    z: f64,
    h: usize,
}

/// A broken bridge's piece.
#[derive(Clone, Debug)]
struct BrPiece {
    k: &'static str,
    gap: f64,
    amp: f64,
    period: f64,
    phase: f64,
    beat: f64,
    at: f64,
}

/// A broken bridge's break.
#[derive(Clone, Debug)]
struct Br {
    a: f64,
    b: f64,
    hd: usize,
    d: f64,
    x0: f64,
    x1: f64,
    z0: f64,
    z1: f64,
    pieces: Vec<BrPiece>,
}

/// A room drawn for a leg.
#[derive(Clone, Debug)]
struct RoomPick {
    k: &'static str,
    p: Vec<f64>,
    kit: &'static str,
    i: usize,
    o: usize,
    t: f64,
    down: bool,
}

/// A leg of the way.
#[derive(Clone, Debug)]
struct Leg {
    kind: &'static str,
    len: f64,
    rise: f64,
    start: Port,
    end: Port,
    vols: Vec<V>,
    br: Option<Br>,
    c: [f64; 2],
    room: Option<RoomPick>,
}

/// A volume of the way laid.
#[derive(Clone, Debug)]
struct WVol {
    v: V,
    leg: usize,
    y: f64,
    kind: &'static str,
    part: Option<i64>,
}

/// The plan as it is laid (`W`).
struct Way {
    nodes: Vec<[f64; 3]>,
    links: Vec<ALink>,
    legs: usize,
    vols: Vec<WVol>,
    climbs: Vec<Climb>,
    wells: Vec<Well>,
    rooms: Vec<ARoom>,
    segs: Vec<Seg>,
    leg_kind: HashMap<usize, &'static str>,
    part: i64,
    tail: Option<usize>,
    forked: bool,
    crossed: HashSet<(Option<i64>, i64)>,
}

/// What a stretch brings the way to: a course's measured shape (its volumes about its foot) or the door.
struct Shape {
    door: bool,
    vols: Vec<B6>,
    dx: f64,
    dy: f64,
    dz: f64,
}

impl Shape {
    fn plan(&self) -> Vec<B6> {
        if self.door {
            door_leg(Port { x: 0.0, y: 0.0, z: 0.0, h: 0 }).vols.iter().map(|q| q.b).collect()
        } else {
            self.vols.clone()
        }
    }
}

/// `egAscentLay(H)`: the hall laid as a way; `None` where no plan stands.
pub fn eg_ascent_lay(l: &mut Lay) -> Option<Asc> {
    let mut w = Way {
        nodes: vec![[0.0, 0.0, 0.0]],
        links: vec![],
        legs: 0,
        vols: vec![WVol {
            v: v(floor_vol(-500.0, -500.0, 500.0, 500.0, 0.0, 0.0, HANG_DISC)),
            leg: 0,
            y: 0.0,
            kind: "plate",
            part: None,
        }],
        climbs: vec![],
        wells: vec![],
        rooms: vec![],
        segs: vec![],
        leg_kind: HashMap::from([(0, "plate")]),
        part: 0,
        tail: None,
        forked: false,
        crossed: HashSet::new(),
    };
    let kind = l.kind;
    let (mut rc, courses) = recipe(l);
    let l10 = l.law >= EG_BROKEN_LAW;
    let front = l10 && FIGHT_FIRST.contains(&kind);
    let (lo, hi) = match kind {
        "yard" => (2.0, 4.0),
        "athenaeum" | "scriptorium" => (3.0, 5.0),
        _ => (2.0, 3.0),
    };
    let n_rooms = if l.plain || l.lean { lo } else { die(&mut l.rp, lo, hi) };
    let deep = l.rp.draw() < 0.25 && kind != "rampart" && !l.lean;
    let peak = die(&mut l.rp, 12.0, 26.0) * 100.0 * if deep { -1.0 } else { 1.0 };
    let door = if deep { -die(&mut l.rp, 0.0, 6.0) * 100.0 } else { die(&mut l.rp, 2.0, 8.0) * 100.0 };
    let stretches = courses.len() + 1;
    let mut share = vec![0usize; stretches];
    for _ in 0..n_rooms as usize {
        let k = if kind == "rampart" {
            stretches - 1
        } else if front {
            0
        } else {
            die(&mut l.rp, 0.0, stretches as f64 - 1.0) as usize
        };
        share[k] += 1;
    }
    if NO_DOOR.contains(&kind) && share[stretches - 1] > 0 {
        share[0] += share[stretches - 1];
        share[stretches - 1] = 0;
    }
    let targets: Vec<Option<f64>> = (0..stretches)
        .map(|k| {
            if front {
                (k == 0).then_some(peak)
            } else if k == stretches - 1 {
                Some(if kind == "rampart" { peak } else { door })
            } else if courses.len() == 1 {
                Some(peak)
            } else {
                Some(((peak * (k as f64 + 1.0)) / courses.len() as f64).trunc())
            }
        })
        .collect();
    let mut port = Port { x: 0.0, y: 0.0, z: 500.0, h: 0 };
    for k in 0..=courses.len() {
        let last = k == courses.len();
        let shape = if last {
            None
        } else {
            let s = measure(l, &mut rc, courses[k]);
            s.as_ref()?;
            s
        };
        let need = if last {
            if NO_DOOR.contains(&kind) {
                None
            } else {
                Some(Shape { door: true, vols: vec![], dx: 0.0, dy: 0.0, dz: 0.0 })
            }
        } else {
            shape.as_ref().map(|s| Shape { door: false, vols: s.vols.clone(), dx: s.dx, dy: s.dy, dz: s.dz })
        };
        if let Some(need) = need {
            let to_y = targets[k].unwrap_or(port.y);
            let mut plan = stretch(l, &w, port, share[k], to_y, &need, (k == 0 || front) && share[k] == 0);
            let mut less = share[k] as i64 - 1;
            while plan.is_none() && l10 && less >= 0 {
                plan = stretch(l, &w, port, less as usize, to_y, &need, (k == 0 || front) && less == 0);
                less -= 1;
            }
            let (legs, end) = plan?;
            w.part += 1;
            for leg in &legs {
                commit(l, &mut w, leg);
            }
            port = end;
        }
        if last {
            break;
        }
        let shape = shape?;
        let fin = NO_DOOR.contains(&kind) && k == courses.len() - 1;
        port = lay_course(l, &mut w, &mut rc, courses[k], port, &shape, fin)?;
    }
    finish(l, w)
}

/// `measure(H, fn)`: course `c` laid at the origin, its volumes read and everything it laid taken back.
fn measure(l: &mut Lay, rc: &mut Recipe, c: Course) -> Option<Shape> {
    let snap = l.snap();
    let n = parts_mark(l);
    let i0 = l.s.save().n;
    l.set(SetTo { x: Some(0.0), y: Some(0.0), edge: Some(0.0), road: Some(0.0), x_road: Some(0.0) });
    l.s.floor(0.0);
    lay_course_of(l, rc, c);
    let end = l.get();
    let mut vols: Vec<B6> = parts_vols(l, &n, i0).into_iter().map(|q| q.0).collect();
    l.undo(&snap);
    if vols.is_empty() {
        return None;
    }
    vols.push([
        end.x - EG_ASCENT_PORCH_W,
        end.y - HANG_DISC,
        end.edge,
        end.x + EG_ASCENT_PORCH_W,
        end.y + EG_ASCENT_HEAD_CM,
        end.edge + EG_ASCENT_PORCH_D,
    ]);
    Some(Shape { door: false, vols, dx: end.x, dy: end.y, dz: end.edge })
}

/// `layCourse`: a course laid for real at `port`, its volumes one leg, its route's nodes and links.
fn lay_course(
    l: &mut Lay,
    w: &mut Way,
    rc: &mut Recipe,
    c: Course,
    port: Port,
    shape: &Shape,
    fin: bool,
) -> Option<Port> {
    if port.h != 0 {
        return None;
    }
    let n = parts_mark(l);
    let i0 = l.s.save().n;
    let ni = l.p.islands.len();
    l.set(SetTo { x: Some(port.x), y: Some(port.y), edge: Some(port.z), road: Some(0.0), x_road: Some(0.0) });
    l.s.road(0.0, None);
    l.s.floor(port.y);
    lay_course_of(l, rc, c);
    let end = l.get();
    if end.x != port.x + shape.dx || end.y != port.y + shape.dy || end.edge != port.z + shape.dz {
        return None;
    }
    if let Some(f) = &mut l.p.foe {
        if f.y.is_none() {
            f.y = Some(end.y);
        }
    }
    if let Some(r) = &mut l.p.ring {
        if r.y.is_none() {
            r.y = Some(end.y);
        }
    }
    for q in &mut l.p.rifts {
        if q.y.is_none() {
            q.y = Some(end.y);
        }
    }
    w.legs += 1;
    let leg = w.legs;
    let vols = parts_vols(l, &n, i0);
    w.part += 1;
    for (b, y) in &vols {
        if !in_bound(b) || y.abs() > EG_ASCENT_BOUND_Y {
            return None;
        }
        w.vols.push(WVol { v: v(*b), leg, y: *y, kind: "course", part: Some(w.part) });
    }
    w.leg_kind.insert(leg, "course");
    let steps: Vec<_> = l.s.lay().into_iter().filter(|s| s.i >= i0).collect();
    let g: Option<(f64, f64)> =
        if fin { l.p.ring.as_ref().map(|r| (r.x, r.z)).or_else(|| l.p.foe.as_ref().map(|f| (f.x, f.z))) } else { None };
    let on_line = g.is_some_and(|(gx, gz)| gx == port.x && gz > port.z && gz < end.edge);
    let mut pts: Vec<[f64; 3]> = l.p.islands[ni..]
        .iter()
        .filter(|q| q.road == 0.0 && (!on_line || g.is_some_and(|(_, gz)| q.z < gz)))
        .map(|q| [q.x, q.y, q.z])
        .collect();
    let last_pt = match g {
        Some((gx, gz)) if on_line => [gx, end.y, gz],
        _ => [end.x, end.y, end.edge],
    };
    pts.push(last_pt);
    let mut order: Vec<usize> = (0..pts.len()).collect();
    order.sort_by(|a, b| pts[*a][2].partial_cmp(&pts[*b][2]).unwrap_or(std::cmp::Ordering::Equal));
    let mut from = w.tail.unwrap_or(0);
    for (oi, &pi) in order.iter().enumerate() {
        let p = pts[pi];
        if p[2] <= w.nodes[from][2] && oi != order.len() - 1 {
            continue;
        }
        let (z0, z1) = (w.nodes[from][2], p[2]);
        let has_step = steps.iter().any(|s| s.road == 0.0 && s.z > z0 && s.z < z1);
        let b = node(w, p);
        from = link(w, from, b, if has_step { "span" } else { "walk" }, 0.0, 0.0, -1.0);
    }
    if let (Some(fork), false) = (l.p.fork.clone(), w.forked) {
        w.forked = true;
        let fz = fork.z;
        let f = w.nodes.iter().position(|q| q[0] == port.x && (q[2] - fz).abs() <= 400.0);
        let isl1: Vec<[f64; 3]> = l.p.islands.iter().filter(|q| q.road == 1.0).map(|q| [q.x, q.y, q.z]).collect();
        let mut a = f.unwrap_or_else(|| nearest_node(w, [port.x, fork.y, fz]));
        for (n, q) in isl1.iter().enumerate() {
            let b = node(w, *q);
            a = link(w, a, b, if l10_of(l) && n > 0 { "span" } else { "bridge" }, 1.0, 0.0, -1.0);
        }
        let meet = nearest_node(w, [port.x, fork.y_low, fork.plate]);
        let lb = l.p.lanes.iter().find(|q| q.role == "bridge" && q.ax == fork.low_x && q.bz == fork.plate).cloned();
        if let Some(lb) = lb {
            let b = node(w, [fork.low_x, fork.y_low, lb.az]);
            link(w, a, b, "span", 1.0, 0.0, -1.0);
            let c = node(w, [lb.bx, fork.y_low, lb.bz]);
            link(w, w.nodes.len() - 2, c, "bridge", 1.0, 0.0, -1.0);
        } else {
            let b = node(w, [fork.low_x, fork.y_low, fork.plate - 600.0]);
            link(w, a, b, "span", 1.0, 0.0, -1.0);
        }
        link(w, w.nodes.len() - 1, meet, "bridge", 1.0, 0.0, -1.0);
    }
    w.tail = Some(from);
    let mut ext =
        [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for (b, y) in &vols {
        ext[0] = ext[0].min(b[0]);
        ext[3] = ext[3].max(b[3]);
        ext[2] = ext[2].min(b[2]);
        ext[5] = ext[5].max(b[5]);
        ext[1] = ext[1].min(*y);
        ext[4] = ext[4].max(*y);
    }
    w.segs.push(Seg { x0: ext[0], x1: ext[3], z0: ext[2], z1: ext[5], y0: ext[1], y1: ext[4], broken: false });
    Some(Port { x: end.x, y: end.y, z: end.edge, h: 0 })
}

fn l10_of(l: &Lay) -> bool {
    l.law >= EG_BROKEN_LAW
}

fn node(w: &mut Way, p: [f64; 3]) -> usize {
    w.nodes.push(p);
    w.nodes.len() - 1
}

/// `link(W, a, b, kind, road, one, climb)`: answers b.
fn link(w: &mut Way, a: usize, b: usize, kind: &'static str, road: f64, one: f64, climb: f64) -> usize {
    let (p, q) = (w.nodes[a], w.nodes[b]);
    let (dx, dy, dz) = (q[0] - p[0], q[1] - p[1], q[2] - p[2]);
    let len = if kind == "climb" || kind == "drop" {
        dy.abs() + eg_isqrt(dx * dx + dz * dz)
    } else {
        eg_isqrt(dx * dx + dy * dy + dz * dz)
    };
    w.links.push(ALink { a, b, kind, road, len, one, climb: (climb >= 0.0).then_some(climb) });
    b
}

fn nearest_node(w: &Way, p: [f64; 3]) -> usize {
    let (mut k, mut bd) = (0, f64::INFINITY);
    for (i, q) in w.nodes.iter().enumerate() {
        let d = (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2);
        if d < bd {
            bd = d;
            k = i;
        }
    }
    k
}

// ── the stretch ────────────────────────────────────────────────────────────────────────────────────────────────────

/// `stretch(...)`: the legs from `port` through `rooms` rooms toward `to_y` to a foot where `need` stands clear.
fn stretch(
    l: &mut Lay,
    w: &Way,
    port: Port,
    rooms: usize,
    to_y: f64,
    need: &Shape,
    direct: bool,
) -> Option<(Vec<Leg>, Port)> {
    if direct && rooms == 0 && port.h == 0 {
        let ahead: Vec<B6> = if need.door {
            door_leg(port).vols.iter().map(|q| q.b).collect()
        } else {
            need.vols.iter().map(|b| shift(b, port.x, port.y, port.z)).collect()
        };
        if (need.door || port.z + need.dz + EG_ASCENT_ROOM_ON_CM <= EG_ASCENT_BOUND_Z1)
            && ahead.iter().all(|b| {
                in_bound(b) && w.vols.iter().all(|q| q.leg == w.legs || eg_ascent_apart(b, &q.v.b, EG_ASCENT_APART_CM))
            })
        {
            return Some((vec![], port));
        }
    }
    let feet = feet_of(l, w, need, port, rooms);
    if feet.is_empty() {
        return None;
    }
    let draws = if l.plain { 3 * EG_ASCENT_DRAWS } else { EG_ASCENT_DRAWS };
    for foot in feet {
        for _ in 0..draws {
            if let Some(p) = program(l, w, port, rooms, to_y, need, foot) {
                return Some(p);
            }
        }
    }
    None
}

fn fl(x: f64) -> i64 {
    x.floor() as i64
}
fn ce(x: f64) -> i64 {
    x.ceil() as i64
}

/// `feetOf`: the cells a course (or the door) may stand at, the best `EG_ASCENT_FEET`.
fn feet_of(l: &mut Lay, w: &Way, need: &Shape, port: Port, rooms: usize) -> Vec<(f64, f64)> {
    let c = EG_APPROACH_CELL;
    let m = EG_ASCENT_APART_CM;
    let i0 = -fl((port.x + EG_ASCENT_BOUND_X) / c);
    let i1 = fl((EG_ASCENT_BOUND_X - port.x) / c);
    let j0 = -fl((port.z - EG_ASCENT_BOUND_Z0) / c);
    let j1 = fl((EG_ASCENT_BOUND_Z1 - port.z) / c);
    let ni = (i1 - i0 + 1).max(0) as usize;
    let nj = (j1 - j0 + 1).max(0) as usize;
    let mut occ = vec![0i32; ni * nj];
    for q in &w.vols {
        let b = &q.v.b;
        let a0 = i0.max(fl((b[0] - m - port.x) / c));
        let a1 = i1.min(ce((b[3] + m - port.x) / c));
        let c0 = j0.max(fl((b[2] - m - port.z) / c));
        let c1 = j1.min(ce((b[5] + m - port.z) / c));
        for i in a0..=a1 {
            for j in c0..=c1 {
                occ[(i - i0) as usize * nj + (j - j0) as usize] = 1;
            }
        }
    }
    let w1 = nj + 1;
    let mut sum = vec![0i32; (ni + 1) * w1];
    for a in 0..ni {
        for cc in 0..nj {
            sum[(a + 1) * w1 + cc + 1] =
                occ[a * nj + cc] + sum[a * w1 + cc + 1] + sum[(a + 1) * w1 + cc] - sum[a * w1 + cc];
        }
    }
    let rects: Vec<[i64; 4]> =
        need.plan().iter().map(|b| [fl(b[0] / c), ce(b[3] / c), fl(b[2] / c), ce(b[5] / c)]).collect();
    let free = |i: i64, j: i64| {
        rects.iter().all(|&[a0, a1, c0, c1]| {
            let (p0, p1, q0, q1) = (i + a0 - i0, i + a1 - i0 + 1, j + c0 - j0, j + c1 - j0 + 1);
            if p0 < 0 || q0 < 0 || p1 > ni as i64 || q1 > nj as i64 {
                return false;
            }
            let (p0, p1, q0, q1) = (p0 as usize, p1 as usize, q0 as usize, q1 as usize);
            sum[p1 * w1 + q1] - sum[p0 * w1 + q1] - sum[p1 * w1 + q0] + sum[p0 * w1 + q0] == 0
        })
    };
    let mut out: Vec<(f64, f64, f64)> = Vec::new();
    for i in i0..=i1 {
        for j in j0..=j1 {
            let x = port.x + i as f64 * c;
            let z = port.z + j as f64 * c;
            if !need.door && z + need.dz + EG_ASCENT_ROOM_ON_CM > EG_ASCENT_BOUND_Z1 {
                continue;
            }
            if z - (AP_RUN as f64 + 1.0) * c < EG_ASCENT_BOUND_Z0 {
                continue;
            }
            if !free(i, j) {
                continue;
            }
            let far = (x - port.x).abs() + (z - port.z).abs();
            let want = 1200.0 + rooms as f64 * 2600.0;
            let s = (far - want).abs() * 0.7
                + if need.door { 0.0 } else { (z - EG_ASCENT_BOUND_Z0) * 0.5 }
                + l.rp.draw() * 1600.0;
            out.push((x, z, s));
        }
    }
    out.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
    out.into_iter().take(EG_ASCENT_FEET).map(|q| (q.0, q.1)).collect()
}

/// The plan's chain checks (`fitsAll`, `clear`, `offFoot`) over the way laid and the legs placed.
struct Chain<'a> {
    w: &'a Way,
    placed: Vec<Vec<V>>,
    kinds: Vec<&'static str>,
    keep_off: Vec<B6>,
}

fn near(v: &B6, b: &V, j: bool) -> bool {
    if j {
        !b.brk || eg_ascent_apart(v, &b.b, EG_BROKEN_CLEAR_CM)
    } else {
        eg_ascent_apart(v, &b.b, EG_ASCENT_APART_CM)
    }
}

impl Chain<'_> {
    fn fits_all(&self, vols: &[V], extra: &[&[V]], extra_k: &[&'static str]) -> bool {
        let n = self.placed.len() + extra.len();
        let ck = |m: usize| {
            if m < self.kinds.len() {
                self.kinds[m]
            } else {
                extra_k.get(m - self.kinds.len()).copied().unwrap_or("")
            }
        };
        let joined = |m: usize| m + 1 == n || (m + 2 == n && ck(n - 1) == "landing");
        let adj_w = n == 0 || (n == 1 && ck(0) == "landing");
        let chain: Vec<&[V]> = self.placed.iter().map(Vec::as_slice).chain(extra.iter().copied()).collect();
        vols.iter().all(|vv| {
            in_bound(&vv.b)
                && self.w.vols.iter().all(|q| near(&vv.b, &q.v, adj_w && q.leg == self.w.legs))
                && chain.iter().enumerate().all(|(m, pv)| pv.iter().all(|b| near(&vv.b, b, joined(m))))
        })
    }
    fn clear(&self, vv: &V, extra: &[&[V]]) -> bool {
        self.w.vols.iter().all(|q| eg_ascent_apart(&vv.b, &q.v.b, EG_BROKEN_CLEAR_CM))
            && self
                .placed
                .iter()
                .map(Vec::as_slice)
                .chain(extra.iter().copied())
                .all(|pv| pv.iter().all(|b| eg_ascent_apart(&vv.b, &b.b, EG_BROKEN_CLEAR_CM)))
    }
    fn off_foot(&self, vols: &[V]) -> bool {
        vols.iter().all(|q| {
            let v = &q.b;
            self.keep_off
                .iter()
                .all(|b| v[3] + 300.0 <= b[0] || b[3] + 300.0 <= v[0] || v[5] + 300.0 <= b[2] || b[5] + 300.0 <= v[2])
        })
    }
    /// `brk(leg, chainV, chainK, off)`: the bridge broken where its break stands, else whole.
    fn brk(&self, l: &mut Lay, leg: Leg, chain_v: &[&[V]], chain_k: &[&'static str], off: bool) -> Leg {
        let b = break_leg(l, &leg, &mut |vols: &[V]| {
            self.fits_all(vols, chain_v, chain_k) && self.clear(&vols[1], chain_v) && (!off || self.off_foot(vols))
        });
        b.unwrap_or(leg)
    }
}

/// `program(...)`: the legs from `port` to `foot`, each checked as drawn; `None` where one does not stand.
fn program(
    l: &mut Lay,
    w: &Way,
    port: Port,
    rooms: usize,
    to_y: f64,
    need: &Shape,
    foot: (f64, f64),
) -> Option<(Vec<Leg>, Port)> {
    let mut legs: Vec<Leg> = vec![];
    let mut cur = port;
    let mut used: Vec<&'static str> = w.rooms.iter().map(|q| q.k).collect();
    let mut keep_off: Vec<B6> = need.plan().iter().map(|b| shift(b, foot.0, 0.0, foot.1)).collect();
    keep_off.push([foot.0 - 200.0, 0.0, foot.1 - 3.0 * EG_APPROACH_CELL, foot.0 + 200.0, 0.0, foot.1]);
    let mut ch = Chain { w, placed: vec![], kinds: vec![], keep_off };
    let to_foot = |p: &Port| (foot.0 - p.x).abs() + (foot.1 - p.z).abs();
    fn take(ch: &mut Chain, legs: &mut Vec<Leg>, cur: &mut Port, leg: Leg) -> bool {
        if !ch.fits_all(&leg.vols, &[], &[]) {
            return false;
        }
        ch.placed.push(leg.vols.clone());
        ch.kinds.push(leg.kind);
        *cur = leg.end;
        legs.push(leg);
        true
    }
    for _ in 0..rooms {
        let mut best: Option<(Vec<Leg>, Leg, f64)> = None;
        for _ in 0..EG_ASCENT_ROOM_CANDS {
            let left = to_y - cur.y;
            let pick = l.rp.draw();
            let run = die(&mut l.rp, EG_ASCENT_BRIDGE_CM[0] / 100.0, EG_ASCENT_BRIDGE_CM[1] / 100.0) * 100.0;
            let mut lead: Vec<Option<Leg>> = vec![];
            if pick < 0.3 && left.abs() > 250.0 {
                let r = die(&mut l.rp, 3.0, 6.0) * 100.0;
                lead.push(stair_leg(cur, left.signum() * left.abs().min(r)));
            } else {
                let b = ch.brk(l, bridge_leg(cur, run), &[], &[], true);
                let e = b.end;
                lead.push(Some(b));
                if pick < 0.65 {
                    lead.push(turn_toward(l, e, foot));
                }
            }
            let mut ok = true;
            for n in 0..lead.len() {
                if !ok {
                    break;
                }
                ok = match &lead[n] {
                    None => false,
                    Some(q) => {
                        let pv: Vec<&[V]> =
                            lead[..n].iter().map(|x| x.as_ref().map_or(&[][..], |x| x.vols.as_slice())).collect();
                        let pk: Vec<&'static str> =
                            lead[..n].iter().map(|x| x.as_ref().map_or("", |x| x.kind)).collect();
                        ch.fits_all(&q.vols, &pv, &pk) && ch.off_foot(&q.vols)
                    }
                };
            }
            if !ok {
                continue;
            }
            let lead: Vec<Leg> = lead.into_iter().flatten().collect();
            let end = lead[lead.len() - 1].end;
            let Some(room) = room_leg(l, end, to_y - end.y, &used) else { continue };
            let pv: Vec<&[V]> = lead.iter().map(|x| x.vols.as_slice()).collect();
            let pk: Vec<&'static str> = lead.iter().map(|x| x.kind).collect();
            if !ch.fits_all(&room.vols, &pv, &pk) || !ch.off_foot(&room.vols) {
                continue;
            }
            let probe = bridge_leg(room.end, 3.0 * EG_APPROACH_CELL);
            let mut pv2 = pv.clone();
            pv2.push(&room.vols);
            let mut pk2 = pk.clone();
            pk2.push("room");
            if !ch.fits_all(&probe.vols, &pv2, &pk2) {
                continue;
            }
            let sc = to_foot(&room.end)
                + if room.end.h == 0 && foot.1 < room.end.z { 1500.0 } else { 0.0 }
                + l.rp.draw() * 1200.0;
            if best.as_ref().is_none_or(|b| sc < b.2) {
                best = Some((lead, room, sc));
            }
        }
        let (lead, room, _) = best?;
        for q in lead {
            take(&mut ch, &mut legs, &mut cur, q);
        }
        let k = room.room.as_ref().map_or("", |r| r.k);
        take(&mut ch, &mut legs, &mut cur, room);
        used.push(k);
    }
    let left = to_y - cur.y;
    if left.abs() > 300.0 {
        if let Some(st) = stair_leg(cur, left.signum() * left.abs().min(600.0)) {
            if ch.fits_all(&st.vols, &[], &[]) {
                take(&mut ch, &mut legs, &mut cur, st);
            }
        }
    }
    if cur.y.abs() > EG_ASCENT_BOUND_Y - 300.0 {
        return None;
    }
    let shape = need.plan();
    let way = {
        let chr = &ch;
        let mut check = |l: &mut Lay, way: &mut Vec<Leg>| -> i64 {
            for n in 0..way.len() {
                let cv: Vec<Vec<V>> = way[..n].iter().map(|q| q.vols.clone()).collect();
                let cvr: Vec<&[V]> = cv.iter().map(Vec::as_slice).collect();
                let ck: Vec<&'static str> = way[..n].iter().map(|q| q.kind).collect();
                if way[n].kind == "bridge" {
                    let leg = way[n].clone();
                    way[n] = chr.brk(l, leg, &cvr, &ck, false);
                }
                if !chr.fits_all(&way[n].vols, &cvr, &ck) {
                    return n as i64;
                }
            }
            let at = way[way.len() - 1].end;
            if !need.door && at.z + need.dz + EG_ASCENT_ROOM_ON_CM > EG_ASCENT_BOUND_Z1 {
                return -2;
            }
            let ahead: Vec<V> = if need.door {
                door_leg(at).vols
            } else {
                need.vols.iter().map(|b| v(shift(b, at.x, at.y, at.z))).collect()
            };
            let cv: Vec<&[V]> = way.iter().map(|q| q.vols.as_slice()).collect();
            let ck: Vec<&'static str> = way.iter().map(|q| q.kind).collect();
            if chr.fits_all(&ahead, &cv, &ck) {
                -1
            } else {
                -2
            }
        };
        if l.law >= EG_BROKEN_LAW {
            let (a, unreached) =
                approach(l, chr, cur, foot, &mut check, &shape, EG_BROKEN_RUN, AP_POPS >> 2, EG_BROKEN_SPLIT_CM);
            if a.is_none() && !unreached {
                approach(l, chr, cur, foot, &mut check, &shape, 2, AP_POPS, EG_BROKEN_SPLIT_CM).0
            } else {
                a
            }
        } else {
            approach(l, chr, cur, foot, &mut check, &shape, 2, AP_POPS, f64::INFINITY).0
        }
    };
    for leg in way? {
        if !take(&mut ch, &mut legs, &mut cur, leg) {
            return None;
        }
    }
    Some((legs, cur))
}

/// `turnToward(port, foot, rp)`: a landing turning toward the foot.
fn turn_toward(l: &mut Lay, port: Port, foot: (f64, f64)) -> Option<Leg> {
    let (dx, dz) = (foot.0 - port.x, foot.1 - port.z);
    let mut opts: Vec<usize> = (0..4).filter(|q| *q != port.h && *q != (port.h + 2) % 4).collect();
    let val = |q: usize| DIR[q][0] * dx + DIR[q][1] * dz;
    opts.sort_by(|a, b| (val(*b) - val(*a)).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
    let to = if l.rp.draw() < 0.8 { opts[0] } else { opts[1] };
    turn_leg(port, to)
}

/// `approach(...)`: A* over the hall's grid from `port` to `foot`; its legs, and whether no way reaches at all.
#[allow(clippy::type_complexity)]
fn approach(
    l: &mut Lay,
    ch: &Chain,
    port: Port,
    foot: (f64, f64),
    check: &mut dyn FnMut(&mut Lay, &mut Vec<Leg>) -> i64,
    shape: &[B6],
    into: usize,
    pop_max: usize,
    split: f64,
) -> (Option<Vec<Leg>>, bool) {
    let c = EG_APPROACH_CELL;
    let y = port.y;
    let i0 = -fl((port.x + EG_ASCENT_BOUND_X) / c);
    let i1 = fl((EG_ASCENT_BOUND_X - port.x) / c);
    let j0 = -fl((port.z - EG_ASCENT_BOUND_Z0) / c);
    let j1 = fl((EG_ASCENT_BOUND_Z1 - port.z) / c);
    let gi = round((foot.0 - port.x) / c) as i64;
    let gj = round((foot.1 - port.z) / c) as i64;
    if gi < i0 || gi > i1 || gj < j0 || gj > j1 || (gi == 0 && gj == 0) {
        return (None, true);
    }
    let ni = (i1 - i0 + 1) as usize;
    let nj = (j1 - j0 + 1) as usize;
    let cells = ni * nj;
    let mut held = vec![0u8; cells];
    let at = |i: i64, j: i64| (i - i0) as usize * nj + (j - j0) as usize;
    let lo = y - HANG_DISC;
    let hi = y + EG_ASCENT_HEAD_CM;
    let pad_b = EG_ASCENT_APART_CM + EG_ASCENT_STAIR_HW;
    let pad_l = EG_ASCENT_APART_CM + EG_ASCENT_LANDING_CM;
    let (sx, sz) = (DIR[port.h][0] as i64, DIR[port.h][1] as i64);
    let rank = [0u8, 4, 1, 3];
    let mark = |held: &mut Vec<u8>, b: &B6, near: bool| {
        let over = b[4] <= lo || b[1] >= hi;
        let a0 = i0.max(ce((b[0] - pad_l - port.x) / c));
        let a1 = i1.min(fl((b[3] + pad_l - port.x) / c));
        let c0 = j0.max(ce((b[2] - pad_l - port.z) / c));
        let c1 = j1.min(fl((b[5] + pad_l - port.z) / c));
        for i in a0..=a1 {
            for j in c0..=c1 {
                if near && ((i == 0 && j == 0) || (i == sx && j == sz) || (i == 2 * sx && j == 2 * sz)) {
                    continue;
                }
                let x = port.x + i as f64 * c;
                let z = port.z + j as f64 * c;
                let in_b = x >= b[0] - pad_b && x <= b[3] + pad_b && z >= b[2] - pad_b && z <= b[5] + pad_b;
                let vv: u8 = if over {
                    2
                } else if in_b {
                    1
                } else {
                    3
                };
                let k = at(i, j);
                if rank[vv as usize] > rank[held[k] as usize] {
                    held[k] = vv;
                }
            }
        }
    };
    let n0 = ch.placed.len();
    let adj_w = n0 == 0 || (n0 == 1 && ch.kinds[0] == "landing");
    for q in &ch.w.vols {
        mark(&mut held, &q.v.b, adj_w && q.leg == ch.w.legs);
    }
    for (n, pv) in ch.placed.iter().enumerate() {
        let nr = n + 1 == n0 || (n + 2 == n0 && ch.kinds[n0 - 1] == "landing");
        for b in pv {
            mark(&mut held, &b.b, nr);
        }
    }
    let fx = port.x + gi as f64 * c;
    let fz = port.z + gj as f64 * c;
    let keep: [Option<usize>; 3] =
        [Some(at(gi, gj)), (gj > j0).then(|| at(gi, gj - 1)), (gj - 2 >= j0).then(|| at(gi, gj - 2))];
    let was: Vec<u8> = keep.iter().map(|k| k.map_or(0, |k| held[k])).collect();
    for b in shape {
        mark(&mut held, &shift(b, fx, y, fz), false);
    }
    for (n, k) in keep.iter().enumerate() {
        if let Some(k) = k {
            held[*k] = was[n];
        }
    }
    let rt = AP_RUN;
    let r_max = rt.max(into);
    let ns = cells * 4 * (r_max + 1);
    let nsf = ns as f64;
    let mut g = vec![0f64; ns];
    let mut prev = vec![-1i64; ns];
    let mut seen = vec![0u32; ns];
    let mut shut = vec![0u32; ns];
    let mut fill_seen = vec![0u32; cells];
    let mut stamp = 0u32;
    let sid = |k: usize, h: usize, r: usize| (k * 4 + h) * (r_max + 1) + r;
    let j_in = gj - into as i64 + 1;
    let est = |k: usize| -> f64 {
        let i = (k / nj) as i64 + i0;
        let j = (k % nj) as i64 + j0;
        if into > 2 {
            if i == gi && j <= gj {
                (gj - j) as f64
            } else {
                ((i - gi).abs() + if j <= j_in { gj - j } else { j - j_in + gj - j_in }) as f64
            }
        } else {
            ((i - gi).abs() + (j - gj).abs()) as f64
        }
    };
    let mut heap: Vec<f64> = Vec::new();
    for _round in 0..AP_ROUNDS {
        stamp += 1;
        let mk = stamp;
        let mut fill: Vec<usize> = Vec::with_capacity(cells);
        fill.push(at(0, 0));
        fill_seen[at(0, 0)] = mk;
        let mut qh = 0;
        while qh < fill.len() {
            let k = fill[qh];
            qh += 1;
            let i = (k / nj) as i64 + i0;
            let j = (k % nj) as i64 + j0;
            for d in DIR {
                let (ni2, nj2) = (i + d[0] as i64, j + d[1] as i64);
                if ni2 < i0 || ni2 > i1 || nj2 < j0 || nj2 > j1 {
                    continue;
                }
                let nk = at(ni2, nj2);
                if fill_seen[nk] == mk || held[nk] == 1 {
                    continue;
                }
                fill_seen[nk] = mk;
                fill.push(nk);
            }
        }
        if fill_seen[at(gi, gj)] != mk {
            return (None, true);
        }
        stamp += 1;
        let gen = stamp;
        heap.clear();
        let start = sid(at(0, 0), port.h, rt - AP_FIRST);
        g[start] = 0.0;
        prev[start] = -1;
        seen[start] = gen;
        heap_push(&mut heap, est(at(0, 0)) * nsf + start as f64);
        let mut pops = 0usize;
        let mut refused = false;
        while !heap.is_empty() && pops < pop_max {
            let s = (heap_pop(&mut heap) % nsf) as usize;
            if shut[s] == gen {
                continue;
            }
            shut[s] = gen;
            pops += 1;
            let r = s % (r_max + 1);
            let h = (s / (r_max + 1)) % 4;
            let k = s / (4 * (r_max + 1));
            let i = (k / nj) as i64 + i0;
            let j = (k % nj) as i64 + j0;
            if i == gi && j == gj && h == 0 && r >= into {
                let Some(mut legs) = way_legs(&prev, s, port, i0, j0, nj, r_max, split) else { return (None, false) };
                let bad = check(l, &mut legs);
                if bad == -1 {
                    return (Some(legs), false);
                }
                if bad == -2 {
                    return (None, false);
                }
                let b = legs[bad as usize].vols[0].b;
                let a0 = i0.max(fl((b[0] - port.x) / c));
                let a1 = i1.min(ce((b[3] - port.x) / c));
                let c0 = j0.max(fl((b[2] - port.z) / c));
                let c1 = j1.min(ce((b[5] - port.z) / c));
                let mut marked = 0;
                for ii in a0..=a1 {
                    for jj in c0..=c1 {
                        let kk = at(ii, jj);
                        if !(ii == 0 && jj == 0) && !(ii == gi && jj == gj) && held[kk] != 1 {
                            held[kk] = 1;
                            marked += 1;
                        }
                    }
                }
                if marked == 0 {
                    return (None, false);
                }
                refused = true;
                break;
            }
            let mut moves: Vec<(usize, usize, f64)> = vec![(h, r_max.min(r + 1), 1.0)];
            if !(i == 0 && j == 0) && held[k] != 3 && r >= rt {
                moves.push(((h + 1) % 4, 1, 1.0 + AP_TURN));
                moves.push(((h + 3) % 4, 1, 1.0 + AP_TURN));
            }
            for (h2, r2, cost) in moves {
                let (ni2, nj2) = (i + DIR[h2][0] as i64, j + DIR[h2][1] as i64);
                if ni2 < i0 || ni2 > i1 || nj2 < j0 || nj2 > j1 {
                    continue;
                }
                let nk = at(ni2, nj2);
                if held[nk] == 1 {
                    continue;
                }
                let nsid = sid(nk, h2, r2);
                let d = g[s] + cost + if held[nk] == 2 { AP_OVER } else { 0.0 };
                if seen[nsid] != gen || d < g[nsid] {
                    seen[nsid] = gen;
                    g[nsid] = d;
                    prev[nsid] = s as i64;
                    heap_push(&mut heap, (d + est(nk)) * nsf + nsid as f64);
                }
            }
        }
        if !refused {
            return (None, false);
        }
    }
    (None, false)
}

fn heap_push(heap: &mut Vec<f64>, v: f64) {
    heap.push(v);
    let mut c = heap.len() - 1;
    while c > 0 {
        let p = (c - 1) >> 1;
        if heap[p] <= heap[c] {
            break;
        }
        heap.swap(p, c);
        c = p;
    }
}

fn heap_pop(heap: &mut Vec<f64>) -> f64 {
    let top = heap[0];
    let last = heap.pop().unwrap_or(top);
    if !heap.is_empty() {
        heap[0] = last;
        let mut c = 0;
        loop {
            let (lc, rc) = (2 * c + 1, 2 * c + 2);
            let mut m = c;
            if lc < heap.len() && heap[lc] < heap[m] {
                m = lc;
            }
            if rc < heap.len() && heap[rc] < heap[m] {
                m = rc;
            }
            if m == c {
                break;
            }
            heap.swap(m, c);
            c = m;
        }
    }
    top
}

/// `wayLegs`: the legs of the way A* found to state `s`.
fn way_legs(
    prev: &[i64],
    s: usize,
    port: Port,
    i0: i64,
    j0: i64,
    nj: usize,
    r_max: usize,
    split: f64,
) -> Option<Vec<Leg>> {
    let c = EG_APPROACH_CELL;
    let mut path = vec![];
    let mut q = s as i64;
    while q >= 0 {
        path.push(q as usize);
        q = prev[q as usize];
    }
    path.reverse();
    let cell_of = |q: usize| {
        let k = q / (4 * (r_max + 1));
        ((k / nj) as i64 + i0, (k % nj) as i64 + j0)
    };
    let head_of = |q: usize| (q / (r_max + 1)) % 4;
    let mut legs = vec![];
    let mut cur = port;
    for n in 1..path.len() {
        if head_of(path[n]) == head_of(path[n - 1]) {
            continue;
        }
        let (ci, cj) = cell_of(path[n - 1]);
        let (cx, cz) = (port.x + ci as f64 * c, port.z + cj as f64 * c);
        let run = (cx - cur.x).abs() + (cz - cur.z).abs() - EG_ASCENT_LANDING_CM;
        if run < 0.0 {
            return None;
        }
        if run > 0.0 {
            cur = bridges(&mut legs, cur, run, split);
        }
        let t = turn_leg(cur, head_of(path[n]))?;
        cur = t.end;
        legs.push(t);
    }
    let (fi, fj) = cell_of(s);
    let (fx, fz) = (port.x + fi as f64 * c, port.z + fj as f64 * c);
    let run = (fx - cur.x).abs() + (fz - cur.z).abs();
    if cur.x != fx && cur.z != fz {
        return None;
    }
    if run > 0.0 {
        bridges(&mut legs, cur, run, split);
    }
    (!legs.is_empty()).then_some(legs)
}

/// `bridges`: a straight run as its bridges; answers the run's end.
fn bridges(legs: &mut Vec<Leg>, mut cur: Port, run: f64, split: f64) -> Port {
    let n = 1f64.max((run / split).ceil().min((run / EG_BROKEN_CHUNK_CM).floor()));
    let mut q = 0.0;
    while q < n {
        let len = if q == n - 1.0 { run - (run / n).floor() * (n - 1.0) } else { (run / n).floor() };
        let b = bridge_leg(cur, len);
        cur = b.end;
        legs.push(b);
        q += 1.0;
    }
    cur
}

fn plain_leg(kind: &'static str, start: Port, end: Port, vols: Vec<V>) -> Leg {
    Leg { kind, len: 0.0, rise: 0.0, start, end, vols, br: None, c: [0.0, 0.0], room: None }
}

/// `bridgeLeg(port, len)`: a bridge `len` on from `port` along its heading.
fn bridge_leg(port: Port, len: f64) -> Leg {
    let [dx, dz] = DIR[port.h];
    let hw = 200.0;
    let (bx, bz) = (port.x + dx * len, port.z + dz * len);
    let w = |d: f64| if d != 0.0 { hw } else { 0.0 };
    let b = floor_vol(
        port.x.min(bx) - w(dz),
        port.z.min(bz) - w(dx),
        port.x.max(bx) + w(dz),
        port.z.max(bz) + w(dx),
        port.y,
        port.y,
        HANG_BAND,
    );
    let mut leg = plain_leg("bridge", port, Port { x: bx, z: bz, ..port }, vec![v(b)]);
    leg.len = len;
    leg
}

/// `breakLeg(H, leg, fits)`: the bridge broken, or `None` where it stays whole.
fn break_leg(l: &mut Lay, leg: &Leg, fits: &mut dyn FnMut(&[V]) -> bool) -> Option<Leg> {
    if !(l.law >= EG_BROKEN_LAW) || leg.kind != "bridge" || leg.br.is_some() || leg.len < EG_BROKEN_MIN_CM {
        return None;
    }
    let hd = leg.start.h;
    let band = EG_BROKEN_KINDS.get(l.bnd).copied().unwrap_or(EG_BROKEN_KINDS[0]);
    let kinds: Vec<&'static str> =
        if hd != 0 { band.iter().copied().filter(|q| EG_BROKEN_TURNED.contains(q)).collect() } else { band.to_vec() };
    let room = leg.len - 2.0 * EG_BROKEN_FOOT_CM;
    let want = EG_BROKEN_MOST.min(
        die(&mut l.rp, EG_BROKEN_PIECES[0], EG_BROKEN_PIECES[1])
            + (0f64.max(room - EG_BROKEN_LONG_CM) / EG_BROKEN_PER_CM).floor(),
    );
    let pool: Vec<&'static str> = if want == 1.0 && kinds.iter().any(|q| *q != "still") {
        kinds.iter().copied().filter(|q| *q != "still").collect()
    } else {
        kinds
    };
    let k = pool[((l.rp.draw() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
    let (sw, sd) = eg_step_size(k);
    let dd = if hd % 2 == 1 { sw } else { sd };
    let mut drawn: Vec<BrPiece> = vec![];
    let mut used = 0.0;
    let mut q = 0.0;
    while q < want {
        let g = die(&mut l.rp, EG_GAP_MIN_CM, EG_GAP_MAX_CM);
        if used + g + dd + EG_GAP_MIN_CM > room {
            break;
        }
        let mut p = BrPiece { k, gap: g, amp: 0.0, period: 0.0, phase: 0.0, beat: 0.0, at: 0.0 };
        if k == "drift" {
            p.amp = die(&mut l.rp, 100.0, 200.0);
            p.period = die(&mut l.rp, 40.0, 70.0) * 100.0;
            p.phase = q * 900.0;
        } else if k == "beat" {
            p.beat = (q % 2.0) * EG_BEAT_HALF_MS;
        } else if k == "pend" {
            p.period = die(&mut l.rp, 30.0, 50.0) * 100.0;
            p.phase = q * 700.0;
        } else if k == "vent" {
            p.period = die(&mut l.rp, 40.0, 60.0) * 100.0;
            p.phase = die(&mut l.rp, 0.0, 39.0) * 100.0;
        }
        drawn.push(p);
        used += g + dd;
        q += 1.0;
    }
    if drawn.is_empty() {
        return None;
    }
    let last_g = die(&mut l.rp, EG_GAP_MIN_CM, EG_GAP_MAX_CM);
    let s = leg.start;
    let [ux, uz] = DIR[hd];
    let pt = |t: f64| [s.x + ux * t, s.z + uz * t];
    let bx = |t0: f64, t1: f64, hw: f64, hang: f64| {
        let ([ax, az], [bx, bz]) = (pt(t0), pt(t1));
        let w = |d: f64| if d != 0.0 { hw } else { 0.0 };
        floor_vol(ax.min(bx) - w(uz), az.min(bz) - w(ux), ax.max(bx) + w(uz), az.max(bz) + w(ux), s.y, s.y, hang)
    };
    for n in (1..=drawn.len()).rev() {
        let mut pieces: Vec<BrPiece> = drawn[..n].to_vec();
        let u: f64 = pieces.iter().fold(0.0, |t, p| t + p.gap + dd);
        let last = last_g.min(room - u);
        let free = room - u - last;
        let sway = if k == "drift" {
            pieces.iter().map(|p| p.amp).fold(f64::NEG_INFINITY, f64::max)
        } else if k == "pend" {
            round((EG_PEND_REACH + EG_PEND_HALF) * 100.0)
        } else {
            0.0
        };
        let across = 200f64.max(half(if hd % 2 == 1 { sd } else { sw }) + sway);
        for f in EG_BROKEN_SLIDES {
            let a = EG_BROKEN_FOOT_CM + if f == 0.5 { half(free) } else { (free * f).floor() };
            let b = a + u + last;
            let mut e = a;
            for p in &mut pieces {
                p.at = e + p.gap + half(dd);
                e += p.gap + dd;
            }
            let brk = bx(a, b, across, HANG_STEP);
            let vols =
                vec![v(bx(0.0, a, 200.0, HANG_BAND)), V { b: brk, brk: true }, v(bx(b, leg.len, 200.0, HANG_BAND))];
            if fits(&vols) {
                let mut out = leg.clone();
                out.br = Some(Br {
                    a,
                    b,
                    hd,
                    d: dd,
                    x0: brk[0],
                    x1: brk[3],
                    z0: brk[2],
                    z1: brk[5],
                    pieces: pieces.clone(),
                });
                out.vols = vols;
                return Some(out);
            }
        }
    }
    None
}

/// `stairLeg(port, rise)`: a stair along the heading rising `rise`.
fn stair_leg(port: Port, rise: f64) -> Option<Leg> {
    if rise == 0.0 || rise.is_nan() {
        return None;
    }
    let [dx, dz] = DIR[port.h];
    let run = eg_stair_run(rise) + 100.0;
    let hw = EG_ASCENT_STAIR_HW;
    let (bx, bz, y1) = (port.x + dx * run, port.z + dz * run, port.y + rise);
    let w = |d: f64| if d != 0.0 { hw } else { 0.0 };
    let b = floor_vol(
        port.x.min(bx) - w(dz),
        port.z.min(bz) - w(dx),
        port.x.max(bx) + w(dz),
        port.z.max(bz) + w(dx),
        port.y.min(y1),
        port.y.max(y1),
        HANG_BAND,
    );
    let mut leg = plain_leg("stair", port, Port { x: bx, y: y1, z: bz, h: port.h }, vec![v(b)]);
    leg.rise = rise;
    Some(leg)
}

/// `turnLeg(null, port, null, to)`: a landing whose near rim is `port`, the way on along heading `h`.
fn turn_leg(port: Port, h: usize) -> Option<Leg> {
    let r = EG_ASCENT_LANDING_CM;
    let [dx, dz] = DIR[port.h];
    let (cx, cz) = (port.x + dx * r, port.z + dz * r);
    if h == (port.h + 2) % 4 {
        return None;
    }
    let [ex, ez] = DIR[h];
    let mut leg = plain_leg(
        "landing",
        port,
        Port { x: cx + ex * r, y: port.y, z: cz + ez * r, h },
        vec![v(floor_vol(cx - r, cz - r, cx + r, cz + r, port.y, port.y, HANG_DISC))],
    );
    leg.c = [cx, cz];
    Some(leg)
}

/// `roomLeg(H, port, left, used, rp)`: a room on the way at `port`.
fn room_leg(l: &mut Lay, port: Port, left: f64, used: &[&'static str]) -> Option<Leg> {
    let bag: &[&'static str] = if left.abs() < 300.0 {
        &BAG_LEVEL
    } else if left > 0.0 {
        &BAG_CLIMB
    } else {
        &BAG_FALL
    };
    let fresh: Vec<&'static str> = bag.iter().copied().filter(|k| !used.contains(k)).collect();
    let pool: Vec<&'static str> = if fresh.is_empty() { bag.to_vec() } else { fresh };
    let k = if l.law >= EG_BROKEN_LAW {
        pool[((l.rp.draw() * pool.len() as f64).floor() as usize).min(pool.len() - 1)]
    } else {
        let m = pool.len().min(4) as f64;
        pool[(pool.len() - 1).min((l.rp.draw() * m).floor() as usize)]
    };
    let p = {
        let rp = &mut l.rp;
        eg_room_draw(k, &mut || rp.draw())
    };
    let kit = if k == "corridor" || k == "switchback" { EG_PASSAGE_KITS[l.bnd][0] } else { EG_CHAMBER_KITS[l.bnd][0] };
    let bnd = l.bnd as f64;
    let r0 = eg_room_build(k, &p, &[0], bnd, kit);
    let pairs: Vec<(usize, usize, f64)> =
        eg_room_pairs(k).iter().map(|&[i, o]| (i, o, r0.sockets[o].y - r0.sockets[i].y)).collect();
    let want: Vec<(usize, usize, f64)> = pairs
        .iter()
        .copied()
        .filter(|q| if left.abs() < 300.0 { q.2.abs() <= 250.0 } else { q.2.signum() == left.signum() && q.2 != 0.0 })
        .collect();
    let cands = if want.is_empty() { pairs } else { want };
    let pr = cands[((l.rp.draw() * cands.len() as f64).floor() as usize).min(cands.len() - 1)];
    let r1 = eg_room_build(k, &p, &[pr.0, pr.1], bnd, kit);
    room_main(&r1, r1.sockets[pr.0].n, r1.sockets[pr.1].n)?;
    let t = eg_turn_for(r1.sockets[pr.0].yaw, port.h as f64);
    let r = eg_room_turned(&r1, pr.0, t);
    let bx = eg_room_box(&r);
    let o = &r.sockets[pr.1];
    let end = Port { x: port.x + o.x, y: port.y + o.y, z: port.z + o.z, h: eg_heading_of(o.yaw) };
    let mut leg = plain_leg("room", port, end, vec![v(shift(&bx, port.x, port.y, port.z))]);
    leg.room = Some(RoomPick { k, p, kit, i: pr.0, o: pr.1, t, down: pr.2 < 0.0 });
    Some(leg)
}

/// `doorLeg(port)`: a bridge on and the end plate; `end` the bridge's end, `c` the plate's middle.
fn door_leg(port: Port) -> Leg {
    let b = bridge_leg(port, 500.0);
    let [dx, dz] = DIR[port.h];
    let (cx, cz) = (b.end.x + dx * 500.0, b.end.z + dz * 500.0);
    let mut vols = b.vols.clone();
    vols.push(v(floor_vol(cx - 500.0, cz - 500.0, cx + 500.0, cz + 500.0, port.y, port.y, HANG_DISC)));
    let mut leg = plain_leg("door", port, b.end, vols);
    leg.c = [cx, cz];
    leg
}

/// `commit(H, W, leg)`: a leg laid for real.
fn commit(l: &mut Lay, w: &mut Way, leg: &Leg) {
    w.legs += 1;
    let id = w.legs;
    let s = leg.start;
    w.leg_kind.insert(id, leg.kind);
    let y = s.y.min(leg.end.y);
    let prev_landing = w.leg_kind.get(&(id.wrapping_sub(1))) == Some(&"landing");
    for vv in &leg.vols {
        let mut add = vec![];
        for q in &w.vols {
            let joined = q.leg + 1 == id || (q.leg + 2 == id && prev_landing);
            if !joined && q.part != Some(w.part) && over_plan(&vv.b, &q.v.b) {
                add.push((q.part, w.part));
            }
        }
        w.crossed.extend(add);
        w.vols.push(WVol {
            v: *vv,
            leg: id,
            y: if leg.kind == "room" { vv.b[1] + 50.0 } else { y },
            kind: leg.kind,
            part: Some(w.part),
        });
    }
    let from = w.tail.unwrap_or(0);
    match (leg.kind, &leg.br, &leg.room) {
        ("bridge", Some(br), _) => {
            let [ux, uz] = DIR[br.hd];
            let at = |t: f64| [s.x + ux * t, s.z + uz * t];
            let [ax, az] = at(br.a);
            let [bx, bz] = at(br.b);
            l.lane(s.x, s.z, ax, az, 200.0, "bridge", s.y);
            if br.hd == 0 {
                l.set(SetTo { x: Some(s.x), y: Some(s.y), edge: Some(az), road: Some(0.0), x_road: Some(0.0) });
                l.s.road(0.0, None);
                l.s.floor(s.y);
                for p in &br.pieces {
                    let o = StepO {
                        x: Some(0.0),
                        amp: Some(p.amp),
                        period: Some(p.period),
                        phase: Some(p.phase),
                        beat: Some(p.beat),
                        size: None,
                    };
                    l.step(p.k, p.gap, o);
                }
            } else {
                let n = br.pieces.len();
                for (q, p) in br.pieces.iter().enumerate() {
                    let [px, pz] = at(p.at);
                    let o = PutOpts {
                        x: px,
                        y: s.y,
                        z: pz,
                        gap: p.gap,
                        period: p.period,
                        phase: p.phase,
                        beat: p.beat,
                        hd: br.hd as f64,
                        after: if q == n - 1 { br.b - p.at - half(br.d) } else { 0.0 },
                    };
                    l.s.put(p.k, &o);
                }
            }
            l.lane(bx, bz, leg.end.x, leg.end.z, 200.0, "bridge", s.y);
            let na = node(w, [ax, s.y, az]);
            let a = link(w, from, na, "bridge", 0.0, 0.0, -1.0);
            let nb = node(w, [bx, s.y, bz]);
            let b = link(w, a, nb, "span", 0.0, 0.0, -1.0);
            let ne = node(w, [leg.end.x, leg.end.y, leg.end.z]);
            w.tail = Some(link(w, b, ne, "bridge", 0.0, 0.0, -1.0));
            w.segs.push(Seg {
                x0: br.x0,
                x1: br.x1,
                z0: if br.hd == 0 { s.z } else { br.z0 },
                z1: if br.hd == 0 { leg.end.z } else { br.z1 },
                y0: s.y,
                y1: s.y,
                broken: true,
            });
        }
        ("bridge", None, _) => {
            l.lane(s.x, s.z, leg.end.x, leg.end.z, 200.0, "bridge", s.y);
            let ne = node(w, [leg.end.x, leg.end.y, leg.end.z]);
            w.tail = Some(link(w, from, ne, "bridge", 0.0, 0.0, -1.0));
        }
        ("stair", _, _) => {
            let up = leg.rise > 0.0;
            let (a, b) = if up { (s, leg.end) } else { (leg.end, s) };
            l.p.ramps.push(super::lay::RampP {
                ax: a.x,
                az: a.z,
                bx: b.x,
                bz: b.z,
                hw: EG_ASCENT_STAIR_HW,
                y0: a.y,
                y1: b.y,
            });
            let ne = node(w, [leg.end.x, leg.end.y, leg.end.z]);
            w.tail = Some(link(w, from, ne, "stair", 0.0, 0.0, -1.0));
        }
        ("landing", _, _) => {
            l.disc(leg.c[0], leg.c[1], EG_ASCENT_LANDING_CM, "landing", s.y);
            let nc = node(w, [leg.c[0], s.y, leg.c[1]]);
            let c = link(w, from, nc, "walk", 0.0, 0.0, -1.0);
            let ne = node(w, [leg.end.x, leg.end.y, leg.end.z]);
            w.tail = Some(link(w, c, ne, "walk", 0.0, 0.0, -1.0));
        }
        ("room", _, Some(rp)) => commit_room(l, w, leg, rp, from),
        _ => {}
    }
}

fn commit_room(l: &mut Lay, w: &mut Way, leg: &Leg, rp: &RoomPick, from: usize) {
    let s = leg.start;
    let r = eg_room_turned(&eg_room_build(rp.k, &rp.p, &[rp.i, rp.o], l.bnd as f64, rp.kit), rp.i, rp.t);
    let hero = l.room_lay(&r, rp.o, s.x, s.y, s.z, &format!("room:{}", rp.k));
    w.rooms.push(ARoom { k: rp.k, hero });
    let used_s = [r.in_i, rp.o];
    let mut sock_n: HashMap<usize, usize> = HashMap::new();
    for (i, q) in r.sockets.iter().enumerate() {
        sock_n.insert(q.n, i);
        sock_n.insert(q.ni, i);
    }
    let in_n = r.sockets[r.in_i].n;
    let mut ids: HashMap<usize, usize> = HashMap::new();
    let mut nid = |w: &mut Way, n: usize| -> usize {
        if let Some(&q) = ids.get(&n) {
            return q;
        }
        let q = if n == in_n {
            from
        } else {
            let p = r.nodes[n];
            node(w, [s.x + p[0], s.y + p[1], s.z + p[2]])
        };
        ids.insert(n, q);
        q
    };
    let Some(main) = room_main(&r, in_n, r.sockets[rp.o].n) else { return };
    let mut on_main: HashSet<usize> = HashSet::from([in_n]);
    for &(li, _) in &main {
        on_main.insert(r.links[li].a);
        on_main.insert(r.links[li].b);
    }
    let open: Vec<usize> = (0..r.links.len())
        .filter(|&li| {
            let q = &r.links[li];
            main.iter().any(|m| m.0 == li)
                || [q.a, q.b].iter().all(|n| sock_n.get(n).is_none_or(|si| used_s.contains(si)) || on_main.contains(n))
        })
        .collect();
    let mut reach = on_main.clone();
    let mut grew = true;
    while grew {
        grew = false;
        for &li in &open {
            let q = &r.links[li];
            if reach.contains(&q.a) != reach.contains(&q.b) {
                reach.insert(q.a);
                reach.insert(q.b);
                grew = true;
            }
        }
    }
    let c0 = w.climbs.len() as f64;
    for &li in open.iter().filter(|&&li| reach.contains(&r.links[li].a) && reach.contains(&r.links[li].b)) {
        let q = &r.links[li];
        let cl = match q.climb {
            Some(c) if c >= 0.0 => c0 + c,
            _ => -1.0,
        };
        if let Some(m) = main.iter().find(|m| m.0 == li) {
            let (a, b) = if m.1 { (q.b, q.a) } else { (q.a, q.b) };
            let (na, nb) = (nid(w, a), nid(w, b));
            link(w, na, nb, q.kind, 0.0, q.one, cl);
        } else {
            let (na, nb) = (nid(w, q.a), nid(w, q.b));
            link(w, na, nb, q.kind, if q.road == 0.0 { 1.0 } else { q.road }, q.one, cl);
        }
    }
    let out_n = r.sockets[rp.o].n;
    w.tail = Some(nid(w, out_n));
    for c in &r.climbs {
        let mut c2 = c.clone();
        c2.x0 = c.x0 + s.x;
        c2.z0 = c.z0 + s.z;
        c2.x1 = c.x1 + s.x;
        c2.z1 = c.z1 + s.z;
        c2.y0 = c.y0 + s.y;
        c2.y1 = c.y1 + s.y;
        c2.ledges = c.ledges.iter().map(|y| y + s.y).collect();
        w.climbs.push(c2);
    }
    if rp.down {
        for wl in &r.wells {
            w.wells.push(Well {
                poly: wl.poly.iter().map(|p| [p[0] + s.x, p[1] + s.z]).collect(),
                y0: wl.y0 + s.y,
                y1: wl.y1 + s.y,
            });
        }
    }
}

/// `roomMain(R, links, a, b)`: a room's main way by the fewest centimetres, each link (its index) and whether it is
/// taken backward.
fn room_main(r: &Room, a: usize, b: usize) -> Option<Vec<(usize, bool)>> {
    let n = r.nodes.len();
    let mut dist = vec![f64::INFINITY; n];
    let mut prev: Vec<Option<(usize, bool, usize)>> = vec![None; n];
    let mut done = vec![false; n];
    dist[a] = 0.0;
    let len = |li: usize| {
        let q = &r.links[li];
        let (p, s) = (r.nodes[q.a], r.nodes[q.b]);
        eg_isqrt((p[0] - s[0]).powi(2) + (p[1] - s[1]).powi(2) + (p[2] - s[2]).powi(2))
            + if q.road > 0.0 { 400.0 } else { 0.0 }
    };
    loop {
        let mut u: Option<usize> = None;
        for i in 0..n {
            if !done[i] && dist[i] < f64::INFINITY && u.is_none_or(|u| dist[i] < dist[u]) {
                u = Some(i);
            }
        }
        let Some(u) = u else { break };
        if u == b {
            break;
        }
        done[u] = true;
        for li in 0..r.links.len() {
            let q = &r.links[li];
            if q.a == u && dist[u] + len(li) < dist[q.b] {
                dist[q.b] = dist[u] + len(li);
                prev[q.b] = Some((li, false, u));
            }
            if q.one == 0.0 && q.b == u && dist[u] + len(li) < dist[q.a] {
                dist[q.a] = dist[u] + len(li);
                prev[q.a] = Some((li, true, u));
            }
        }
    }
    if a != b && prev[b].is_none() {
        return None;
    }
    let mut out = vec![];
    let mut vv = b;
    let mut guard = 0;
    while let Some((li, rev, from)) = prev[vv] {
        out.push((li, rev));
        vv = from;
        guard += 1;
        if guard > n {
            break;
        }
    }
    out.reverse();
    Some(out)
}

/// `finish(H, W)`: the door laid, the main way found, the voids laid and the plan's laws held.
fn finish(l: &mut Lay, mut w: Way) -> Option<Asc> {
    let door_n;
    if !NO_DOOR.contains(&l.kind) {
        let tail = w.nodes[w.tail.unwrap_or(0)];
        let port = Port { x: tail[0], y: tail[1], z: tail[2], h: 0 };
        let d = door_leg(port);
        w.legs += 1;
        let id = w.legs;
        for vv in &d.vols {
            w.vols.push(WVol { v: *vv, leg: id, y: port.y, kind: "door", part: None });
        }
        l.lane(port.x, port.z, d.end.x, d.end.z, 200.0, "bridge", port.y);
        let e = l.disc(d.c[0], d.c[1], 500.0, "end", port.y);
        l.p.end = Some(e);
        let ne = node(&mut w, [d.c[0], port.y, d.c[1]]);
        let from = w.tail.unwrap_or(0);
        let t = link(&mut w, from, ne, "bridge", 0.0, 0.0, -1.0);
        w.tail = Some(t);
        door_n = t;
    } else {
        let g = l.p.ring.as_ref().map(|r| (r.x, r.z)).or_else(|| l.p.foe.as_ref().map(|f| (f.x, f.z)));
        let t = w.nodes[w.tail.unwrap_or(0)];
        if let Some((gx, gz)) = g {
            if t[0] != gx || t[2] != gz {
                let y = l.y;
                let ng = node(&mut w, [gx, y, gz]);
                let from = w.tail.unwrap_or(0);
                let tl = link(&mut w, from, ng, "walk", 0.0, 0.0, -1.0);
                w.tail = Some(tl);
            }
        }
        door_n = w.tail.unwrap_or(0);
    }
    let main = eg_route_main_of(&w.nodes, &w.links, 0, door_n)?;
    let ys: Vec<f64> = main.iter().map(|&i| w.nodes[i][1]).collect();
    let rise = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max) - ys.iter().copied().fold(f64::INFINITY, f64::min);
    if rise < EG_ASCENT_RISE_CM[0] || rise > EG_ASCENT_RISE_CM[1] {
        return None;
    }
    if w.crossed.len() > EG_ASCENT_CROSSINGS_MAX {
        return None;
    }
    if l.p.frags.len() > EG_ASCENT_FRAGS_MAX {
        return None;
    }
    let voids = voids_of(&w, l.law >= EG_BROKEN_LAW);
    Some(Asc {
        segs: w.segs,
        vols: w.vols.iter().map(|q| Vol { b: q.v.b }).collect(),
        nodes: w.nodes,
        links: w.links,
        main,
        climbs: w.climbs,
        voids,
        rooms: w.rooms,
    })
}

/// `egRouteMainOf(nodes, links, a, b)`: the main way over road 0 by the fewest centimetres, or `None`.
fn eg_route_main_of(nodes: &[[f64; 3]], links: &[ALink], a: usize, b: usize) -> Option<Vec<usize>> {
    let n = nodes.len();
    let mut dist = vec![f64::INFINITY; n];
    let mut prev: Vec<i64> = vec![-1; n];
    let mut done = vec![false; n];
    dist[a] = 0.0;
    loop {
        let mut u: Option<usize> = None;
        for i in 0..n {
            if !done[i] && dist[i] < f64::INFINITY && u.is_none_or(|u| dist[i] < dist[u]) {
                u = Some(i);
            }
        }
        let Some(u) = u else { break };
        if u == b {
            break;
        }
        done[u] = true;
        for q in links {
            if q.road != 0.0 {
                continue;
            }
            if q.a == u && dist[u] + q.len < dist[q.b] {
                dist[q.b] = dist[u] + q.len;
                prev[q.b] = u as i64;
            }
            if q.one == 0.0 && q.b == u && dist[u] + q.len < dist[q.a] {
                dist[q.a] = dist[u] + q.len;
                prev[q.a] = u as i64;
            }
        }
    }
    if dist[b] == f64::INFINITY {
        return None;
    }
    let mut out = vec![];
    let mut vv = b as i64;
    while vv >= 0 && out.len() <= n {
        out.push(vv as usize);
        vv = prev[vv as usize];
    }
    out.reverse();
    Some(out)
}

/// `voidsOf(W, plate)`: where a leg taken earlier stands over one taken later, and each room taken downward its wells.
fn voids_of(w: &Way, plate: bool) -> Vec<Well> {
    let mut out = w.wells.clone();
    for u in &w.vols {
        for d in &w.vols {
            if !(u.leg + 1 < d.leg) || u.y - d.y < 500.0 || !over_plan(&u.v.b, &d.v.b) || (u.kind == "plate" && !plate)
            {
                continue;
            }
            let (ub, db) = (&u.v.b, &d.v.b);
            let x0 = (ub[0] - 300.0).max(db[0]);
            let z0 = (ub[2] - 300.0).max(db[2]);
            let x1 = (ub[3] + 300.0).min(db[3]);
            let z1 = (ub[5] + 300.0).min(db[5]);
            let y0 = db[4] - 150.0;
            let y1 = u.y - 50.0;
            if x1 - x0 < 100.0 || z1 - z0 < 100.0 || y1 - y0 < 100.0 {
                continue;
            }
            out.push(Well { poly: vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]], y0, y1 });
        }
    }
    out
}

// ── the route's sanity (metres) ────────────────────────────────────────────────────────────────────────────────────

fn node_of(r: &Value, i: usize) -> [f64; 3] {
    let n = list(r, "nodes").get(i);
    let k = |j: usize| n.and_then(|n| n.get(j)).and_then(Value::as_f64).unwrap_or(f64::NAN);
    [k(0), k(1), k(2)]
}

fn idx(v: &Value, k: &str) -> Option<usize> {
    v.get(k).and_then(Value::as_f64).filter(|x| *x >= 0.0 && x.fract() == 0.0).map(|x| x as usize)
}

/// `egAscentSane(spec)`: why the hall's route is not a way a body can walk, or "".
pub fn eg_ascent_sane(spec: &Value) -> String {
    let Some(r) = spec.get("route").filter(|r| r.is_object()) else { return "no route".into() };
    let (nodes, links) = (r.get("nodes"), r.get("links"));
    let main = r.get("main").and_then(Value::as_array);
    if !nodes.is_some_and(Value::is_array) || !links.is_some_and(Value::is_array) || main.is_none_or(|m| m.len() < 2) {
        return "no route".into();
    }
    let main: Vec<f64> = main.map(|m| m.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()).unwrap_or_default();
    let n = list(r, "nodes").len();
    if main[0] != 0.0 {
        return "the main way does not begin at the arrival plate".into();
    }
    for (i, q) in list(r, "links").iter().enumerate() {
        let (a, b) = (nan(q, "a"), nan(q, "b"));
        if !(a >= 0.0 && a < n as f64 && b >= 0.0 && b < n as f64) {
            return format!("link {i}: not two nodes");
        }
        let kind = text(q, "kind");
        let road = nan(q, "road");
        if !["walk", "stair", "climb", "drop", "span", "bridge"].contains(&kind) || ![0.0, 1.0, 2.0].contains(&road) {
            return format!("link {i}: a {kind} on road {road}");
        }
        let (p, s) = (node_of(r, a as usize), node_of(r, b as usize));
        let dy = (s[1] - p[1]).abs();
        let dx = round((s[0] - p[0]) * 100.0);
        let dz = round((s[2] - p[2]) * 100.0);
        let plan = eg_isqrt(dx * dx + dz * dz) / 100.0;
        if (kind == "walk" || kind == "bridge") && dy > 0.6 {
            return format!("link {i}: a {kind} up");
        }
        if kind == "stair" && dy * 5.0 > (plan + 0.6) * 3.0 {
            return format!("link {i}: a stair too steep");
        }
        if kind == "climb" && plan > EG_ROUTE_CLIMB_PLAN_M {
            return format!("link {i}: a climb from its line");
        }
        if kind == "drop" && (dy > 4.6 || s[1] > p[1]) {
            return format!("link {i}: a drop too deep");
        }
    }
    for k in 0..main.len() - 1 {
        let (a, b) = (main[k], main[k + 1]);
        let ok = list(r, "links").iter().any(|q| {
            let one = q.get("one").is_some_and(|o| dfo_items::js::truthy(Some(o)));
            nan(q, "road") == 0.0
                && ((nan(q, "a") == a && nan(q, "b") == b) || (!one && nan(q, "b") == a && nan(q, "a") == b))
        });
        if !ok {
            return format!("the main way leaps from node {a} to node {b}");
        }
    }
    let x = eg_route_crossings(spec);
    if x > EG_ASCENT_CROSSINGS_MAX {
        return format!("the main way crosses itself {x} times");
    }
    let len = eg_route_length(spec);
    if len > EG_ROUTE_LEN_MAX_M {
        return "the main way runs too long".into();
    }
    let s = eg_route_cross(spec, 0.0).median;
    if !(s <= EG_ROUTE_S_MAX) {
        return "the main way takes too long at the span build".into();
    }
    String::new()
}

/// The main way's links in order (`mainLinks`): each the road-0 link between two of its nodes, either way.
fn main_links(r: &Value) -> Vec<Option<&Value>> {
    let main = list(r, "main");
    let links = list(r, "links");
    (1..main.len())
        .map(|k| {
            let (a, b) = (main[k - 1].as_f64().unwrap_or(f64::NAN), main[k].as_f64().unwrap_or(f64::NAN));
            links.iter().find(|q| {
                nan(q, "road") == 0.0
                    && ((nan(q, "a") == a && nan(q, "b") == b) || (nan(q, "b") == a && nan(q, "a") == b))
            })
        })
        .collect()
}

/// `egRouteLength(spec)`: the main way's length (m).
pub fn eg_route_length(spec: &Value) -> f64 {
    let Some(r) = spec.get("route") else { return 0.0 };
    main_links(r).iter().fold(0.0, |s, q| s + q.and_then(|q| num(q, "len")).unwrap_or(0.0))
}

/// `egRouteCrossings(spec)`: how many times the main way passes over or under itself, a pair of parts once.
pub fn eg_route_crossings(spec: &Value) -> usize {
    let Some(r) = spec.get("route") else { return 0 };
    if list(r, "main").is_empty() {
        return 0;
    }
    let cm = |x: f64| round(x * 100.0);
    let nodes: Vec<[f64; 3]> = (0..list(r, "nodes").len()).map(|i| node_of(r, i).map(cm)).collect();
    let ml = main_links(r);
    let heroes = list(spec, "heroes");
    let boxes: Vec<[f64; 6]> = list(spec, "rooms")
        .iter()
        .filter_map(|q| idx(q, "h").and_then(|h| heroes.get(h)).and_then(|h| h.get("box")).and_then(Value::as_array))
        .map(|b| {
            let k = |i: usize| b.get(i).and_then(Value::as_f64).map_or(f64::NAN, cm);
            [k(0), k(1), k(2), k(3), k(4), k(5)]
        })
        .collect();
    let grounds: Vec<[f64; 6]> = list(r, "courses")
        .iter()
        .map(|g| [nan(g, "x0"), nan(g, "y0"), nan(g, "z0"), nan(g, "x1"), nan(g, "y1"), nan(g, "z1")].map(cm))
        .collect();
    let holds = |b: &[f64; 6], p: &[f64; 3], d: f64, dy: f64| {
        p[0] >= b[0] - d
            && p[0] <= b[3] + d
            && p[2] >= b[2] - d
            && p[2] <= b[5] + d
            && p[1] >= b[1] - dy
            && p[1] <= b[4] + dy
    };
    let ends = |q: &Value| -> Option<([f64; 3], [f64; 3])> {
        let (a, b) = (idx(q, "a")?, idx(q, "b")?);
        Some((*nodes.get(a)?, *nodes.get(b)?))
    };
    let part: Vec<String> = ml
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let Some((a, b)) = q.and_then(ends) else { return format!("l{i}") };
            if let Some(rr) = boxes.iter().position(|bx| holds(bx, &a, 1.0, 50.0) && holds(bx, &b, 1.0, 50.0)) {
                return format!("r{rr}");
            }
            match grounds.iter().position(|g| holds(g, &a, 100.0, 100.0) && holds(g, &b, 100.0, 100.0)) {
                Some(c) => format!("c{c}"),
                None => format!("l{i}"),
            }
        })
        .collect();
    let side = |p: &[f64; 3], q: &[f64; 3], r: &[f64; 3]| {
        ((q[0] - p[0]) * (r[2] - p[2]) - (q[2] - p[2]) * (r[0] - p[0])).signum0()
    };
    let mut pairs: HashSet<(String, String)> = HashSet::new();
    for i in 0..ml.len() {
        for j in i + 2..ml.len() {
            let (Some(li), Some(lj)) = (ml[i], ml[j]) else { continue };
            if part[i] == part[j] {
                continue;
            }
            let (Some((a0, a1)), Some((b0, b1))) = (ends(li), ends(lj)) else { continue };
            if side(&a0, &a1, &b0) * side(&a0, &a1, &b1) < 0.0 && side(&b0, &b1, &a0) * side(&b0, &b1, &a1) < 0.0 {
                let (x, y) = if part[i] < part[j] { (&part[i], &part[j]) } else { (&part[j], &part[i]) };
                pairs.insert((x.clone(), y.clone()));
            }
        }
    }
    pairs.len()
}

/// `Math.sign` (0 for 0, NaN for NaN).
trait Sign0 {
    fn signum0(self) -> f64;
}
impl Sign0 for f64 {
    fn signum0(self) -> f64 {
        if self > 0.0 {
            1.0
        } else if self < 0.0 {
            -1.0
        } else {
            self
        }
    }
}
