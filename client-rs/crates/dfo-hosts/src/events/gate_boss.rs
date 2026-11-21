//! The Warden and his Flame as they are seen and heard (the display side of `src/world/gate/gateBoss.js`): where a
//! body stands and what it is doing at a moment of the relay's clock, the sprite frame that shows it, the glow on it,
//! the hit flash, the halves' names and the voice's cues.
//!
//! The fight's laws (the attacks, the telegraph clock, the walk, the leap's flight) are dfo-events `gate`'s; the
//! stand-in entity a blow is computed against (`bossStandIn`) is a rule and stays with the rules' port.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

use super::gate_court::{
    court_to_dungeon, ember_color, FALL_GLOW_K, FALL_MS, FALL_SINK_M, GLOW_RANGE_LANDING, GLOW_UP_SHARE,
    LANDING_LIGHT_Y, THUD_AT_MS,
};
use crate::hit_flash::hit_flash_strength;
use dfo_events::gate::brain::{air_of, attack_by_id, half, is_dagons, leap_at, AtkWord, Attack, Move, Profile};
use dfo_events::gate::link::boss_at;
use dfo_events::gate::strike::{charge_head, telegraph_at};
use dfo_mobiles::unit::{
    mobile_orientation, Anims, HURT_ANIMS, IDLE_ANIMS, IDLE_ANIM_SPEED, MOVE_ANIMS, MOVE_ANIM_SPEED,
    PRIMARY_ATTACK_ANIMS, PRIMARY_ATTACK_ANIM_SPEED,
};
use dfo_render::PointLight;
use std::f64::consts::PI;

/// A body's look: the mobile whose sprite it wears and how many times its size it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub mobile: u16,
    pub scale: f64,
}
/// FLAME_LOOKS: his aspect's Atronach (the Fire, the Ice, the Iron under the storm, the Flesh under the venom).
pub fn flame_look_of(aspect: Option<&str>) -> Look {
    let mobile = match aspect {
        Some("rime") => 38,
        Some("storm") => 36,
        Some("venom") => 37,
        _ => 35,
    };
    Look { mobile, scale: super::gate_court::WARDEN_SCALE }
}
/// halfName: half `b`'s name under aspect `aspect` for a boss named `name` (the last word of it, else "Ruhn").
pub fn half_name(b: usize, aspect: Option<&str>, name: &str) -> String {
    let boss = name.split_whitespace().last().unwrap_or("Ruhn");
    if b != half::FLAME {
        return format!("{boss}'s Blade");
    }
    let word = match aspect {
        Some("rime") => "Rime",
        Some("storm") => "Storm",
        Some("venom") => "Venom",
        _ => "Flame",
    };
    format!("{boss}'s {word}")
}

/// The charge's run on the walk's frames (frames a second); a blow's flinch; the stunned reel's pace.
pub const RUN_ANIM_SPEED: f64 = 14.0;
pub const FLINCH_MS: f64 = 450.0;
pub const STUN_ANIM_SPEED: f64 = 3.0;
/// His fire is cast: the spell frame held through a fire's wind-up and the one it is loosed on.
pub const CAST_RAISE_FRAME: i64 = 1;
pub const CAST_LOOSE_FRAME: i64 = 3;
/// His heaviest blows leave him in their last frame until his recovery ends.
pub const SPENT_ON: [&str; 3] = ["slam", "leap", "nova"];
pub const SPENT_FRAME: i64 = 4;
/// The court's blow flashes him at this share of mine.
pub const GATE_FLASH_COURT: f64 = 0.4;
/// His wake: before the opening ends, and how long his flare lasts; under LOW_HEALTH his ember sputters.
pub const WAKE_LEAD_MS: f64 = 1200.0;
pub const WAKE_FLARE_MS: f64 = 1500.0;
pub const LOW_HEALTH: f64 = 0.1;
/// The leap's and the bound's arc tops (metres).
pub const LEAP_HEIGHT: f64 = 3.2;
pub const CROSS_HEIGHT: f64 = 22.0;
/// GLOW_RANGE's ember and wind-up reaches (the landing's is gate_court's).
pub const GLOW_RANGE_EMBER: f64 = 7.0;
pub const GLOW_RANGE_WINDUP: f64 = 12.0;
pub const STUN_COLOR: [f64; 3] = [0.62, 0.7, 1.0];
pub const WARD_COLOR: [f64; 3] = [1.0, 0.86, 0.5];
pub const SPUTTER_STEP_MS: f64 = 90.0;

/// gateHitFlash: the flash on a body this frame from when my blow and the court's last met it (ms).
pub fn gate_hit_flash(mine_at: f64, court_at: f64, now: f64) -> f64 {
    hit_flash_strength((now - mine_at) / 1000.0).max(GATE_FLASH_COURT * hit_flash_strength((now - court_at) / 1000.0))
}
/// sputter: the ember's share of light at a moment, a hash of the step, 0.2 to 1.
pub fn sputter(now: f64) -> f64 {
    let x = ((now / SPUTTER_STEP_MS).floor() * 12.9898).sin() * 43758.5453;
    0.2 + 0.8 * (x - x.floor())
}

/// ATTACK_COLORS (display-encoded).
pub fn attack_color_of(key: &str) -> Option<[f64; 3]> {
    Some(match key {
        "cleave" => [1.0, 0.3, 0.12],
        "slam" => [1.0, 0.52, 0.1],
        "charge" => [1.0, 0.16, 0.08],
        "hellfire" => [1.0, 0.64, 0.14],
        "nova" => [1.0, 0.8, 0.28],
        "wrath" => [0.9, 0.06, 0.03],
        "leap" => [1.0, 0.42, 0.1],
        "meteor" => [1.0, 0.56, 0.06],
        "spokes" => [1.0, 0.14, 0.32],
        "cross" => [1.0, 0.46, 0.12],
        "reckon" => [0.95, 0.08, 0.16],
        "chains" => [1.0, 0.34, 0.1],
        "brand" => [1.0, 0.24, 0.2],
        "torment" => [1.0, 0.8, 0.28],
        "wheel" => [1.0, 0.38, 0.16],
        "gaze" => [1.0, 0.97, 0.9],
        "unmake" => [0.78, 0.2, 0.62],
        "sunder" => [1.0, 0.22, 0.4],
        "rejoin" => [1.0, 0.62, 0.22],
        _ => return None,
    })
}
/// ASPECT_COLORS: an aspect's own colour for one of his elemental blows.
fn aspect_color(aspect: &str, key: &str) -> Option<[f64; 3]> {
    Some(match (aspect, key) {
        ("rime", "hellfire") => [0.5, 0.78, 1.0],
        ("rime", "nova") => [0.72, 0.9, 1.0],
        ("rime", "meteor") => [0.4, 0.68, 1.0],
        ("rime", "spokes") => [0.46, 0.56, 1.0],
        ("rime", "brand") => [0.42, 0.62, 1.0],
        ("storm", "hellfire") => [0.66, 0.52, 1.0],
        ("storm", "nova") => [0.84, 0.8, 1.0],
        ("storm", "meteor") => [0.96, 0.92, 0.5],
        ("storm", "spokes") => [0.74, 0.46, 1.0],
        ("storm", "brand") => [0.7, 0.4, 1.0],
        ("venom", "hellfire") => [0.5, 1.0, 0.26],
        ("venom", "nova") => [0.68, 1.0, 0.38],
        ("venom", "meteor") => [0.38, 0.92, 0.16],
        ("venom", "spokes") => [0.28, 1.0, 0.52],
        ("venom", "brand") => [0.4, 0.95, 0.2],
        _ => return None,
    })
}
/// attackColor: his aspect's colour for an elemental blow, else the attack's own.
pub fn attack_color(a: &Attack, p: &Profile) -> Option<[f64; 3]> {
    aspect_color(p.aspect.id, a.key).or_else(|| attack_color_of(a.key))
}
/// fxBurstOf(A)?.light: a landing whose burst carries its own light (it lights where it lands, not him).
fn burst_lights(a: &Attack) -> bool {
    matches!(a.key, "hellfire" | "meteor")
}

/// What the boss's look reads of the court's state (src/net/gate/gateLink.js GateState), or a half's view of it.
#[derive(Clone, Debug, Default)]
pub struct BossView {
    pub day: Option<f64>,
    /// When he fell (`fell.at`).
    pub fell: Option<f64>,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub mv: Option<Move>,
    pub atk: Option<AtkWord>,
    pub phase: f64,
    pub shield_until: f64,
    pub stun_until: Option<f64>,
    pub stun_at: Option<f64>,
    pub open_until: Option<f64>,
    pub hp: f64,
    pub max: f64,
}

/// What he is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Gone,
    Fall,
    Stunned,
    Windup,
    Strike,
    Spent,
    Run,
    Walk,
    Flinch,
    Idle,
}
/// bossAct's answer: the act, the table that shows it, the frame (a held index, or a count a loop wraps), the
/// attack's key while one is shown, its wind-up's share and his fall's sink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BossAct {
    pub act: Act,
    pub anims: &'static Anims,
    pub frame: i64,
    pub looping: bool,
    pub atk: Option<&'static str>,
    pub t: f64,
    pub sink: f64,
}
fn act(act: Act, anims: &'static Anims, frame: f64, looping: bool, atk: Option<&'static str>, t: f64) -> BossAct {
    BossAct { act, anims, frame: frame as i64, looping, atk, t, sink: 0.0 }
}

/// bossPlace: where he stands at `now` in the court's frame: down the charge's lane, through a leap's air, else
/// his walk from the last word.
pub fn boss_place(s: &BossView, now: f64) -> [f64; 2] {
    if let Some(atk) = &s.atk {
        if let Some(a) = attack_by_id(atk.a).filter(|a| a.key == "charge" && now >= atk.at) {
            if let Some(head) = charge_head(atk, now.min(atk.at + a.active)) {
                return head;
            }
        }
        if let Some(leap) = leap_at(atk, now) {
            return leap;
        }
    }
    boss_at(s.x, s.z, s.mv.as_ref(), now)
}
/// bossHop: how high over the floor a leap's or a bound's arc carries him at `now` (metres).
pub fn boss_hop(s: &BossView, now: f64) -> f64 {
    let Some((atk, a)) = s.atk.as_ref().and_then(|w| attack_by_id(w.a).map(|a| (w, a))) else { return 0.0 };
    if a.key != "leap" && a.key != "cross" {
        return 0.0;
    }
    let air = air_of(a);
    if now < atk.at - air || now >= atk.at {
        return 0.0;
    }
    let k = (now - (atk.at - air)) / air;
    4.0 * (if a.key == "cross" { CROSS_HEIGHT } else { LEAP_HEIGHT }) * k * (1.0 - k)
}

/// bossAct: what he is doing at `now`; `hurt_at` when a blow of mine last landed on him.
pub fn boss_act(s: &BossView, now: f64, hurt_at: f64) -> BossAct {
    if s.day.is_none() {
        return act(Act::Gone, &IDLE_ANIMS, 0.0, false, None, 0.0);
    }
    if let Some(fell) = s.fell {
        let since = now - fell;
        if since >= FALL_MS {
            return act(Act::Gone, &HURT_ANIMS, 0.0, false, None, 1.0);
        }
        let sink = if since > THUD_AT_MS {
            FALL_SINK_M * 1f64.min((since - THUD_AT_MS) / (FALL_MS - THUD_AT_MS))
        } else {
            0.0
        };
        let frame = 0f64.max(4f64.min((since / THUD_AT_MS * 5.0).floor()));
        return BossAct { sink, ..act(Act::Fall, &HURT_ANIMS, frame, false, None, since / FALL_MS) };
    }
    if now < s.stun_until.unwrap_or(0.0) && now >= s.stun_at.unwrap_or(0.0) {
        let frame = ((now - s.stun_at.unwrap_or(now)) / 1000.0 * STUN_ANIM_SPEED).floor();
        return act(Act::Stunned, &HURT_ANIMS, frame, true, None, 0.0);
    }
    if let Some((atk, a)) = s.atk.as_ref().and_then(|w| attack_by_id(w.a).map(|a| (w, a))) {
        let tel = telegraph_at(atk, s.phase, now);
        let air = air_of(a);
        let key = Some(a.key);
        if (a.key == "leap" || a.key == "cross") && now < atk.at && now >= atk.at - air {
            let frame = ((now - atk.at + air) / 1000.0 * RUN_ANIM_SPEED).floor();
            return act(Act::Run, &MOVE_ANIMS, frame, true, key, tel.as_ref().map_or(1.0, |t| t.t));
        }
        let cast = a.el.is_some();
        if let Some(tel) = tel.as_ref().filter(|_| now < atk.at) {
            let frame = if cast {
                CAST_RAISE_FRAME
            } else if tel.t < 0.5 {
                0
            } else {
                1
            };
            return act(Act::Windup, &PRIMARY_ATTACK_ANIMS, frame as f64, false, key, tel.t);
        }
        if a.key == "charge" && now < atk.at + a.active {
            let frame = ((now - atk.at) / 1000.0 * RUN_ANIM_SPEED).floor();
            return act(Act::Run, &MOVE_ANIMS, frame, true, key, 1.0);
        }
        let played = ((now - atk.at) / 1000.0 * PRIMARY_ATTACK_ANIM_SPEED).floor();
        if a.key != "charge" && played < 3.0 {
            let frame = if cast { CAST_LOOSE_FRAME as f64 } else { 2.0 + played };
            return act(Act::Strike, &PRIMARY_ATTACK_ANIMS, frame, false, key, 1.0);
        }
        if SPENT_ON.contains(&a.key) && now < atk.at + a.active + a.recover {
            let frame = if cast { CAST_LOOSE_FRAME } else { SPENT_FRAME };
            return act(Act::Spent, &PRIMARY_ATTACK_ANIMS, frame as f64, false, key, 1.0);
        }
    }
    let walking = s.mv.as_ref().filter(|m| m.v > 0.0).is_some_and(|m| {
        let at = boss_at(s.x, s.z, Some(m), now);
        (m.tx - at[0]).hypot(m.tz - at[1]) > 0.05
    });
    if now - hurt_at >= 0.0 && now - hurt_at < FLINCH_MS {
        return act(Act::Flinch, &HURT_ANIMS, ((now - hurt_at) / FLINCH_MS * 2.0).floor(), false, None, 0.0);
    }
    if walking {
        return act(Act::Walk, &MOVE_ANIMS, (now / 1000.0 * MOVE_ANIM_SPEED).floor(), true, None, 0.0);
    }
    act(Act::Idle, &IDLE_ANIMS, (now / 1000.0 * IDLE_ANIM_SPEED).floor(), true, None, 0.0)
}

/// The record and frame that show an act, and whether it is drawn mirrored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossFrame {
    pub record: u16,
    pub frame: i64,
    pub flip: bool,
}
/// bossFrame: the frame showing `a` to an eye at `cam` (the dungeon's frame) for a body facing `yaw` at `feet`;
/// `frame_count` a record's frames.
pub fn boss_frame(
    a: &BossAct,
    yaw: f64,
    feet: [f64; 3],
    cam: Option<[f64; 3]>,
    frame_count: impl Fn(u16) -> i64,
) -> BossFrame {
    let o = mobile_orientation(yaw, feet, cam.unwrap_or(feet));
    let anim = a.anims.get(o).unwrap_or(&a.anims[0]);
    let n = frame_count(anim.record).max(1);
    let frame = if a.looping { a.frame.rem_euclid(n) } else { a.frame.clamp(0, n - 1) };
    BossFrame { record: anim.record, frame, flip: anim.flip }
}

fn lit(at: [f64; 3], color: [f64; 3], k: f64, range: f64) -> PointLight {
    PointLight { pos: at.map(|v| v as f32), range: range as f32, color: color.map(|c| (c * k) as f32) }
}
/// bossGlow: the light at his chest in the court's channel - the attack's colour through its wind-up and flaring at
/// the landing, gold while the ward stands, dazed blue while stunned, his wake's flare, a sputter under LOW_HEALTH,
/// a low ember otherwise; None once he is gone. `p` the body's profile (his, or his Flame's).
pub fn boss_glow(s: &BossView, now: f64, p: &Profile) -> Option<PointLight> {
    s.day?;
    if s.fell.is_some_and(|f| now - f >= FALL_MS) {
        return None;
    }
    let ember = ember_color(Some(p.aspect.id));
    let [cx, cz] = boss_place(s, now);
    let at = court_to_dungeon(cx, p.boss_h * GLOW_UP_SHARE, cz);
    if let Some(f) = s.fell {
        return Some(lit(at, ember, FALL_GLOW_K * (1.0 - (now - f) / FALL_MS), GLOW_RANGE_LANDING));
    }
    if let Some((atk, a)) = s.atk.as_ref().and_then(|w| attack_by_id(w.a).map(|a| (w, a))) {
        let tel = telegraph_at(atk, s.phase, now);
        let color = attack_color(a, p).unwrap_or(ember);
        let floor = [at[0], court_to_dungeon(cx, LANDING_LIGHT_Y, cz)[1], at[2]];
        let away = burst_lights(a);
        if let Some(tel) = tel.as_ref().filter(|t| !t.over) {
            if tel.landing {
                return Some(if away {
                    lit(at, ember, 0.45, GLOW_RANGE_EMBER)
                } else {
                    lit(floor, color, 2.4, GLOW_RANGE_LANDING)
                });
            }
            return Some(lit(at, color, 0.35 + 1.25 * tel.t * tel.t, GLOW_RANGE_WINDUP));
        }
        let span = a.active.max(1.0);
        if let Some(tel) = tel.filter(|t| !away && t.since < span + 350.0) {
            return Some(lit(floor, color, 2.4 * (1.0 - (tel.since - span) / 350.0), GLOW_RANGE_LANDING));
        }
    }
    if now < s.shield_until {
        return Some(lit(at, WARD_COLOR, 0.9 + 0.3 * (now / 90.0).sin(), GLOW_RANGE_WINDUP));
    }
    if now < s.stun_until.unwrap_or(0.0) {
        return Some(lit(at, STUN_COLOR, 0.55 + 0.25 * (now / 160.0).sin(), GLOW_RANGE_WINDUP));
    }
    let open = s.open_until.unwrap_or(0.0);
    let wake = if open > 0.0 { now - (open - WAKE_LEAD_MS) } else { -1.0 };
    if (0.0..WAKE_FLARE_MS).contains(&wake) {
        return Some(lit(at, ember, 0.45 + 2.2 * (PI * wake / WAKE_FLARE_MS).sin(), GLOW_RANGE_LANDING));
    }
    if s.max > 0.0 && s.hp / s.max < LOW_HEALTH {
        return Some(lit(at, ember, 0.45 * sputter(now), GLOW_RANGE_EMBER));
    }
    Some(lit(at, ember, 0.45, GLOW_RANGE_EMBER))
}

// ── his voice ──
/// A DAGGER.SND record by index (`Clip`) or a sound id played through the id door (`Id`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Clip(u32),
    Id(u32),
}
/// Where a cue sounds: at him, at each of the attack's targets, or at a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueAt {
    Him,
    Targets,
    Point,
}
/// A cue: its sound, pitch, volume and reach (m), and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub sound: Sound,
    pub pitch: f64,
    pub volume: f64,
    pub reach: f64,
    pub at: CueAt,
}
/// The cue kinds an attack carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueKind {
    Windup,
    Release,
    Land,
}
/// The Daedra Lord's (mobile 31) bark, attack and move sounds (src/characters/enemy/enemyBasics.js).
const BARK: u32 = 208;
const ATTACK: u32 = 209;
const MOVE: u32 = 207;
pub const BURNING: u32 = 420;
pub const BODY_FALL: u32 = 15;
pub const THUNDER_ROLL: u32 = 350;
pub const FIRE_CAST_ID: u32 = 352;
pub const SWING_LOW: u32 = 105;
/// The release sounds this long before each landing.
pub const RELEASE_LEAD_MS: f64 = 350.0;
/// QUAKE_ON: the landings that shake the ground (the quake cue).
pub const QUAKE_ON: [&str; 10] =
    ["slam", "charge", "nova", "wrath", "leap", "meteor", "cross", "reckon", "sunder", "rejoin"];
/// BOSS_CUES.quake.
pub const CUE_QUAKE: Cue = Cue { sound: Sound::Clip(BODY_FALL), pitch: 0.3, volume: 1.8, reach: 70.0, at: CueAt::Him };

const fn c(sound: Sound, pitch: f64, volume: f64, reach: f64, at: CueAt) -> Cue {
    Cue { sound, pitch, volume, reach, at }
}
const fn voice(clip: u32, pitch: f64, volume: f64) -> Cue {
    c(Sound::Clip(clip), pitch, volume, 60.0, CueAt::Him)
}
const fn fire(volume: f64, reach: f64, at: CueAt) -> Cue {
    c(Sound::Id(FIRE_CAST_ID), 1.1, volume, reach, at)
}
use CueAt::{Him, Targets};
use Sound::{Clip, Id};
/// BOSS_CUES[kind][key].
pub fn cue_of(kind: CueKind, key: &str) -> Option<Cue> {
    Some(match kind {
        CueKind::Windup => match key {
            "cleave" => voice(BARK, 0.96, 1.3),
            "slam" => voice(BARK, 0.76, 1.3),
            "charge" => voice(MOVE, 0.7, 1.3),
            "hellfire" => c(Id(FIRE_CAST_ID), 0.8, 1.3, 60.0, Him),
            "nova" => c(Id(FIRE_CAST_ID), 0.63, 1.4, 60.0, Him),
            "wrath" => voice(BARK, 0.45, 1.8),
            "leap" => voice(BARK, 0.6, 1.5),
            "meteor" => c(Id(FIRE_CAST_ID), 0.5, 1.5, 70.0, Him),
            "spokes" => voice(BARK, 0.47, 1.6),
            "cross" => c(Clip(BARK), 0.46, 1.9, 160.0, Him),
            "reckon" => c(Clip(BARK), 0.38, 2.1, 160.0, Him),
            "chains" => voice(MOVE, 0.9, 1.4),
            "brand" => c(Id(FIRE_CAST_ID), 0.39, 1.4, 60.0, Him),
            "torment" => voice(ATTACK, 0.85, 1.4),
            "wheel" => voice(BARK, 0.37, 1.6),
            "gaze" => voice(BARK, 0.29, 1.8),
            "unmake" => c(Id(FIRE_CAST_ID), 0.305, 1.7, 80.0, Him),
            "sunder" => c(Clip(ATTACK), 0.62, 1.9, 160.0, Him),
            "rejoin" => c(Clip(ATTACK), 0.48, 2.0, 160.0, Him),
            _ => return None,
        },
        CueKind::Release => match key {
            "cleave" | "charge" => c(Clip(SWING_LOW), 0.45, 1.5, 40.0, Him),
            "slam" | "leap" => c(Clip(BODY_FALL), 0.5, 1.4, 50.0, Him),
            "cross" => c(Clip(BODY_FALL), 0.4, 1.7, 120.0, Him),
            "hellfire" => fire(1.1, 40.0, Targets),
            "nova" => fire(1.3, 50.0, Him),
            "meteor" => fire(1.3, 60.0, Targets),
            "spokes" => fire(1.3, 50.0, Him),
            "wrath" => fire(1.8, 120.0, Him),
            "reckon" => fire(1.8, 160.0, Him),
            "chains" => c(Clip(SWING_LOW), 0.7, 1.4, 40.0, Him),
            "brand" | "torment" => fire(1.1, 40.0, Targets),
            "wheel" => c(Clip(SWING_LOW), 0.55, 1.6, 45.0, Him),
            "gaze" => fire(1.4, 70.0, Him),
            "unmake" => fire(1.5, 60.0, Him),
            "sunder" => c(Clip(BODY_FALL), 0.45, 1.7, 120.0, Him),
            "rejoin" => c(Clip(BODY_FALL), 0.36, 1.8, 160.0, Him),
            _ => return None,
        },
        CueKind::Land => match key {
            "cleave" => voice(ATTACK, 0.8, 1.3),
            "slam" => voice(ATTACK, 0.6, 1.6),
            "charge" => voice(ATTACK, 0.72, 1.3),
            "hellfire" => c(Clip(BURNING), 0.9, 1.2, 40.0, Targets),
            "nova" => c(Clip(BURNING), 0.7, 1.8, 60.0, Him),
            "wrath" => c(Clip(BURNING), 0.5, 2.0, 120.0, Him),
            "leap" => voice(ATTACK, 0.55, 1.7),
            "meteor" => c(Clip(BURNING), 0.55, 2.0, 80.0, Targets),
            "spokes" => c(Clip(BURNING), 0.65, 1.8, 60.0, Him),
            "cross" => c(Clip(BODY_FALL), 0.24, 2.2, 160.0, Him),
            "reckon" => c(Clip(BURNING), 0.42, 2.2, 200.0, Him),
            "chains" => voice(ATTACK, 0.9, 1.3),
            "brand" => c(Clip(BURNING), 0.95, 1.4, 40.0, Targets),
            "torment" => c(Clip(BURNING), 0.8, 1.6, 40.0, Targets),
            "wheel" => voice(ATTACK, 0.66, 1.6),
            "gaze" => c(Clip(BURNING), 0.85, 1.6, 70.0, Him),
            "unmake" => c(Clip(BURNING), 0.6, 2.0, 80.0, Him),
            "sunder" => voice(ATTACK, 0.5, 2.0),
            "rejoin" => c(Clip(BODY_FALL), 0.22, 2.2, 160.0, Him),
            _ => return None,
        },
    })
}
/// bossCue: the cue of `kind` for an attack under a profile - an elemental blow under the rime, the storm or the
/// venom takes its element's cast (and at the landing its element's own sound), keeping the burning cue's weight.
pub fn boss_cue(kind: CueKind, a: &Attack, p: &Profile) -> Option<Cue> {
    let cue = cue_of(kind, a.key)?;
    let aspect_id = match p.aspect.id {
        "rime" => 353,
        "storm" => 351,
        "venom" => 350,
        _ => return Some(cue),
    };
    if is_dagons(a) || p.line(a).el.is_none() {
        return Some(cue);
    }
    if kind != CueKind::Land {
        return Some(Cue { sound: Id(aspect_id), ..cue });
    }
    let (sound, pitch) = match p.aspect.id {
        "rime" => (Id(353), 0.55),
        "storm" => (Clip(THUNDER_ROLL), 0.9),
        _ => (Id(350), 0.5),
    };
    Some(Cue { sound, pitch: pitch * (cue.pitch / 0.7), ..cue })
}
