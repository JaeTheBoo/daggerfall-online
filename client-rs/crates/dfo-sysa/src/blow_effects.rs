//! `src/systems/blowEffects.js`: what a foe's technique does to the player besides its damage - a push, a rattle,
//! a bleed over three seconds, an iron foe's knockdown (with a guard after it). The bleed's ticks are dealt by the
//! page today (CLIENT-DECIDES: the game server would own them with the blow).

use serde_json::Value;

/// `BLOW_EFFECT`.
pub const PUSH_LUNGE: f64 = 3.0;
pub const PUSH_CHARGE: f64 = 5.0;
pub const RATTLE: [&str; 3] = ["slam", "ring", "leap"];
pub const RATTLE_S: f64 = 0.6;
pub const RATTLE_WALK: f64 = 0.6;
pub const RATTLE_SHAKE: f64 = 0.5;
pub const BLEED: [&str; 1] = ["sweep"];
pub const BLEED_SHARE: f64 = 0.3;
pub const BLEED_TICKS: f64 = 3.0;
pub const BLEED_EVERY: f64 = 1.0;
pub const KNOCKDOWN: [&str; 3] = ["slam", "ring", "charge"];
pub const KNOCKDOWN_S: f64 = 0.9;
pub const KNOCKDOWN_GUARD: f64 = 5.0;
pub const KNOCKDOWN_DROP: f64 = 0.6;

/// A technique's effects.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlowEffect {
    pub push: f64,
    pub rattle: bool,
    pub bleed: bool,
    pub knockdown: bool,
}

/// `blowEffectOf(kind, iron)`.
pub fn blow_effect_of(kind: &str, iron: bool) -> BlowEffect {
    BlowEffect {
        push: match kind {
            "lunge" => PUSH_LUNGE,
            "charge" => PUSH_CHARGE,
            _ => 0.0,
        },
        rattle: RATTLE.contains(&kind),
        bleed: BLEED.contains(&kind),
        knockdown: iron && KNOCKDOWN.contains(&kind),
    }
}

/// The player's motor as the effects move it (`src/player/motor.js`).
pub trait BlowMotor {
    /// `blowKnockDown(s, drop)`: false when the motor refuses.
    fn knock_down(&mut self, s: f64, drop: f64) -> bool;
    fn push(&mut self, x: f64, z: f64);
    fn rattle(&mut self, s: f64, walk: f64);
    /// `isDown()`, None for a motor that cannot say.
    fn is_down(&self) -> Option<bool>;
}

/// A bleed on a body.
#[derive(Debug, Clone, PartialEq)]
pub struct Bleed {
    pub per: f64,
    pub left: f64,
    pub next: f64,
    pub health: f64,
    pub foe: Option<Value>,
}

/// One landed blow's effects, waiting for the frame.
#[derive(Debug, Clone, PartialEq)]
struct Queued {
    fx: BlowEffect,
    dmg: f64,
    dir: Option<[f64; 2]>,
    foe: Option<Value>,
}

/// The module's state: the queue and the knockdown's clock.
#[derive(Debug, Clone)]
pub struct BlowEffects {
    queue: Vec<Queued>,
    down_until: f64,
    guard_until: f64,
    /// Whether the motor that took the knockdown is the one asked `is_down` (the JS keeps the motor itself).
    downed: bool,
}

impl Default for BlowEffects {
    fn default() -> Self {
        Self { queue: Vec::new(), down_until: f64::NEG_INFINITY, guard_until: f64::NEG_INFINITY, downed: false }
    }
}

impl BlowEffects {
    /// `queueBlowEffect(fx, dmg, dir, foe)`.
    pub fn queue(&mut self, fx: Option<BlowEffect>, dmg: f64, dir: Option<[f64; 2]>, foe: Option<Value>) {
        if let Some(fx) = fx {
            self.queue.push(Queued { fx, dmg, dir, foe });
        }
    }
    /// `knockedDown(now)`: `is_down` is the downing motor's own word (None: it cannot say).
    pub fn knocked_down(&self, now: f64, is_down: Option<bool>) -> bool {
        now < self.down_until && (!self.downed || is_down.unwrap_or(true))
    }
    /// `drainBlowEffects({ motor, entity, shake, now })`: `health` is the body's (None: no entity).
    pub fn drain(
        &mut self,
        mut motor: Option<&mut dyn BlowMotor>,
        mut body: Option<(&mut Option<Bleed>, f64)>,
        mut shake: impl FnMut(f64),
        now: f64,
    ) {
        if let Some((_, health)) = &body {
            if !(*health > 0.0) {
                self.queue.clear();
                return;
            }
        }
        for q in std::mem::take(&mut self.queue) {
            let knock = q.fx.knockdown
                && now >= self.guard_until
                && motor.as_mut().is_none_or(|m| m.knock_down(KNOCKDOWN_S, KNOCKDOWN_DROP));
            if knock {
                self.down_until = now + KNOCKDOWN_S;
                self.guard_until = self.down_until + KNOCKDOWN_GUARD;
                self.downed = motor.is_some();
            } else if q.fx.push > 0.0 {
                if let Some(dir) = q.dir {
                    let l = crate::js::jsmath::hypot2(dir[0], dir[1]);
                    if l > 0.0 {
                        if let Some(m) = motor.as_mut() {
                            m.push((dir[0] / l) * q.fx.push, (dir[1] / l) * q.fx.push);
                        }
                    }
                }
            }
            if q.fx.rattle {
                if let Some(m) = motor.as_mut() {
                    m.rattle(RATTLE_S, RATTLE_WALK);
                }
                shake(RATTLE_SHAKE);
            }
            if let Some((bleed, health)) = body.as_mut() {
                if q.fx.bleed && q.dmg > 0.0 {
                    start_bleed(bleed, *health, q.dmg * BLEED_SHARE, q.foe.clone(), now);
                }
            }
        }
    }
    /// `resetBlowEffects()`.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// `startBleed(entity, total, foe, now)`: what is still to bleed joins the new total over three ticks.
pub fn start_bleed(bleed: &mut Option<Bleed>, health: f64, total: f64, foe: Option<Value>, now: f64) {
    if !(health > 0.0) {
        return;
    }
    let left = bleed.as_ref().map_or(0.0, |b| b.per * b.left);
    *bleed = Some(Bleed { per: (left + total) / BLEED_TICKS, left: BLEED_TICKS, next: now + BLEED_EVERY, health, foe });
}

/// `tickBleed(entity, hurt, now)`: the damage dealt. A heal (health above the bleed's mark) or death ends it.
/// `hurt(n)` deals `n` and answers the body's health after; `harm(foe)` marks the bleed's foe (src/systems/harmMark.js).
pub fn tick_bleed(
    bleed: &mut Option<Bleed>,
    mut health: f64,
    mut hurt: impl FnMut(f64) -> f64,
    mut harm: impl FnMut(&Value),
    now: f64,
) -> f64 {
    let Some(b) = bleed.as_mut() else { return 0.0 };
    if health > b.health || !(health > 0.0) {
        *bleed = None;
        return 0.0;
    }
    let mut dealt = 0.0;
    let mut ended = false;
    while !ended && now >= b.next && b.left > 0.0 {
        let rem = b.per * b.left;
        let n = crate::js::round(rem / b.left);
        if n > 0.0 {
            if let Some(f) = &b.foe {
                harm(f);
            }
            health = hurt(n);
            dealt += n;
        }
        b.left -= 1.0;
        b.next += BLEED_EVERY;
        b.per = if b.left > 0.0 { (rem - n) / b.left } else { 0.0 };
        b.health = health;
        if b.left <= 0.0 || !(health > 0.0) {
            ended = true;
        }
    }
    if ended {
        *bleed = None;
    }
    dealt
}
