//! The wagon train (`src/systems/livingWorld/wagons.js`): the horses and wagons the road's parties travel with, and
//! where each stands at any minute. A merchant's caravan draws a wagon (two from a great house), a noble's procession
//! its baggage wagon, a pedlar or a carter a pack horse. On the march the train walks in file in its lane, each axle
//! its hitch straight behind its horse; at camp the wagons stand round the fire; the cargo is the trip's.

use crate::lw_census::Resident;
use crate::lw_seed::{lw_seed, text_seed};
use crate::lw_trips::{lane_at, PartyAt, Trip, WayPoint, NATIVE_PER_M};
use crate::town_js::{atan2, cos, hypot, sin};
use std::f64::consts::PI;

/// A merchant of a town this big (blocks) trades in two wagons.
pub const GREAT_HOUSE_BLOCKS: i32 = 36;
/// The train's spacing (native): a walker's gap, the leader before their horse, the hitch, a wagon's tail.
pub const WALK_GAP_N: f64 = 72.0;
pub const LEAD_N: f64 = 40.0;
/// src/systems/horse/horseCartLaw.js `HITCHED_HORSE_LOCAL_Z` (m).
pub const HITCHED_HORSE_LOCAL_Z: f64 = 3.1;
pub const HITCH_N: f64 = HITCHED_HORSE_LOCAL_Z * NATIVE_PER_M;
pub const WAGON_TAIL_N: f64 = 110.0;
/// The cargo's tiers: full, sold, bought, robbed.
pub const CARGO_FULL: f64 = 90.0;
pub const CARGO_SOLD: f64 = 50.0;
pub const CARGO_BOUGHT: f64 = 75.0;
pub const CARGO_ROBBED: f64 = 25.0;
/// At camp the wagons stand this far beyond the ring, a horse this far to a wagon's side (native).
pub const CAMP_PARK_N: f64 = 120.0;
pub const CAMP_HORSE_SIDE_N: f64 = 70.0;
/// A party on the march walks this far right of the road's middle (native).
pub const LANE_N: f64 = 80.0;
/// A shared camp's park is at least this far round a team (native).
pub const CAMP_TEAM_ARC_N: f64 = 200.0;
/// A body's girth kept off a team (native).
pub const BODY_CLEAR_N: f64 = 14.0;
/// src/systems/horse/horseCartLaw.js `HORSE_BOX_SIZE` (m), `MATHF_EPSILON`, `WHEEL_ROTATION_SIGN`.
pub const HORSE_BOX_SIZE: [f64; 3] = [1.1, 2.2, 2.6];
pub const MATHF_EPSILON: f64 = 1.401298e-45;
pub const WHEEL_ROTATION_SIGN: f64 = 1.0;
/// src/world/wagonModels.js `MEASURED.cart`: its bottom's back edge, its shafts' tips, its body's half width (m).
pub const CART_BOTTOM_BACK_Z: f64 = -0.4852;
#[allow(clippy::approx_constant)] // the cart's measured 3.14 m, no circle's
pub const CART_FRONT_Z: f64 = 3.14;
pub const CART_SIDE_X: f64 = 1.1589;

/// A footprint about its middle (native): behind, before, half its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    pub back: f64,
    pub front: f64,
    pub half: f64,
}

/// `CART_FOOT_N`: the road's wagon's footprint about its axle.
pub const CART_FOOT_N: Foot = Foot {
    back: -CART_BOTTOM_BACK_Z * NATIVE_PER_M,
    front: CART_FRONT_Z * NATIVE_PER_M,
    half: CART_SIDE_X * NATIVE_PER_M,
};

/// `HORSE_FOOT_N`: the horse's body about its feet.
pub const HORSE_FOOT_HALF: f64 = (HORSE_BOX_SIZE[2] / 2.0) * NATIVE_PER_M;
pub const HORSE_FOOT_SIDE: f64 = (HORSE_BOX_SIZE[0] / 2.0) * NATIVE_PER_M;

/// A trip's team: its wagons (each with its horse) and its pack horses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Team {
    pub wagons: usize,
    pub packs: usize,
}

/// A horse's place (native).
#[derive(Clone, Debug, PartialEq)]
pub struct HorsePlace {
    pub key: String,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub moving: bool,
}

/// A wagon's axle's place, its cargo tier, the distance it has walked and whether its horse is in its shafts.
#[derive(Clone, Debug, PartialEq)]
pub struct WagonPlace {
    pub key: String,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub moving: bool,
    pub tier: f64,
    pub s: f64,
    pub hitched: bool,
}

/// A member's place in file.
#[derive(Clone, Debug, PartialEq)]
pub struct PersonPlace {
    pub res: Resident,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub moving: bool,
}

/// `teamOf(trip)`.
pub fn team_of(trip: &Trip) -> Team {
    match trip.kind.as_str() {
        "merchant" => Team { wagons: if trip.from.block_count() >= GREAT_HOUSE_BLOCKS { 2 } else { 1 }, packs: 0 },
        "noble" => Team { wagons: 1, packs: 0 },
        "pedlar" | "carter" => Team { wagons: 0, packs: 1 },
        _ => Team { wagons: 0, packs: 0 },
    }
}

/// `cargoOf(trip, t)`: full out, home by its trade, a quarter robbed.
pub fn cargo_of(trip: &Trip, t: f64) -> f64 {
    if trip.robbed.as_ref().is_some_and(|r| t >= r.0) {
        return CARGO_ROBBED;
    }
    if t < trip.back_t0 {
        return CARGO_FULL;
    }
    if lw_seed(&[f64::from(text_seed(&trip.id)), 0x63617267 as f64]) % 2 == 1 {
        CARGO_SOLD
    } else {
        CARGO_BOUGHT
    }
}

/// `chordBehind(at, s0, dir, dist)`: the distance along a path behind `s0` whose point stands `dist` from `s0`'s,
/// straight (where an axle hitched `dist` behind its horse stands).
pub fn chord_behind(at: &dyn Fn(f64) -> WayPoint, s0: f64, dir: f64, dist: f64) -> f64 {
    let p0 = at(s0);
    let far = |k: f64| {
        let q = at(s0 - dir * k);
        hypot(q.x - p0.x, q.z - p0.z)
    };
    if (far(dist) - dist).abs() < 1e-9 {
        return s0 - dir * dist;
    }
    let step = dist / 8.0;
    let (mut lo, mut hi) = (0.0, step);
    while far(hi) < dist {
        lo = hi;
        hi += step;
        if hi > dist * 3.0 {
            return s0 - dir * dist;
        }
    }
    for _ in 0..20 {
        let mid = (lo + hi) / 2.0;
        if far(mid) < dist {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    s0 - dir * hi
}

/// The train in file: each member's place, each horse's, each wagon's.
#[derive(Clone, Debug, PartialEq)]
pub struct Train {
    pub people: Vec<PersonPlace>,
    pub horses: Vec<HorsePlace>,
    pub wagons: Vec<WagonPlace>,
}

/// `trainOf(trip, at, members, t, hitchN, lane)`: the train in file at a moment of its walk (`at` partyAt's).
pub fn train_of(trip: &Trip, at: &PartyAt, members: &[Resident], t: f64, hitch_n: f64, lane: f64) -> Train {
    let team = team_of(trip);
    let back = at.phase == "back";
    let dir = if back { -1.0 } else { 1.0 };
    let moving = at.halt != Some(true) && at.camp != Some(true);
    let place = |s: f64, side: f64| {
        let p = lane_at(&trip.way, s, dir * lane + side);
        (p.x, p.z, if back { p.yaw + PI } else { p.yaw })
    };
    let line = |s: f64| lane_at(&trip.way, s, dir * lane);
    let leader = members.iter().find(|m| m.id == trip.leader.id);
    let others: Vec<&Resident> = members.iter().filter(|m| m.id != trip.leader.id || leader.is_none()).collect();
    let armed: Vec<&Resident> = others.iter().filter(|m| m.cls.is_some()).copied().collect();
    let van: Vec<&Resident> = armed.iter().take(armed.len().div_ceil(2)).copied().collect();
    let rear: Vec<&Resident> = others.iter().filter(|m| !van.iter().any(|v| std::ptr::eq(*v, **m))).copied().collect();
    let s0 = at.s.unwrap_or(f64::NAN);
    let mut people = Vec::new();
    let pp = |res: &Resident, (x, z, yaw): (f64, f64, f64)| PersonPlace { res: res.clone(), x, z, yaw, moving };
    let side_of = |i: usize| (if i % 2 == 1 { 1.0 } else { -1.0 }) * 22.0;
    for (i, m) in van.iter().enumerate() {
        people.push(pp(m, place(s0 + dir * (van.len() - i) as f64 * WALK_GAP_N, side_of(i))));
    }
    if let Some(l) = leader {
        people.push(pp(l, place(s0, 30.0)));
    }
    let mut horses = Vec::new();
    let mut wagons = Vec::new();
    let mut s = s0 - dir * LEAD_N;
    for i in 0..team.wagons + team.packs {
        let (hx, hz, hyaw) = place(s, 0.0);
        horses.push(HorsePlace { key: format!("{}:h{i}", trip.id), x: hx, z: hz, yaw: hyaw, moving });
        if i < team.wagons {
            let axle = chord_behind(&line, s, dir, hitch_n);
            let (ax, az, ayaw) = place(axle, 0.0);
            let yaw = if hypot(hx - ax, hz - az) > 1e-6 { atan2(hx - ax, hz - az) } else { ayaw };
            wagons.push(WagonPlace {
                key: format!("{}:w{i}", trip.id),
                x: ax,
                z: az,
                yaw,
                moving,
                tier: cargo_of(trip, t),
                s: if back { trip.way.len - axle } else { axle },
                hitched: true,
            });
            s = chord_behind(&line, axle, dir, WAGON_TAIL_N);
        } else {
            s -= dir * WALK_GAP_N;
        }
    }
    for (i, m) in rear.iter().enumerate() {
        people.push(pp(m, place(s - dir * (i + 1) as f64 * WALK_GAP_N, side_of(i))));
    }
    Train { people, horses, wagons }
}

/// `fileSpan(trip, n, hitchN, gap)`: how far a party's file runs before its own place and behind it (native).
pub fn file_span(trip: &Trip, n: f64, hitch_n: f64, gap: f64) -> (f64, f64) {
    let team = team_of(trip);
    if team.wagons + team.packs == 0 {
        return (0.0, dfo_sheet::js::max(0.0, n - 1.0) * gap);
    }
    let armed = trip.party.iter().filter(|m| m.id != trip.leader.id && m.cls.is_some()).count();
    let van = armed.div_ceil(2) as f64;
    let rear = dfo_sheet::js::max(0.0, n - 1.0 - van);
    (
        van * WALK_GAP_N,
        LEAD_N + team.wagons as f64 * (hitch_n + WAGON_TAIL_N) + team.packs as f64 * WALK_GAP_N + rear * WALK_GAP_N,
    )
}

/// A shared camp's slots for a party's teams: its first of the camp's `n` teams, and the camp's turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CampSlots {
    pub k0: f64,
    pub n: f64,
    pub turn: f64,
}

/// `campTeam(trip, cx, cz, r, t, slots)`: the wagons at the ring's edge facing the fire, each horse at its side.
pub fn camp_team(
    trip: &Trip,
    cx: f64,
    cz: f64,
    r: f64,
    t: f64,
    slots: Option<CampSlots>,
) -> (Vec<HorsePlace>, Vec<WagonPlace>) {
    let team = team_of(trip);
    let turn = slots.map_or_else(|| camp_turn(trip), |s| s.turn);
    let n = (team.wagons + team.packs) as f64;
    let all = slots.map_or(n, |s| dfo_sheet::js::max(s.n, n));
    let k0 = slots.map_or(0.0, |s| s.k0);
    let d =
        dfo_sheet::js::max(r + CAMP_PARK_N, if slots.is_some() { (all * CAMP_TEAM_ARC_N) / (PI * 2.0) } else { 0.0 });
    let mut horses = Vec::new();
    let mut wagons = Vec::new();
    for i in 0..team.wagons + team.packs {
        let a = turn + ((k0 + i as f64) / dfo_sheet::js::max(1.0, all)) * PI * 2.0;
        let (x, z) = (cx + sin(a) * d, cz + cos(a) * d);
        let face = atan2(cx - x, cz - z);
        if i < team.wagons {
            wagons.push(WagonPlace {
                key: format!("{}:w{i}", trip.id),
                x,
                z,
                yaw: face,
                moving: false,
                tier: cargo_of(trip, t),
                s: 0.0,
                hitched: false,
            });
            horses.push(HorsePlace {
                key: format!("{}:h{i}", trip.id),
                x: x + cos(face) * CAMP_HORSE_SIDE_N,
                z: z - sin(face) * CAMP_HORSE_SIDE_N,
                yaw: face,
                moving: false,
            });
        } else {
            horses.push(HorsePlace { key: format!("{}:h{i}", trip.id), x, z, yaw: face + PI / 2.0, moving: false });
        }
    }
    (horses, wagons)
}

/// `campTurn(trip)`: a party's park turned its own way round its fire (radians).
pub fn camp_turn(trip: &Trip) -> f64 {
    f64::from(lw_seed(&[f64::from(text_seed(&trip.id)), 0x7061726b as f64]) % 628) / 100.0
}

/// `clearOfTeam(x, z, team, foot)`: a body's place moved out of every wagon's and horse's footprint it stands in.
pub fn clear_of_team(
    mut x: f64,
    mut z: f64,
    wagons: &[(f64, f64, f64)],
    horses: &[(f64, f64, f64)],
    foot: Foot,
) -> (f64, f64) {
    let horse = Foot { back: HORSE_FOOT_HALF, front: HORSE_FOOT_HALF, half: HORSE_FOOT_SIDE };
    let boxes: Vec<((f64, f64, f64), Foot)> =
        wagons.iter().map(|w| (*w, foot)).chain(horses.iter().map(|h| (*h, horse))).collect();
    for _ in 0..3 {
        let mut moved = false;
        for ((bx, bz, yaw), b) in &boxes {
            let (fx, fz) = (sin(*yaw), cos(*yaw));
            let (dx, dz) = (x - bx, z - bz);
            let f = dx * fx + dz * fz;
            let r = dx * fz - dz * fx;
            let back = b.back + BODY_CLEAR_N;
            let front = b.front + BODY_CLEAR_N;
            let half = b.half + BODY_CLEAR_N;
            if f <= -back || f >= front || r.abs() >= half {
                continue;
            }
            let mut out = [(front - f, 'f'), (f + back, 'b'), (half - r.abs(), 'r')];
            dfo_js::sort_by(&mut out, |p, q| (crate::town_js::order(p.0 - q.0)) as i8 as f64);
            let (mut nf, mut nr) = (f, r);
            match out[0].1 {
                'f' => nf = front,
                'b' => nf = -back,
                _ => nr = (if r < 0.0 { -1.0 } else { 1.0 }) * half,
            }
            x = bx + nf * fx + nr * fz;
            z = bz + nf * fz - nr * fx;
            moved = true;
        }
        if !moved {
            break;
        }
    }
    (x, z)
}

/// src/systems/horse/horseCartLaw.js `wheelRotationDegrees(signedDistance, wheelRadius)`.
pub fn wheel_rotation_degrees(signed_distance: f64, wheel_radius: f64) -> f64 {
    if wheel_radius <= MATHF_EPSILON {
        0.0
    } else {
        ((WHEEL_ROTATION_SIGN * signed_distance) / wheel_radius) * (180.0 / PI)
    }
}

/// src/systems/horse/horseCartLaw.js `wrapWheelAngle(a)`.
pub fn wrap_wheel_angle(a: f64) -> f64 {
    let r = a + 180.0;
    r - (r / 360.0).floor() * 360.0 - 180.0
}

/// `wheelAngleAt(s, wheelRadius)`: a wagon's wheels at the distance it has walked (native).
pub fn wheel_angle_at(s: f64, wheel_radius: f64) -> f64 {
    wrap_wheel_angle(wheel_rotation_degrees(s / NATIVE_PER_M, wheel_radius))
}
