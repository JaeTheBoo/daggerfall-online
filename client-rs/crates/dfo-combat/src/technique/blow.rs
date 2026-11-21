//! A technique's blow: which foes it reaches and what the formula's number is weighed by
//! (`src/combat/technique/techniqueBlow.js`).

use dfo_motor::jsmath;
use dfo_sheet::js;

/// A foe's capsule radius when its record states none.
pub const TECH_BODY_RADIUS: f64 = 0.45;
/// How far above or below the feet a technique's strike reaches.
pub const TECH_REACH_UP: f64 = 2.2;
/// The foe at your feet is in every arc.
pub const TECH_POINT_BLANK: f64 = 0.6;

/// A foe as the technique laws read it. `id` stands for the JS's object identity (a blow's target).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Foe {
    pub id: u64,
    pub dead: bool,
    /// `ai.feet`, None where it has none.
    pub feet: Option<[f64; 3]>,
    /// `ai.yaw`, None reads as 0.
    pub yaw: Option<f64>,
    /// `ai.height`, None reads as 1.8.
    pub height: Option<f64>,
    /// The record's own `radius`.
    pub radius: Option<f64>,
    /// A big body's `ai.radius`.
    pub ai_radius: Option<f64>,
    /// A player's body: a duel's, a siege's, the open zone's, an arena rival's (playerBody).
    pub player_body: bool,
    /// A companion.
    pub companion: bool,
    /// A foe at peace with the player (src/combat/playerWeapon.js friendlyProtected).
    pub protected: bool,
}

/// A body's radius (bodyRadius): its record's own, else its AI's, else a foe's capsule.
pub fn body_radius(foe: &Foe) -> f64 {
    match (foe.radius, foe.ai_radius) {
        (Some(r), _) if r.is_finite() => r,
        (_, Some(r)) if r.is_finite() => r,
        _ => TECH_BODY_RADIUS,
    }
}

/// The arc a blow strikes in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlowArc {
    All,
    View,
    /// A half-angle about the blow's yaw, in radians.
    Half(f64),
}

/// A dash's path on the level: every foe the body passed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lane {
    pub from: [f64; 2],
    /// A unit direction on the level.
    pub dir: [f64; 2],
    pub len: f64,
    pub half_w: f64,
}

/// The blow a technique's swing carries.
#[derive(Debug, Clone, PartialEq)]
pub struct Blow {
    pub id: String,
    pub mult: f64,
    pub wounded: f64,
    pub to_hit: f64,
    pub reach: f64,
    pub arc: BlowArc,
    pub single: bool,
    pub lane: Option<Lane>,
    /// The one foe (by id) a Shadowstep's blow is for.
    pub target: Option<u64>,
    pub feet: Option<[f64; 3]>,
    pub yaw: f64,
}

/// The host's own sight of a foe: the eye's distance to it, DFU's camera view, a clear line from the eye.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight {
    pub dist: f64,
    pub in_view: bool,
    pub los_clear: bool,
}

/// Does the blow reach this foe (blowReaches)? Nothing behind a wall is ever struck.
pub fn blow_reaches(blow: &Blow, foe: &Foe, sight: &Sight) -> bool {
    if !sight.los_clear {
        return false;
    }
    let f = foe.feet;
    let r = body_radius(foe);
    let level = |y: f64| blow.feet.is_none_or(|b| (y - b[1]).abs() <= TECH_REACH_UP);
    if let Some(l) = blow.lane {
        let Some(f) = f else { return false };
        if !level(f[1]) {
            return false;
        }
        let (rx, rz) = (f[0] - l.from[0], f[2] - l.from[1]);
        let along = rx * l.dir[0] + rz * l.dir[1];
        let across = (rx * l.dir[1] - rz * l.dir[0]).abs();
        return along >= -0.5 && along <= l.len + r && across <= l.half_w + r;
    }
    if blow.target.is_some_and(|t| t != foe.id) {
        return false;
    }
    let arc = if blow.target.is_some() { BlowArc::All } else { blow.arc };
    if arc == BlowArc::View {
        return sight.in_view && sight.dist <= blow.reach;
    }
    let (Some(f), Some(b)) = (f, blow.feet) else { return sight.dist <= blow.reach };
    let (dx, dz) = (f[0] - b[0], f[2] - b[2]);
    let d = jsmath::hypot2(dx, dz);
    if !((d - r <= blow.reach && level(f[1])) || sight.dist <= blow.reach) {
        return false;
    }
    if arc == BlowArc::All || d < TECH_POINT_BLANK {
        return true;
    }
    let half = match blow.arc {
        BlowArc::Half(h) => h,
        // the JS's Math.cos of a word is NaN: no foe off point blank passes
        _ => f64::NAN,
    };
    let cos = (dx * jsmath::sin(blow.yaw) + dz * jsmath::cos(blow.yaw)) / d;
    cos >= jsmath::cos(half)
}

/// The blow's weight on a foe (blowMult): its multiplier, and Headsman's Chop's share of what the foe has lost.
/// `health_share` is src/combat/healthShare.js's answer for the foe (None where its word said nothing: whole).
pub fn blow_mult(mult: f64, wounded: f64, health_share: Option<f64>) -> f64 {
    let mut m = if mult.is_finite() { mult } else { 1.0 };
    if wounded > 0.0 {
        m += wounded * js::max(0.0, js::min(1.0, 1.0 - health_share.unwrap_or(1.0)));
    }
    m
}

/// The formula's number weighed by the technique (scaleBlowDamage): a landed blow lands at least 1, a miss stays.
pub fn scale_blow_damage(damage: f64, mult: f64) -> f64 {
    if damage > 0.0 {
        js::max(1.0, js::round(damage * mult))
    } else {
        damage
    }
}
