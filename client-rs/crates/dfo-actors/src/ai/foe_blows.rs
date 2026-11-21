//! The telegraphed blows on the ground: src/ai/foeBlows.js (the shapes and the tell law are `super::tells`).
//!
//! The client winds up, draws and resolves the blows of the foes it hosts. CLIENT-DECIDES: `BlowVerdict::connects`
//! and `blow_scaled` settle whether a page-hosted foe's blow lands and how hard (src/ai/foeBlows.js:232, :277).
//! The game server keeps one board a room (`withBlowRoom`); the client keeps one, so rooms are not ported.

use super::tells::{self, TellFoe};
use crate::shared::{clamp, js_round, jsmath};

pub const BLOW_TIER_LEVEL: f64 = 10.0;
pub const BLOW_COOLDOWN_MIN: f64 = tells::COOLDOWN_ORDINARY.0;
pub const BLOW_COOLDOWN_MAX: f64 = tells::COOLDOWN_ORDINARY.1;
pub const BLOW_CHANCE: f64 = 1.0 / 10.0;
pub const BLOW_NEAR: f64 = 20.0;
pub const BLOW_FLASH: f64 = 0.3;
pub const BLOW_VERDICT_LIFE: f64 = 1.0;
pub const BLOW_STALE: f64 = 0.3;
pub const BLOW_SHATTER: f64 = 0.25;
pub const SAND_DRAW_RANGE: f64 = 100.0;
pub const BLOW_COLOR: [f64; 3] = [1.0, 0.42, 0.12];
pub const IRON_COLOR: [f64; 3] = [1.0, 0.12, 0.08];

/// `blowTier(entity)`: level 10 and up, an elite, a champion or a revenant telegraphs. `level` `None` reads 0.
pub fn blow_tier(level: Option<f64>, ent: &TellFoe) -> bool {
    level.unwrap_or(0.0) >= BLOW_TIER_LEVEL || tells::whole_set(Some(ent))
}

/// `throwsBlows(entity)`.
pub fn throws_blows(level: Option<f64>, mobile_type: i64, ent: &TellFoe) -> bool {
    blow_tier(level, ent) && !tells::blow_shapes_of(mobile_type, Some(ent)).is_empty()
}

/// A wound-up blow (`makeBlow`'s object and the fields the brain adds later).
#[derive(Clone, Debug, PartialEq)]
pub struct Blow {
    pub kind: String,
    pub origin: [f64; 3],
    pub yaw: f64,
    pub start: f64,
    pub land: f64,
    pub mult: f64,
    pub color: Option<[f64; 3]>,
    /// "poise" or "iron".
    pub guard: &'static str,
    /// A cut feint: when it was cut.
    pub cut: Option<f64>,
    pub chain_until: Option<f64>,
    pub dash_until: Option<f64>,
    pub ahead: Option<f64>,
    /// Wound up between two fighters on the arena's sand: drawn farther.
    pub sand: bool,
    /// The ground's rise per metre (across, along), from `fit_blow_to_ground`.
    pub slope: Option<[f64; 2]>,
}

/// `makeBlow(kind, origin, yaw, now, color, guard, windup)`; `None` for a kind that is no shape (the JS throws).
pub fn make_blow(
    kind: &str,
    origin: [f64; 3],
    yaw: f64,
    now: f64,
    color: Option<[f64; 3]>,
    guard: &str,
    windup: Option<f64>,
) -> Option<Blow> {
    let p = tells::blow(kind)?;
    let iron = guard == "iron";
    let w = match windup {
        Some(w) if w.is_finite() && w > 0.0 => w,
        _ => p.windup + if iron { tells::TELL_IRON_EXTRA } else { 0.0 },
    };
    Some(Blow {
        kind: kind.into(),
        origin,
        yaw,
        start: now,
        land: now + w,
        mult: p.mult,
        color,
        guard: if iron { "iron" } else { "poise" },
        cut: None,
        chain_until: None,
        dash_until: None,
        ahead: None,
        sand: false,
        slope: None,
    })
}

/// `fitBlowToGround(b, collider)`: `down(origin, maxDist)` is the collider's straight-down ray (its hit distance).
/// No ground under the foot leaves the blow flat.
pub fn fit_blow_to_ground(b: &mut Blow, down: &dyn Fn([f64; 3], f64) -> Option<f64>) {
    let fx = jsmath::sin(b.yaw);
    let fz = jsmath::cos(b.yaw);
    let (wx, wz) = (-fz, fx);
    let y0 = b.origin[1];
    let at = |x: f64, z: f64| -> Option<f64> {
        let d = down([x, y0 + 2.5, z], 5.0)?;
        d.is_finite().then_some(y0 + 2.5 - d)
    };
    let Some(h0) = at(b.origin[0], b.origin[2]) else { return };
    let far = match b.ahead {
        Some(a) if a > 2.0 => a,
        _ => 2.0,
    };
    let hf = at(b.origin[0] + fx * far, b.origin[2] + fz * far);
    let hw = at(b.origin[0] + wx * 2.0, b.origin[2] + wz * 2.0);
    b.origin[1] = h0;
    b.slope = Some([
        hw.map_or(0.0, |h| clamp((h - h0) / 2.0, -1.0, 1.0)),
        hf.map_or(0.0, |h| clamp((h - h0) / far, -1.0, 1.0)),
    ]);
}

/// A blow's phase on the ground (`blowPhase`): `t` its fill 0..1, `flash` the landing's, `cut` a feint's fade,
/// `shatter` a broken wind-up's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Phase {
    pub t: f64,
    pub flash: f64,
    pub cut: Option<f64>,
    pub shatter: Option<f64>,
}

/// `blowPhase(b, now)`: `None` once the blow is gone.
pub fn blow_phase(b: &Blow, now: f64) -> Option<Phase> {
    if let Some(cut) = b.cut {
        let after = now - cut;
        if after > tells::TELL_FEINT_FADE || after < 0.0 {
            return None;
        }
        return Some(Phase {
            t: clamp((cut - b.start) / (b.land - b.start), 0.0, 1.0),
            flash: 0.0,
            cut: Some(1.0 - after / tells::TELL_FEINT_FADE),
            shatter: None,
        });
    }
    if now < b.land {
        return Some(Phase { t: jsmath::max(0.0, (now - b.start) / (b.land - b.start)), ..Phase::default() });
    }
    let after = now - b.land;
    if after > BLOW_FLASH {
        return None;
    }
    Some(Phase { t: 1.0, flash: 1.0 - after / BLOW_FLASH, ..Phase::default() })
}

/// One mark `drawable` hands the ground.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub foe: u64,
    pub blow: Blow,
    pub phase: Phase,
    pub near_floor: f64,
}

/// The live blows by foe and the shattering marks (src/ai/foeBlows.js's `_live` and `_shards`), in the JS Map's order.
#[derive(Clone, Debug, Default)]
pub struct BlowBoard {
    live: Vec<(u64, Blow)>,
    shards: Vec<(u64, Blow, f64)>,
    /// When the brain last stepped each foe (`ai._tac.seen`).
    seen: Vec<(u64, f64)>,
}

impl BlowBoard {
    /// The live blow of `foe`.
    pub fn live(&self, foe: u64) -> Option<&Blow> {
        self.live.iter().find(|(id, _)| *id == foe).map(|(_, b)| b)
    }

    /// The live blow of `foe`, to change.
    pub fn live_mut(&mut self, foe: u64) -> Option<&mut Blow> {
        self.live.iter_mut().find(|(id, _)| *id == foe).map(|(_, b)| b)
    }

    /// How many blows are live.
    pub fn live_len(&self) -> usize {
        self.live.len()
    }

    /// Notes the brain stepped `foe` at `now`.
    pub fn note_seen(&mut self, foe: u64, now: f64) {
        match self.seen.iter_mut().find(|(id, _)| *id == foe) {
            Some(s) => s.1 = now,
            None => self.seen.push((foe, now)),
        }
    }

    fn gone(&self, foe: u64, now: f64) -> bool {
        self.seen.iter().find(|(id, _)| *id == foe).is_some_and(|(_, s)| now - s > BLOW_STALE)
    }

    /// `setLiveBlow(ai, b)`: a Map's set keeps a key's first place.
    pub fn set_live(&mut self, foe: u64, b: Option<Blow>) {
        let at = self.live.iter().position(|(id, _)| *id == foe);
        match (at, b) {
            (Some(i), Some(b)) => self.live[i].1 = b,
            (None, Some(b)) => self.live.push((foe, b)),
            (Some(i), None) => {
                self.live.remove(i);
            }
            (None, None) => {}
        }
    }

    /// `shatterBlow(ai, now)`.
    pub fn shatter(&mut self, foe: u64, now: f64) {
        if let Some(i) = self.live.iter().position(|(id, _)| *id == foe) {
            let (_, b) = self.live.remove(i);
            if b.cut.is_none() && now < b.land {
                self.shards.push((foe, b, now));
            }
        }
    }

    /// `windupNear(feet, now, except)`: is any foe winding up within BLOW_NEAR?
    pub fn windup_near(&self, feet: [f64; 3], now: f64, except: Option<u64>) -> bool {
        self.live.iter().any(|(id, b)| {
            if Some(*id) == except || b.cut.is_some() || self.gone(*id, now) {
                return false;
            }
            let later = |v: Option<f64>| v.is_some_and(|t| t > now);
            if now >= b.land && !later(b.chain_until) && !later(b.dash_until) {
                return false;
            }
            jsmath::hypot2(b.origin[0] - feet[0], b.origin[2] - feet[2]) <= BLOW_NEAR
        })
    }

    /// `drawableBlows(now, near, range)`: what the ground draws, dropping blows past their flash or whose foe is gone.
    pub fn drawable(&mut self, now: f64, near: Option<[f64; 3]>, range: f64) -> Vec<Drawn> {
        let mut out = Vec::new();
        let dist = |b: &Blow| near.map_or(f64::INFINITY, |p| jsmath::hypot2(b.origin[0] - p[0], b.origin[2] - p[2]));
        let reach = |b: &Blow| if b.sand { jsmath::max(range, SAND_DRAW_RANGE) } else { range };
        let floor = |d: f64| if d <= tells::TELL_NEAR_M { tells::TELL_NEAR_FLOOR } else { 0.0 };
        let mut keep = Vec::with_capacity(self.live.len());
        for (id, b) in std::mem::take(&mut self.live) {
            let phase = blow_phase(&b, now);
            let Some(phase) = phase.filter(|_| !(now < b.land && self.gone(id, now))) else { continue };
            let d = dist(&b);
            if near.is_none() || d <= reach(&b) {
                out.push(Drawn { foe: id, blow: b.clone(), phase, near_floor: floor(d) });
            }
            keep.push((id, b));
        }
        self.live = keep;
        // The JS walks the shards backwards, splicing the spent ones.
        let mut i = self.shards.len();
        while i > 0 {
            i -= 1;
            let after = now - self.shards[i].2;
            if !(after >= 0.0 && after <= BLOW_SHATTER) {
                self.shards.remove(i);
                continue;
            }
            let (id, b, at) = &self.shards[i];
            let d = dist(b);
            if near.is_some() && d > reach(b) {
                continue;
            }
            let t = clamp((at - b.start) / (b.land - b.start), 0.0, 1.0);
            let phase = Phase { t, flash: 0.0, cut: None, shatter: Some(1.0 - after / BLOW_SHATTER) };
            out.push(Drawn { foe: *id, blow: b.clone(), phase, near_floor: floor(d) });
        }
        out
    }

    /// `offsetBlows(offset)`: a floating-origin recentre moves every mark with the world.
    pub fn offset(&mut self, o: [f64; 3]) {
        for b in self.live.iter_mut().map(|(_, b)| b).chain(self.shards.iter_mut().map(|(_, b, _)| b)) {
            for (v, d) in b.origin.iter_mut().zip(o) {
                *v += d;
            }
        }
    }

    /// `resetBlows()`.
    pub fn reset(&mut self) {
        self.live.clear();
        self.shards.clear();
    }
}

/// A foe's landed verdict (`ai._blowVerdict`, `_blowAt`, `_blowFor`, `_blowMult`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlowVerdict {
    /// `Some(true)` the feet were in the shape, `Some(false)` dodged, `None` no telegraphed blow landed.
    pub verdict: Option<bool>,
    pub at: Option<f64>,
    /// The target key it landed on (`None`: the JS's undefined).
    pub target: Option<String>,
    pub mult: Option<f64>,
}

impl BlowVerdict {
    /// `blowConnects(ai, classic, now)`: the shape's verdict once, else `classic`. `target_now` is the brain's
    /// `targetKey(ai)` now (`None`: no brain registered one; the key is never null). Answers `(hit, dodged)`; a dodge is told to the
    /// listeners by the caller.
    pub fn connects(&mut self, classic: bool, now: Option<f64>, target_now: Option<&str>) -> (bool, bool) {
        let Some(v) = self.verdict.take() else { return (classic, false) };
        let fresh = match (now, self.at) {
            (Some(n), Some(a)) => n - a <= BLOW_VERDICT_LIFE,
            _ => true,
        };
        let turned = match (&self.target, target_now) {
            (Some(t), Some(k)) => t != k,
            _ => false,
        };
        if !fresh || turned {
            self.mult = None;
            return (classic, false);
        }
        if !v {
            self.mult = None;
            return (false, true);
        }
        (true, false)
    }
}

/// `blowScaled(ai, dmg)`: the landed blow's weight on DFU's damage, spent once.
pub fn blow_scaled(mult: &mut Option<f64>, dmg: f64) -> f64 {
    let Some(m) = mult.take() else { return dmg };
    if dmg > 0.0 {
        jsmath::max(1.0, js_round(dmg * m))
    } else {
        dmg
    }
}
