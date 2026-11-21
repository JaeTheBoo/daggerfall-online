//! Where the Sigil Broker stands and how she acts (`src/scenes/sigilBrokerPool.js`, its pure part): her cage's spot
//! at the faithful's circle, her place in the scene, whether her cage or her post would close round a body, her turn
//! toward a player, her cage's door and the words a press on her says. Her sprite, meshes, collider and window are the
//! host's. The circle's and the gate's spots (`riteLocalOf`, `gateSpotLocal`) and her hours (`cageStands`,
//! `riteWindow`) are the gate's rules: the caller hands them in.

use dfo_motor::jsmath::{atan2, cos, hypot2, sin};
use dfo_motor::motor::{CAPSULE_HEIGHT, CAPSULE_RADIUS};

use dfo_items::js::max;

/// `BROKER_MOBILE`: the Daedra Seducer, whose sprite she wears.
pub const BROKER_MOBILE: i64 = 29;
/// `CAGE_R`: her cage's distance from the circle's heart (metres).
pub const CAGE_R: f64 = 11.5;
/// `CAGE_TURN`: its turn from the circle's bearing to the gate.
pub const CAGE_TURN: f64 = -std::f64::consts::PI / 3.0;
/// `BROKER_REACH`: a press reaches her as it reaches a static NPC.
pub const BROKER_REACH: f64 = 6.4;
/// `BROKER_NOTICE_M`: a player this near turns her head.
pub const BROKER_NOTICE_M: f64 = 12.0;
/// `BROKER_TURN_RATE`: radians a second.
pub const BROKER_TURN_RATE: f64 = 2.4;
/// `BROKER_FREED_SAY_M`: her door opening is said to a player this near.
pub const BROKER_FREED_SAY_M: f64 = 60.0;
/// `BROKER_SHUT_SEEN_MS`: one who saw it shut this long first.
pub const BROKER_SHUT_SEEN_MS: f64 = 3000.0;
/// `BROKER_GROUND_EVERY`: the ground under her is read again every this many frames.
pub const BROKER_GROUND_EVERY: u32 = 15;
/// `BROKER_BODY_R`, `BROKER_BODY_H`: her post in the collider.
pub const BROKER_BODY_R: f64 = 0.3;
pub const BROKER_BODY_H: f64 = 1.9;
/// `src/world/cageModel.js`: the cage's width, depth, height, cap, foot under the ground and walls' reach out.
pub const CAGE_W: f64 = 2.2;
pub const CAGE_D: f64 = 2.2;
pub const CAGE_H: f64 = 2.7;
pub const CAGE_CAP: f64 = 0.04;
pub const CAGE_FOOT: f64 = 0.5;
pub const CAGE_WALL_OUT: f64 = 0.05;
/// `BROKER_BOX_HX`, `BROKER_BOX_HZ`, `BROKER_BOX_H`: the eye's box, her cage's own.
pub const BROKER_BOX_HX: f64 = CAGE_W / 2.0 + CAGE_WALL_OUT + 0.05;
pub const BROKER_BOX_HZ: f64 = CAGE_D / 2.0 + CAGE_WALL_OUT + 0.05;
pub const BROKER_BOX_H: f64 = CAGE_H + CAGE_CAP + 0.06;

/// `BROKER_TEXT`: her plaque, her trade, who holds her, the Info and Steal presses, a press on her shut cage while
/// the rite holds and after it, her door opening, midnight taking her (English).
pub mod text {
    pub const NAME: &str = "Sigil Broker";
    pub const TRADE: &str = "Trades in Deadlands Embers";
    pub const CAGED: &str = "Caged by Dagon's Faithful";
    pub const INFO: &str = "You see the Sigil Broker.";
    pub const STEAL: &str = "The Broker's eyes never leave her embers.";
    pub const HELD: &str = "Kill all of Dagon's Faithful to free her.";
    pub const LOST: &str = "She stays caged tonight.";
    pub const FREED: &str = "The Sigil Broker is free.";
    pub const GONE: &str = "The Sigil Broker leaves for the night.";
}

/// A cage's spot in the gate pixel's frame, and the circle's bearing to its gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CageSpot {
    pub x: f64,
    pub z: f64,
    pub facing: f64,
}

/// `cageSpotLocal(day)`, from the day's circle (`riteLocalOf(day)`, [east, north]) and gate (`gateSpotLocal(day)`).
pub fn cage_spot(rite: [f64; 2], gate: [f64; 2]) -> CageSpot {
    let [e, n] = rite;
    let facing = atan2(gate[0] - e, gate[1] - n);
    let a = facing + CAGE_TURN;
    CageSpot { x: e + sin(a) * CAGE_R, z: n + cos(a) * CAGE_R, facing }
}

/// Where she stands for a breach: its day and pixel, her feet, and her rest (the bearing to the gate).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrokerPlace {
    pub day: f64,
    pub px: f64,
    pub py: f64,
    pub feet: [f64; 3],
    pub rest: f64,
}

/// `brokerPlace(site, nowMs, pixelTranslation, heightAt)`: her cage's spot carried into the scene by the pixel's
/// translation `t`, on the ground there - or none with no site, a day not a safe integer, outside her hours
/// (`stands`, the gate's `cageStands(day, nowMs)`), or no ground. The pixel is the world's (any of Tamriel's).
pub fn broker_place(
    site: Option<(f64, f64, f64)>,
    stands: bool,
    spot: CageSpot,
    t: [f64; 3],
    height_at: impl FnOnce(f64, f64) -> f64,
) -> Option<BrokerPlace> {
    let (day, px, py) = site?;
    if !(day.fract() == 0.0 && day.abs() <= 9_007_199_254_740_991.0) || !stands {
        return None;
    }
    let (x, z) = (t[0] + spot.x, t[2] + spot.z);
    let h = height_at(x, z);
    h.is_finite().then_some(BrokerPlace { day, px, py, feet: [x, h, z], rest: spot.facing })
}

/// `cageTraps(at, rest, f)`: would her cage, at feet `at` turned to `rest`, rise round a body whose feet are at `f`?
pub fn cage_traps(at: Option<[f64; 3]>, rest: f64, f: Option<[f64; 3]>) -> bool {
    let (Some(at), Some(f)) = (at, f) else { return false };
    let (c, s) = (cos(rest), sin(rest));
    let (dx, dz) = (f[0] - at[0], f[2] - at[2]);
    let (lx, lz) = (c * dx - s * dz, s * dx + c * dz);
    let reach = CAGE_WALL_OUT + CAPSULE_RADIUS;
    lx.abs() < CAGE_W / 2.0 + reach
        && lz.abs() < CAGE_D / 2.0 + reach
        && f[1] < at[1] + CAGE_H
        && f[1] + CAPSULE_HEIGHT > at[1] - CAGE_FOOT
}

/// `postTraps(at, f)`: would her post, at feet `at`, rise round a body whose feet are at `f`?
pub fn post_traps(at: Option<[f64; 3]>, f: Option<[f64; 3]>) -> bool {
    let (Some(at), Some(f)) = (at, f) else { return false };
    let reach = BROKER_BODY_R + CAPSULE_RADIUS;
    (f[0] - at[0]).abs() < reach
        && (f[2] - at[2]).abs() < reach
        && f[1] < at[1] + BROKER_BODY_H
        && f[1] + CAPSULE_HEIGHT > at[1]
}

/// `brokerFacing(at, rest, feet)`: the yaw she turns toward - feet within `BROKER_NOTICE_M`, else her rest.
pub fn broker_facing(at: [f64; 3], rest: f64, feet: Option<[f64; 3]>) -> f64 {
    let Some(feet) = feet else { return rest };
    let (dx, dz) = (feet[0] - at[0], feet[2] - at[2]);
    let d = hypot2(dx, dz);
    if d > 1e-6 && d <= BROKER_NOTICE_M {
        atan2(dx, dz)
    } else {
        rest
    }
}

/// `turnToward(yaw, want, dt, rate)`: one step of a turn, the short way round, at most `rate * dt`.
pub fn turn_toward(yaw: f64, want: f64, dt: f64, rate: f64) -> f64 {
    let tau = std::f64::consts::PI * 2.0;
    let mut d = (want - yaw) % tau;
    if d > std::f64::consts::PI {
        d -= tau;
    }
    if d < -std::f64::consts::PI {
        d += tau;
    }
    let step = rate * max(0.0, dt);
    if d.abs() <= step {
        return want;
    }
    let sign = if d > 0.0 {
        1.0
    } else if d < 0.0 {
        -1.0
    } else {
        d
    };
    yaw + sign * step
}

/// Her cage's door (`tendCage`'s state, made explicit): the day it is kept for, open or shut, when it began to swing
/// (-Infinity: open when first seen), when she was first seen shut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CageDoor {
    pub day: Option<f64>,
    pub open: bool,
    pub opened_at: f64,
    pub shut_since: Option<f64>,
}

impl Default for CageDoor {
    fn default() -> Self {
        CageDoor { day: None, open: false, opened_at: f64::NEG_INFINITY, shut_since: None }
    }
}

impl CageDoor {
    /// `tendCage(t)` for her `day` at time `t`: a new day's cage shut; open once `freed` (every one of the faithful
    /// fell), `freed_at` when the hub said it (NaN unknown). `near` is the player's distance from her feet on the
    /// ground (None for no player). Answers whether `BROKER_TEXT.freed` is said.
    pub fn tend(&mut self, day: f64, t: f64, freed: bool, freed_at: f64, near: Option<f64>) -> bool {
        if self.day != Some(day) {
            *self = CageDoor { day: Some(day), ..CageDoor::default() };
        }
        if self.open {
            return false;
        }
        if !freed {
            self.shut_since.get_or_insert(t);
            return false;
        }
        self.open = true;
        let saw = self.shut_since.is_some_and(|s| t - s >= BROKER_SHUT_SEEN_MS && !(freed_at < s));
        self.opened_at = if saw { t } else { f64::NEG_INFINITY };
        saw && near.is_some_and(|d| d <= BROKER_FREED_SAY_M)
    }

    /// `hoverName(key).subs[0]`: what she deals in, or who holds her.
    pub fn hover_sub(&self) -> &'static str {
        if self.open {
            text::TRADE
        } else {
            text::CAGED
        }
    }
}

/// What a press on her does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// A line said.
    Say(&'static str),
    /// Her window opens.
    Open,
}

/// `activate(key, mode)`: Info names her, Steal is watched, anything else opens her window once she is free; caged,
/// it says what frees her, or after the opening (`rite_until`, `riteWindow(day).to + RITE_GRACE_MS`) that she stays
/// caged tonight.
pub fn press(mode: &str, door_open: bool, now: f64, rite_until: f64) -> Press {
    match mode {
        "info" => Press::Say(text::INFO),
        "steal" => Press::Say(text::STEAL),
        _ if !door_open => Press::Say(if now < rite_until { text::HELD } else { text::LOST }),
        _ => Press::Open,
    }
}
