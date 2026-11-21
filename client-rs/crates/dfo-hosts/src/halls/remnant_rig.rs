//! src/scenes/superDungeon/sdRemnantRig.js: the Brass Remnant and its Echoes stood as seven parts (dfo-scene
//! `sd::remnant`), each turned about its own joint by the fight the page holds; the Volley's gears in flight and
//! forming in its hands; the Hour-Hand's beam on the floor; the back-dial and the heart at its fall.
//!
//! Pure: the fight state is the server's (dfo-events `super_dungeon::fight`), and every answer here is a pose or a
//! matrix (column-major, as dfo-render reads them). The blows' laws (wind-ups, shapes, the pillars' shade) are the
//! rule thread's and are called, never restated.

use dfo_events::super_dungeon::brain::{SD_ARENA, SD_REALM_ORIGIN};
use dfo_events::super_dungeon::fight::{sd_body_at, SdBody, SdFightState};
use dfo_events::super_dungeon::remnant::{
    atk_windup, behind_pillar, blow_shape, sd_blow, sd_blow_of, SdAtk, SdBlow, SD_BODY_GOLD, SD_BODY_REMNANT,
    SD_BREAK_MS, SD_ECHO, SD_REM,
};
use dfo_scene::sd::remnant as body;

use super::remnant_voice::{SD_ECHO_STRIDE_M, SD_RELEASE_MS, SD_SLIP_FRAC, SD_STRIDE_M};

use std::f64::consts::PI;

/// A column-major 4x4.
pub type M4 = [f64; 16];

/// The rig's eighteen states: the one that leads a pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigState {
    Dormant,
    Wake,
    Still,
    Walk,
    StompRaise,
    StompLand,
    HandRaise,
    HandSweep,
    VolleyGather,
    VolleyThrow,
    Pulse,
    ResetRaise,
    ResetSlam,
    End,
    Stunned,
    Rising,
    Slip,
    Fallen,
}

impl RigState {
    /// The JS name (`SD_REM_STATES`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Dormant => "dormant",
            Self::Wake => "wake",
            Self::Still => "still",
            Self::Walk => "walk",
            Self::StompRaise => "stompRaise",
            Self::StompLand => "stompLand",
            Self::HandRaise => "handRaise",
            Self::HandSweep => "handSweep",
            Self::VolleyGather => "volleyGather",
            Self::VolleyThrow => "volleyThrow",
            Self::Pulse => "pulse",
            Self::ResetRaise => "resetRaise",
            Self::ResetSlam => "resetSlam",
            Self::End => "end",
            Self::Stunned => "stunned",
            Self::Rising => "rising",
            Self::Slip => "slip",
            Self::Fallen => "fallen",
        }
    }
}

/// The parts turned, in the order the scene stands them (after the pelvis, which stands where the body does).
pub const SD_RIG_PARTS: [&str; 6] = ["legR", "legL", "torso", "head", "armR", "armL"];

/// The joints in the body's own frame: the hips, the waist, the neck, the shoulders.
pub const HIP: f64 = body::LEG_H;
pub const WAIST: f64 = body::LEG_H + body::HIP_H;
pub const NECK: f64 = body::LEG_H + body::HIP_H + body::CAGE_H + body::SHOULDER_H;
pub const SHOULDER: f64 = body::LEG_H + body::HIP_H + body::CAGE_H + body::SHOULDER_H / 2.0;

/// The wake's span, the slip's beat and its stagger, a landing's settling (ms).
pub const SD_WAKE_MS: f64 = 1600.0;
pub const SD_SLIP_EVERY_MS: f64 = 3200.0;
pub const SD_SLIP_MS: f64 = 450.0;
pub const SD_SETTLE_MS: f64 = 700.0;
/// The gears' flight (ms, at most, and at most this share of the wind-up), their arc (m), their spin (rad/s).
pub const SD_GEAR_FLIGHT_MS: f64 = 900.0;
pub const SD_GEAR_FLIGHT_SHARE: f64 = 0.45;
pub const SD_GEAR_ARC_M: f64 = 7.0;
pub const SD_GEAR_SPIN: f64 = 9.0;
/// The beam's light over the floor (m), how far past the hand's reach it falls, how fine its stop at a pillar is.
pub const SD_BEAM_FLOOR_Y: f64 = 0.04;
pub const SD_BEAM_DROP_M: f64 = 6.0;
const BEAM_STEPS: usize = 18;
/// The beam's light coming up and going out over the sweep's first and last moments (ms).
pub const SD_BEAM_FADE_MS: [f64; 2] = [120.0, 220.0];

/// The trunk's numbers: the torso's bob, lean (+ forward), twist (+ toward +x), the head's nod (+ down).
pub const BOB: usize = 0;
pub const LEAN: usize = 1;
pub const TWIST: usize = 2;
pub const NOD: usize = 3;

/// A pose: the legs' swings (+ forward), the trunk's numbers, each arm's [raise forward, raise outward].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rig {
    pub state: RigState,
    pub legs: [f64; 2],
    pub trunk: [f64; 4],
    pub arms: [[f64; 2]; 2],
}

impl Default for Rig {
    fn default() -> Self {
        Self { state: RigState::Still, legs: [0.0; 2], trunk: [0.0; 4], arms: [[0.0; 2]; 2] }
    }
}

fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
fn ease(x: f64) -> f64 {
    let k = clamp01(x);
    k * k * (3.0 - 2.0 * k)
}
/// 0 before a, rising to 1 by b (eased).
fn rise(t: f64, a: f64, b: f64) -> f64 {
    if b > a {
        ease((t - a) / (b - a))
    } else if t >= a {
        1.0
    } else {
        0.0
    }
}
/// 1 until a, falling to 0 by b (eased).
fn fall(t: f64, a: f64, b: f64) -> f64 {
    1.0 - rise(t, a, b)
}
fn live(s: &SdFightState) -> bool {
    s.fi > 0.0 && (s.lost == 0.0 || s.lost.is_nan())
}
/// A seeded [0, 1) of n.
fn seeded(n: f64) -> f64 {
    let x = (n * 12.9898 + 78.233).sin() * 43758.5453;
    x - x.floor()
}
fn both(o: &mut Rig, f: f64, out: f64) {
    o.arms[0][0] += f;
    o.arms[1][0] += f;
    o.arms[0][1] += out;
    o.arms[1][1] += out;
}

/// The body `who` is (-1 the Remnant, 0 gold, 1 silver) with its Echo's health, up and down, or None.
/// An Echo's health, up and down.
type EchoLife = (f64, f64, f64);
fn body_of(s: &SdFightState, who: i32) -> Option<(&SdBody, Option<EchoLife>)> {
    if who < 0 {
        return Some((&s.rem, None));
    }
    let e = s.ec.as_ref()?.get(who as usize)?;
    Some((&e.body, Some((e.h, e.up, e.dn))))
}
fn echo_count(s: &SdFightState) -> i32 {
    s.ec.as_ref().map_or(0, |e| e.len() as i32)
}
fn echo_up(s: &SdFightState, who: i32) -> bool {
    who < 0 || body_of(s, who).and_then(|(_, e)| e).is_some_and(|(h, _, _)| h > 0.0)
}
fn body_id(who: i32) -> f64 {
    if who < 0 {
        SD_BODY_REMNANT
    } else {
        SD_BODY_GOLD + who as f64
    }
}

fn dormant(o: &mut Rig) {
    o.state = RigState::Dormant;
    o.trunk[NOD] += 0.45;
    o.trunk[LEAN] += 0.12;
    both(o, 0.0, 0.05);
}
fn fallen(o: &mut Rig, k: f64) {
    o.state = RigState::Fallen;
    o.trunk[LEAN] += 0.95 * k;
    o.trunk[NOD] += 0.6 * k;
    o.legs[0] -= 0.25 * k;
    o.legs[1] += 0.2 * k;
    o.arms[0][0] += 0.7 * k;
    o.arms[1][0] += 0.5 * k;
    o.arms[0][1] += 0.6 * k;
    o.arms[1][1] += 0.75 * k;
}
fn waking(o: &mut Rig, t: f64, op: f64) {
    let k = rise(t, op, op + SD_WAKE_MS);
    let fling = (PI * k).sin();
    o.state = if t < op { RigState::Dormant } else { RigState::Wake };
    o.trunk[NOD] += 0.45 * (1.0 - k) - 0.25 * fling;
    o.trunk[LEAN] += 0.12 * (1.0 - k) - 0.1 * fling;
    both(o, 0.4 * fling, 0.05 + 0.9 * fling);
}
fn rising(o: &mut Rig, k: f64) {
    o.state = RigState::Rising;
    both(o, 2.7 * (1.0 - k), 0.0);
    o.trunk[NOD] -= 0.35 * (1.0 - k);
}
fn stunned(o: &mut Rig, t: f64, su: f64) {
    let k = rise(t, su - 8000.0, su - 8000.0 + 500.0) * fall(t, su - 600.0, su);
    o.state = RigState::Stunned;
    o.trunk[LEAN] += 0.45 * k + 0.03 * k * (t / 380.0).sin();
    o.trunk[NOD] += 0.5 * k;
    o.arms[0][0] += 0.35 * k;
    o.arms[1][0] += 0.3 * k;
}
fn walking(o: &mut Rig, b: &SdBody, t: f64, stride: f64) {
    let Some(m) = b.mv else { return };
    let (lx, lz) = (m.tx - m.x, m.tz - m.z);
    let len = (lx * lx + lz * lz).sqrt();
    let along = len.min((0f64.max(t - m.at) / 1000.0) * m.v);
    if !(len > 1e-6 && along < len) {
        return;
    }
    let amp = 1f64.min(along).min(len - along);
    let c = ((PI * along) / stride).cos();
    o.state = RigState::Walk;
    o.legs[0] += 0.42 * amp * c;
    o.legs[1] -= 0.42 * amp * c;
    o.arms[0][0] -= 0.28 * amp * c;
    o.arms[1][0] += 0.28 * amp * c;
    o.trunk[BOB] -= 0.14 * amp * c.abs();
    o.trunk[LEAN] += 0.06 * amp;
}
fn slipping(o: &mut Rig, t: f64, fi: f64) {
    let n = (t / SD_SLIP_EVERY_MS).floor();
    let at = n * SD_SLIP_EVERY_MS + seeded(n + fi * 31.0) * (SD_SLIP_EVERY_MS - SD_SLIP_MS);
    if !(t >= at && t < at + SD_SLIP_MS) {
        return;
    }
    let k = ((PI * (t - at)) / SD_SLIP_MS).sin();
    o.state = RigState::Slip;
    o.trunk[LEAN] += 0.18 * k;
    o.trunk[NOD] += 0.22 * k;
    o.arms[1][1] -= 0.25 * k;
    o.arms[1][0] += 0.3 * k;
    o.legs[1] += 0.15 * k;
}
fn clock_blow(o: &mut Rig, c: &SdAtk, t: f64) {
    let Some(ca) = sd_blow_of(c.a) else { return };
    if ca.key == "pulse" {
        let k = if t < c.at { rise(t, c.at - ca.windup, c.at) } else { fall(t, c.at, c.at + SD_SETTLE_MS) };
        if k > 0.0 {
            o.state = RigState::Pulse;
            o.trunk[LEAN] -= 0.16 * k;
            o.trunk[NOD] -= 0.22 * k;
            both(o, 0.0, 0.4 * k);
        }
    } else if ca.key == "end" {
        let k = rise(t, c.at - ca.windup, c.at - ca.windup + 600.0);
        if k > 0.0 {
            o.state = RigState::End;
            o.trunk[LEAN] -= 0.14 * k;
            o.trunk[NOD] -= 0.4 * k;
            both(o, 0.45 * k, 1.15 * k);
        }
    }
}
fn stomping(o: &mut Rig, sh: &SdBlow, a: &SdAtk, t: f64, t0: f64, w: f64) {
    if t < a.at {
        let lift = if t < a.at - SD_RELEASE_MS {
            rise(t, t0, t0 + 0.6 * (w - SD_RELEASE_MS))
        } else {
            fall(t, a.at - SD_RELEASE_MS, a.at)
        };
        o.state = RigState::StompRaise;
        o.legs[0] = 0.95 * lift;
        o.trunk[LEAN] += -0.12 * lift + 0.22 * rise(t, a.at - SD_RELEASE_MS, a.at);
        both(o, 0.25 * lift, 0.45 * lift);
        return;
    }
    let k = fall(t, a.at, a.at + sh.active * 0.4 + SD_SETTLE_MS);
    if k > 0.0 {
        o.state = RigState::StompLand;
        o.trunk[LEAN] += 0.22 * k;
        o.trunk[NOD] += 0.15 * k;
        both(o, 0.45 * k, 0.0);
        o.trunk[BOB] -= 0.25 * k;
    }
}
fn sweeping(o: &mut Rig, sh: &SdBlow, a: &SdAtk, t: f64, t0: f64, w: f64) {
    let sw = a.sw.unwrap_or(1.0);
    let arc = sh.arc.unwrap_or(f64::NAN);
    let end = a.at + sh.active;
    let back = sh.recover.min(SD_SETTLE_MS);
    let arm = rise(t, t0, t0 + 700f64.min(w * 0.5)) * fall(t, end, end + back);
    if t < a.at {
        o.state = RigState::HandRaise;
        o.trunk[TWIST] += -sw * (arc / 2.0) * rise(t, t0, a.at - SD_RELEASE_MS);
    } else if t < end {
        o.state = RigState::HandSweep;
        o.trunk[TWIST] += sw * (arc * ((t - a.at) / sh.active) - arc / 2.0);
    } else {
        o.trunk[TWIST] += sw * (arc / 2.0) * fall(t, end, end + back);
        if arm > 0.0 {
            o.state = RigState::HandSweep;
        }
    }
    o.arms[0][0] = (PI / 2.0) * arm;
    o.arms[0][1] = 0.0;
    o.arms[1][1] += 0.3 * arm;
    o.trunk[LEAN] += 0.08 * arm;
}
fn throwing(o: &mut Rig, a: &SdAtk, t: f64, t0: f64, w: f64) {
    let go = a.at - gear_flight_of(w);
    if t < go {
        let k = rise(t, t0, go);
        o.state = RigState::VolleyGather;
        both(o, -0.7 * k, 0.3 * k);
        o.trunk[LEAN] -= 0.12 * k;
        return;
    }
    let k = rise(t, go, go + 250.0) * fall(t, a.at, a.at + SD_SETTLE_MS);
    let back = 1.0 - rise(t, go, go + 250.0);
    o.state = RigState::VolleyThrow;
    both(o, 2.1 * k - 0.7 * back, 0.0);
    o.trunk[LEAN] += 0.15 * k;
}
fn resetting(o: &mut Rig, sh: &SdBlow, a: &SdAtk, t: f64, t0: f64) {
    if t < a.at {
        let k = rise(t, t0, t0 + 1500.0);
        let shake = rise(t, t0, a.at) * 0.05 * (t / 37.0).sin();
        o.state = RigState::ResetRaise;
        o.arms[0][0] += 2.6 * k + shake;
        o.arms[1][0] += 2.6 * k - shake;
        both(o, 0.0, 0.45 * k);
        o.trunk[LEAN] -= 0.2 * k + shake;
        o.trunk[NOD] -= 0.35 * k;
        return;
    }
    let k = fall(t, a.at, a.at + sh.active + SD_SETTLE_MS);
    if k > 0.0 {
        o.state = RigState::ResetSlam;
        both(o, 0.5 * k, 0.0);
        o.trunk[LEAN] += 0.3 * k;
        o.trunk[NOD] += 0.2 * k;
        o.trunk[BOB] -= 0.3 * k;
    }
}
fn blowing(o: &mut Rig, s: &SdFightState, who: i32, b: &SdBody, t: f64) {
    let Some(a) = b.atk.as_ref() else { return };
    let Some(blow) = sd_blow_of(a.a) else { return };
    if !a.at.is_finite() {
        return;
    }
    let w = atk_windup(Some(a), blow, s.ph, body_id(who));
    let t0 = a.at - w;
    let Some(sh) = blow_shape(a) else { return };
    if t < t0 {
        return;
    }
    match blow.key {
        "stomp" => stomping(o, &sh, a, t, t0, w),
        "hand" => sweeping(o, &sh, a, t, t0, w),
        "volley" => throwing(o, a, t, t0, w),
        "reset" => resetting(o, &sh, a, t, t0),
        _ => {}
    }
}

/// The pose of body `who` (-1 the Remnant, 0 or 1 an Echo) at `t` on the relay's clock, its leading state named.
pub fn remnant_rig(s: &SdFightState, who: i32, t: f64) -> Rig {
    let mut o = Rig::default();
    let breath = ((t / 4200.0) * PI * 2.0).sin();
    o.trunk[LEAN] += 0.025 * breath;
    o.trunk[NOD] += 0.02 * breath;
    both(&mut o, 0.03 * breath, 0.0);
    let Some((b, echo)) = (if live(s) { body_of(s, who) } else { None }) else {
        dormant(&mut o);
        return o;
    };
    let fell = match echo {
        Some((h, _, dn)) => {
            (!(h > 0.0)).then(|| (if dn == 0.0 || dn.is_nan() { f64::NEG_INFINITY } else { dn }, 1500.0))
        }
        None => s.fell.as_ref().map(|f| (f.at, 4000.0)),
    };
    if let Some((at, span)) = fell {
        fallen(&mut o, rise(t, at, at + span));
        return o;
    }
    if echo.is_none() && t < s.op + SD_WAKE_MS {
        waking(&mut o, t, s.op);
        return o;
    }
    let up_at = echo.map_or(s.ou, |(_, up, _)| up);
    if t < up_at {
        rising(&mut o, clamp01(1.0 - (up_at - t) / SD_BREAK_MS));
        return o;
    }
    if echo.is_none() && t < s.su {
        stunned(&mut o, t, s.su);
        return o;
    }
    if b.mv.is_some_and(|m| m.v > 0.0) {
        walking(&mut o, b, t, if echo.is_some() { SD_ECHO_STRIDE_M } else { SD_STRIDE_M });
    }
    if echo.is_none() && s.m > 0.0 && s.h / s.m < SD_SLIP_FRAC {
        slipping(&mut o, t, s.fi);
    }
    if let Some(c) = s.clk.as_ref() {
        clock_blow(&mut o, c, t);
    }
    blowing(&mut o, s, who, b, t);
    o
}

/// When a Volley's gears leave its hands: SD_GEAR_FLIGHT_MS before it lands, at most SD_GEAR_FLIGHT_SHARE of its
/// wind-up.
pub fn gear_flight_of(w: f64) -> f64 {
    SD_GEAR_FLIGHT_MS.min(w * SD_GEAR_FLIGHT_SHARE)
}

/// out = a * b, column-major.
pub fn mul4(a: &M4, b: &M4) -> M4 {
    let mut t = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            t[c * 4 + r] =
                a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3];
        }
    }
    t
}

/// The joints' places in the body's own frame (x, y), in SD_RIG_PARTS' order; its right at +x.
const PIVOT: [[f64; 2]; 6] = [
    [body::LEG_X, HIP],
    [-body::LEG_X, HIP],
    [0.0, WAIST],
    [0.0, NECK],
    [body::ARM_X, SHOULDER],
    [-body::ARM_X, SHOULDER],
];

/// A turn about joint `k`: pitch `p` about x, then roll `r` about z, then twist `y` about y, the joint held.
fn joint(k: usize, p: f64, r: f64, y: f64) -> M4 {
    let [px, py] = PIVOT[k];
    let (cp, sp, cr, sr, cy, sy) = (p.cos(), p.sin(), r.cos(), r.sin(), y.cos(), y.sin());
    let m = [
        cy * cr,
        sr,
        -sy * cr,
        -cy * sr * cp + sy * sp,
        cr * cp,
        sy * sr * cp + cy * sp,
        cy * sr * sp + sy * cp,
        -cr * sp,
        -sy * sr * sp + cy * cp,
    ];
    [
        m[0],
        m[1],
        m[2],
        0.0,
        m[3],
        m[4],
        m[5],
        0.0,
        m[6],
        m[7],
        m[8],
        0.0,
        px - (m[0] * px + m[3] * py),
        py - (m[1] * px + m[4] * py),
        -(m[2] * px + m[5] * py),
        1.0,
    ]
}

/// The parts' matrices: each of SD_RIG_PARTS stood by `base` (the body's own) turned by `rig` about its joint, the
/// head and the arms riding the torso.
pub fn rig_matrices(base: &M4, rig: &Rig) -> [M4; 6] {
    let (l, t, a) = (rig.legs, rig.trunk, rig.arms);
    let mut torso = joint(2, t[LEAN], 0.0, t[TWIST]);
    torso[13] += t[BOB];
    [
        mul4(base, &joint(0, -l[0], 0.0, 0.0)),
        mul4(base, &joint(1, -l[1], 0.0, 0.0)),
        mul4(base, &torso),
        mul4(base, &mul4(&torso, &joint(3, t[NOD], 0.0, 0.0))),
        mul4(base, &mul4(&torso, &joint(4, -a[0][0], a[0][1], 0.0))),
        mul4(base, &mul4(&torso, &joint(5, -a[1][0], -a[1][1], 0.0))),
    ]
}

/// A point of a part's own frame where `m` stands it.
pub fn apply4(m: &M4, p: [f64; 3]) -> [f64; 3] {
    [
        m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
        m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
        m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
    ]
}
/// The hands, in their arms' own frame: the arms' feet (its right at +x).
pub const SD_REM_HAND: [[f64; 3]; 2] = [[body::ARM_X, body::ARM_BOT, 0.0], [-body::ARM_X, body::ARM_BOT, 0.0]];

/// A body's base matrix in the arena's frame, on its floor (no sink).
pub fn arena_base(x: f64, z: f64, yw: f64, scale: f64) -> M4 {
    let (c, s) = (yw.cos() * scale, yw.sin() * scale);
    [c, 0.0, -s, 0.0, 0.0, scale, 0.0, 0.0, s, 0.0, c, 0.0, x, 0.0, z, 1.0]
}

/// Where body `who`'s hand `h` (0 its right, 1 its left) stands at `t`, in the arena's frame.
pub fn hand_at(s: &SdFightState, who: i32, h: usize, t: f64) -> Option<[f64; 3]> {
    let (b, _) = body_of(s, who)?;
    let at = sd_body_at(Some(b), t);
    let scale = if who < 0 { 1.0 } else { SD_ECHO.1 / SD_REM.1 };
    let parts = rig_matrices(&arena_base(at[0], at[1], b.yw, scale), &remnant_rig(s, who, t));
    Some(apply4(&parts[4 + h], SD_REM_HAND[h]))
}

/// A Volley gear in flight: where (the arena's frame), its spin, whose, how far through its flight, its bearing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gear {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub spin: f64,
    pub who: i32,
    pub k: f64,
    pub yaw: f64,
}

/// The Volley's gears in flight at `t`: each mark's gear from between the hands as they leave them to its mark.
pub fn sd_gears_at(s: &SdFightState, t: f64) -> Vec<Gear> {
    let mut list = Vec::new();
    if !live(s) || s.fell.is_some() {
        return list;
    }
    let volley = sd_blow("volley");
    for who in -1..echo_count(s) {
        let Some((b, _)) = body_of(s, who) else { continue };
        let Some(a) = b.atk.as_ref() else { continue };
        if a.a != volley.id || !echo_up(s, who) {
            continue;
        }
        let fl = gear_flight_of(atk_windup(Some(a), volley, s.ph, body_id(who)));
        let go = a.at - fl;
        if !(t >= go && t < a.at) {
            continue;
        }
        let (Some(r), Some(l)) = (hand_at(s, who, 0, go), hand_at(s, who, 1, go)) else { continue };
        let (fx, fy, fz) = ((r[0] + l[0]) / 2.0, (r[1] + l[1]) / 2.0, (r[2] + l[2]) / 2.0);
        let k = (t - go) / fl;
        if a.tg.is_none() {
            continue;
        }
        for (i, q) in a.targets().into_iter().enumerate() {
            list.push(Gear {
                x: fx + (q[0] - fx) * k,
                y: fy + (0.4 - fy) * k + SD_GEAR_ARC_M * 4.0 * k * (1.0 - k),
                z: fz + (q[1] - fz) * k,
                spin: (t / 1000.0) * SD_GEAR_SPIN + i as f64,
                who,
                k,
                yaw: (q[0] - fx).atan2(q[1] - fz),
            });
        }
    }
    list
}

/// A gear forming in a hand through the Volley's gather: whose, which hand, its size, spin and facing. The scene
/// stands it at its drawn hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gather {
    pub who: i32,
    pub h: usize,
    pub k: f64,
    pub spin: f64,
    pub yaw: f64,
}

/// The Volley's gears forming at `t`: through each standing body's gather, a gear grows in each hand.
pub fn sd_gather_gears_at(s: &SdFightState, t: f64) -> Vec<Gather> {
    let mut list = Vec::new();
    if !live(s) || s.fell.is_some() {
        return list;
    }
    let volley = sd_blow("volley");
    for who in -1..echo_count(s) {
        let Some((b, _)) = body_of(s, who) else { continue };
        let Some(a) = b.atk.as_ref() else { continue };
        if a.a != volley.id || !echo_up(s, who) || (who < 0 && (s.ph == 2.0 || t < s.su)) {
            continue;
        }
        let w = atk_windup(Some(a), volley, s.ph, body_id(who));
        let (t0, go) = (a.at - w, a.at - gear_flight_of(w));
        if !(t >= t0 && t < go) {
            continue;
        }
        for h in 0..2 {
            list.push(Gather {
                who,
                h,
                k: (t - t0) / (go - t0),
                spin: (t / 1000.0) * SD_GEAR_SPIN * if h == 1 { -1.0 } else { 1.0 },
                yaw: b.yw + PI / 2.0,
            });
        }
    }
    list
}

/// A forming gear at `at` (the dungeon's frame): gear_matrix's turn at its size.
pub fn gather_gear_matrix(q: &Gather, at: [f64; 3]) -> M4 {
    let mut m = gear_matrix(0.0, 0.0, 0.0, q.spin, q.yaw);
    for v in m.iter_mut().take(11) {
        *v *= q.k;
    }
    m[12] = at[0];
    m[13] = at[1];
    m[14] = at[2];
    m
}

/// The distance along bearing `b` from (x, z) to the first pillar's face, `len` at most.
pub fn beam_reach(x: f64, z: f64, b: f64, len: f64) -> f64 {
    let (sx, cz) = (b.sin(), b.cos());
    if !behind_pillar(x, z, x + sx * len, z + cz * len) {
        return len;
    }
    let (mut lo, mut hi) = (0.0, len);
    for _ in 0..BEAM_STEPS {
        let m = (lo + hi) / 2.0;
        if behind_pillar(x, z, x + sx * m, z + cz * m) {
            hi = m;
        } else {
            lo = m;
        }
    }
    hi
}

/// An Hour-Hand beam: its hand, where its light meets the floor, the band on the floor (from the body's rim to its
/// reach), its width, its share of the sweep, whose, its bearing, its reach and the sweep's span. The arena's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub f0: [f64; 3],
    pub f1: [f64; 3],
    pub w: f64,
    pub k: f64,
    pub who: i32,
    pub bearing: f64,
    pub reach: f64,
    pub active: f64,
}

/// The Hour-Hand's beams at `t`: each sweeping body's, out of its pointing hand, stopped at a pillar's face.
pub fn sd_beams_at(s: &SdFightState, t: f64) -> Vec<Beam> {
    let mut list = Vec::new();
    if !live(s) || s.fell.is_some() {
        return list;
    }
    let hand = sd_blow("hand");
    for who in -1..echo_count(s) {
        let Some((b, _)) = body_of(s, who) else { continue };
        let Some(a) = b.atk.as_ref() else { continue };
        if a.a != hand.id {
            continue;
        }
        let Some(sh) = blow_shape(a) else { continue };
        if !(t >= a.at && t < a.at + sh.active) || !echo_up(s, who) {
            continue;
        }
        let k = (t - a.at) / sh.active;
        let arc = sh.arc.unwrap_or(f64::NAN);
        let bearing = a.yw + a.sw.unwrap_or(1.0) * (arc * k - arc / 2.0);
        let Some(p) = hand_at(s, who, 0, t) else { continue };
        let reach = beam_reach(a.x, a.z, bearing, hand.len.unwrap_or(f64::NAN));
        let (sx, cz) = (bearing.sin(), bearing.cos());
        let rim = reach.min(if who < 0 { SD_REM.0 } else { SD_ECHO.0 });
        let fwd = (p[0] - a.x) * sx + (p[2] - a.z) * cz;
        let floor = |m: f64| [a.x + sx * m, SD_BEAM_FLOOR_Y, a.z + cz * m];
        list.push(Beam {
            a: p,
            b: floor(reach.min(rim.max(fwd) + SD_BEAM_DROP_M)),
            f0: floor(rim),
            f1: floor(reach),
            w: sh.width.unwrap_or(f64::NAN),
            k,
            who,
            bearing,
            reach,
            active: sh.active,
        });
    }
    list
}

fn to_dungeon(p: [f64; 3]) -> [f64; 3] {
    [SD_REALM_ORIGIN[0] + SD_ARENA.x + p[0], SD_REALM_ORIGIN[1] + p[1], SD_REALM_ORIGIN[2] + SD_ARENA.z + p[2]]
}

/// A beam as the pass draws it (src/render/superDungeon/sdBeam.js): the dungeon's frame, with its light's alpha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamDraw {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub f0: [f64; 3],
    pub f1: [f64; 3],
    pub w: f64,
    pub alpha: f64,
}

/// The beams as the pass draws them.
pub fn sd_beam_draws(s: &SdFightState, t: f64) -> Vec<BeamDraw> {
    sd_beams_at(s, t)
        .into_iter()
        .map(|g| {
            let ms = g.k * g.active;
            let alpha = (ms / SD_BEAM_FADE_MS[0]).min((g.active - ms) / SD_BEAM_FADE_MS[1]).min(1.0);
            BeamDraw {
                a: to_dungeon(g.a),
                b: to_dungeon(g.b),
                f0: to_dungeon(g.f0),
                f1: to_dungeon(g.f1),
                w: g.w,
                alpha: alpha.max(0.0),
            }
        })
        .collect()
}

/// The fall's decor: the back-dial drops `pop` back, rolls `roll` toward the body's right by `roll_s`, topples over
/// `topple_s` and sinks `sink` by `sink_s` (s); the heart rises `rise` over `rise_s`, spinning `spin` turns.
pub struct FallDecor {
    pub g: f64,
    pub pop: f64,
    pub roll: f64,
    pub roll_s: f64,
    pub topple_s: f64,
    pub sink: f64,
    pub sink_s: f64,
    pub rise: f64,
    pub rise_s: f64,
    pub spin: f64,
}
pub const SD_FALL_DECOR: FallDecor = FallDecor {
    g: 9.8,
    pop: 0.6,
    roll: 3.0,
    roll_s: 2.0,
    topple_s: 0.5,
    sink: 1.2,
    sink_s: 4.0,
    rise: 3.0,
    rise_s: 1.2,
    spin: 2.5,
};

/// The back-dial's hand turned `turn` clockwise from XII as the dial's back is seen, on `torso`.
pub fn dial_hand_matrix(torso: &M4, turn: f64) -> M4 {
    let (c, s, y) = ((-turn).cos(), (-turn).sin(), body::DIAL_Y);
    let mut r = [0.0; 16];
    r[0] = c;
    r[1] = s;
    r[4] = -s;
    r[5] = c;
    r[10] = 1.0;
    r[15] = 1.0;
    r[12] = y * s;
    r[13] = y - y * c;
    mul4(torso, &r)
}

/// The back-dial free at `t` of the fall at `fell_at`, on `base` (the body's matrix where it fell, unsunk), or None
/// once it has sunk away.
pub fn dial_fall_matrix(base: &M4, fell_at: f64, t: f64) -> Option<M4> {
    let f = &SD_FALL_DECOR;
    let tau = 0f64.max(t - fell_at) / 1000.0;
    if tau >= f.sink_s {
        return None;
    }
    let v0 = (2.0 * f.roll) / f.roll_s;
    let tr = tau.min(f.roll_s);
    let dx = v0 * tr - (v0 / (2.0 * f.roll_s)) * tr * tr;
    let cy = body::DIAL_R.max(body::DIAL_Y - 0.5 * f.g * tau * tau);
    let dz = -f.pop * 1f64.min(tau / 0.5);
    let phi = -dx / body::DIAL_R;
    let q = clamp01((tau - f.roll_s) / f.topple_s);
    let psi = (PI / 2.0) * q * q * (3.0 - 2.0 * q);
    let sink = f.sink * clamp01((tau - f.roll_s - f.topple_s) / (f.sink_s - f.roll_s - f.topple_s));
    let (cp, sp, cs, ss, r) = (phi.cos(), phi.sin(), psi.cos(), psi.sin(), body::DIAL_R);
    let mut m = [cp, cs * sp, ss * sp, 0.0, -sp, cs * cp, ss * cp, 0.0, 0.0, -ss, cs, 0.0, 0.0, 0.0, 0.0, 1.0];
    let (px, py, pz) = (dx, cy - r - -r * cs - sink, body::DIAL_Z + dz - -r * ss);
    m[12] = px - (m[0] * 0.0 + m[4] * body::DIAL_Y + m[8] * body::DIAL_Z);
    m[13] = py - (m[1] * 0.0 + m[5] * body::DIAL_Y + m[9] * body::DIAL_Z);
    m[14] = pz - (m[2] * 0.0 + m[6] * body::DIAL_Y + m[10] * body::DIAL_Z);
    Some(mul4(base, &m))
}

/// The heart torn out at `t` of the fall at `fell_at`, on `base`: risen out of the cage, spinning faster as it goes,
/// or None once it has gone.
pub fn heart_fall_matrix(base: &M4, fell_at: f64, t: f64) -> Option<M4> {
    let f = &SD_FALL_DECOR;
    let tau = 0f64.max(t - fell_at) / 1000.0;
    if tau >= f.rise_s {
        return None;
    }
    let k = tau / f.rise_s;
    let y = body::HEART_Y + f.rise * (1.0 - (1.0 - k) * (1.0 - k));
    let a = PI * 2.0 * f.spin * k * k;
    let (c, s) = (a.cos(), a.sin());
    let m = [c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, 0.0, y, 0.0, 1.0];
    Some(mul4(base, &m))
}

/// A gear stood at (x, y, z) of the arena's frame, on edge along its flight's bearing `yaw` and spun by `spin`, in
/// the dungeon's frame.
pub fn gear_matrix(x: f64, y: f64, z: f64, spin: f64, yaw: f64) -> M4 {
    let (c, s) = ((-spin).cos(), (-spin).sin());
    let (ct, st) = ((yaw - PI / 2.0).cos(), (yaw - PI / 2.0).sin());
    [
        ct * c,
        s,
        -st * c,
        0.0,
        -ct * s,
        c,
        st * s,
        0.0,
        st,
        0.0,
        ct,
        0.0,
        SD_REALM_ORIGIN[0] + SD_ARENA.x + x,
        SD_REALM_ORIGIN[1] + y,
        SD_REALM_ORIGIN[2] + SD_ARENA.z + z,
        1.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * (1.0 + b.abs())
    }
    fn nums(v: &Value) -> Vec<f64> {
        v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
    }
    fn same(got: &[f64], want: &Value, what: &str) {
        let want = nums(want);
        assert_eq!(got.len(), want.len(), "{what}");
        for (g, w) in got.iter().zip(&want) {
            assert!(close(*g, *w), "{what}: {got:?} vs {want:?}");
        }
    }

    /// Cases pinned from Node runs of src/scenes/superDungeon/sdRemnantRig.js (testdata/remnant_rig.json; made by testdata/remnant_rig.mjs).
    #[test]
    fn matches_the_js() {
        let cases: Value = serde_json::from_str(include_str!("testdata/remnant_rig.json")).unwrap();
        let mut n = 0;
        for c in cases.as_array().unwrap() {
            let s: SdFightState = serde_json::from_value(c["s"].clone()).unwrap();
            for row in c["rows"].as_array().unwrap() {
                let (who, t) = (row["who"].as_i64().unwrap() as i32, row["t"].as_f64().unwrap());
                let rig = remnant_rig(&s, who, t);
                let what = format!("{} who {who} t {t}", c["name"]);
                assert_eq!(rig.state.name(), row["state"].as_str().unwrap(), "{what}");
                let mut flat = rig.legs.to_vec();
                flat.extend(rig.trunk);
                flat.extend(rig.arms[0]);
                flat.extend(rig.arms[1]);
                same(&flat, &row["rig"], &what);
                let base = arena_base(1.5, -2.0, 0.7, 0.9);
                let parts = rig_matrices(&base, &rig);
                same(&parts.concat(), &row["parts"], &what);
                match hand_at(&s, who, 0, t) {
                    Some(h) => same(&h, &row["hand"], &what),
                    None => assert!(row["hand"].is_null(), "{what}"),
                }
                n += 1;
            }
            let t = c["frameT"].as_f64().unwrap();
            let gears: Vec<f64> =
                sd_gears_at(&s, t).iter().flat_map(|g| [g.x, g.y, g.z, g.spin, g.who as f64, g.k, g.yaw]).collect();
            same(&gears, &c["gears"], "gears");
            let gather: Vec<f64> =
                sd_gather_gears_at(&s, t).iter().flat_map(|g| [g.who as f64, g.h as f64, g.k, g.spin, g.yaw]).collect();
            same(&gather, &c["gather"], "gather");
            let beams: Vec<f64> = sd_beam_draws(&s, t)
                .iter()
                .flat_map(|d| [d.a.to_vec(), d.b.to_vec(), d.f0.to_vec(), d.f1.to_vec(), vec![d.w, d.alpha]].concat())
                .collect();
            same(&beams, &c["beams"], "beams");
        }
        assert!(n > 20);
    }

    #[test]
    fn fall_decor_matches_the_js() {
        let c: Value = serde_json::from_str(include_str!("testdata/remnant_fall.json")).unwrap();
        let base = arena_base(1.5, -2.0, 0.7, 1.0);
        for row in c.as_array().unwrap() {
            let t = row["t"].as_f64().unwrap();
            match dial_fall_matrix(&base, 1000.0, t) {
                Some(m) => same(&m, &row["dial"], "dial"),
                None => assert!(row["dial"].is_null()),
            }
            match heart_fall_matrix(&base, 1000.0, t) {
                Some(m) => same(&m, &row["heart"], "heart"),
                None => assert!(row["heart"].is_null()),
            }
            same(&dial_hand_matrix(&base, t / 1000.0), &row["hand"], "hand");
            same(&gear_matrix(1.0, 2.0, 3.0, t / 300.0, 0.4), &row["gear"], "gear");
            assert!(close(beam_reach(0.0, 0.0, t / 700.0, 34.0), row["reach"].as_f64().unwrap()));
        }
    }
}
