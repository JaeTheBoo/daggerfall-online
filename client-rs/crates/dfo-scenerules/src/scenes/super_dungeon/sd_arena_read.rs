//! The peril read of `src/scenes/superDungeon/sdArenaRead.js`: whether my feet stand in a blow still to come, the
//! way out of it, and the floor's colour each blow is drawn in (src/scenes/superDungeon/sdRemnantBlows.js `sdTint`).

use dfo_events::super_dungeon::brain::SD_PILLAR_W;
use dfo_events::super_dungeon::fight::SdFightState;
use dfo_events::super_dungeon::remnant::{
    atk_windup, blow_shape, sd_blow, sd_blow_of, sd_pillars, stomp_front_at, SdAtk, SdBlow, SD_BODY_GOLD,
    SD_BODY_REMNANT,
};
use serde_json::Value;

use super::{
    hand_sweep_of, HandSweep, SdWayOut, SD_ARENA_R, SD_PERIL_BEARINGS, SD_PERIL_REACH_M, SD_PERIL_RIM_M,
    SD_PERIL_STEP_M,
};
use crate::js::jsmath;
use crate::scenes::gate::screen_bearing;

/// src/scenes/superDungeon/sdArenaRead.js `SD_JUMP_CALL_M`: the Stomp's ring called this far before its front reaches me (m).
pub const SD_JUMP_CALL_M: f64 = 3.0;
/// src/render/gate/gateTelegraph.js `TELEGRAPH_NOW_MS`: a blow this near its landing is "now".
pub const TELEGRAPH_NOW_MS: f64 = 180.0;
/// src/scenes/superDungeon/sdRemnantBlows.js `SD_TINT_LEAN`: how far an element's colour leans a blow's own.
pub const SD_TINT_LEAN: f64 = 0.35;

/// src/scenes/superDungeon/sdRemnantBlows.js `SD_BLOW_COLOR`: each blow's colour on the floor (linear rgb).
pub fn sd_blow_color(key: &str) -> Option<[f64; 3]> {
    Some(match key {
        "stomp" => [1.0, 0.7, 0.26],
        "hand" => [1.0, 0.86, 0.5],
        "volley" => [1.0, 0.52, 0.26],
        "pulse" => [0.45, 1.0, 0.6],
        "reset" => [0.6, 1.0, 0.82],
        "end" => [1.0, 0.32, 0.26],
        _ => return None,
    })
}
/// src/scenes/superDungeon/sdRemnantBlows.js `SD_ELEMENT_COLOR`: an Ending's element on the floor.
pub fn sd_element_color(el: &str) -> Option<[f64; 3]> {
    Some(match el {
        "fire" => [1.0, 0.45, 0.16],
        "frost" => [0.5, 0.82, 1.0],
        "shock" => [0.7, 0.76, 1.0],
        "poison" => [0.5, 0.95, 0.25],
        "magic" => [0.78, 0.5, 1.0],
        _ => return None,
    })
}
/// src/scenes/superDungeon/sdRemnantBlows.js `sdTint`: blow `key`'s colour in element `el` (none: its own).
pub fn sd_tint(key: &str, el: Option<&str>) -> [f64; 3] {
    let base = sd_blow_color(key).unwrap_or([1.0, 0.7, 0.26]);
    match el.filter(|e| !e.is_empty()).and_then(sd_element_color) {
        None => base,
        Some(e) => [0, 1, 2].map(|i| base[i] + (e[i] - base[i]) * SD_TINT_LEAN),
    }
}

/// src/scenes/superDungeon/sdArenaRead.js `handSweepHas`: whether (x, z) is in the sweep, and not shaded by a pillar unless it stands `over`.
pub fn hand_sweep_has(h: &HandSweep, x: f64, z: f64) -> bool {
    let (dx, dz) = (x - h.ax, z - h.az);
    let d = jsmath::sqrt(dx * dx + dz * dz);
    if d > h.len || !(h.a1 >= h.a0) {
        return false;
    }
    let half = if d > h.w2 { jsmath::asin(h.w2 / d) } else { std::f64::consts::PI };
    let mut r = (jsmath::atan2(dx, dz) - h.yw + std::f64::consts::PI) % (2.0 * std::f64::consts::PI);
    if r < 0.0 {
        r += 2.0 * std::f64::consts::PI;
    }
    let u = h.sw * (r - std::f64::consts::PI) + h.arc / 2.0;
    if !(u + half >= h.a0 && u - half <= h.a1) {
        return false;
    }
    h.over || !sd_pillars().iter().any(|p| behind_pillar(h.ax, h.az, dx, dz, p[0], p[1]))
}
/// Whether the segment from (ax, az) along (dx, dz) meets a pillar's square short of its far end.
fn behind_pillar(ax: f64, az: f64, dx: f64, dz: f64, px: f64, pz: f64) -> bool {
    let w = SD_PILLAR_W / 2.0;
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (a, d, p) in [(ax, dx, px), (az, dz, pz)] {
        if d.abs() < 1e-9 {
            if a < p - w || a > p + w {
                return false;
            }
        } else {
            let (lo, hi) = ((p - w - a) / d, (p + w - a) / d);
            t0 = jsmath::max(t0, jsmath::min(lo, hi));
            t1 = jsmath::min(t1, jsmath::max(lo, hi));
            if t0 > t1 {
                return false;
            }
        }
    }
    t0 < 1.0
}

fn num(v: Option<f64>) -> f64 {
    v.unwrap_or(f64::NAN)
}
fn sweep(atk: &SdAtk, s: &SdBlow, t: f64, over: bool) -> HandSweep {
    hand_sweep_of(atk.at, atk.x, atk.z, atk.yw, atk.sw, s.active, num(s.len), num(s.width), num(s.arc), t, over)
}
/// A Volley's marks as (x, z) pairs.
fn marks(atk: &SdAtk) -> Option<Vec<[f64; 2]>> {
    let tg = atk.tg.as_ref()?.as_array()?;
    let n = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    Some(tg.iter().map(|p| [n(&p[0]), n(&p[1])]).collect())
}
fn in_marks(tg: &[[f64; 2]], r: f64, x: f64, z: f64) -> bool {
    tg.iter().any(|p| (x - p[0]) * (x - p[0]) + (z - p[1]) * (z - p[1]) <= r * r)
}
/// src/scenes/superDungeon/sdArenaRead.js `insideAt`: whether (x, z) is in the blow's ground still to strike at `t`.
fn inside_at(a: &SdBlow, atk: &SdAtk, s: &SdBlow, t: f64, over: bool, x: f64, z: f64) -> bool {
    match a.key {
        "stomp" => {
            let (dx, dz, r) = (x - atk.x, z - atk.z, num(s.r));
            dx * dx + dz * dz <= r * r
        }
        "hand" => hand_sweep_has(&sweep(atk, s, t, over), x, z),
        _ => marks(atk).is_some_and(|tg| in_marks(&tg, num(s.r), x, z)),
    }
}
/// The walk of src/scenes/superDungeon/sdArenaRead.js's `discWay`, `marksWay` and `sweepWay`: the nearest safe ground along 24 bearings.
fn walk(inside: impl Fn(f64, f64) -> bool, fx: f64, fz: f64) -> Option<SdWayOut> {
    let r2 = (SD_ARENA_R - SD_PERIL_RIM_M) * (SD_ARENA_R - SD_PERIL_RIM_M);
    let steps = (SD_PERIL_REACH_M / SD_PERIL_STEP_M + 1e-9).floor() as u32;
    let mut best: Option<SdWayOut> = None;
    for b in 0..SD_PERIL_BEARINGS {
        let a = (f64::from(b) / f64::from(SD_PERIL_BEARINGS)) * std::f64::consts::PI * 2.0;
        let (dx, dz) = (jsmath::sin(a), jsmath::cos(a));
        for k in 1..=steps {
            let m = f64::from(k) * SD_PERIL_STEP_M;
            if best.is_some_and(|w| m >= w.m) {
                break;
            }
            let (x, z) = (fx + dx * m, fz + dz * m);
            if x * x + z * z > r2 {
                break;
            }
            if !inside(x, z) {
                best = Some(SdWayOut { dir: [dx, dz], m });
                break;
            }
        }
    }
    best
}
/// src/scenes/superDungeon/sdArenaRead.js `wayOutOf`: the way out of a blow's own ground.
fn way_out_of(a: &SdBlow, atk: &SdAtk, s: &SdBlow, t: f64, over: bool, fx: f64, fz: f64) -> Option<SdWayOut> {
    let r = num(s.r);
    match a.key {
        "stomp" => walk(|x, z| (x - atk.x) * (x - atk.x) + (z - atk.z) * (z - atk.z) <= r * r, fx, fz),
        "hand" => {
            let h = sweep(atk, s, t, over);
            if !(h.a1 >= h.a0) {
                return None;
            }
            walk(|x, z| hand_sweep_has(&h, x, z), fx, fz)
        }
        _ => {
            let tg = marks(atk).unwrap_or_default();
            walk(|x, z| in_marks(&tg, r, x, z), fx, fz)
        }
    }
}

/// A blow still to come on my feet: its name, its wind-up's share, whether it lands now, its floor colour, the
/// screen bearing of the way out and the way itself, and whether it is the Stomp's ring to jump.
#[derive(Clone, Debug, PartialEq)]
pub struct SdPeril {
    pub name: &'static str,
    pub t: f64,
    pub now: bool,
    pub color: [f64; 3],
    pub arrow: Option<f64>,
    pub way: Option<SdWayOut>,
    pub jump: bool,
}

/// src/scenes/superDungeon/sdArenaRead.js `sdPerilAt`: the soonest of the Remnant's and its Echoes' blows whose ground my feet (fx, fz) stand
/// in at `t`, or else the Stomp's ring rolling toward me within SD_JUMP_CALL_M. `yaw` the camera's (None: no
/// arrow), `over` my feet on or over a pillar's top.
pub fn sd_peril_at(s: &SdFightState, t: f64, fx: f64, fz: f64, yaw: Option<f64>, over: bool) -> Option<SdPeril> {
    let lost = s.lost != 0.0 && !s.lost.is_nan();
    if !(s.fi > 0.0) || s.fell.is_some() || lost || s.ended > 0.0 || !fx.is_finite() || !fz.is_finite() {
        return None;
    }
    let mut best: Option<(&SdAtk, &'static SdBlow, f64)> = None;
    let mut jump: Option<&SdAtk> = None;
    let ec = s.ec.as_deref().unwrap_or(&[]);
    for i in -1..ec.len() as i64 {
        let atk = if i < 0 {
            s.rem.atk.as_ref()
        } else {
            let e = &ec[i as usize];
            if e.h > 0.0 {
                e.body.atk.as_ref()
            } else {
                None
            }
        };
        let Some(atk) = atk else { continue };
        let Some(a) = sd_blow_of(atk.a) else { continue };
        if !atk.at.is_finite() {
            continue;
        }
        let shape = blow_shape(atk).unwrap_or_else(|| a.clone());
        let body = if i < 0 { SD_BODY_REMNANT } else { SD_BODY_GOLD + i as f64 };
        let w = atk_windup(Some(atk), a, s.ph, body);
        let end = atk.at + jsmath::max(shape.active, 0.0);
        if a.key == "stomp" && t >= atk.at && t <= end {
            let (ddx, ddz) = (fx - atk.x, fz - atk.z);
            let d = jsmath::sqrt(ddx * ddx + ddz * ddz);
            let front = stomp_front_at(atk, t);
            if d > front && d - front <= SD_JUMP_CALL_M && jump.is_none_or(|j| atk.at < j.at) {
                jump = Some(atk);
            }
            continue;
        }
        let live = if a.key == "hand" { t < end } else { t < atk.at };
        let place = matches!(a.key, "stomp" | "hand" | "volley");
        if !live
            || t < atk.at - w
            || best.is_some_and(|(b, _, _)| b.at <= atk.at)
            || !place
            || !inside_at(a, atk, &shape, t, over, fx, fz)
        {
            continue;
        }
        best = Some((atk, a, w));
    }
    if let Some((atk, a, w)) = best {
        let shape = blow_shape(atk).unwrap_or_else(|| a.clone());
        let yaw = yaw.filter(|y| y.is_finite());
        let way = yaw.and_then(|_| way_out_of(a, atk, &shape, t, over, fx, fz));
        let tt = if w > 0.0 { jsmath::max(0.0, jsmath::min(1.0, (t - (atk.at - w)) / w)) } else { 1.0 };
        return Some(SdPeril {
            name: a.name,
            t: tt,
            now: atk.at - t <= TELEGRAPH_NOW_MS,
            color: sd_tint(a.key, shape.el.as_deref()),
            arrow: way.zip(yaw).map(|(w, y)| screen_bearing(w.dir, y)),
            way,
            jump: false,
        });
    }
    jump.map(|j| SdPeril {
        name: sd_blow("stomp").name,
        t: 1.0,
        now: true,
        color: sd_tint("stomp", blow_shape(j).and_then(|b| b.el).as_deref()),
        arrow: None,
        way: None,
        jump: true,
    })
}
