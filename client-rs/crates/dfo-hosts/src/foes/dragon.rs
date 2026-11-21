//! The Dwarven Dragon on this screen, its display side (src/scenes/dragonHost.js, src/scenes/dragonViewHost.js and
//! src/scenes/dragonKeepHost.js): how far it is drawn and heard, its size, what its sprite shows at an instant, where an unfought
//! dragon flies, the colours of its blows, its voice, and where the camera and a rider's cosmetics sit on a ridden one.
//! Its fight, its blows' verdicts, the sighting's asks and the keep's calls are rules (dfo-events::dragon).

use super::Act;
use dfo_events::dragon::body::{climb_leg, dragon_leg_at, roost_leg, Leg, Place};
use dfo_events::dragon::brain::DRAGON_MODE_GROUND;
use dfo_events::dragon::law::{
    dragon_times, dragon_watches_about, is_dragon_omen, Omen, DRAGON_CLIMB_MS, DRAGON_REMAINS_MS,
};
use dfo_mobiles::unit::{state_anims, State, HURT_ANIM_SPEED, PRIMARY_ATTACK_ANIM_SPEED};
use dfo_mobiles::Basics;

/// Its drawn size over its sprite's own, how far it is drawn, heard and sighted (m).
pub const DRAGON_SCALE: f64 = 1.6;
pub const DRAGON_SIGHT_R: f64 = 4000.0;
pub const DRAGON_ROAR_R: f64 = 3000.0;
pub const DRAGON_NOTICE_R: f64 = 1500.0;
/// Its roar comes once in this span while it flies unslain (ms, the shared clock's).
pub const DRAGON_ROAR_MS: f64 = 40_000.0;
/// A landing seen later than this is not drawn, and a blow's shape lingers this long after it (ms).
pub const DRAGON_LATE_MS: f64 = 400.0;
pub const DRAGON_LINGER_MS: f64 = 300.0;
/// Its remains' wash once its glow is out.
pub const REMAINS_WASH: [f64; 3] = [0.42, 0.4, 0.38];
/// The dragon's mobile id (src/characters/dwarvenDragonId.js).
pub const DWARVEN_DRAGON_ID: u16 = 512;

/// A blow's telegraph colour by its element ("fire", "shock", anything else the plain one).
pub fn blow_colour(element: Option<&str>) -> [f64; 3] {
    match element {
        Some("fire") => [1.0, 0.45, 0.1],
        Some("shock") => [0.6, 0.7, 1.0],
        _ => [1.0, 0.62, 0.22],
    }
}

/// A sound cue: the clip, its pitch and loudness scales, and how far it is heard (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub clip: i64,
    pub pitch: f64,
    pub volume: f64,
    pub reach: f64,
}

/// The roar: a Dragonling's bark (mobile 34's barkSound) an octave down, loud, heard far.
pub const DRAGON_ROAR: Cue = Cue { clip: 217, pitch: 0.5, volume: 1.6, reach: DRAGON_ROAR_R };

/// Every other cue: the Iron Atronach's (the gate host's cue for the dragon's id) pitched down for its size.
pub fn dragon_cue(base: Cue) -> Cue {
    Cue { clip: base.clip, pitch: base.pitch * 0.7, volume: base.volume * 1.3, reach: base.reach * 2.5 }
}

/// What the dragon's state says of it at an instant, as far as its sprite needs.
#[derive(Clone, Copy, Debug, Default)]
pub struct DragonShown<'a> {
    /// When it fell (its death's word), if it has.
    pub fell_at: Option<f64>,
    /// Its plan's first leg (its fall once fallen).
    pub first_leg: Option<&'a Leg>,
    /// Its mode (0 air, 1 ground) and the instant it is fully down.
    pub md: f64,
    pub ma: f64,
}

/// A blow it is giving: the instant it lands and its wind-up (ms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    pub at: f64,
    pub wu: f64,
}

fn tab(state: State) -> &'static dfo_mobiles::unit::Anims {
    let b = Basics {
        has_idle: Some(true),
        has_spell_animation: Some(false),
        has_ranged_attack1: Some(true),
        has_ranged_attack2: Some(false),
        ..Basics::default()
    };
    state_anims(state, DWARVEN_DRAGON_ID, &b, false, false).expect("only transforms have no table")
}

/// dragonAct: what it is doing at `t` as its sprite's animation: falling, lying, winding up, striking, flinching,
/// walking or flying (at rest in the air it hovers on the ranged records).
pub fn dragon_act(s: Option<&DragonShown>, t: f64, blow: Option<Blow>, moving: bool, hurt_at: f64) -> Act {
    if let Some(fell) = s.and_then(|s| s.fell_at) {
        let leg = s.and_then(|s| s.first_leg);
        let ms = match leg {
            Some(Leg::Line { ms, .. }) => *ms,
            _ => 0.0,
        };
        let land = leg.map_or(fell, |l| l.at()) + ms;
        return if t < land {
            Act::once("fall", tab(State::Hurt), ((t - fell) / 1000.0 * HURT_ANIM_SPEED).floor())
        } else {
            Act::once("remains", tab(State::Idle), 0.0)
        };
    }
    if let Some(b) = blow {
        if t < b.at {
            let k = (t - (b.at - b.wu)) / b.wu.max(1.0);
            let mut a = Act::once("windup", tab(State::Attack), if k >= 0.5 { 1.0 } else { 0.0 });
            a.k = Some(k);
            return a;
        }
        if t - b.at < 600.0 {
            let f = 2.0 + ((t - b.at) / 1000.0 * PRIMARY_ATTACK_ANIM_SPEED).floor();
            return Act::once("strike", tab(State::Attack), f);
        }
    }
    if t - hurt_at < 350.0 {
        return Act::once("flinch", tab(State::Hurt), ((t - hurt_at) / 1000.0 * HURT_ANIM_SPEED).floor());
    }
    let aloft = s.is_none_or(|s| s.md != DRAGON_MODE_GROUND || t < s.ma);
    let anims = tab(if moving {
        State::Move
    } else if aloft {
        State::Ranged
    } else {
        State::Idle
    });
    let frame = (t / 1000.0 * anims[0].fps).floor();
    Act { act: if moving { "walk" } else { "fly" }, anims, frame, looped: true, k: None }
}

/// dragonSkyAt: where omen `o`'s dragon flies at `t` with no fight heard: its roost, then its climb away from its leaving.
pub fn dragon_sky_at(o: Omen, t: f64) -> Place {
    let roost = roost_leg(o);
    let leave_at = dragon_times(o).leave_at;
    if t < leave_at {
        return dragon_leg_at(&roost, t);
    }
    dragon_leg_at(&climb_leg(dragon_leg_at(&roost, leave_at), leave_at, DRAGON_CLIMB_MS), t)
}

/// The dragon a screen draws: its omen and its landing and leaving.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyWatch {
    pub w: f64,
    pub s: f64,
    pub land_at: f64,
    pub leave_at: f64,
}

/// skyWatchAt: this watch's dragon or the last's, from its landing while its remains may still lie, of an omen its cell
/// has told (`seed_of(w)`), or None.
pub fn sky_watch_at(t: f64, seed_of: impl Fn(f64) -> Option<f64>) -> Option<SkyWatch> {
    for w in dragon_watches_about(t) {
        let Some(s) = seed_of(w) else { continue };
        let o = Omen { w, s };
        if !is_dragon_omen(Some(o)) {
            continue;
        }
        let p = dragon_times(o);
        if t >= p.land_at && t < p.leave_at + DRAGON_REMAINS_MS {
            return Some(SkyWatch { w, s, land_at: p.land_at, leave_at: p.leave_at });
        }
    }
    None
}

// src/scenes/dragonViewHost.js: the camera and the rider's cosmetics on a ridden dragon.

/// The camera's pivot over the dragon's feet as a share of the drawn sprite's height, and the seat until it is up (m).
pub const DRAGON_VIEW_SEAT: f64 = 0.75;
pub const DRAGON_VIEW_SEAT_M: f64 = 4.0;
/// How far under the rider's seat a horse rider's ground would be (m): the auras hang from there.
pub const DRAGON_AURA_DROP_M: f64 = 1.7;
/// Where the art sits its rider, as a share of the sprite's height: walking (records 0..19) and hovering (20..24).
pub const DRAGON_RIDER_SEAT: f64 = 0.6;
pub const DRAGON_RIDER_SEAT_HOVER: f64 = 0.5;
const HOVER_RECORD: f64 = 20.0;
/// Below this speed (m/s) the ridden dragon hovers rather than walks.
pub const DRAGON_MOVING_MPS: f64 = 0.3;

/// dragonSeatOver: the camera's pivot over the feet by the drawn height `h`.
pub fn dragon_seat_over(h: f64) -> f64 {
    if h > 0.0 {
        h * DRAGON_VIEW_SEAT
    } else {
        DRAGON_VIEW_SEAT_M
    }
}

/// dragonRiderSeatShare: the seat share for a drawn record, given as the record or a batch's "record#frame" key.
pub fn dragon_rider_seat_share(record: &str) -> f64 {
    // parseInt: the leading digits (a sign allowed); no digits is NaN, which is not a hover record.
    let t = record.trim_start();
    let (sign, rest) = match t.as_bytes().first() {
        Some(b'-') => (-1.0, &t[1..]),
        Some(b'+') => (1.0, &t[1..]),
        _ => (1.0, t),
    };
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    match digits.parse::<f64>() {
        Ok(n) if sign * n >= HOVER_RECORD => DRAGON_RIDER_SEAT_HOVER,
        _ => DRAGON_RIDER_SEAT,
    }
}

/// dragonAuraLift: how far over the dragon's feet its rider's cosmetics stand (m).
pub fn dragon_aura_lift(h: f64, record: &str) -> f64 {
    (if h > 0.0 { h * dragon_rider_seat_share(record) } else { DRAGON_VIEW_SEAT_M }) - DRAGON_AURA_DROP_M
}

// src/scenes/dragonKeepHost.js: a tamed dragon where it waits.

/// Its press's reach off its body's box, and how far from the eye it is drawn (m).
pub const DRAGON_KEEP_REACH: f64 = 4.0;
pub const DRAGON_KEEP_DRAW_R: f64 = 2500.0;
/// A waiting tamed dragon is drawn at its ridden size, never the boss's DRAGON_SCALE.
pub const DRAGON_KEEP_SCALE: f64 = 1.0;
/// Within this of the player a call is not needed (m).
pub const DRAGON_HERE_M: f64 = 40.0;
