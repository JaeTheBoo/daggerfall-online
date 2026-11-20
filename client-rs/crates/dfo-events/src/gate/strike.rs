//! What the Warden's and his host's blows strike, judged on the struck player's own machine: the shapes, the burning
//! ground, the charge's and the Wheel's sweeps, the marked blows, the verdict and the damage. Ports
//! `src/net/gate/gateStrike.js` (and `src/world/segment.js` `segmentDistance`, which it re-exports).
//!
//! `asin` and `acos` (the Wheel's slack) are Rust's, not V8's fdlibm: dfo-motor's jsmath has neither. The slack only
//! widens a comparison, so a last-bit difference moves no verdict the fixture has met.

use dfo_motor::jsmath;

use super::brain::{
    attack, attack_by_id, host_blow, is_dagons, windup_of, AtkWord, Attack, Profile, CHAIN_HOLD_M, CHAIN_PULL_MAX_M,
    CHAIN_PULL_TO_M, GAZE_HALF_DEG, GAZE_RANGE_M,
};
use crate::js::{round, to_int32, JsMath};

/// A landing met later than this past its span lets it pass.
pub const STRIKE_LATE_MS: f64 = 400.0;

const PI: f64 = std::f64::consts::PI;
const TAU: f64 = 2.0 * PI;
const DEG: f64 = PI / 180.0;

fn wrap(a: f64) -> f64 {
    let mut x = (a + PI) % (2.0 * PI);
    if x < 0.0 {
        x += 2.0 * PI;
    }
    x - PI
}
fn wrap0(a: f64) -> f64 {
    ((a % TAU) + TAU) % TAU
}

/// `segmentDistance`: from (px, pz) to the segment (ax, az)-(bx, bz).
pub fn segment_distance(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (vx, vz) = (bx - ax, bz - az);
    let len2 = vx * vx + vz * vz;
    let t = if len2 > 0.0 { 0f64.js_max(1f64.js_min(((px - ax) * vx + (pz - az) * vz) / len2)) } else { 0.0 };
    jsmath::hypot2(px - (ax + vx * t), pz - (az + vz * t))
}

fn of(atk: &AtkWord) -> Option<&'static Attack> {
    attack_by_id(atk.a)
}
fn lanes(atk: &AtkWord, a0: f64, n: f64, len: f64) -> Vec<[f64; 4]> {
    (0..n as usize)
        .map(|k| {
            let a = a0 + (k as f64 * 2.0 * PI) / n;
            [atk.x, atk.z, atk.x + jsmath::sin(a) * len, atk.z + jsmath::cos(a) * len]
        })
        .collect()
}

/// `spokeLanes`: the Spokes of Dagon's lanes, `[ax, az, bx, bz]` each.
pub fn spoke_lanes(atk: &AtkWord) -> Vec<[f64; 4]> {
    match of(atk) {
        Some(a) if a.shape == "spokes" => lanes(atk, atk.yw, a.n.unwrap_or(0.0), a.len.unwrap_or(0.0)),
        _ => Vec::new(),
    }
}
/// `wheelSpin`: +1 or -1 by the attack's own number.
pub fn wheel_spin(atk: &AtkWord) -> f64 {
    if to_int32(atk.i).unsigned_abs() % 2 == 1 {
        1.0
    } else {
        -1.0
    }
}
/// `wheelAngle`: the Wheel's first blade's bearing at `now`.
pub fn wheel_angle(atk: &AtkWord, now: f64) -> f64 {
    let a = attack("wheel");
    let k = 0f64.js_max(a.active.js_min(now - atk.at));
    atk.yw + (wheel_spin(atk) * a.spin.unwrap_or(0.0) * k) / 1000.0
}
/// `wheelBlades`: the Wheel's blades at `now`.
pub fn wheel_blades(atk: &AtkWord, now: f64) -> Vec<[f64; 4]> {
    let a = attack("wheel");
    lanes(atk, wheel_angle(atk, now), a.n.unwrap_or(0.0), a.len.unwrap_or(0.0))
}
/// `wheelStrikes`: does the Wheel sweep (px, pz) between `prev` and `now`?
pub fn wheel_strikes(atk: &AtkWord, px: f64, pz: f64, now: f64, prev: f64) -> bool {
    let a = attack("wheel");
    if of(atk).map(|x| x.id) != Some(a.id)
        || now < atk.at
        || prev > atk.at + a.active
        || !px.is_finite()
        || !pz.is_finite()
    {
        return false;
    }
    let (dx, dz) = (px - atk.x, pz - atk.z);
    let d = jsmath::hypot2(dx, dz);
    let half = a.width.unwrap_or(0.0) / 2.0;
    let len = a.len.unwrap_or(0.0);
    if d > len + half {
        return false;
    }
    if d <= half {
        return true;
    }
    let a0 = wheel_angle(atk, prev.js_max(atk.at));
    let a1 = wheel_angle(atk, now.js_min(atk.at + a.active));
    let slack = wheel_slack(d, len, half);
    let phi = jsmath::atan2(dx, dz);
    let n = a.n.unwrap_or(0.0);
    (0..n as usize).any(|k| {
        let off = (k as f64 * TAU) / n;
        let lo = a0.js_min(a1) + off - slack;
        let span = (a1 - a0).abs() + 2.0 * slack;
        wrap0(phi - lo) <= span
    })
}
/// `wheelSlack`: how far either side of a blade's line a point `d` from its root stands inside the blade drawn.
pub fn wheel_slack(d: f64, len: f64, half: f64) -> f64 {
    let side = if d <= jsmath::hypot2(len, half) { 1f64.js_min(half / d).asin() } else { 0.0 };
    let tip = if d > len {
        (-1f64).js_max(1f64.js_min((d * d + len * len - half * half) / (2.0 * d * len))).acos()
    } else {
        0.0
    };
    side.js_max(tip)
}
/// `inWedges`: is (px, pz) in a lit wedge of the Unmaking?
pub fn in_wedges(atk: &AtkWord, px: f64, pz: f64, r: f64) -> bool {
    let a = attack("unmake");
    let Some(c) = atk.tg.first() else { return false };
    if !px.is_finite() || !pz.is_finite() {
        return false;
    }
    let (dx, dz) = (px - c[0], pz - c[1]);
    if jsmath::hypot2(dx, dz) > r {
        return false;
    }
    let n = a.n.unwrap_or(0.0);
    let per = (2.0 * TAU) / n;
    let ang = jsmath::atan2(dx, dz) - atk.yw;
    (ang - per * round(ang / per)).abs() <= TAU / (2.0 * n)
}

/// `inAttack`: is (px, pz) inside the attack's shape under profile `p`?
pub fn in_attack(atk: &AtkWord, px: f64, pz: f64, p: &Profile) -> bool {
    let Some(a) = of(atk) else { return false };
    if !px.is_finite() || !pz.is_finite() {
        return false;
    }
    let r = p.line(a).r.unwrap_or(f64::NAN);
    let (dx, dz) = (px - atk.x, pz - atk.z);
    let d = jsmath::hypot2(dx, dz);
    let half_w = a.width.unwrap_or(f64::NAN) / 2.0;
    match a.shape {
        "cone" => {
            d <= r
                && (d <= p.boss_r
                    || wrap(jsmath::atan2(dx, dz) - atk.yw).abs() <= (a.arc.unwrap_or(f64::NAN) / 2.0) * DEG)
        }
        "disc" => {
            if a.aim == "self" {
                d <= r
            } else {
                let tg: &[[f64; 2]] = if a.aim == "point" { &atk.tg[..atk.tg.len().min(1)] } else { &atk.tg };
                tg.iter().any(|q| jsmath::hypot2(px - q[0], pz - q[1]) <= r)
            }
        }
        "lane" => atk
            .tg
            .first()
            .is_some_and(|e| segment_distance(px, pz, atk.x, atk.z, e[0], e[1]) <= half_w.js_max(p.boss_r)),
        "ring" => d >= a.r0.unwrap_or(f64::NAN) && d <= a.r1.unwrap_or(f64::NAN),
        "spokes" => spoke_lanes(atk).iter().any(|l| segment_distance(px, pz, l[0], l[1], l[2], l[3]) <= half_w),
        "wheel" => {
            d <= half_w
                || wheel_blades(atk, atk.at).iter().any(|l| segment_distance(px, pz, l[0], l[1], l[2], l[3]) <= half_w)
        }
        "wedges" => in_wedges(atk, px, pz, r),
        "all" => true,
        _ => false,
    }
}

/// One pool of burning ground a landing leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandPool {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub from: f64,
    pub until: f64,
    pub pct: f64,
    pub base: f64,
    pub el: &'static str,
}
/// `landingPools`.
pub fn landing_pools(atk: &AtkWord, p: &Profile) -> Vec<LandPool> {
    let Some(a) = of(atk) else { return Vec::new() };
    let Some(g) = p.line(a).pool else { return Vec::new() };
    if !atk.at.is_finite() {
        return Vec::new();
    }
    let spots: Vec<[f64; 2]> = match a.aim {
        "point" => atk.tg.iter().take(1).copied().collect(),
        "self" => vec![[atk.x, atk.z]],
        _ => atk.tg.clone(),
    };
    spots
        .into_iter()
        .map(|q| LandPool {
            x: q[0],
            z: q[1],
            r: g.r,
            from: atk.at,
            until: atk.at + g.ms,
            pct: g.pct,
            base: g.base,
            el: p.el,
        })
        .collect()
}
/// `poolUnder`: the first live pool that holds the point.
pub fn pool_under(pools: &[LandPool], px: f64, pz: f64, now: f64) -> Option<LandPool> {
    pools.iter().copied().find(|q| now >= q.from && now < q.until && jsmath::hypot2(px - q.x, pz - q.z) <= q.r)
}
/// `chargeHead`: where the charge's head stands at `now`, or `None` outside the run.
pub fn charge_head(atk: &AtkWord, now: f64) -> Option<[f64; 2]> {
    let a = attack("charge");
    let e = atk.tg.first()?;
    if of(atk).map(|x| x.id) != Some(a.id) || now < atk.at || now > atk.at + a.active {
        return None;
    }
    let k = 1f64.js_min((now - atk.at) / a.active);
    Some([atk.x + (e[0] - atk.x) * k, atk.z + (e[1] - atk.z) * k])
}
/// `chargeStrikes`: does the charge sweep (px, pz) between `prev` and `now`?
pub fn charge_strikes(atk: &AtkWord, px: f64, pz: f64, now: f64, prev: f64, p: &Profile) -> bool {
    let a = attack("charge");
    if of(atk).map(|x| x.id) != Some(a.id) || now < atk.at || prev > atk.at + a.active {
        return false;
    }
    let (Some(h0), Some(h1)) = (charge_head(atk, prev.js_max(atk.at)), charge_head(atk, now.js_min(atk.at + a.active)))
    else {
        return false;
    };
    segment_distance(px, pz, h0[0], h0[1], h1[0], h1[1]) <= (a.width.unwrap_or(0.0) / 2.0).js_max(p.boss_r)
}
/// `strikeVerdict`: "hit", "miss" or "wait".
pub fn strike_verdict(atk: &AtkWord, px: f64, pz: f64, now: f64, prev: f64, p: &Profile) -> &'static str {
    let Some(a) = of(atk) else { return "miss" };
    if !atk.at.is_finite() || is_marked_blow(Some(a)) {
        return "miss";
    }
    if now < atk.at {
        return "wait";
    }
    if now > atk.at + a.active.js_max(1.0) + STRIKE_LATE_MS {
        return "miss";
    }
    let sweep = match a.key {
        "charge" => Some(charge_strikes(atk, px, pz, now, prev, p)),
        "wheel" => Some(wheel_strikes(atk, px, pz, now, prev)),
        _ => None,
    };
    match sweep {
        Some(true) => "hit",
        Some(false) if now >= atk.at + a.active => "miss",
        Some(false) => "wait",
        None if in_attack(atk, px, pz, p) => "hit",
        None => "miss",
    }
}

/// `markedOf`: an attack's marked fighters, by peer id.
pub fn marked_of(atk: &AtkWord) -> &[String] {
    atk.pk.as_deref().unwrap_or(&[])
}
/// `markedAt`: where the `k`th marked fighter stands on this screen.
pub fn marked_at(
    atk: &AtkWord,
    k: usize,
    me: Option<&str>,
    mine: Option<[f64; 2]>,
    place_of: &dyn Fn(&str) -> Option<[f64; 2]>,
) -> Option<[f64; 2]> {
    let id = marked_of(atk).get(k).map(String::as_str).filter(|s| !s.is_empty());
    if let (Some(id), Some(m)) = (id, mine) {
        if Some(id) == me {
            return Some(m);
        }
    }
    let p = id.filter(|id| Some(*id) != me).and_then(place_of);
    p.or_else(|| atk.tg.get(k).copied())
}
/// `markedMe`.
pub fn marked_me(atk: &AtkWord, me: Option<&str>) -> bool {
    me.is_some_and(|m| !m.is_empty() && marked_of(atk).iter().any(|x| x == m))
}
/// `chainHolds`: within CHAIN_HOLD_M of where he stood.
pub fn chain_holds(atk: &AtkWord, px: f64, pz: f64) -> bool {
    px.is_finite() && pz.is_finite() && jsmath::hypot2(px - atk.x, pz - atk.z) <= CHAIN_HOLD_M
}
/// `chainPull`: the push that carries me to CHAIN_PULL_TO_M of him, or `None`.
pub fn chain_pull(atk: &AtkWord, px: f64, pz: f64, decay: f64) -> Option<[f64; 2]> {
    let (dx, dz) = (atk.x - px, atk.z - pz);
    let d = jsmath::hypot2(dx, dz);
    let run = CHAIN_PULL_MAX_M.js_min(d - CHAIN_PULL_TO_M);
    if !(run > 0.0) || !(decay > 0.0) {
        return None;
    }
    let v = (2.0 * decay * run).sqrt();
    Some([(dx / d) * v, (dz / d) * v])
}
/// Dagon's Brand on me: branded myself, and within a branded other's burst.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrandOn {
    pub self_: bool,
    pub burst: bool,
}
/// `brandOn`.
pub fn brand_on(
    atk: &AtkWord,
    me: Option<&str>,
    px: f64,
    pz: f64,
    place_of: &dyn Fn(&str) -> Option<[f64; 2]>,
    p: &Profile,
) -> BrandOn {
    let r = p.line(attack("brand")).r.unwrap_or(f64::NAN);
    let pk = marked_of(atk);
    let self_ = marked_me(atk, me);
    let mut burst = false;
    let n = pk.len().max(atk.tg.len());
    for k in 0..n {
        if burst {
            break;
        }
        let id = pk.get(k).map(String::as_str).filter(|s| !s.is_empty());
        if id.is_some() && id == me {
            continue;
        }
        if id.is_none() && self_ {
            continue;
        }
        if let Some(q) = marked_at(atk, k, me, None, place_of) {
            if jsmath::hypot2(px - q[0], pz - q[1]) <= r {
                burst = true;
            }
        }
    }
    BrandOn { self_, burst }
}
/// `tormentShare`: 0 outside its ring, else how many it is shared among.
pub fn torment_share(
    atk: &AtkWord,
    me: Option<&str>,
    px: f64,
    pz: f64,
    place_of: &dyn Fn(&str) -> Option<[f64; 2]>,
    others: &[Option<[f64; 2]>],
    p: &Profile,
) -> f64 {
    let Some(c) = marked_at(atk, 0, me, Some([px, pz]), place_of) else { return 0.0 };
    let r = p.line(attack("torment")).r.unwrap_or(f64::NAN);
    if jsmath::hypot2(px - c[0], pz - c[1]) > r {
        return 0.0;
    }
    1.0 + others.iter().flatten().filter(|o| jsmath::hypot2(o[0] - c[0], o[1] - c[1]) <= r).count() as f64
}
/// `gazeHolds`: within GAZE_RANGE_M of him and he within GAZE_HALF_DEG of my view's heading.
pub fn gaze_holds(bx: f64, bz: f64, px: f64, pz: f64, yaw: f64) -> bool {
    if !yaw.is_finite() || !px.is_finite() || !pz.is_finite() {
        return false;
    }
    let (dx, dz) = (bx - px, bz - pz);
    let d = jsmath::hypot2(dx, dz);
    if d > GAZE_RANGE_M {
        return false;
    }
    if d < 1e-6 {
        return true;
    }
    wrap(jsmath::atan2(dx, dz) - yaw).abs() <= (GAZE_HALF_DEG * PI) / 180.0
}
/// `markedVerdict`: "wait", "judge" or "miss".
pub fn marked_verdict(atk: &AtkWord, now: f64) -> &'static str {
    let Some(a) = of(atk) else { return "miss" };
    if !atk.at.is_finite() {
        return "miss";
    }
    if atk.at > now {
        return "wait";
    }
    if now > atk.at + a.active.js_max(1.0) + STRIKE_LATE_MS {
        "miss"
    } else {
        "judge"
    }
}
/// The attacks whose verdict is markedVerdict's.
pub const MARKED_SHAPES: [&str; 4] = ["tether", "brand", "torment", "gaze"];
/// `isMarkedBlow`.
pub fn is_marked_blow(a: Option<&Attack>) -> bool {
    a.is_some_and(|a| MARKED_SHAPES.contains(&a.shape))
}
/// What an attack does to a player it strikes.
#[derive(Debug, Clone, PartialEq)]
pub struct Blow {
    pub pct: f64,
    pub base: f64,
    pub el: Option<&'static str>,
    pub name: &'static str,
    pub saved: bool,
}
/// `blowOf`.
pub fn blow_of(atk: &AtkWord, p: &Profile) -> Option<Blow> {
    let a = of(atk)?;
    let l = p.line(a);
    Some(Blow { pct: l.pct, base: l.base, el: l.el, name: l.name, saved: l.el.is_some() && !is_dagons(a) })
}
/// `strikeDamage`: `pct` of max health and `base` points beside it, whole, at least one.
pub fn strike_damage(pct: f64, max_health: f64, base: f64) -> f64 {
    1f64.js_max(round(pct * 1f64.js_max(max_health) + 0f64.js_max(base)))
}
/// `savedShare`: an elemental strike's share after the saving throw (0..100 percent).
pub fn saved_share(dmg: f64, save_pct: f64) -> f64 {
    ((dmg * 0f64.js_max(100f64.js_min(save_pct))) / 100.0).trunc()
}
/// The telegraph's clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Telegraph {
    pub t: f64,
    pub landing: bool,
    pub over: bool,
    pub key: &'static str,
    pub since: f64,
}
/// `telegraphAt`.
pub fn telegraph_at(atk: &AtkWord, phase: f64, now: f64) -> Option<Telegraph> {
    let a = of(atk)?;
    if !atk.at.is_finite() {
        return None;
    }
    let w = windup_of(a, phase);
    let span = a.active.js_max(1.0);
    let t = if w > 0.0 { 0f64.js_max(1f64.js_min((now - (atk.at - w)) / w)) } else { 1.0 };
    Some(Telegraph {
        t,
        landing: now >= atk.at && now < atk.at + span,
        over: now >= atk.at + span,
        key: a.key,
        since: now - atk.at,
    })
}
/// A host blow laid: when it lands and the disc's centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostAtk {
    pub at: f64,
    pub x: f64,
    pub z: f64,
}
/// `hostVerdict`.
pub fn host_verdict(atk: Option<&HostAtk>, k: f64, px: f64, pz: f64, now: f64) -> &'static str {
    let (Some(b), Some(atk)) = (host_blow(k), atk) else { return "miss" };
    if !atk.at.is_finite() {
        return "miss";
    }
    if !(now >= atk.at) {
        return "wait";
    }
    if now > atk.at + b.active.js_max(1.0) + STRIKE_LATE_MS {
        return "miss";
    }
    if px.is_finite() && pz.is_finite() && jsmath::hypot2(px - atk.x, pz - atk.z) <= b.r {
        "hit"
    } else {
        "miss"
    }
}
/// `hostTelegraphAt`.
pub fn host_telegraph_at(atk: Option<&HostAtk>, k: f64, now: f64) -> Option<Telegraph> {
    let b = host_blow(k)?;
    let atk = atk?;
    if !atk.at.is_finite() {
        return None;
    }
    let span = b.active.js_max(1.0);
    Some(Telegraph {
        t: 0f64.js_max(1f64.js_min((now - (atk.at - b.windup)) / b.windup)),
        landing: now >= atk.at && now < atk.at + span,
        over: now >= atk.at + span,
        since: now - atk.at,
        key: b.key,
    })
}
