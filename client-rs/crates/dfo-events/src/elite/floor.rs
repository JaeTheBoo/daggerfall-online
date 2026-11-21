//! A hall's floors as the client tests them: the fight floors, heights and storeys (`src/net/eliteGates/egWalkGraph.js`),
//! the fight-floor tests of `src/net/eliteGates/egLaw.js` (on a fight floor, the piece under a body, kept on a floor,
//! the floors a stamp lands on, the door, the arrival, the Molten Rim's casting back), and a body's trail and ride
//! (`src/net/eliteGates/egFair.js`).

use dfo_motor::jsmath;
use serde_json::Value;

use super::law::EG_DOOR_REACH_M;
use super::shape::{eg_in_shape, eg_piece_in, eg_poly_in, eg_poly_keep, r2, seg_dist, FightPiece, PieceKind, Shape};
use super::span::{eg_piece_at, Step, EG_BODY_R};

/// The law from which a hall reads heights.
pub const EG_HEIGHT_LAW: f64 = 9.0;
/// How far under a floor a body's feet may stand on it.
pub const EG_GROUND_UNDER_M: f64 = 0.5;
/// How far over it.
pub const EG_GROUND_OVER_M: f64 = 3.0;
/// The height between storeys.
pub const EG_STACK_M: f64 = 4.0;
/// The pad a piece's edge holds a body by.
pub const EG_PIECE_TOUCH_M: f64 = 0.3;
/// A ring's wall sides.
pub const EG_RING_WALL_SIDES: f64 = 32.0;
/// A ring's door: width and height.
pub const EG_RING_DOOR: (f64, f64) = (2.2, 2.8);
const RING_ALCOVE_LAW: f64 = 10.0;
/// How far under a fight floor a body may stand on it.
pub const EG_FLOOR_UNDER_M: f64 = 0.5;
/// How far over.
pub const EG_FLOOR_OVER_M: f64 = 3.0;
/// How long the relay waits for a pose.
pub const EG_POSE_WAIT_MS: f64 = 800.0;
/// How near a pose must be to a moment to stand for it.
pub const EG_POSE_NEAR_MS: f64 = 300.0;
/// The most a pose's stamp may lag.
pub const EG_TS_LAG_MAX_MS: f64 = 300.0;
/// How long a body's trail is kept.
pub const EG_TRAIL_MS: f64 = 3000.0;
/// How far under a ridden piece a body may stand on it.
pub const EG_RIDE_DOWN_M: f64 = 0.3;
/// How far over.
pub const EG_RIDE_UP_M: f64 = 0.6;
/// The pieces a body rides.
pub const EG_RIDE_KINDS: [&str; 3] = ["drift", "rail", "drum"];
/// What holds a body up (`EG_HOLD`): nothing, an island, still ground, a piece.
pub const EG_HOLD_NONE: u8 = 0;
/// An island.
pub const EG_HOLD_ISLAND: u8 = 1;
/// Still ground.
pub const EG_HOLD_STILL: u8 = 2;
/// A piece.
pub const EG_HOLD_PIECE: u8 = 3;

/// A disc of a hall (an arrival, a door, an island, a pillar).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disc {
    /// Its centre.
    pub x: f64,
    /// Its height (0 when left out).
    pub y: f64,
    /// Its centre.
    pub z: f64,
    /// Its radius.
    pub r: f64,
    /// Its role (pillar, winch...).
    pub role: Option<String>,
}

impl Disc {
    fn from_json(v: &Value) -> Disc {
        let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
        Disc {
            x: n("x"),
            y: v.get("y").and_then(Value::as_f64).unwrap_or(0.0),
            z: n("z"),
            r: n("r"),
            role: v.get("role").and_then(Value::as_str).map(str::to_string),
        }
    }
}

/// An alcove's place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Alcove {
    /// Its place.
    pub x: f64,
    /// Its height.
    pub y: f64,
    /// Its place.
    pub z: f64,
}

/// A fragment's extent along a hall (what a ring's wall reads).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FragSpan {
    /// Its class.
    pub cls: String,
    /// Its x.
    pub x: f64,
    /// Where it starts.
    pub z0: f64,
    /// Where it ends.
    pub z1: f64,
}

/// What the client reads of a hall's spec to test its floors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HallFloors {
    /// The spec's law (`law`, else `v`, else 0).
    pub law: f64,
    /// Its kind.
    pub kind: String,
    /// Its variant.
    pub variant: Option<String>,
    /// Its fight floors.
    pub fl: Vec<FightPiece>,
    /// Its arrival.
    pub arrive: Option<Disc>,
    /// Its door.
    pub end: Option<Disc>,
    /// A span's islands.
    pub islands: Vec<Disc>,
    /// Its discs.
    pub discs: Vec<Disc>,
    /// Its steps.
    pub steps: Vec<Step>,
    /// Its alcoves.
    pub alcoves: Vec<Alcove>,
    /// Its fragments (`None` when the spec has none).
    pub frags: Option<Vec<FragSpan>>,
    /// The Falling Wall's start.
    pub walk_z0: Option<f64>,
    /// Its Spire x.
    pub x0: f64,
}

impl HallFloors {
    /// Reads what it needs from a spec's JSON.
    pub fn from_json(v: &Value) -> HallFloors {
        let list = |k: &str| v.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
        let n = |x: &Value, k: &str| x.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
        HallFloors {
            law: v
                .get("law")
                .filter(|x| !x.is_null())
                .or_else(|| v.get("v").filter(|x| !x.is_null()))
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
            kind: v.get("kind").and_then(Value::as_str).unwrap_or("").to_string(),
            variant: v.get("variant").and_then(Value::as_str).map(str::to_string),
            fl: list("fl").iter().map(FightPiece::from_json).collect(),
            arrive: v.get("arrive").filter(|a| a.is_object()).map(Disc::from_json),
            end: v.get("end").filter(|a| a.is_object()).map(Disc::from_json),
            islands: list("islands").iter().map(Disc::from_json).collect(),
            discs: list("discs").iter().map(Disc::from_json).collect(),
            steps: list("steps").iter().map(Step::from_json).collect(),
            alcoves: list("alcoves")
                .iter()
                .map(|a| Alcove { x: n(a, "x"), y: a.get("y").and_then(Value::as_f64).unwrap_or(0.0), z: n(a, "z") })
                .collect(),
            frags: v.get("frags").and_then(Value::as_array).map(|a| {
                a.iter()
                    .map(|f| FragSpan {
                        cls: f.get("cls").and_then(Value::as_str).unwrap_or("").to_string(),
                        x: n(f, "x"),
                        z0: n(f, "z0"),
                        z1: n(f, "z1"),
                    })
                    .collect()
            }),
            walk_z0: v.get("walk").and_then(|w| w.get("z0")).and_then(Value::as_f64),
            x0: v.get("x0").and_then(Value::as_f64).unwrap_or(f64::NAN),
        }
    }
}

/// `egByHeight`: the spec reads heights.
pub fn eg_by_height(law: f64) -> bool {
    law >= EG_HEIGHT_LAW
}

/// `egFeetY`: a body's feet when the spec reads heights, else NaN (every floor bears it).
pub fn eg_feet_y(spec: &HallFloors, y: f64) -> f64 {
    if eg_by_height(spec.law) && y.is_finite() {
        y
    } else {
        f64::NAN
    }
}

/// `egBears`: a floor at `fy` bears feet at `y`.
pub fn eg_bears(fy: f64, y: f64) -> bool {
    !y.is_finite() || (fy <= y + EG_GROUND_UNDER_M && y - fy <= EG_GROUND_OVER_M)
}

/// `egOneStorey`: two heights within one storey.
pub fn eg_one_storey(a: f64, b: f64) -> bool {
    !a.is_finite() || !b.is_finite() || (a - b).abs() < EG_STACK_M
}

fn disc_piece(d: &Disc) -> FightPiece {
    FightPiece { y: d.y, kind: PieceKind::Disc { x: d.x, z: d.z, r: d.r } }
}

/// `egFightView`: the fight floors with a span's islands and plates and the pillars and winches added.
pub fn eg_fight_view(spec: &HallFloors) -> Vec<FightPiece> {
    let mut fl = spec.fl.clone();
    if spec.kind == "span" {
        fl.extend(spec.islands.iter().map(disc_piece));
        fl.extend([&spec.arrive, &spec.end].into_iter().flatten().map(disc_piece));
    }
    fl.extend(spec.discs.iter().filter(|d| matches!(d.role.as_deref(), Some("pillar" | "winch"))).map(disc_piece));
    fl
}

/// `egGroundAt`: the floor under a body (the highest that bears it; the lowest when its height is unknown).
pub fn eg_ground_at(fl: &[FightPiece], x: f64, y: f64, z: f64, pad: f64) -> Option<&FightPiece> {
    let high = y.is_finite();
    let mut best: Option<&FightPiece> = None;
    for f in fl {
        if high && !(f.y <= y + EG_GROUND_UNDER_M && y - f.y <= EG_GROUND_OVER_M) {
            continue;
        }
        if !eg_piece_in(f, x, z, pad) {
            continue;
        }
        if best.is_none_or(|b| if high { f.y > b.y } else { f.y < b.y }) {
            best = Some(f);
        }
    }
    best
}

/// `egStoreyY`: the storey a body stands on.
pub fn eg_storey_y(fl: &[FightPiece], x: f64, y: f64, z: f64) -> f64 {
    if !y.is_finite() {
        return f64::NAN;
    }
    eg_ground_at(fl, x, y, z, EG_PIECE_TOUCH_M).map_or(y, |f| f.y)
}

/// `egRingSideWalls`: the stretches (0..1) of a ring's side `k` of `n` that stand as wall; none on its open ends, and
/// gaps for alcove doors from law 10.
pub fn eg_ring_side_walls(spec: &HallFloors, d: &Disc, k: f64, n: f64) -> Vec<[f64; 2]> {
    let tau = std::f64::consts::PI * 2.0;
    let (a0, a1) = (k / n * tau, (k + 1.0) / n * tau);
    let mid = (a0 + a1) / 2.0;
    if jsmath::sin(mid).abs() < 0.2 {
        return vec![];
    }
    let mut walls = vec![[0.0, 1.0]];
    if !(spec.law >= RING_ALCOVE_LAW) {
        return walls;
    }
    let (x0, z0) = (d.x + jsmath::sin(a0) * d.r, d.z + jsmath::cos(a0) * d.r);
    let (vx, vz) = (d.x + jsmath::sin(a1) * d.r - x0, d.z + jsmath::cos(a1) * d.r - z0);
    let l = jsmath::hypot2(vx, vz);
    for a in &spec.alcoves {
        if (a.y - d.y).abs() >= 1.0 || ((a.x - x0) * vz - (a.z - z0) * vx).abs() / l > 2.0 {
            continue;
        }
        if let Some(frags) = &spec.frags {
            if !frags.iter().any(|f| f.cls == "chamber" && (f.x - d.x).abs() < 0.01 && a.z > f.z0 && a.z < f.z1) {
                continue;
            }
        }
        let t = ((a.x - x0) * vx + (a.z - z0) * vz) / (l * l);
        let h = EG_RING_DOOR.0 / 2.0 / l;
        if t + h <= 0.0 || t - h >= 1.0 {
            continue;
        }
        walls = walls
            .into_iter()
            .flat_map(|[s0, s1]| [[s0, jsmath::min(s1, t - h)], [jsmath::max(s0, t + h), s1]])
            .filter(|[s0, s1]| s1 - s0 > 1e-3)
            .collect();
    }
    walls
}

/// `egOnFight`: a body on a fight floor that bears it.
pub fn eg_on_fight(spec: &HallFloors, x: f64, z: f64, pad: f64, y: f64) -> bool {
    let h = eg_feet_y(spec, y);
    spec.fl.iter().any(|f| eg_bears(f.y, h) && eg_piece_in(f, x, z, pad))
}

/// `egFightPieceAt`: the index of the fight floor under a body (the highest that bears it).
pub fn eg_fight_piece_at(spec: &HallFloors, x: f64, z: f64, pad: f64, y: f64) -> Option<usize> {
    let h = eg_feet_y(spec, y);
    if !h.is_finite() {
        return spec.fl.iter().position(|f| eg_piece_in(f, x, z, pad));
    }
    let mut best: Option<usize> = None;
    for (i, f) in spec.fl.iter().enumerate() {
        if eg_bears(f.y, h) && eg_piece_in(f, x, z, pad) && best.is_none_or(|b| f.y > spec.fl[b].y) {
            best = Some(i);
        }
    }
    best
}

/// `egKeepOnFight`: a point kept on the fight floors, `inset` inside their edges (with its floor's height when the
/// spec reads heights).
pub fn eg_keep_on_fight(spec: &HallFloors, x: f64, z: f64, inset: f64, y: f64) -> Vec<f64> {
    if spec.fl.is_empty() {
        return vec![x, z];
    }
    let h = eg_feet_y(spec, y);
    let bearing: Vec<&FightPiece> = spec.fl.iter().filter(|f| eg_bears(f.y, h)).collect();
    let fl: Vec<&FightPiece> = if h.is_finite() && !bearing.is_empty() { bearing } else { spec.fl.iter().collect() };
    if h.is_finite() {
        let mut on: Option<&FightPiece> = None;
        for f in &fl {
            if eg_piece_in(f, x, z, -inset) && on.is_none_or(|o| f.y > o.y) {
                on = Some(f);
            }
        }
        if let Some(on) = on {
            return vec![x, z, on.y];
        }
    } else if eg_on_fight(spec, x, z, -inset, f64::NAN) {
        return vec![x, z];
    }
    let mut best: Option<Vec<f64>> = None;
    let mut bd = f64::INFINITY;
    for f in &fl {
        let (px, pz, d) = match &f.kind {
            PieceKind::Poly(p) => {
                let [px, pz] = eg_poly_keep(p, x, z, inset);
                (px, pz, jsmath::hypot2(px - x, pz - z))
            }
            PieceKind::Disc { x: cx, z: cz, r } => {
                let (dx, dz) = (x - cx, z - cz);
                let dd = jsmath::hypot2(dx, dz);
                let rr = jsmath::max(0.0, r - inset);
                let div = if dd == 0.0 || dd.is_nan() { 1.0 } else { dd };
                let px = if dd <= rr { x } else { cx + dx / div * rr };
                let pz = if dd <= rr { z } else { cz + dz / div * rr };
                (px, pz, jsmath::max(0.0, dd - rr))
            }
            PieceKind::Lane { ax, az, bx, bz, hw } => {
                let (sd, sx, sz) = seg_point(x, z, *ax, *az, *bx, *bz);
                let w = jsmath::max(0.0, hw - inset);
                if sd <= w {
                    (x, z, 0.0)
                } else {
                    let div = if sd == 0.0 || sd.is_nan() { 1.0 } else { sd };
                    (sx + (x - sx) / div * w, sz + (z - sz) / div * w, sd - w)
                }
            }
        };
        if d < bd {
            bd = d;
            best = Some(if h.is_finite() { vec![px, pz, f.y] } else { vec![px, pz] });
        }
    }
    best.unwrap_or_else(|| vec![x, z])
}

/// The nearest point of a segment and its distance (`segD` in `src/net/eliteGates/egLaw.js`).
fn seg_point(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> (f64, f64, f64) {
    let (dx, dz) = (bx - ax, bz - az);
    let l = dx * dx + dz * dz;
    let t = if l > 0.0 { jsmath::max(0.0, jsmath::min(1.0, ((px - ax) * dx + (pz - az) * dz) / l)) } else { 0.0 };
    (jsmath::hypot2(px - (ax + dx * t), pz - (az + dz * t)), ax + dx * t, az + dz * t)
}

/// `egStampFloors`: the heights of the fight floors in a body's storey a stamp's centre lands on (`None` for the
/// whole floor, for out-of-havens, or when it lands on none).
pub fn eg_stamp_floors(spec: &HallFloors, s: Option<&Shape>, y: f64, pad: f64) -> Option<Vec<f64>> {
    let (sx, sz) = match s? {
        Shape::Disc { x, z, .. } | Shape::Cone { x, z, .. } | Shape::Ring { x, z, .. } => (*x, *z),
        Shape::Lane { ax, az, .. } => (*ax, *az),
        Shape::All | Shape::Out(_) => return None,
    };
    let h = eg_feet_y(spec, y);
    let ys: Vec<f64> =
        spec.fl.iter().filter(|f| eg_one_storey(f.y, h) && eg_piece_in(f, sx, sz, pad)).map(|f| f.y).collect();
    (!ys.is_empty()).then_some(ys)
}

/// `egAtDoor`: a body at the hall's door.
pub fn eg_at_door(spec: &HallFloors, x: f64, z: f64, y: f64, pad: f64) -> bool {
    spec.end
        .as_ref()
        .is_some_and(|e| jsmath::hypot2(x - e.x, z - e.z) <= EG_DOOR_REACH_M + pad && eg_bears(e.y, eg_feet_y(spec, y)))
}

/// `egOnArrive`: a body on the arrival plate.
pub fn eg_on_arrive(spec: &HallFloors, x: f64, z: f64, pad: f64, y: f64) -> bool {
    spec.arrive
        .as_ref()
        .is_some_and(|a| jsmath::hypot2(x - a.x, z - a.z) <= a.r + pad && eg_bears(a.y, eg_feet_y(spec, y)))
}

/// A Molten Rim zone: a shape live between two moments, at a height, magma ("void") or a way across ("haven").
#[derive(Clone, Debug, PartialEq)]
pub struct RimZone {
    /// From (ms).
    pub from: f64,
    /// Until (ms).
    pub until: f64,
    /// Its shape.
    pub s: Option<Shape>,
    /// Its height (NaN for every height).
    pub y: f64,
    /// "void" or "haven".
    pub kind: String,
}

/// `egRimCastsBack`: the rim's magma casts a body back, unless a way across holds it.
pub fn eg_rim_casts_back(zones: &[RimZone], x: f64, z: f64, t: f64, y: f64) -> bool {
    let mut magma = false;
    for q in zones {
        if !(t >= q.from && t < q.until) || !eg_in_shape(q.s.as_ref(), x, z) {
            continue;
        }
        if q.y.is_finite() && !eg_bears(q.y, y) {
            continue;
        }
        if q.kind == "haven" {
            return false;
        }
        if q.kind == "void" {
            magma = true;
        }
    }
    magma
}

/// A body's trail entry: `[t, x, y, z, hall, flag...]`.
pub type TrailEntry = Vec<f64>;

/// `egTrailAt`: the last entry at or before `t`.
pub fn eg_trail_at(tr: &[TrailEntry], t: f64) -> Option<&TrailEntry> {
    let mut q = None;
    for e in tr {
        if e.first().copied().unwrap_or(f64::NAN) <= t {
            q = Some(e);
        } else {
            break;
        }
    }
    q
}

/// `egTrailAfter`: the first entry after `t`.
pub fn eg_trail_after(tr: &[TrailEntry], t: f64) -> Option<&TrailEntry> {
    tr.iter().find(|e| e.first().copied().unwrap_or(f64::NAN) > t)
}

/// `egTrailNear`: an entry within a pose's reach of `t`.
pub fn eg_trail_near(tr: &[TrailEntry], t: f64) -> bool {
    tr.iter().any(|e| (e.first().copied().unwrap_or(f64::NAN) - t).abs() <= EG_POSE_NEAR_MS)
}

/// `egTrailReady`: the trail can judge `at` (the wait is over, or a later pose came).
pub fn eg_trail_ready(tr: &[TrailEntry], at: f64, now: f64) -> bool {
    now >= at + EG_POSE_WAIT_MS || eg_trail_after(tr, at).is_some()
}

/// `egFightFloorAt`: the highest fight floor under a body that bears it.
pub fn eg_fight_floor_at(fl: &[FightPiece], x: f64, y: f64, z: f64) -> Option<&FightPiece> {
    let mut best: Option<&FightPiece> = None;
    for f in fl {
        if !(f.y <= y + EG_FLOOR_UNDER_M && y - f.y <= EG_FLOOR_OVER_M) {
            continue;
        }
        let on = match &f.kind {
            PieceKind::Poly(p) => eg_poly_in(p, x, z, 0.0),
            PieceKind::Disc { x: cx, z: cz, r } => jsmath::hypot2(x - cx, z - cz) <= *r,
            PieceKind::Lane { ax, az, bx, bz, hw } => seg_dist(x, z, *ax, *az, *bx, *bz) <= *hw,
        };
        if on && best.is_none_or(|b| f.y > b.y) {
            best = Some(f);
        }
    }
    best
}

fn ridden(spec: &HallFloors, i: f64) -> Option<&Step> {
    if !(i >= 0.0) || i.fract() != 0.0 {
        return None;
    }
    spec.steps.get(i as usize).filter(|s| s.i == i && EG_RIDE_KINDS.contains(&s.kind.as_str()))
}

/// `egRideAt`: where a body riding a piece (`[step, dx, dy, dz]`) stands at `t_s` seconds.
pub fn eg_ride_at(spec: &HallFloors, pl: &[f64], t_s: f64) -> Option<[f64; 3]> {
    let s = ridden(spec, *pl.first()?)?;
    let q = eg_piece_at(s, t_s);
    let at = |i: usize| pl.get(i).copied().unwrap_or(f64::NAN);
    Some([s.x + q.dx + at(1), s.y + at(2), s.z + q.dz + at(3)])
}

/// `egRideOf`: the piece a body rides and its place on it, `[step, dx, dy, dz]`.
pub fn eg_ride_of(spec: &HallFloors, x: f64, y: f64, z: f64, t_s: f64) -> Option<[f64; 4]> {
    for s in &spec.steps {
        if !EG_RIDE_KINDS.contains(&s.kind.as_str()) {
            continue;
        }
        let q = eg_piece_at(s, t_s);
        if !q.solid {
            continue;
        }
        let (dx, dz, dy) = (x - (s.x + q.dx), z - (s.z + q.dz), y - s.y);
        if dx.abs() <= s.w / 2.0 + EG_BODY_R
            && dz.abs() <= s.d / 2.0 + EG_BODY_R
            && (-EG_RIDE_DOWN_M..=EG_RIDE_UP_M).contains(&dy)
        {
            return Some([s.i, r2(dx), r2(dy), r2(dz)]);
        }
    }
    None
}

/// `egBlowLandsOn`: a blow thrown at height `by` reaches a body (always, when the spec reads no heights or the blow is
/// aimed): the body's floor must be in the blow's storey and among the floors its first stamp lands on.
pub fn eg_blow_lands_on(
    spec: &HallFloors,
    blow_y: f64,
    aimed: bool,
    first: Option<&Shape>,
    x: f64,
    y: f64,
    z: f64,
) -> bool {
    let by = eg_feet_y(spec, blow_y);
    let h = eg_feet_y(spec, y);
    if !by.is_finite() || !h.is_finite() || aimed {
        return true;
    }
    let f = eg_fight_floor_at(&spec.fl, x, h, z);
    if !eg_one_storey(f.map_or(h, |f| f.y), by) {
        return false;
    }
    let ys = if f.is_some() { eg_stamp_floors(spec, first, by, 1.0) } else { None };
    match (ys, f) {
        (Some(ys), Some(f)) => ys.contains(&f.y),
        _ => true,
    }
}
