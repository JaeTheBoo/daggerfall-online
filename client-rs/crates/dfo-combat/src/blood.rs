//! Blood as data and timing: when a blow marks, how much and how far, when a wounded body drips, how a corpse's pool
//! spreads, how long marks stay wet, how the gibs fly. Ports the rule parts of `src/combat/blood/` (src/combat/blood/bloodSwitch.js,
//! src/combat/blood/bloodDecals.js, src/combat/blood/bloodBleed.js, src/combat/blood/bloodGibs.js, src/combat/blood/bloodArt.js's drying). The decal geometry, the atlas and the shading
//! are the drawing thread's. Held to the JS by `conformance/combat_blood.fixture.mjs`.
//!
//! Full paths of the JS this module ports: `src/combat/blood/bloodBleed.js`, `src/combat/blood/bloodDecals.js`,
//! `src/combat/blood/bloodGibs.js`, `src/combat/blood/bloodSwitch.js`.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_motor::camera::{pow, round};
use dfo_motor::jsmath;

// ---- src/combat/blood/bloodSwitch.js ----------------------------------------------------------------------------------------------

/// The player's gore setting (`GORE_TIERS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gore {
    /// Half the marks, 300 kept.
    Light,
    /// The default: 600 kept.
    Normal,
    /// 1500 kept.
    Heavy,
    /// 4000 kept.
    Abattoir,
}

impl Gore {
    /// The tier a stored setting names (`bloodGore`); anything else is the default, Normal.
    pub fn of(pref: Option<&str>) -> Gore {
        match pref {
            Some("light") => Gore::Light,
            Some("heavy") => Gore::Heavy,
            Some("abattoir") => Gore::Abattoir,
            _ => Gore::Normal,
        }
    }
    /// The share of marks a blow leaves (`bloodDensity`).
    pub fn density(self) -> f64 {
        if self == Gore::Light {
            0.5
        } else {
            1.0
        }
    }
    /// How many marks are kept (`bloodCapacity`), within BLOOD_CAPACITY_MIN..=BLOOD_CAPACITY_MAX.
    pub fn capacity(self) -> f64 {
        match self {
            Gore::Light => 300.0,
            Gore::Normal => 600.0,
            Gore::Heavy => 1500.0,
            Gore::Abattoir => 4000.0,
        }
    }
}

/// The fewest marks any tier keeps.
pub const BLOOD_CAPACITY_MIN: f64 = 50.0;
/// The most marks any tier keeps.
pub const BLOOD_CAPACITY_MAX: f64 = 4000.0;

/// Whether blow marks show (`bloodMarksOn`): the setting is not off and the page's `blood` parameter is not `off`.
pub fn blood_marks_on(pref_off: bool, page_param: Option<&str>) -> bool {
    !pref_off && page_param != Some("off")
}

// ---- src/combat/blood/bloodDecals.js ----------------------------------------------------------------------------------------------

/// A blow of at least this percent of a body's health is overkill.
pub const OVERKILL_PERCENT: f64 = 175.0;
/// `RATE_LADDER`: `(up to percent, rate)`.
pub const RATE_LADDER: [(f64, f64); 3] = [(25.0, 30.0), (50.0, 50.0), (100.0, 70.0)];
/// The rate past the ladder and short of overkill.
pub const RATE_NEAR_LETHAL: f64 = 150.0;
/// The rate of an overkill.
pub const RATE_MAX: f64 = 200.0;
/// The rate of an overkill burst with the heavy weapon.
pub const OVERKILL_RATE_HEAVY: f64 = 450.0;
/// The rate of an overkill burst.
pub const OVERKILL_RATE: f64 = 350.0;
/// `OVERKILL_SPEED`: `(min, max)`.
pub const OVERKILL_SPEED: (f64, f64) = (5.0, 10.0);
/// `ORDINARY_SPEED`: `(min, max)`.
pub const ORDINARY_SPEED: (f64, f64) = (1.0, 5.0);
/// How much further an overkill throws.
pub const OVERKILL_REACH_SCALE: f64 = (OVERKILL_SPEED.0 + OVERKILL_SPEED.1) / (ORDINARY_SPEED.0 + ORDINARY_SPEED.1);
/// The Warhammer: its overkill is heavy.
pub const HEAVY_WEAPON_TEMPLATE: i64 = 126;

/// A blow's damage as a percent of a body's health (`damagePercent`); 0 for none.
pub fn damage_percent(damage: f64, max_health: f64) -> f64 {
    if !(max_health > 0.0) || !(damage > 0.0) {
        return 0.0;
    }
    (damage / max_health) * 100.0
}

/// The rate a percent reads on the ladder (`ladderRate`).
pub fn ladder_rate(percent: f64) -> f64 {
    if percent >= OVERKILL_PERCENT {
        return RATE_MAX;
    }
    for (up_to, rate) in RATE_LADDER {
        if percent <= up_to {
            return rate;
        }
    }
    RATE_NEAR_LETHAL
}

/// A rate after the gore density (`scaleRate`), at least 1.
pub fn scale_rate(rate: f64, density: f64) -> f64 {
    let d = if density.is_finite() { jsmath::max(0.0, density) } else { 1.0 };
    jsmath::max(1.0, round(rate * d))
}

/// A blow's rate (`bloodRate`).
pub fn blood_rate(damage: f64, max_health: f64, density: f64) -> f64 {
    scale_rate(ladder_rate(damage_percent(damage, max_health)), density)
}

/// The smallest mark.
pub const MARK_SIZE_MIN: f64 = 0.35;
/// The largest mark.
pub const MARK_SIZE_MAX: f64 = 1.2;

fn rate_share(rate: f64) -> f64 {
    let (lo, hi) = (ladder_rate(0.0), RATE_MAX);
    jsmath::max(0.0, jsmath::min(1.0, (rate - lo) / (hi - lo)))
}

/// A mark's size at a rate (`markSize`).
pub fn mark_size(rate: f64) -> f64 {
    MARK_SIZE_MIN + (MARK_SIZE_MAX - MARK_SIZE_MIN) * rate_share(rate)
}

/// The share of a rate that sprays as drops.
pub const SPRAY_SHARE: f64 = 0.12;
/// The most drops a spray throws.
pub const SPRAY_MAX: f64 = 24.0;

/// The drops a blow sprays (`sprayCount`).
pub fn spray_count(rate: f64) -> f64 {
    if !(rate > 0.0) {
        return 1.0;
    }
    jsmath::max(1.0, jsmath::min(SPRAY_MAX, round(rate * SPRAY_SHARE)))
}

/// The nearest a spray reaches.
pub const SPRAY_RADIUS_MIN: f64 = 0.35;
/// The furthest a spray reaches.
pub const SPRAY_RADIUS_MAX: f64 = 1.8;

/// How far a spray reaches at a rate (`sprayRadius`).
pub fn spray_radius(rate: f64) -> f64 {
    SPRAY_RADIUS_MIN + (SPRAY_RADIUS_MAX - SPRAY_RADIUS_MIN) * rate_share(rate)
}

/// The smallest spray drop's scale.
pub const SPRAY_SCALE_MIN: f64 = 0.3;
/// The largest.
pub const SPRAY_SCALE_MAX: f64 = 2.1;

/// A spray drop's scale for a draw `u` in 0..1 (`sprayScale`).
pub fn spray_scale(u: f64) -> f64 {
    let v = jsmath::max(0.0, jsmath::min(1.0, u));
    if v < 0.5 {
        SPRAY_SCALE_MIN + (1.0 - SPRAY_SCALE_MIN) * pow(2.0 * v, 1.5)
    } else {
        1.0 + (SPRAY_SCALE_MAX - 1.0) * pow(2.0 * v - 1.0, 3.0)
    }
}

/// A spatter drop's size against the first.
pub const SPATTER_SCALE: f64 = 0.45;
/// A drop's size varies by this share either way.
pub const SIZE_JITTER: f64 = 0.3;

/// Drop `i`'s size at a rate (`dropSize`), one draw of `rng`.
pub fn drop_size(i: f64, rate: f64, rng: &mut dyn FnMut() -> f64) -> f64 {
    let base = mark_size(rate) * if i > 0.0 { SPATTER_SCALE } else { 1.0 };
    jsmath::max(0.0, base * (1.0 + (rng() - 0.5) * 2.0 * SIZE_JITTER))
}

/// The most drops an overkill burst throws.
pub const BURST_DROPS_MAX: f64 = 48.0;

/// An overkill burst's rate (`burstRate`).
pub fn burst_rate(heavy: bool, density: f64) -> f64 {
    scale_rate(if heavy { OVERKILL_RATE_HEAVY } else { OVERKILL_RATE }, density)
}

/// An overkill burst's drops (`burstCount`).
pub fn burst_count(heavy: bool, density: f64) -> f64 {
    jsmath::max(1.0, jsmath::min(BURST_DROPS_MAX, round(burst_rate(heavy, density) * SPRAY_SHARE)))
}

/// How far an overkill burst reaches (`burstReach`).
pub fn burst_reach(heavy: bool, density: f64) -> f64 {
    spray_radius(burst_rate(heavy, density)) * OVERKILL_REACH_SCALE
}

/// A surface whose normal points down further than this is a ceiling.
pub const CEILING_DOT: f64 = 0.7;

fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let l = jsmath::hypot3(v[0], v[1], v[2]);
    if l > 1e-6 {
        Some([v[0] / l, v[1] / l, v[2] / l])
    } else {
        None
    }
}

/// Whether a hit surface is a ceiling (`isCeilingNormal`).
pub fn is_ceiling_normal(normal: [f64; 3]) -> bool {
    unit(normal).is_some_and(|n| -n[1] > CEILING_DOT)
}

/// Every this many drops, one is thrown up.
pub const CEILING_EVERY: i64 = 4;

/// Whether drop `i` is thrown at the ceiling (`looksUp`).
pub fn looks_up(i: i64) -> bool {
    i > 0 && (i + 1) % CEILING_EVERY == 0
}

/// How a swing pushes the spray (`SWING_PUSH`): `[right, up, forward]` for each strike.
pub fn swing_push(state: &str) -> Option<[f64; 3]> {
    Some(match state {
        "StrikeDown" => [0.0, 3.0, 0.0],
        "StrikeDownLeft" => [-7.5, -7.5, 0.0],
        "StrikeLeft" => [-7.5, 0.0, 0.0],
        "StrikeRight" => [7.5, 0.0, 0.0],
        "StrikeDownRight" => [7.5, -7.5, 0.0],
        "StrikeUp" => [0.0, 0.0, -5.0],
        _ => return None,
    })
}

/// How much of the swing's push the spray leans with.
pub const SWING_LEAN: f64 = 0.08;

/// The ground-plane throw `[x, z]` a swing gives a blow's spray (`swingThrow`), facing `forward`.
pub fn swing_throw(state: Option<&str>, forward: Option<[f64; 3]>) -> [f64; 2] {
    let Some(p) = state.and_then(swing_push) else { return [0.0, 0.0] };
    let fw = forward.unwrap_or([0.0; 3]);
    let Some(f) = unit([fw[0], 0.0, fw[2]]) else { return [0.0, 0.0] };
    let (rx, rz) = (f[2], -f[0]);
    [(rx * p[0] + f[0] * p[2]) * SWING_LEAN, (rz * p[0] + f[2] * p[2]) * SWING_LEAN]
}

/// The blood index that leaves no marks (a skeleton's dust).
pub const BLOODLESS_INDEX: i64 = 2;

/// Whether a body of this blood index marks (`marksBlood`).
pub fn marks_blood(blood_index: Option<i64>) -> bool {
    blood_index.unwrap_or(0) != BLOODLESS_INDEX
}

/// Whether a blow is overkill (`isOverkill`).
pub fn is_overkill(damage: f64, max_health: f64) -> bool {
    damage_percent(damage, max_health) >= OVERKILL_PERCENT
}

/// What a blow tells the marks (`bloodHit`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BloodHit {
    /// The damage (0 when not a number).
    pub damage: f64,
    /// The body's health, 0 when unknown or the relay holds it.
    pub max_health: f64,
    /// The player struck it.
    pub from_player: bool,
    /// Struck with the heavy weapon.
    pub heavy: bool,
    /// The swing's throw (see [`swing_throw`]).
    pub throw: [f64; 2],
}

/// A blow as the marks read it (`bloodHit`): `max_health` the body's, `relay_health` whether the relay holds it,
/// `weapon_template` the striking weapon's template.
#[allow(clippy::too_many_arguments)]
pub fn blood_hit(
    damage: f64,
    max_health: Option<f64>,
    relay_health: bool,
    from_player: bool,
    weapon_template: Option<i64>,
    swing: Option<&str>,
    forward: Option<[f64; 3]>,
) -> BloodHit {
    BloodHit {
        damage: if damage.is_finite() { damage } else { 0.0 },
        max_health: match max_health {
            Some(m) if m.is_finite() && !relay_health => m,
            _ => 0.0,
        },
        from_player,
        heavy: weapon_template.unwrap_or(-1) == HEAVY_WEAPON_TEMPLATE,
        throw: swing_throw(swing, forward),
    }
}

/// The longest a streak stretches.
pub const STREAK_MAX: f64 = 2.5;

/// A drop's stretch for the share of its reach it flew (`streakFor`).
pub fn streak_for(flown: f64, reach: f64) -> f64 {
    if !(flown > 0.0) || !(reach > 0.0) {
        return 1.0;
    }
    1.0 + jsmath::min(1.0, flown / reach) * (STREAK_MAX - 1.0)
}

/// A drop's stretch where it meets a wall (`impactStretch`).
pub fn impact_stretch(across: f64, down: f64) -> f64 {
    let (h, v) = (across.abs(), down.abs());
    if !(h > 0.0) || !h.is_finite() {
        return 1.0;
    }
    if !(v > 0.0) {
        return STREAK_MAX;
    }
    jsmath::min(STREAK_MAX, jsmath::hypot2(h, v) / v)
}

// ---- src/combat/blood/bloodGibs.js ------------------------------------------------------------------------------------------------

/// Gibs an overkill throws.
pub const GIB_COUNT: f64 = 10.0;
/// The most sideways speed of a gib.
pub const GIB_THROW_SIDE: f64 = 15.0;
/// `GIB_THROW_UP`: `(min, max)` upward speed.
pub const GIB_THROW_UP: (f64, f64) = (5.0, 15.0);
/// Unity's gravity.
pub const UNITY_GRAVITY: f64 = 9.81;
/// Gibs fall this many times as fast.
pub const GIB_GRAVITY_SCALE: f64 = 3.0;
/// A gib's gravity.
pub const GIB_GRAVITY: f64 = UNITY_GRAVITY * GIB_GRAVITY_SCALE;
/// A gib's drag a second.
pub const GIB_DRAG: f64 = 0.1;
/// Seconds a gib flies before it rests.
pub const GIB_LIFE: f64 = 4.0;
/// A gib's fixed step.
pub const GIB_FIXED_DT: f64 = 0.02;
/// The rate a gib's landing splashes at.
pub const GIB_SPLASH_RATE: f64 = 20.0;
/// `GIB_SPLASH_SPEED`: `(min, max)`.
pub const GIB_SPLASH_SPEED: (f64, f64) = (2.0, 4.0);
/// A gib's spray starts this far above it.
pub const GIB_SPRAY_LIFT: f64 = 0.1;
/// The rate a drip's landing splashes at.
pub const DRIP_SPLASH_RATE: f64 = 1.0;

/// One flying gib (or drip).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gib {
    /// Where it is.
    pub pos: [f64; 3],
    /// Its velocity.
    pub vel: [f64; 3],
    /// Seconds flown.
    pub age: f64,
    /// Time not yet stepped.
    pub acc: f64,
    /// At rest.
    pub still: bool,
}

/// The gibs an overkill throws from `pos` (`throwGibs`), three draws of `rng` each.
pub fn throw_gibs(pos: [f64; 3], rng: &mut dyn FnMut() -> f64, count: f64) -> Vec<Gib> {
    let mut out = Vec::new();
    if !(count > 0.0) {
        return out;
    }
    let n = jsmath::min((if count.is_finite() { count } else { GIB_COUNT }).floor(), GIB_COUNT * 10.0);
    let mut i = 0.0;
    while i < n {
        let vx = (rng() * 2.0 - 1.0) * GIB_THROW_SIDE;
        let vy = GIB_THROW_UP.0 + rng() * (GIB_THROW_UP.1 - GIB_THROW_UP.0);
        let vz = (rng() * 2.0 - 1.0) * GIB_THROW_SIDE;
        out.push(Gib { pos, vel: [vx, vy, vz], age: 0.0, acc: 0.0, still: false });
        i += 1.0;
    }
    out
}

/// A gib's move this frame (`gibStep`): from, unit direction, distance and destination.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GibMove {
    /// Where it starts.
    pub from: [f64; 3],
    /// The unit direction.
    pub dir: [f64; 3],
    /// How far.
    pub dist: f64,
    /// Where it ends unless it hits something.
    pub to: [f64; 3],
}

/// Step a gib by `dt` (`gibStep`): its velocity in fixed steps; the caller casts the move and then flies or lands it.
pub fn gib_step(g: &mut Gib, dt: f64) -> Option<GibMove> {
    if g.still || !(dt > 0.0) {
        return None;
    }
    g.age += dt;
    if g.age >= GIB_LIFE {
        g.still = true;
        return None;
    }
    let (mut dx, mut dy, mut dz) = (0.0, 0.0, 0.0);
    g.acc += dt;
    while g.acc >= GIB_FIXED_DT - 1e-9 {
        g.acc -= GIB_FIXED_DT;
        let damp = jsmath::max(0.0, 1.0 - GIB_DRAG * GIB_FIXED_DT);
        g.vel[0] *= damp;
        g.vel[1] *= damp;
        g.vel[2] *= damp;
        g.vel[1] -= GIB_GRAVITY * GIB_FIXED_DT;
        dx += g.vel[0] * GIB_FIXED_DT;
        dy += g.vel[1] * GIB_FIXED_DT;
        dz += g.vel[2] * GIB_FIXED_DT;
    }
    let dist = jsmath::hypot3(dx, dy, dz);
    if !(dist > 0.0) {
        return None;
    }
    Some(GibMove {
        from: g.pos,
        dir: [dx / dist, dy / dist, dz / dist],
        dist,
        to: [g.pos[0] + dx, g.pos[1] + dy, g.pos[2] + dz],
    })
}

/// Fly a gib to its step's end (`gibFly`).
pub fn gib_fly(g: &mut Gib, step: &GibMove) {
    g.pos = step.to;
}

/// Land a gib at `point` (or where it is) and rest it (`gibLand`).
pub fn gib_land(g: &mut Gib, point: Option<[f64; 3]>) {
    if let Some(p) = point {
        g.pos = p;
    }
    g.still = true;
}

/// Where a gib's landing spray starts (`gibSprayOrigin`).
pub fn gib_spray_origin(g: &Gib) -> [f64; 3] {
    [g.pos[0], g.pos[1] + GIB_SPRAY_LIFT, g.pos[2]]
}

/// A drip falling from `point` (`dripFrom`): a gib at rest speed.
pub fn drip_from(point: [f64; 3]) -> Gib {
    Gib { pos: point, vel: [0.0; 3], age: 0.0, acc: 0.0, still: false }
}

/// Move every gib by `delta` when the world recentres (`shiftGibs`); answers how many moved.
pub fn shift_gibs(gibs: &mut [Gib], delta: [f64; 3]) -> usize {
    for g in gibs.iter_mut() {
        g.pos[0] += delta[0];
        g.pos[1] += delta[1];
        g.pos[2] += delta[2];
    }
    gibs.len()
}

// ---- src/combat/blood/bloodBleed.js -----------------------------------------------------------------------------------------------

/// A body below this share of its health bleeds.
pub const BLEED_THRESHOLD: f64 = 0.5;
/// `BLEED_WAIT`: `(min, max)` seconds between drips.
pub const BLEED_WAIT: (f64, f64) = (2.0, 5.0);
/// The most drops a drip throws.
pub const BLEED_DROPS_MAX: f64 = 6.0;
/// How far a drip's drops fall from the feet.
pub const BLEED_RADIUS: f64 = 0.35;
/// A drip's rate.
pub const BLEED_RATE: f64 = GIB_SPLASH_RATE;
/// A wound bleeds at least this share.
pub const WOUND_SHARE: f64 = 0.5;
/// A wound drips this often (s).
pub const WOUND_WAIT: f64 = 1.0;
/// `POOL_SIZE`: `(start, end)` of a corpse's pool.
pub const POOL_SIZE: (f64, f64) = (0.45, 1.5);
/// Seconds a pool takes to spread.
pub const POOL_SPREAD: f64 = 12.0;
/// The steps it spreads in.
pub const POOL_STEPS: f64 = 8.0;
/// A bleeding body's footprint stride (m).
pub const STRIDE: f64 = 0.7;
/// Faster than this is a teleport, not a walk (m/s).
pub const TELEPORT_SPEED: f64 = 40.0;

/// How hard a body bleeds (`bleedShare`): 0 above the threshold, 1 at death's door.
pub fn bleed_share(health: f64, max_health: f64, threshold: f64) -> f64 {
    if !(max_health > 0.0) || !(health > 0.0) {
        return 0.0;
    }
    let pct = health / max_health;
    if pct >= threshold {
        return 0.0;
    }
    jsmath::max(0.0, jsmath::min(1.0, 1.0 - (pct - 0.01) / (threshold - 0.01)))
}

/// The drops a drip throws (`bleedDrops`).
pub fn bleed_drops(share: f64) -> f64 {
    if !(share > 0.0) {
        return 0.0;
    }
    jsmath::max(1.0, round(share * BLEED_DROPS_MAX))
}

/// A corpse's pool size `t` seconds after death (`poolSizeAt`).
pub fn pool_size_at(t: f64) -> f64 {
    let f = jsmath::max(0.0, jsmath::min(1.0, t / POOL_SPREAD));
    let step = (f * POOL_STEPS).floor() / POOL_STEPS;
    POOL_SIZE.0 + (POOL_SIZE.1 - POOL_SIZE.0) * step
}

/// A body as the bleed ledger reads it each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BleedBody {
    /// The body's own key (the JS keys a WeakMap by the body itself).
    pub id: u64,
    /// Its feet.
    pub feet: [f64; 3],
    /// Its blood index (`None` reads 0).
    pub blood_index: Option<i64>,
    /// `false` when its footsteps should not print (a puppet that eases); the JS's `strides !== false`.
    pub strides: bool,
    /// Dead.
    pub dead: bool,
    /// Its corpse is down (a pool spreads).
    pub corpse: bool,
    /// It carries a fresh wound.
    pub wound: bool,
    /// Its health.
    pub health: f64,
    /// Its full health.
    pub max_health: f64,
}

/// What the ledger tells the marks this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BleedEvent {
    /// A bloody footprint: the body, where, and the way it walked.
    Step { body: u64, pos: [f64; 3], forward: [f64; 3] },
    /// A corpse's pool begins.
    Pool { body: u64, pos: [f64; 3], blood_index: i64 },
    /// A wounded body drips `count` drops at bleed `share`.
    Drip { body: u64, pos: [f64; 3], blood_index: i64, count: f64, share: f64 },
}

/// One body's bleeding, as the ledger keeps it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BleedState {
    /// Seconds to the next drip.
    pub next: f64,
    /// Its pool has begun.
    pub pooled: bool,
    /// Bleeding now.
    pub bleeding: bool,
    /// Its feet last frame.
    pub last: Option<[f64; 3]>,
    /// Metres walked since the last print.
    pub walked: f64,
}

/// The bleed ledger (`createBleedLedger`): drips, pools and bloody steps over the bodies the frame shows.
#[derive(Clone, Debug, Default)]
pub struct BleedLedger {
    state: std::collections::HashMap<u64, BleedState>,
}

impl BleedLedger {
    /// One frame (`tick`): `rng` draws each wait.
    pub fn tick(&mut self, dt: f64, bodies: &[BleedBody], rng: &mut dyn FnMut() -> f64) -> Vec<BleedEvent> {
        let mut out = Vec::new();
        if !(dt > 0.0) {
            return out;
        }
        let mut wait = || BLEED_WAIT.0 + rng() * (BLEED_WAIT.1 - BLEED_WAIT.0);
        for v in bodies {
            if !marks_blood(v.blood_index) || !v.feet.iter().all(|x| x.is_finite()) {
                continue;
            }
            let bi = v.blood_index.unwrap_or(0);
            let s = self.state.entry(v.id).or_insert_with(|| BleedState {
                next: wait(),
                pooled: v.dead,
                bleeding: false,
                last: None,
                walked: 0.0,
            });
            if let (Some(last), true) = (s.last, v.strides) {
                let (dx, dy, dz) = (v.feet[0] - last[0], v.feet[1] - last[1], v.feet[2] - last[2]);
                let run = jsmath::hypot2(dx, dz);
                if run > 0.0 && run <= TELEPORT_SPEED * dt {
                    let (fx, fz) = (dx / run, dz / run);
                    let mut a = STRIDE - s.walked;
                    while a <= run {
                        let f = a / run;
                        out.push(BleedEvent::Step {
                            body: v.id,
                            pos: [last[0] + dx * f, last[1] + dy * f, last[2] + dz * f],
                            forward: [fx, 0.0, fz],
                        });
                        a += STRIDE;
                    }
                    s.walked = (s.walked + run) % STRIDE;
                } else if run > 0.0 {
                    s.walked = 0.0;
                }
            }
            s.last = Some(v.feet);
            if v.dead {
                if !s.pooled && v.corpse {
                    s.pooled = true;
                    out.push(BleedEvent::Pool { body: v.id, pos: v.feet, blood_index: bi });
                }
                s.bleeding = false;
                continue;
            }
            s.pooled = false;
            let share = jsmath::max(
                bleed_share(v.health, v.max_health, BLEED_THRESHOLD),
                if v.wound { WOUND_SHARE } else { 0.0 },
            );
            if !(share > 0.0) {
                if s.bleeding {
                    s.bleeding = false;
                    s.next = wait();
                }
                continue;
            }
            s.bleeding = true;
            if v.wound && s.next > WOUND_WAIT {
                s.next = WOUND_WAIT;
            }
            s.next -= dt;
            if s.next > 0.0 {
                continue;
            }
            s.next = if v.wound { WOUND_WAIT } else { wait() };
            out.push(BleedEvent::Drip { body: v.id, pos: v.feet, blood_index: bi, count: bleed_drops(share), share });
        }
        out
    }

    /// Forget every body (`clear`).
    pub fn clear(&mut self) {
        self.state.clear();
    }

    /// One body's state, if the ledger has seen it.
    pub fn state(&self, id: u64) -> Option<&BleedState> {
        self.state.get(&id)
    }
}

// ---- src/combat/blood/bloodArt.js: drying -----------------------------------------------------------------------------------------

/// Seconds a mark takes to dry.
pub const DRY_TIME: f64 = 180.0;
/// The stages it dries in.
pub const DRY_STAGES: f64 = 8.0;
/// Seconds between the marks' drying passes.
pub const DRY_TICK: f64 = 2.0;
/// The wetness curve's power.
pub const WET_POWER: f64 = 2.0;

/// A mark's drying stage at `age` seconds (`dryStage`).
pub fn dry_stage(age: f64) -> f64 {
    if !(age > 0.0) {
        return 0.0;
    }
    jsmath::min(DRY_STAGES, ((age / DRY_TIME) * DRY_STAGES).floor())
}

/// A mark's wetness at a stage (`wetAt`): 1 fresh, 0 dry.
pub fn wet_at(stage: f64) -> f64 {
    let t = jsmath::max(0.0, jsmath::min(1.0, (if stage.is_finite() { stage } else { 0.0 }) / DRY_STAGES));
    pow(1.0 - t, WET_POWER)
}
