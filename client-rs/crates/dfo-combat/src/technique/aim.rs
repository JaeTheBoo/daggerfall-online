//! What an aiming technique aims at, the flight a leap or a dash takes, and the blow a technique's swing carries: the
//! pure laws of `src/combat/techniques.js` (lookOf, floorUnder, groundAim, foeUnderLook, launchTo, flightApex, aimFor,
//! swingBlow, backsAt; isBackFacing from `src/characters/enemy/enemyMotor.js`).

use super::blow::{body_radius, Blow, BlowArc, Foe, Lane};
use super::roster::{technique_mult, Aim, Arc, Mech, Technique, TECHNIQUE_MAX_SPEED};
use super::world::{ray_hit, World};
use dfo_motor::jsmath;
use dfo_sheet::js;
use std::cmp::Ordering;

/// The motor's gravity (src/player/motor.js GRAVITY).
pub const GRAVITY: f64 = 20.0;
/// How far below the feet a leap or a dash may land (metres).
pub const TECH_DROP_MAX: f64 = 4.0;
/// How far above the feet a leap or a dash may land (metres).
pub const TECH_RISE_MAX: f64 = 2.5;
/// A dash's own apex: a low hop.
pub const DASH_APEX: f64 = 0.25;
/// A plain swing's reach (src/combat/playerWeapon.js WEAPON_REACH: DFU's 2.25 and the sphere cast's 0.25).
pub const WEAPON_REACH: f64 = 2.25 + 0.25;

/// Said when the aim cannot be reached.
pub const OUT_OF_REACH_TEXT: &str = "Out of reach.";
/// Said when a Shadowstep has no foe under the crosshair.
pub const NO_FOE_TEXT: &str = "No foe there.";
/// Said when a leap or a dash cannot go from here.
pub const CANNOT_LEAP_TEXT: &str = "You cannot leap from here.";
/// Said where the host cannot do it.
pub const NOT_HERE_TEXT: &str = "Not here.";
/// Said when no apex fits under the ceilings along the flight.
pub const NO_ROOM_TEXT: &str = "No room to leap.";

/// The rig's camera: the eye, the look and the feet.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cam {
    pub pos: Option<[f64; 3]>,
    pub feet: Option<[f64; 3]>,
    /// None reads as 0.
    pub yaw: Option<f64>,
    /// None reads as 0.
    pub pitch: Option<f64>,
}

/// The look's unit vector (lookOf).
pub fn look_of(yaw: f64, pitch: f64) -> [f64; 3] {
    [jsmath::sin(yaw) * jsmath::cos(pitch), jsmath::sin(pitch), jsmath::cos(yaw) * jsmath::cos(pitch)]
}

fn flat_of(yaw: f64) -> [f64; 3] {
    [jsmath::sin(yaw), 0.0, jsmath::cos(yaw)]
}

fn at(o: [f64; 3], d: [f64; 3], s: f64) -> [f64; 3] {
    [o[0] + d[0] * s, o[1] + d[1] * s, o[2] + d[2] * s]
}

fn flat_dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    jsmath::hypot2(b[0] - a[0], b[2] - a[2])
}

/// The floor under a point (floorUnder): the nearest ground at or below `p` within 40 m, or None.
pub fn floor_under<W: World + ?Sized>(p: [f64; 3], w: &W) -> Option<f64> {
    let o = [p[0], p[1] + 1.0, p[2]];
    let down = [0.0, -1.0, 0.0];
    let d = match w.surface_hit(o, down, 41.0) {
        Some(d) if d.is_finite() => d,
        _ => w.raycast(o, down, 41.0),
    };
    d.is_finite().then(|| o[1] - d)
}

/// Where the look meets the ground within `range` of the feet on the level (groundAim): `(point, dist)` or None.
pub fn ground_aim<W: World + ?Sized>(
    eye: [f64; 3],
    look: [f64; 3],
    feet: [f64; 3],
    w: &W,
    range: f64,
) -> Option<([f64; 3], f64)> {
    let mut d = range + 2.0;
    let hit = ray_hit(eye, look, range + 2.0, w);
    if hit.is_finite() {
        d = js::max(0.0, hit - 0.3);
    }
    let mut p = at(eye, look, d);
    let h = flat_dist(feet, p);
    if h > range {
        let k = range / h;
        p = [feet[0] + (p[0] - feet[0]) * k, p[1], feet[2] + (p[2] - feet[2]) * k];
    }
    let y = floor_under(p, w)?;
    let point = [p[0], y, p[2]];
    Some((point, flat_dist(feet, point)))
}

/// The foe under the crosshair within `range` (foeUnderLook): its index in `foes`, or None.
pub fn foe_under_look<W: World + ?Sized>(
    eye: [f64; 3],
    look: [f64; 3],
    range: f64,
    w: &W,
    foes: &[Foe],
) -> Option<usize> {
    let mut best = None;
    let mut score = f64::INFINITY;
    for (i, f) in foes.iter().enumerate() {
        let Some(feet) = f.feet else { continue };
        if f.dead || f.player_body || f.companion || f.protected {
            continue;
        }
        let c = [feet[0], feet[1] + f.height.unwrap_or(1.8) * 0.5, feet[2]];
        let v = [c[0] - eye[0], c[1] - eye[1], c[2] - eye[2]];
        let dist = jsmath::hypot3(v[0], v[1], v[2]);
        if dist.partial_cmp(&0.1) != Some(Ordering::Greater) || dist > range + 1.5 {
            continue;
        }
        let along = v[0] * look[0] + v[1] * look[1] + v[2] * look[2];
        if along <= 0.0 {
            continue;
        }
        let perp = jsmath::sqrt(js::max(0.0, dist * dist - along * along));
        if perp > 0.6 + 0.06 * along {
            continue;
        }
        let wall = ray_hit(eye, [v[0] / dist, v[1] / dist, v[2] / dist], dist, w);
        if wall.is_finite() && wall < dist - 0.4 {
            continue;
        }
        let s = perp + along * 0.05;
        if s < score {
            score = s;
            best = Some(i);
        }
    }
    best
}

/// A ballistic flight (launchTo): the horizontal unit, the speed along it, the speed up and the time to land.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    pub dir: [f64; 3],
    pub along: f64,
    pub up: f64,
    pub time: f64,
}

/// A ballistic flight from `from` to `to` on gravity `g`, its peak at least `apex` above the start, raised until the
/// run on the level is no faster than `max_speed` (launchTo).
pub fn launch_to(from: [f64; 3], to: [f64; 3], apex: f64, max_speed: f64, g: f64) -> Flight {
    let (dx, dz, dy) = (to[0] - from[0], to[2] - from[2], to[1] - from[1]);
    let h = jsmath::hypot2(dx, dz);
    let time_at = |top: f64| jsmath::sqrt((2.0 * top) / g) + jsmath::sqrt((2.0 * js::max(0.0, top - dy)) / g);
    let mut top = js::max(js::max(apex, dy + 0.4), 0.05);
    if h / time_at(top) > max_speed {
        let (mut lo, mut hi) = (top, top + 40.0);
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            if h / time_at(mid) > max_speed {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        top = hi;
    }
    let time = time_at(top);
    Flight {
        dir: if h > 1e-6 { [dx / h, 0.0, dz / h] } else { [0.0, 0.0, 0.0] },
        along: h / time,
        up: jsmath::sqrt(2.0 * g * top),
        time,
    }
}

fn flight_fits<W: World + ?Sized>(from: [f64; 3], fl: &Flight, body_h: f64, w: &W) -> bool {
    for i in 1..8 {
        let t = (fl.time * i as f64) / 8.0;
        let p = [
            from[0] + fl.dir[0] * fl.along * t,
            from[1] + fl.up * t - 0.5 * GRAVITY * t * t,
            from[2] + fl.dir[2] * fl.along * t,
        ];
        if ray_hit([p[0], p[1] + 0.3, p[2]], [0.0, 1.0, 0.0], js::max(0.1, body_h - 0.2), w).is_finite() {
            return false;
        }
    }
    true
}

/// The highest apex (its own, then lower, down to a dash's hop) whose arc fits under every ceiling, or None
/// (flightApex).
pub fn flight_apex<W: World + ?Sized>(from: [f64; 3], to: [f64; 3], apex: f64, body_h: f64, w: &W) -> Option<f64> {
    [apex, apex * 0.6, apex * 0.35, DASH_APEX].into_iter().find(|&a| {
        a.partial_cmp(&(apex + 1e-9)) != Some(Ordering::Greater)
            && flight_fits(from, &launch_to(from, to, a, TECHNIQUE_MAX_SPEED, GRAVITY), body_h, w)
    })
}

/// A lane as the aim holds it: a dash's or a shot's path, its yaw and its height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AimLane {
    pub from: [f64; 2],
    pub dir: [f64; 2],
    pub len: f64,
    pub half_w: f64,
    pub yaw: f64,
    pub y: f64,
}

/// What an aiming technique aims at now (aimFor's answer). `why` is the line said on release when it cannot go.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AimTarget {
    pub ok: bool,
    pub point: Option<[f64; 3]>,
    /// The foe's index in the list handed in.
    pub foe: Option<usize>,
    pub lane: Option<AimLane>,
    pub why: Option<&'static str>,
    /// The apex that fits the room over a flight's path.
    pub apex: Option<f64>,
}

/// What an aiming technique aims at, off the look (aimFor), with the apex that fits the room for a leap or a dash.
pub fn aim_for<W: World + ?Sized>(tech: &Technique, cam: &Cam, w: &W, foes: &[Foe]) -> AimTarget {
    let res = aim_at(tech, cam, w, foes);
    let (Some(point), Some(feet), Some(pos)) = (res.point, cam.feet, cam.pos) else { return res };
    if !res.ok || (tech.mech != Mech::Leap && tech.mech != Mech::Dash) {
        return res;
    }
    let apex = if tech.mech == Mech::Leap { tech.apex.unwrap_or(f64::NAN) } else { DASH_APEX };
    match flight_apex(feet, point, apex, js::max(1.0, pos[1] - feet[1] + 0.15), w) {
        None => AimTarget { ok: false, why: Some(NO_ROOM_TEXT), ..res },
        Some(a) => AimTarget { apex: Some(a), ..res },
    }
}

fn aim_at<W: World + ?Sized>(tech: &Technique, cam: &Cam, w: &W, foes: &[Foe]) -> AimTarget {
    let (Some(eye), Some(feet)) = (cam.pos, cam.feet) else {
        return AimTarget { why: Some(NOT_HERE_TEXT), ..Default::default() };
    };
    let yaw = cam.yaw.unwrap_or(0.0);
    let look = look_of(yaw, cam.pitch.unwrap_or(0.0));
    let level = |p: [f64; 3]| p[1] - feet[1] >= -TECH_DROP_MAX && p[1] - feet[1] <= TECH_RISE_MAX;
    let range = tech.range.unwrap_or([f64::NAN; 2]);
    let out_of_reach = AimTarget { why: Some(OUT_OF_REACH_TEXT), ..Default::default() };
    if tech.aim == Some(Aim::Ground) {
        let Some((point, dist)) = ground_aim(eye, look, feet, w, range[1]) else { return out_of_reach };
        return AimTarget { ok: dist >= range[0] - 1e-6, point: Some(point), ..out_of_reach };
    }
    if tech.aim == Some(Aim::Lane) {
        let way = flat_of(yaw);
        let length = tech.length.unwrap_or(f64::NAN);
        if tech.mech == Mech::Pierce {
            let mut len = length;
            let hit = ray_hit(eye, look, length, w);
            if hit.is_finite() {
                len = js::max(0.5, hit);
            }
            let lane = AimLane {
                from: [feet[0], feet[2]],
                dir: [way[0], way[2]],
                len: len * jsmath::hypot2(look[0], look[2]),
                half_w: 0.3,
                yaw,
                y: feet[1],
            };
            return AimTarget { ok: true, lane: Some(lane), ..Default::default() };
        }
        let chest = [feet[0], feet[1] + 1.0, feet[2]];
        let mut len = length;
        let hit = ray_hit(chest, way, length + 0.6, w);
        if hit.is_finite() {
            len = js::max(0.0, hit - 0.6);
        }
        let end = at(feet, way, len);
        let y = floor_under([end[0], feet[1] + 0.6, end[2]], w);
        let point = [end[0], y.unwrap_or(feet[1]), end[2]];
        let lane = AimLane {
            from: [feet[0], feet[2]],
            dir: [way[0], way[2]],
            len,
            half_w: tech.half_w.unwrap_or(0.9),
            yaw,
            y: feet[1],
        };
        return AimTarget {
            ok: len >= 1.0 && y.is_some() && level(point),
            point: Some(point),
            lane: Some(lane),
            why: Some(CANNOT_LEAP_TEXT),
            ..Default::default()
        };
    }
    let foe = foe_under_look(eye, look, range[1], w, foes);
    if tech.aim == Some(Aim::Foe) && foe.is_none() {
        return AimTarget { why: Some(NO_FOE_TEXT), ..Default::default() };
    }
    if let Some(fi) = foe {
        let fo = &foes[fi];
        let Some(f) = fo.feet else { return AimTarget { foe, ..out_of_reach } };
        let r = body_radius(fo) + 0.55;
        let fd = flat_dist(feet, f);
        let toward = if fd > 1e-6 { [(f[0] - feet[0]) / fd, 0.0, (f[2] - feet[2]) / fd] } else { flat_of(yaw) };
        let spots: Vec<[f64; 3]> = if tech.aim == Some(Aim::Foe) {
            let fy = fo.yaw.unwrap_or(0.0);
            let behind = tech.behind.unwrap_or(1.0);
            let back = flat_of(fy + std::f64::consts::PI);
            let side = flat_of(fy + std::f64::consts::PI / 2.0);
            vec![at(f, back, behind), at(f, side, behind), at(f, side, -behind), at(f, toward, -r)]
        } else {
            vec![at(f, toward, -r)]
        };
        for s in spots {
            let chest = [f[0], f[1] + 1.0, f[2]];
            let dir = [s[0] - f[0], 0.0, s[2] - f[2]];
            let dl = jsmath::hypot2(dir[0], dir[2]);
            if dl > 1e-6 {
                let wall = ray_hit(chest, [dir[0] / dl, 0.0, dir[2] / dl], dl + 0.4, w);
                if wall.is_finite() && wall < dl + 0.35 {
                    continue;
                }
            }
            let Some(y) = floor_under([s[0], f[1] + 0.8, s[2]], w) else { continue };
            let point = [s[0], y, s[2]];
            let d = flat_dist(feet, point);
            return AimTarget {
                ok: level(point) && d >= range[0] - 1e-6 && d <= range[1] + 1.0,
                point: Some(point),
                foe,
                ..out_of_reach
            };
        }
        return AimTarget { foe, ..out_of_reach };
    }
    let Some((point, dist)) = ground_aim(eye, look, feet, w, range[1]) else { return out_of_reach };
    AimTarget { ok: level(point) && dist >= range[0] - 1e-6, point: Some(point), ..out_of_reach }
}

/// The blow a technique's swing carries at its line's power, from the feet and look now (swingBlow, before the
/// caller's own fields).
pub fn swing_blow(tech: &Technique, value: f64, cam: &Cam) -> Blow {
    let leap = tech.mech == Mech::Leap;
    Blow {
        id: tech.id.to_string(),
        mult: technique_mult(tech.base, value),
        wounded: tech.wounded.unwrap_or(0.0),
        to_hit: tech.to_hit.unwrap_or(0.0),
        reach: if leap { tech.radius.unwrap_or(f64::NAN) } else { tech.reach.unwrap_or(WEAPON_REACH) },
        arc: if leap {
            BlowArc::All
        } else {
            match tech.arc {
                Some(Arc::All) => BlowArc::All,
                Some(Arc::Half(h)) => BlowArc::Half(h),
                Some(Arc::View) | None => BlowArc::View,
            }
        },
        single: tech.single,
        lane: None::<Lane>,
        target: None,
        feet: cam.feet,
        yaw: cam.yaw.unwrap_or(0.0),
    }
}

/// Whether a foe at `foe_feet` facing `foe_yaw` has its back to `viewer` (src/characters/enemy/enemyMotor.js isBackFacing).
pub fn is_back_facing(foe_yaw: f64, foe_feet: [f64; 3], viewer: [f64; 3]) -> bool {
    let (dx, dz) = (viewer[0] - foe_feet[0], viewer[2] - foe_feet[2]);
    let a = jsmath::atan2(dx, dz) - foe_yaw;
    let deg = ((((a * 180.0) / std::f64::consts::PI + 540.0) % 360.0) - 180.0).abs();
    let r = deg / 45.0;
    let base = r.floor();
    let frac = r - base;
    let orientation = if frac > 0.5 {
        base + 1.0
    } else if frac < 0.5 || base % 2.0 == 0.0 {
        base
    } else {
        base + 1.0
    };
    let record = if orientation > 4.0 { 8.0 - orientation } else { orientation };
    record % 5.0 > 2.0
}

/// The foes whose back is to `at` as a technique is committed (backsAt): their indices, None for none.
pub fn backs_at(at: Option<[f64; 3]>, foes: &[Foe]) -> Option<Vec<usize>> {
    let at = at.filter(|p| p.iter().all(|x| x.is_finite()))?;
    let out: Vec<usize> = foes
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            !f.dead && !f.player_body && f.feet.is_some_and(|feet| is_back_facing(f.yaw.unwrap_or(0.0), feet, at))
        })
        .map(|(i, _)| i)
        .collect();
    (!out.is_empty()).then_some(out)
}
