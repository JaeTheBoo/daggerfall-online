//! Play as boss (src/systems/staffBossPilot.js): a staff member steers their event's mini boss from the Staff Panel. The
//! boss takes the staff member's feet and facing; a left click swings at the player nearest the facing, a right click
//! lets its cast run. The JS keeps one pilot per page as module state; here the host owns one `BossPilot`.

use crate::js::jsmath::{atan2, cos, hypot2, sin};

/// `PILOT_CLAIM_AGE`: the oldest claim the pilot's word on the event says (the wire's bound).
pub const PILOT_CLAIM_AGE: f64 = 7_200_000.0;
/// `PILOT_CONCEAL`: the pilot's pose concealment while steering.
pub const PILOT_CONCEAL: f64 = 7.0;
/// `PILOT_SWING_MS`: how long a click stays a swing waiting for its frame.
pub const PILOT_SWING_MS: f64 = 350.0;
/// `PILOT_CAST_MS`: how long a right click lets the boss's spell decision run.
pub const PILOT_CAST_MS: f64 = 1500.0;
/// `PILOT_TARGET_M` / `PILOT_TARGET_DEG`: the farthest player a swing is aimed at, and how far off the facing.
pub const PILOT_TARGET_M: f64 = 8.0;
pub const PILOT_TARGET_DEG: f64 = 60.0;
/// The least the boss walked in a frame to be drawn walking (metres).
const MOVING_M: f64 = 0.01;

#[derive(Clone, Debug, PartialEq)]
struct Steering {
    key: String,
    yaw: f64,
    swing_at: f64,
    cast_at: f64,
    had: bool,
    at: f64,
}

/// A boss's brain, the fields the pilot lays on it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PilotBrain {
    pub feet: [f64; 3],
    pub moving: bool,
    pub yaw: f64,
    /// The player a swing is aimed at: an index into the frame's `peers`.
    pub target: Option<usize>,
    /// A forced swing set and not yet taken (`_blowSwing`).
    pub blow_swing: bool,
    /// `_blowAt`, cleared when a swing is forced.
    pub blow_at: Option<f64>,
}

/// A foe as the pilot reads it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PilotFoe {
    pub puppet: bool,
    pub dead: bool,
    pub raid_key: Option<String>,
    /// `entity.staffBoss`.
    pub staff_boss: bool,
    pub ai: PilotBrain,
}

/// A player the pool sees.
#[derive(Clone, Debug, PartialEq)]
pub struct PilotPeer {
    pub health: f64,
    pub feet: Option<[f64; 3]>,
}

/// What a boss's machines hold this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PilotHolds {
    pub swing: bool,
    pub cast: bool,
}

/// The page's pilot: none until Play as boss.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BossPilot {
    p: Option<Steering>,
}

fn id_ok(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

impl BossPilot {
    /// `pilotStart(id, now)`: Play as boss for the event `id`, whose raid is `s.<id>`. A bad id is refused.
    pub fn start(&mut self, id: &str, now: f64) -> bool {
        if !id_ok(id) {
            return false;
        }
        let yaw = self.p.as_ref().map_or(0.0, |p| p.yaw);
        self.p = Some(Steering {
            key: format!("s.{id}"),
            yaw,
            swing_at: f64::NEG_INFINITY,
            cast_at: f64::NEG_INFINITY,
            had: false,
            at: now,
        });
        true
    }
    /// `pilotStop()`: Leave boss (or the boss fell, or the event ended).
    pub fn stop(&mut self) {
        self.p = None;
    }
    /// `pilotKey()`: the event raid's key the pilot steers the boss of.
    pub fn key(&self) -> Option<&str> {
        self.p.as_ref().map(|p| p.key.as_str())
    }
    /// `piloting()`.
    pub fn piloting(&self) -> bool {
        self.p.is_some()
    }
    /// When the steering began, ms.
    pub fn started_at(&self) -> Option<f64> {
        self.p.as_ref().map(|p| p.at)
    }
    /// `pilotYaw(yaw)`: the camera's facing, each frame.
    pub fn set_yaw(&mut self, yaw: f64) {
        if let Some(p) = self.p.as_mut().filter(|_| yaw.is_finite()) {
            p.yaw = yaw;
        }
    }
    /// `pilotPress(button, now)`: a mouse press while steering: 0 the swing, 2 the spell.
    pub fn press(&mut self, button: f64, now: f64) -> bool {
        let Some(p) = self.p.as_mut() else { return false };
        if button == 0.0 {
            p.swing_at = now;
        } else if button == 2.0 {
            p.cast_at = now;
        } else {
            return false;
        }
        true
    }
    /// `pilotFoe(f)`: is this foe the boss the pilot steers - its own, standing, of the pilot's event?
    pub fn is_pilot_foe(&self, f: &PilotFoe) -> bool {
        self.p
            .as_ref()
            .is_some_and(|p| !f.puppet && !f.dead && f.raid_key.as_deref() == Some(p.key.as_str()) && f.staff_boss)
    }
    /// `pilotSteer(f, feet, peers, now)`: the boss's frame - the pilot's feet and facing; a fresh click aims it.
    /// Answers what its machines hold this frame, or `None` when it is not the pilot's boss.
    pub fn steer(&mut self, f: &mut PilotFoe, feet: [f64; 3], peers: &[PilotPeer], now: f64) -> Option<PilotHolds> {
        if !self.is_pilot_foe(f) {
            return None;
        }
        let p = self.p.as_mut()?;
        p.had = true;
        let a = &mut f.ai;
        a.moving = hypot2(feet[0] - a.feet[0], feet[2] - a.feet[2]) > MOVING_M;
        a.feet = feet;
        a.yaw = p.yaw;
        if now - p.swing_at <= PILOT_SWING_MS {
            if let Some(t) = pilot_target(feet, p.yaw, peers) {
                a.target = Some(t);
            }
        }
        Some(PilotHolds { swing: self.holds(f, false, now), cast: self.holds(f, true, now) })
    }
    /// `pilotHolds(f, kind, now)`: whether the boss's own swing (`cast` false) or cast is held this frame - always,
    /// but for a fresh click, which a swing spends (its forced swing set on the brain).
    pub fn holds(&mut self, f: &mut PilotFoe, cast: bool, now: f64) -> bool {
        if !self.is_pilot_foe(f) {
            return false;
        }
        let Some(p) = self.p.as_mut() else { return false };
        if cast {
            return now - p.cast_at > PILOT_CAST_MS;
        }
        if f.ai.blow_swing {
            return false;
        }
        if now - p.swing_at > PILOT_SWING_MS {
            return true;
        }
        p.swing_at = f64::NEG_INFINITY;
        f.ai.blow_swing = true;
        f.ai.blow_at = None;
        false
    }
    /// `pilotLost(mine, now)`: `Some("fell")` when the boss stood for the pilot and stands no more (`mine` the
    /// pilot's event boss standing now, by whether it is dead). Before one stood, Play as boss waits armed.
    pub fn lost(&mut self, mine_dead: Option<bool>) -> Option<&'static str> {
        let p = self.p.as_mut()?;
        if mine_dead == Some(false) {
            p.had = true;
            return None;
        }
        p.had.then_some("fell")
    }
}

/// `pilotTarget(feet, yaw, peers)`: the index of the player nearest the facing within reach.
pub fn pilot_target(feet: [f64; 3], yaw: f64, peers: &[PilotPeer]) -> Option<usize> {
    let (mut best, mut best_d) = (None, f64::INFINITY);
    for (i, c) in peers.iter().enumerate() {
        let Some(cf) = c.feet.filter(|_| c.health > 0.0) else { continue };
        let (dx, dz) = (cf[0] - feet[0], cf[2] - feet[2]);
        let d = hypot2(dx, dz);
        if d > PILOT_TARGET_M || d >= best_d {
            continue;
        }
        let off = atan2(dx, dz) - yaw;
        let off = atan2(sin(off), cos(off));
        if off.abs() <= (PILOT_TARGET_DEG * std::f64::consts::PI) / 180.0 {
            best = Some(i);
            best_d = d;
        }
    }
    best
}
