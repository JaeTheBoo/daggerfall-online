//! THE HALL'S CLAMP AND ITS ROOMS as the client predicts them, ported from `src/world/eliteGates/egHall.js` (the frames,
//! the fragment zones and their keeps, the motor's arena, the shaft's ledge, a hero alcove's doorway and the niches) and
//! `src/world/eliteGates/egRoomModel.js` (a hall's rooms built again, the climbs' zones and keep).
//!
//! A hall spec is the relay's (`dfo_events::elite::law` keeps the ones it gave), read here as JSON in the hall's frame
//! (metres). The meshes, colliders and lamps beside these rules are drawing and are not ported.
//!
//! shortcut: a field that is null or a numeric string reads as NaN here, where JS arithmetic would coerce it; the
//! relay's specs carry numbers. Read them through the JS's `Number()` if a spec ever says otherwise.

use serde_json::{json, Value};

use super::room::{eg_room_build, eg_room_turned};
use super::route::num;
use crate::js::{jsmath, number_to_string, truthy, value_str};
use dfo_events::elite::shape::{eg_poly_in, seg_dist};
use dfo_events::super_dungeon::brain::{dungeon_to_realm, realm_to_dungeon};

/// `EG_CLIMB_ZONE_OUT_M`: how far a climb's zone reaches out from its face toward the climber (m).
pub const EG_CLIMB_ZONE_OUT_M: f64 = 1.5;
/// `EG_CLAMP_SLACK_M`: a body this far past a zone's footprint is still that zone's to put back (m).
pub const EG_CLAMP_SLACK_M: f64 = 1.5;
/// `CLAMP_BODY_M`: the capsule's height; a zone's ceiling holds the head under it.
const CLAMP_BODY_M: f64 = 1.8;
/// `EG_HERO_GROUND_HAND_M`: a hand (m) over a hero floor that still counts as its ground.
pub const EG_HERO_GROUND_HAND_M: f64 = 0.2;
/// `EG_HERO_DOOR_LOOK_M`: how far a hero alcove's doorway is looked for back toward the course (m).
pub const EG_HERO_DOOR_LOOK_M: f64 = 8.0;
/// `EG_HERO_DOOR_UNDER_M`: how far under the alcove the floor it opens off may stand (m).
pub const EG_HERO_DOOR_UNDER_M: f64 = 1.0;
/// `EG_SHAFT_LEDGE_M`: how far over its foot a shaft's ground stands while a drop is still before it (m).
pub const EG_SHAFT_LEDGE_M: f64 = 0.5;
/// `EG_SHAFT_WAY`: the way down every shaft faces, a unit `[x, z]`.
pub const EG_SHAFT_WAY: [f64; 2] = [0.0, 1.0];
/// `NICHE`: an alcove's niche (m): its width, depth and height.
const NICHE_W: f64 = 2.0;
const NICHE_D: f64 = 2.4;
const NICHE_H: f64 = 2.6;
/// `EG_RING_DOOR.w` (`src/net/eliteGates/egWalkGraph.js`): an alcove's doorway through a court's ring (m).
const RING_DOOR_W: f64 = 2.2;

/// `v ?? d`: a field, or `d` where it is missing or null; NaN where it is no number.
fn or(v: Option<&Value>, d: f64) -> f64 {
    match v {
        None | Some(Value::Null) => d,
        v => num(v),
    }
}
fn list(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
fn poly2(v: Option<&Value>) -> Vec<[f64; 2]> {
    list(v).iter().map(|p| [num(p.get(0)), num(p.get(1))]).collect()
}
fn box6(v: Option<&Value>) -> [f64; 6] {
    std::array::from_fn(|i| num(v.and_then(|b| b.get(i))))
}
/// `Math.min(...xs)` / `Math.max(...xs)`.
fn min_of(xs: impl IntoIterator<Item = f64>) -> f64 {
    xs.into_iter().fold(f64::INFINITY, jsmath::min)
}
fn max_of(xs: impl IntoIterator<Item = f64>) -> f64 {
    xs.into_iter().fold(f64::NEG_INFINITY, jsmath::max)
}
/// `Math.sign`, keeping -0 and NaN.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
/// `x || 1` of a length.
fn or_one(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

/// `egToDungeon(spec, x, y, z)`: a hall-frame point in the dungeon's frame.
pub fn eg_to_dungeon(spec: &Value, x: f64, y: f64, z: f64) -> [f64; 3] {
    realm_to_dungeon(num(spec.get("x0")) + x, y, z)
}
/// `egHallCentre(spec)`: a hall's centre in the dungeon's frame.
pub fn eg_hall_centre(spec: &Value) -> [f64; 3] {
    realm_to_dungeon(num(spec.get("x0")), 0.0, 0.0)
}
/// `egFromDungeon(spec, p)`: a dungeon-frame point in the hall's own frame.
pub fn eg_from_dungeon(spec: &Value, p: [f64; 3]) -> [f64; 3] {
    [p[0] - eg_hall_centre(spec)[0], p[1], p[2] - realm_to_dungeon(0.0, 0.0, 0.0)[2]]
}

/// `egTubeBand(b)`: a Collapsing Tube's floor, stood and felled by the spans.
pub fn eg_tube_band(b: &Value) -> bool {
    b.get("role").and_then(Value::as_str) == Some("tube")
}
/// `egIsleDisc(spec, d)`: one of Grath's islands, stood by the spans.
pub fn eg_isle_disc(spec: &Value, d: &Value) -> bool {
    d.get("role").and_then(Value::as_str) == Some("isle") && spec.get("kind").and_then(Value::as_str) == Some("court")
}
/// `egWallBand(spec, b)`: a Falling Wall's walkway, stood and felled by the spans.
pub fn eg_wall_band(spec: &Value, b: &Value) -> bool {
    spec.get("variant").and_then(Value::as_str) == Some("fallingwall")
        && b.get("role").and_then(Value::as_str) == Some("walk")
}

/// `egInHeroBox(spec, x, z, y)`: a hero's box (never a room's) holds (x, z) in plan, and `y` when given.
pub fn eg_in_hero_box(spec: &Value, x: f64, z: f64, y: Option<f64>) -> bool {
    list(spec.get("heroes")).iter().any(|q| {
        let b = box6(q.get("box"));
        !truthy(q.get("room"))
            && x >= b[0]
            && x <= b[3]
            && z >= b[2]
            && z <= b[5]
            && y.is_none_or(|y| y >= b[1] && y <= b[4])
    })
}

/// A hero alcove's doorway (`egHeroDoor`): where its wall's inner face stands, and the unit way of that floor's edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroDoor {
    /// The doorway's x (the hall's frame).
    pub x: f64,
    /// The floor edge's way, `[x, z]`.
    pub along: [f64; 2],
}

/// `egHeroDoor(spec, a)`: the first hero floor met going from alcove `a` toward the course along x, None for a
/// code-built alcove or none met within EG_HERO_DOOR_LOOK_M.
pub fn eg_hero_door(spec: &Value, a: &Value) -> Option<HeroDoor> {
    let (ax, ay, az) = (num(a.get("x")), num(a.get("y")), num(a.get("z")));
    let h = list(spec.get("heroes")).iter().find(|q| {
        let b = box6(q.get("box"));
        ax >= b[0] && ax <= b[3] && az >= b[2] && az <= b[5]
    })?;
    let side = or(a.get("side"), 1.0);
    let floors: Vec<(f64, Vec<[f64; 2]>)> = list(h.get("floors"))
        .iter()
        .map(|g| (num(g.get("y")), poly2(g.get("poly"))))
        .filter(|(y, _)| *y <= ay + EG_HERO_GROUND_HAND_M && *y >= ay - EG_HERO_DOOR_UNDER_M)
        .collect();
    let mut k = 0.0;
    while k * 0.05 <= EG_HERO_DOOR_LOOK_M {
        let x = ax - side * k * 0.05;
        k += 1.0;
        let Some((_, poly)) = floors.iter().find(|(_, p)| eg_poly_in(p, x, az, 0.0)) else { continue };
        let (mut best, mut bd) = (None, f64::INFINITY);
        for i in 0..poly.len() {
            let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
            let d = seg_dist(x, az, p[0], p[1], q[0], q[1]);
            let l = jsmath::hypot2(q[0] - p[0], q[1] - p[1]);
            if l > 0.0 && d < bd {
                bd = d;
                best = Some([(q[0] - p[0]) / l, (q[1] - p[1]) / l]);
            }
        }
        return Some(HeroDoor { x, along: best.unwrap_or([0.0, 1.0]) });
    }
    None
}

/// `egNicheBoxes(spec)`: each alcove's niche box in the dungeon's frame, `{ b, side, door, a, along? }`.
pub fn eg_niche_boxes(spec: &Value) -> Vec<Value> {
    list(spec.get("alcoves"))
        .iter()
        .map(|a| {
            let (ax, ay, az) = (num(a.get("x")), num(a.get("y")), num(a.get("z")));
            let side = or(a.get("side"), 1.0);
            let hd = eg_hero_door(spec, a);
            let xw = hd.map_or(ax - side * 1.2, |h| h.x);
            let xo = xw + side * (NICHE_D + 0.6);
            let p0 = eg_to_dungeon(spec, jsmath::min(xw, xo), ay, az - NICHE_W / 2.0);
            let p1 = eg_to_dungeon(spec, jsmath::max(xw, xo), ay + NICHE_H, az + NICHE_W / 2.0);
            let b = [
                jsmath::min(p0[0], p1[0]),
                p0[1],
                jsmath::min(p0[2], p1[2]),
                jsmath::max(p0[0], p1[0]),
                p1[1],
                jsmath::max(p0[2], p1[2]),
            ];
            let mut o = json!({ "b": b, "side": side, "door": eg_to_dungeon(spec, xw + side * 0.3, ay, az), "a": a });
            if let Some(h) = hd {
                o["along"] = json!(h.along);
            }
            o
        })
        .collect()
}

/// A room's wall in the hall's frame: its ends `[x, z]`, its foot and head (m), its kind.
pub type RoomWall = ([f64; 2], [f64; 2], f64, f64, &'static str);

/// A room of a hall, built again from its words (`egRoomsOf`): its hero and its walls in the hall's frame.
#[derive(Debug, Clone)]
pub struct HallRoom<'a> {
    /// Its hero, as the spec said it.
    pub q: &'a Value,
    /// Its walls: `(a [x, z], b [x, z], y0, y1, kind)`.
    pub walls: Vec<RoomWall>,
}

/// `egRoomsOf(spec)`: the hall's heroes with a `room`, each built again. A room its law cannot build is left out
/// (the JS throws on one).
pub fn eg_rooms_of(spec: &Value) -> Vec<HallRoom<'_>> {
    let band = or(spec.get("band"), 0.0);
    let mut out = Vec::new();
    for q in list(spec.get("heroes")) {
        let Some(room) = q.get("room").filter(|r| truthy(Some(r))) else { continue };
        let p: Vec<f64> = list(room.get("p")).iter().map(|v| num(Some(v))).collect();
        // a socket that is no whole index throws in the JS: the room is left out
        let Some(u) =
            list(room.get("u")).iter().map(|v| v.as_u64().map(|v| v as usize)).collect::<Option<Vec<usize>>>()
        else {
            continue;
        };
        let kind = room.get("k").and_then(Value::as_str).unwrap_or("");
        let kit = q.get("kit").and_then(Value::as_str).unwrap_or("");
        let Some(r) = eg_room_build(kind, &p, &u, band, kit)
            .and_then(|r| eg_room_turned(&r, u.first().copied()?, num(room.get("t"))))
        else {
            continue;
        };
        let (qx, qy, qz) = (num(q.get("x")), num(q.get("y")), num(q.get("z")));
        let walls = r
            .walls
            .iter()
            .map(|w| {
                let s = w.s;
                (
                    [qx + s[0] / 100.0, qz + s[1] / 100.0],
                    [qx + s[2] / 100.0, qz + s[3] / 100.0],
                    qy + w.y0 / 100.0,
                    qy + w.y1 / 100.0,
                    w.k,
                )
            })
            .collect();
        out.push(HallRoom { q, walls });
    }
    out
}

/// A fragment zone (`egFragZones`): the motor's clamp, in the hall's frame.
#[derive(Debug, Clone)]
pub enum Zone<'a> {
    /// A climb's face: `c` its climb.
    Climb { c: &'a Value, x0: f64, z0: f64, x1: f64, z1: f64, y: f64, ceil: f64 },
    /// A passage (a cave).
    Passage { x: f64, z0: f64, z1: f64, half_w: f64, y: f64, ceil: f64, open: bool, shaft: bool, z_b: f64, y_b: f64 },
    /// A chamber's ring wall.
    Chamber { x: f64, z: f64, r: f64, y: f64, ceil: f64 },
    /// A hero: `h` its hero.
    Hero { h: &'a Value, bx: [f64; 6], y: f64, ceil: f64, shaft: bool, z_b: f64, y_b: f64 },
}

impl Zone<'_> {
    /// Its floor's height.
    pub fn y(&self) -> f64 {
        match *self {
            Zone::Climb { y, .. } | Zone::Passage { y, .. } | Zone::Chamber { y, .. } | Zone::Hero { y, .. } => y,
        }
    }
    /// Its ceiling.
    pub fn ceil(&self) -> f64 {
        match *self {
            Zone::Climb { ceil, .. }
            | Zone::Passage { ceil, .. }
            | Zone::Chamber { ceil, .. }
            | Zone::Hero { ceil, .. } => ceil,
        }
    }
    /// Its kind's word (`t`).
    pub fn t(&self) -> &'static str {
        match self {
            Zone::Climb { .. } => "climb",
            Zone::Passage { .. } => "passage",
            Zone::Chamber { .. } => "chamber",
            Zone::Hero { .. } => "hero",
        }
    }
    /// A shaft's mark, its foot's z and the foot's height (`shaft`, `zB`, `yB`).
    fn shaft(&self) -> Option<(f64, f64)> {
        match *self {
            Zone::Passage { shaft: true, z_b, y_b, .. } | Zone::Hero { shaft: true, z_b, y_b, .. } => Some((z_b, y_b)),
            _ => None,
        }
    }
}

/// `egClimbZones(spec)`: each climb as the motor's zone, from under its foot to over its lip.
pub fn eg_climb_zones(spec: &Value) -> Vec<Zone<'_>> {
    list(spec.get("climbs"))
        .iter()
        .map(|c| {
            let back = num(c.get("d")) * list(c.get("ledges")).len() as f64;
            let face = c.get("face");
            let (nx, nz) = (num(face.and_then(|f| f.get(0))), num(face.and_then(|f| f.get(1))));
            let (x0, x1, z0, z1) = (num(c.get("x0")), num(c.get("x1")), num(c.get("z0")), num(c.get("z1")));
            let o = EG_CLIMB_ZONE_OUT_M;
            let xs = [x0, x1, x0 + nx * o, x1 + nx * o, x0 - nx * back, x1 - nx * back];
            let zs = [z0, z1, z0 + nz * o, z1 + nz * o, z0 - nz * back, z1 - nz * back];
            Zone::Climb {
                c,
                x0: min_of(xs),
                x1: max_of(xs),
                z0: min_of(zs),
                z1: max_of(zs),
                y: num(c.get("y0")) - 0.5,
                ceil: num(c.get("y1")) + 2.5,
            }
        })
        .collect()
}

/// `egClimbKeep(q, x, z, r)`: (x, z) held along climb `c`'s face span, None where it stands within.
pub fn eg_climb_keep(c: &Value, x: f64, z: f64, r: f64) -> Option<[f64; 2]> {
    let (ax, az) = (num(c.get("x0")), num(c.get("z0")));
    let (ex, ez) = (num(c.get("x1")) - ax, num(c.get("z1")) - az);
    let l = or_one(jsmath::hypot2(ex, ez));
    let (ux, uz) = (ex / l, ez / l);
    let t = (x - ax) * ux + (z - az) * uz;
    if t >= r && t <= l - r {
        return None;
    }
    let tt = jsmath::max(r, jsmath::min(l - r, t));
    Some([x + (tt - t) * ux, z + (tt - t) * uz])
}

/// `egFragZones(spec)`: the climbs, the passages, the chambers and the heroes, in that order.
pub fn eg_frag_zones(spec: &Value) -> Vec<Zone<'_>> {
    let mut out = eg_climb_zones(spec);
    for q in list(spec.get("caves")) {
        let (y, y_b) = (num(q.get("y")), or(q.get("yB"), num(q.get("y"))));
        out.push(Zone::Passage {
            x: num(q.get("x")),
            z0: num(q.get("z0")),
            z1: num(q.get("z1")),
            half_w: num(q.get("halfW")),
            y: jsmath::min(y, y_b),
            ceil: jsmath::max(y, y_b) + num(q.get("height")),
            open: truthy(q.get("open")),
            shaft: truthy(q.get("shaft")),
            z_b: or(q.get("zB"), num(q.get("z1"))),
            y_b,
        });
    }
    for d in list(spec.get("deco")) {
        if d.get("t").and_then(Value::as_str) == Some("wall") && truthy(d.get("kit")) {
            let y = or(d.get("y"), 0.0);
            out.push(Zone::Chamber {
                x: num(d.get("x")),
                z: num(d.get("z")),
                r: num(d.get("r")),
                y,
                ceil: y + num(d.get("h")),
            });
        }
    }
    for h in list(spec.get("heroes")) {
        let exit = h.get("exit").and_then(Value::as_u64);
        let o = h.get("sockets").and_then(|s| s.get("out")).and_then(|o| o.get(exit? as usize));
        let bx = box6(h.get("box"));
        out.push(Zone::Hero {
            h,
            bx,
            y: bx[1],
            ceil: bx[4],
            shaft: h.get("cls").and_then(Value::as_str) == Some("shaft"),
            z_b: num(o.and_then(|o| o.get("z"))),
            y_b: num(o.and_then(|o| o.get("y"))),
        });
    }
    out
}

/// `egHeroFloorAt(H, x, y, z)`: the highest floor of hero `h` whose polygon holds (x, z) and whose band (0.5 m under,
/// 3 m over) holds the feet; its index, or None. A `y` that is not finite asks no height.
pub fn eg_hero_floor_at(h: &Value, x: f64, y: f64, z: f64) -> Option<usize> {
    let floors = list(h.get("floors"));
    let mut k: Option<usize> = None;
    for (i, f) in floors.iter().enumerate() {
        let fy = num(f.get("y"));
        if (!y.is_finite() || (y >= fy - 0.5 && y <= fy + 3.0))
            && eg_poly_in(&poly2(f.get("poly")), x, z, 0.0)
            && k.is_none_or(|k| fy > num(floors[k].get("y")))
        {
            k = Some(i);
        }
    }
    k
}

/// `egHeroCeilAt(H, x, z, y)`: the lowest ceiling of hero `h` over (x, z) above `y`, or None (open to the sky).
pub fn eg_hero_ceil_at(h: &Value, x: f64, z: f64, y: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for c in list(h.get("ceil")) {
        let cy = num(c.get("y"));
        if cy > y && best.is_none_or(|b| cy < b) && eg_poly_in(&poly2(c.get("poly")), x, z, 0.0) {
            best = Some(cy);
        }
    }
    best
}

/// `egFragZoneAt(zones, x, y, z)`: the zone a hall-frame point stands in, or None.
pub fn eg_frag_zone_at<'z, 'a>(zones: &'z [Zone<'a>], x: f64, y: f64, z: f64) -> Option<&'z Zone<'a>> {
    let s = EG_CLAMP_SLACK_M;
    zones.iter().find(|q| {
        if y < q.y() - 3.0 || y > q.ceil() + 3.0 {
            return false;
        }
        match **q {
            Zone::Climb { x0, z0, x1, z1, y: qy, ceil, .. } => {
                x >= x0 && x <= x1 && z >= z0 && z <= z1 && y >= qy && y <= ceil
            }
            Zone::Hero { bx, .. } => z >= bx[2] && z <= bx[5] && x >= bx[0] - s && x <= bx[3] + s,
            Zone::Passage { x: qx, z0, z1, half_w, .. } => z >= z0 && z <= z1 && (x - qx).abs() <= half_w + s,
            Zone::Chamber { x: qx, z: qz, r, .. } => jsmath::hypot2(x - qx, z - qz) <= r + s,
        }
    })
}

/// `heroKeep(q, x, z, r, y)`: (x, z) put back inside hero `h` for a body of radius `r` whose feet stand at `y`.
fn hero_keep(h: &Value, x: f64, z: f64, r: f64, y: f64) -> Option<[f64; 2]> {
    let open: Vec<(String, String)> =
        list(h.get("open")).iter().map(|e| (value_str(e.get(0)), value_str(e.get(1)))).collect();
    let is_open = |fi: usize, e: usize| {
        let key = (number_to_string(fi as f64), number_to_string(e as f64));
        open.contains(&key)
    };
    for rp in list(h.get("ramps")) {
        let pts = list(rp.get("poly"));
        let plan: Vec<[f64; 2]> = pts.iter().map(|p| [num(p.get(0)), num(p.get(2))]).collect();
        let ys = || pts.iter().map(|p| num(p.get(1)));
        if eg_poly_in(&plan, x, z, 0.05) && (!y.is_finite() || (y >= min_of(ys()) - 0.5 && y <= max_of(ys()) + 3.0)) {
            return None;
        }
    }
    let floors: Vec<(f64, Vec<[f64; 2]>)> =
        list(h.get("floors")).iter().map(|f| (num(f.get("y")), poly2(f.get("poly")))).collect();
    // the point `r` inside an edge, the body's nearest on it: its inward normal a counter-clockwise outline's left
    let inside = |poly: &[[f64; 2]], e: usize, px: f64, pz: f64| {
        let (a, b) = (poly[e], poly[(e + 1) % poly.len()]);
        let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
        let l2 = or_one(ex * ex + ez * ez);
        let l = jsmath::sqrt(l2);
        let t = jsmath::max(0.0, jsmath::min(1.0, ((px - a[0]) * ex + (pz - a[1]) * ez) / l2));
        [a[0] + ex * t - (ez / l) * r, a[1] + ez * t + (ex / l) * r]
    };
    if let Some(fi) = eg_hero_floor_at(h, x, y, z) {
        let poly = &floors[fi].1;
        let (mut px, mut pz, mut moved) = (x, z, false);
        for _ in 0..2 {
            for e in 0..poly.len() {
                if is_open(fi, e) {
                    continue;
                }
                let (a, b) = (poly[e], poly[(e + 1) % poly.len()]);
                if seg_dist(px, pz, a[0], a[1], b[0], b[1]) < r - 1e-6 {
                    [px, pz] = inside(poly, e, px, pz);
                    moved = true;
                }
            }
        }
        return moved.then_some([px, pz]);
    }
    let (mut best, mut bd) = (None, EG_CLAMP_SLACK_M);
    for (i, (fy, poly)) in floors.iter().enumerate() {
        if y.is_finite() && !(y >= fy - 0.5 && y <= fy + 3.0) {
            continue;
        }
        for e in 0..poly.len() {
            let (a, b) = (poly[e], poly[(e + 1) % poly.len()]);
            let d = seg_dist(x, z, a[0], a[1], b[0], b[1]);
            if d < bd {
                bd = d;
                best = Some((i, e));
            }
        }
    }
    let (i, e) = best?;
    if is_open(i, e) {
        return None;
    }
    Some(inside(&floors[i].1, e, x, z))
}

/// `ringGap(dx, dz)`: a ring's bearing from its centre is one of its open gaps.
fn ring_gap(dx: f64, dz: f64) -> bool {
    let d = jsmath::hypot2(dx, dz);
    d > 1e-9 && (dx / d).abs() < 0.2
}

/// `egFragKeep(q, x, z, r, spec, y)`: a hall-frame (x, z) put back inside zone `q` for a body of radius `r`, or None
/// where it already stands, stands at an open edge, or has left the zone. `y` NaN asks no height.
pub fn eg_frag_keep(q: &Zone<'_>, x: f64, z: f64, r: f64, spec: Option<&Value>, y: f64) -> Option<[f64; 2]> {
    let alcoves = list(spec.and_then(|s| s.get("alcoves")));
    match *q {
        Zone::Hero { h, .. } => hero_keep(h, x, z, r, y),
        Zone::Climb { c, .. } => eg_climb_keep(c, x, z, r),
        Zone::Passage { x: qx, z0, z1, half_w, open, .. } => {
            if open || z < z0 || z > z1 {
                return None;
            }
            let (dx, lim) = (x - qx, half_w - r);
            if dx.abs() <= lim {
                return None;
            }
            let side = sign(dx);
            let door = alcoves.iter().any(|a| {
                let az = num(a.get("z"));
                sign(num(a.get("x")) - qx) == side && (az - z).abs() <= NICHE_W / 2.0 && az > z0 && az < z1
            });
            (!door).then_some([qx + side * lim, z])
        }
        Zone::Chamber { x: qx, z: qz, r: qr, y: qy, .. } => {
            let (dx, dz) = (x - qx, z - qz);
            let d = jsmath::hypot2(dx, dz);
            let lim = qr - r;
            if d <= lim || d > qr + EG_CLAMP_SLACK_M || ring_gap(dx, dz) {
                return None;
            }
            let door_of = |a: &Value| {
                let (ax, az) = (num(a.get("x")), num(a.get("z")));
                let (ox, oz) = (ax - qx, az - qz);
                let al = or_one(jsmath::hypot2(ox, oz));
                ((x - ax) * (oz / al) - (z - az) * (ox / al)).abs() <= RING_DOOR_W / 2.0 - r
                    && ((x - ax) * (ox / al) + (z - az) * (oz / al)).abs() <= NICHE_D
            };
            let law = spec.map_or(0.0, |s| match s.get("law") {
                None | Some(Value::Null) => or(s.get("v"), 0.0),
                v => num(v),
            });
            if law >= 10.0 && alcoves.iter().any(|a| (or(a.get("y"), 0.0) - qy).abs() < 1.0 && door_of(a)) {
                return None;
            }
            Some([qx + (dx / d) * lim, qz + (dz / d) * lim])
        }
    }
}

/// The motor's arena for a body in a hall (`egFragArena`): its zone's floor at the centre, the room over the head,
/// and the clamp ([`Arena::clamp`]).
#[derive(Debug, Clone)]
pub struct Arena<'a> {
    /// The centre, the dungeon's frame.
    pub centre: [f64; 3],
    /// Always 1.
    pub radius: f64,
    /// The ceiling less the body (infinite where open to the sky).
    pub ceil_above: f64,
    /// The zone.
    pub zone: Zone<'a>,
}

impl Arena<'_> {
    /// The arena's clamp: dungeon-frame feet `p` of a body of radius `r` put back inside its walls, `[x, z]` in the
    /// dungeon's frame, or None where they stand.
    pub fn clamp(&self, spec: &Value, p: [f64; 3], r: f64) -> Option<[f64; 2]> {
        let [px, py, pz] = dungeon_to_realm(p[0], p[1], p[2]);
        let x = px - num(spec.get("x0"));
        let to = match self.zone {
            Zone::Climb { c, .. } => eg_climb_keep(c, x, pz, r),
            Zone::Hero { .. } => eg_frag_keep(&self.zone, x, pz, r, Some(spec), py),
            _ => eg_frag_keep(&self.zone, x, pz, r, Some(spec), f64::NAN),
        }?;
        let d = eg_to_dungeon(spec, to[0], 0.0, to[1]);
        Some([d[0], d[2]])
    }
}

/// `egFragArena(spec, pos)`: the motor's arena for a body at dungeon-frame `pos`, or None outside every zone.
pub fn eg_frag_arena(spec: &Value, pos: [f64; 3]) -> Option<Arena<'_>> {
    let [rx, y, z] = dungeon_to_realm(pos[0], pos[1], pos[2]);
    let x = rx - num(spec.get("x0"));
    let zones = eg_frag_zones(spec);
    let zone = eg_frag_zone_at(&zones, x, y, z)?.clone();
    let (centre, ceil_above) = match zone {
        Zone::Climb { c, .. } => {
            let mid = |a: &str, b: &str| (num(c.get(a)) + num(c.get(b))) / 2.0;
            (eg_to_dungeon(spec, mid("x0", "x1"), num(c.get("y0")), mid("z0", "z1")), f64::INFINITY)
        }
        Zone::Hero { h, y: qy, .. } => {
            let fy = eg_hero_floor_at(h, x, y, z).map_or(qy, |fi| num(list(h.get("floors"))[fi].get("y")));
            let top = eg_hero_ceil_at(h, x, z, fy);
            (eg_to_dungeon(spec, x, fy, z), top.map_or(f64::INFINITY, |t| jsmath::max(0.5, t - fy - CLAMP_BODY_M)))
        }
        Zone::Passage { x: qx, z0, z1, y: qy, ceil, .. } => {
            (eg_to_dungeon(spec, qx, qy, (z0 + z1) / 2.0), jsmath::max(0.5, ceil - qy - CLAMP_BODY_M))
        }
        Zone::Chamber { x: qx, z: qz, y: qy, ceil, .. } => {
            (eg_to_dungeon(spec, qx, qy, qz), jsmath::max(0.5, ceil - qy - CLAMP_BODY_M))
        }
    };
    Some(Arena { centre, radius: 1.0, ceil_above, zone })
}

/// `egShaftLedgeAt(spec, pos)`: the shaft's way down while feet at dungeon-frame `pos` stand on a shaft's ground with a
/// drop still before them, else None.
pub fn eg_shaft_ledge_at(spec: &Value, pos: [f64; 3]) -> Option<[f64; 2]> {
    let [rx, y, z] = dungeon_to_realm(pos[0], pos[1], pos[2]);
    let zones = eg_frag_zones(spec);
    let (z_b, y_b) = eg_frag_zone_at(&zones, rx - num(spec.get("x0")), y, z)?.shaft()?;
    (z < z_b && y >= y_b + EG_SHAFT_LEDGE_M).then_some(EG_SHAFT_WAY)
}
