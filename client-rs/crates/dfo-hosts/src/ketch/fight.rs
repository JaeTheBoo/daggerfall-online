//! The voyage's fight on the ship, its display side (src/scenes/ketch/ketchFight.js): the constructs' and the Tonal
//! Warden's looks, the Warden's dyed frames, the floors the telegraphs lie on, and what a construct's sprite shows at
//! an instant. The blows' verdicts, the damage a blow carries and the hits sent to the room are rules (dfo-events
//! ketch and gate); the bodies come in as the link's state holds them (`dfo_events::ketch::link`).

use crate::foes::Act;
use dfo_events::ketch::deck::{KT_BRIDGE, KT_GALLERY, KT_HOLD};
use dfo_events::ketch::link::kt_body_at;
use dfo_mobiles::unit::{state_anims, Anims, State, HURT_ANIM_SPEED, PRIMARY_ATTACK_ANIM_SPEED};
use dfo_mobiles::Basics;
use dfo_motor::jsmath::hypot2;
use serde_json::Value;

/// A construct's look: its mobile, its size, its wash, and whether it drops from the rigging as it rises.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub mobile: u16,
    pub scale: f64,
    pub tint: Option<[f64; 3]>,
    pub drop: bool,
}

/// KT_LOOKS by kind (src/net/ketch/ketchConstructs.js keys).
pub fn kt_look(kind: &str) -> Option<Look> {
    let l = |mobile, scale, tint, drop| Some(Look { mobile, scale, tint, drop });
    match kind {
        "sphere" => l(289, 0.85, None, true),
        "sentry" => l(289, 1.15, Some([0.74, 0.96, 0.86]), false),
        "spider" => l(6, 0.85, Some([1.0, 0.76, 0.42]), false),
        "warden" => l(270, 1.35, Some([1.0, 0.84, 0.52]), false),
        "captain" => l(290, 1.4, None, false),
        _ => None,
    }
}
/// KT_WARDEN_LOOK: the Iron Atronach at its presence, its frames dyed Dwarven.
pub const KT_WARDEN_LOOK: Look = Look { mobile: 36, scale: 2.6, tint: None, drop: false };

/// KT_WARDEN_DARKS: the Iron Atronach's near-black greys to the Dwarven ramp's darks.
pub const KT_WARDEN_DARKS: [(u8, u8); 4] = [(216, 158), (217, 159), (218, 159), (219, 95)];

/// ktWardenDye's second half: KT_WARDEN_DARKS over an indexed frame already dyed Dwarven (src/characters/dyes.js
/// changeDyeBitmap with the Dwarven table over the weapons-and-armour band is the dye pass's).
pub fn kt_warden_darks(data: &mut [u8]) {
    for p in data.iter_mut() {
        if let Some(&(_, to)) = KT_WARDEN_DARKS.iter().find(|(from, _)| from == p) {
            *p = to;
        }
    }
}

/// How long a body's fall plays, how far a sphere drops as it rises (m), how long a blow of mine flinches.
pub const KT_FALL_MS: f64 = 1100.0;
pub const KT_DROP_M: f64 = 5.0;
pub const KT_FLINCH_MS: f64 = 350.0;
/// A landing seen later than this is neither heard nor drawn.
pub const KT_LATE_MS: f64 = 400.0;
/// A body stands on a blow's storey within this of its floor's height.
pub const KT_STOREY_M: f64 = 2.5;
/// A blow's shape lingers this long after its span (ms), fading.
pub const KT_LINGER_MS: f64 = 300.0;

/// A floor the telegraphs lie on: its height (deck y), reach and court's centre (deck x, z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub y: f64,
    pub r: f64,
    pub court: [f64; 2],
}
/// KT_TELEGRAPH_FLOORS.
pub fn kt_telegraph_floor(name: &str) -> Option<Floor> {
    match name {
        "waist" => Some(Floor { y: 0.0, r: 36.0, court: [0.0, 32.0] }),
        "gallery" => Some(Floor { y: KT_GALLERY.y, r: 46.0, court: [0.0, 90.0] }),
        "hold" => Some(Floor { y: KT_HOLD.y, r: 48.0, court: [0.0, 92.0] }),
        "bridge" => Some(Floor { y: KT_BRIDGE.y, r: KT_BRIDGE.r + 2.0, court: [KT_BRIDGE.x, KT_BRIDGE.z] }),
        _ => None,
    }
}
/// ktFloorOf: the floor a blow at deck height `y` and along-keel `z` lies on.
pub fn kt_floor_of(y: f64, z: f64) -> &'static str {
    if y < KT_GALLERY.y - 3.0 {
        "hold"
    } else if y < -3.0 {
        "gallery"
    } else if z > 150.0 {
        "bridge"
    } else {
        "waist"
    }
}
/// A blow's colour by its element (the Spire's); None the null element's.
pub fn kt_blow_color(element: Option<&str>) -> [f64; 3] {
    match element {
        Some("fire") => [1.0, 0.45, 0.1],
        Some("frost") => [0.62, 0.78, 0.82],
        Some("shock") => [0.6, 0.7, 1.0],
        Some("poison") => [0.55, 0.85, 0.3],
        _ => [1.0, 0.3, 0.2],
    }
}

/// A blow a construct is giving: the instant it lands and its wind-up (ms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    pub at: f64,
    pub wu: f64,
}

/// A construct's act: its sprite's act and how far over (negative: under) its floor it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyAct {
    pub act: Act,
    pub lift: f64,
}

fn tab(state: State, mobile: u16) -> &'static Anims {
    let has_idle = dfo_mobiles::basics::basics(mobile).and_then(|b| b.has_idle).unwrap_or(false);
    let b = Basics {
        has_idle: Some(has_idle),
        has_spell_animation: Some(false),
        has_ranged_attack1: Some(true),
        has_ranged_attack2: Some(false),
        ..Basics::default()
    };
    state_anims(state, mobile, &b, false, false).expect("a construct's mobile always has a table")
}
fn num(b: &Value, k: &str) -> f64 {
    b.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// ktBodyAct: what construct `b` (the link's body: `h`, `down`, `up`, `wake`, `hurtAt`, `mv`) is doing at `now` as its
/// mobile's animation: falling, rising, asleep, winding up, striking, flinching, walking, idle.
pub fn kt_body_act(b: &Value, now: f64, mobile: u16, blow: Option<Blow>, look: Option<Look>) -> BodyAct {
    let once = |act, s, frame, lift| BodyAct { act: Act::once(act, tab(s, mobile), frame), lift };
    let looped =
        |act, s, frame| BodyAct { act: Act { act, anims: tab(s, mobile), frame, looped: true, k: None }, lift: 0.0 };
    let h = num(b, "h");
    if h.is_nan() || h <= 0.0 {
        let down = num(b, "down");
        let since = now - if down.is_nan() || down == 0.0 { now } else { down };
        if since >= KT_FALL_MS {
            return once("gone", State::Hurt, 0.0, 0.0);
        }
        let lift = if since > KT_FALL_MS * 0.6 { -((since - KT_FALL_MS * 0.6) / 1000.0) * 2.0 } else { 0.0 };
        return once("fall", State::Hurt, ((since / KT_FALL_MS) * 4.0).floor(), lift);
    }
    let up = num(b, "up");
    if now < up {
        let k = ((up - now) / 1200.0).min(1.0);
        let lift = if look.is_some_and(|l| l.drop) { KT_DROP_M * k * k } else { -2.0 * k };
        return BodyAct {
            act: Act { act: "rise", anims: tab(State::Idle, mobile), frame: 0.0, looped: true, k: None },
            lift,
        };
    }
    let wake = b.get("wake").is_some_and(|w| w.as_bool().unwrap_or(w.as_f64().is_some_and(|x| x != 0.0)));
    if !wake {
        return once("asleep", State::Idle, 0.0, 0.0);
    }
    if let Some(bl) = blow {
        if now < bl.at {
            let t = (now - (bl.at - bl.wu)) / bl.wu.max(1.0);
            let mut a = Act::once("windup", tab(State::Attack, mobile), if t >= 0.5 { 1.0 } else { 0.0 });
            a.k = Some(t);
            return BodyAct { act: a, lift: 0.0 };
        }
        if now - bl.at < 600.0 {
            return once(
                "strike",
                State::Attack,
                2.0 + (((now - bl.at) / 1000.0) * PRIMARY_ATTACK_ANIM_SPEED).floor(),
                0.0,
            );
        }
    }
    let hurt_at = b.get("hurtAt").and_then(Value::as_f64).unwrap_or(f64::NEG_INFINITY);
    if now - hurt_at < KT_FLINCH_MS {
        return once("flinch", State::Hurt, (((now - hurt_at) / 1000.0) * HURT_ANIM_SPEED).floor(), 0.0);
    }
    if let Some(m) = b.get("mv").filter(|m| m.get("v").and_then(Value::as_f64).is_some_and(|v| v > 0.0)) {
        let p = kt_body_at(b, now);
        if hypot2(num(m, "tx") - p[0], num(m, "tz") - p[1]) > 0.05 {
            let t = tab(State::Move, mobile);
            return looped("walk", State::Move, ((now / 1000.0) * t[0].fps).floor());
        }
    }
    let t = tab(State::Idle, mobile);
    looped("idle", State::Idle, ((now / 1000.0) * t[0].fps).floor())
}
