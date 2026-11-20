//! The body's motion, the frame's word (src/characters/bodyMotion/bodyMotion.js motionWord and the gait's input it
//! feeds): whether the layer runs on this body, what the clip keeps (`busy`), the blow's section and the pair's guard,
//! and the gait input read off the word and the body's measured leg.
//!
//! shortcut: createBodyMotion (the layer's frame that feeds the blows - src/characters/bodyMotion/melee.js - and the carry into the solve) is
//! not ported; the gait it drives is (super::gait), and so are the carry (super::carry) and the solve on the skeleton
//! (super::body_solve). Port the frame with src/characters/bodyMotion/melee.js when dfo-app stands Morrowind bodies in third person.

use super::body_kit::{body_kind_of, BodyKind};
use super::gait::{GaitInput, Stance};

/// src/formats/morrowind/mwFirstPerson.js MW_UNITS_PER_METER.
pub const MW_UNITS_PER_METER: f64 = 69.99125109;

/// The layer's eases (seconds; `CARRY` radians a second).
pub mod motion_ease {
    pub const IN: f64 = 0.14;
    pub const OUT: f64 = 0.1;
    pub const OUT_FAST: f64 = 0.05;
    pub const ARM_IN: f64 = 0.12;
    pub const ARM_OUT: f64 = 0.07;
    pub const CLS: f64 = 0.14;
    pub const CARRY: f64 = 14.0;
}
/// A blow's trunk: the share of the steer it takes back, and the most the chest turns off the hips (degrees).
pub const BLOW_TRUNK_STEER: f64 = 0.6;
pub const BLOW_TRUNK_TWIST: f64 = 50.0;
/// The haft hand's wrist held this far (arm lengths) off the trunk's line.
pub const TRUNK_CLEAR: f64 = 0.29;

/// Why the whole body is the clip's this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    Dead,
    Hit,
    Climb,
    Seat,
}
/// A blow's section of the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Windup,
    Release,
    Follow,
}
/// A melee blow while it is in the machine.
#[derive(Clone, Debug, PartialEq)]
pub struct Blow {
    pub kind: String,
    pub reversed: bool,
    pub hand: Option<char>,
    pub section: Section,
    pub progress: f64,
    pub strength: f64,
}

/// What the rig knows of itself this frame (motionWord's arguments, flattened). NaN where the JS's bag has no number.
#[derive(Clone, Debug, PartialEq)]
pub struct MotionSource {
    pub third: bool,
    pub skeleton_path: String,
    pub rig_ok: bool,
    pub creature: bool,
    pub werewolf: bool,
    /// The viewer's 'mwBodyMotion' switch.
    pub pref_on: bool,
    pub dead: bool,
    pub hit: bool,
    pub climb: f64,
    pub cam_climb: bool,
    pub cam_seat: bool,
    /// The upper body's machine state by name.
    pub upper: String,
    pub attack_type: Option<String>,
    pub reversed: bool,
    pub hand: Option<char>,
    pub progress: f64,
    pub strength: f64,
    pub guard: Option<[f64; 2]>,
    pub sneaking: bool,
    pub speed: f64,
    pub forward: f64,
    pub strafe: f64,
    pub running: bool,
    pub grounded: bool,
    pub travel: Option<[f64; 3]>,
    pub carried_yaw: f64,
    pub body_yaw: f64,
    pub cam_yaw: f64,
    pub body_yaw_off: f64,
    pub height: Option<f64>,
    pub weight: Option<f64>,
}

/// The frame's word, the parts the gait and the layer's switches read.
#[derive(Clone, Debug, PartialEq)]
pub struct MotionWord {
    pub on: bool,
    pub kind: Option<BodyKind>,
    pub busy: Option<Busy>,
    pub speed: f64,
    pub forward: f64,
    pub strafe: f64,
    pub running: bool,
    pub sneaking: bool,
    pub grounded: bool,
    pub yaw: f64,
    pub travel: Option<[f64; 3]>,
    pub carried_yaw: f64,
    pub height: f64,
    pub weight: f64,
    pub blow: Option<Blow>,
    pub guard: Option<[f64; 2]>,
}

fn num(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

/// motionWord: the rig's word made from its own state.
pub fn motion_word(m: &MotionSource) -> MotionWord {
    let kind = body_kind_of(&m.skeleton_path);
    let on = m.third && kind.is_some() && m.rig_ok && !m.creature && !m.werewolf && m.pref_on;
    let busy = if m.dead {
        Some(Busy::Dead)
    } else if m.hit {
        Some(Busy::Hit)
    } else if m.climb > 0.02 || m.cam_climb {
        Some(Busy::Climb)
    } else if m.cam_seat {
        Some(Busy::Seat)
    } else {
        None
    };
    let section = match m.upper.as_str() {
        "AttackWindUp" => Some(Section::Windup),
        "AttackRelease" => Some(Section::Release),
        "AttackEnd" => Some(Section::Follow),
        _ => None,
    };
    let blow = match (section, &m.attack_type) {
        (Some(section), Some(t)) if !t.is_empty() => Some(Blow {
            kind: t.clone(),
            reversed: m.reversed,
            hand: m.hand,
            section,
            progress: m.progress,
            strength: m.strength,
        }),
        _ => None,
    };
    MotionWord {
        on,
        kind,
        busy,
        speed: num(m.speed),
        forward: num(m.forward),
        strafe: num(m.strafe),
        running: m.running,
        sneaking: m.sneaking,
        grounded: m.grounded,
        yaw: if m.body_yaw.is_finite() { m.body_yaw } else { num(m.cam_yaw) + num(m.body_yaw_off) },
        travel: m.travel,
        carried_yaw: num(m.carried_yaw),
        height: m.height.unwrap_or(1.0),
        weight: m.weight.unwrap_or(1.0),
        blow,
        guard: m.guard.filter(|g| g[0] > 0.0 || g[1] > 0.0).map(|g| [num(g[0]), num(g[1])]),
    }
}

/// The gait's input off the word: the leg in metres by the race's height, the rig's units a metre by its build.
/// `leg` is the body's measured leg (rig units), None where the body is not measured.
pub fn gait_input(w: &MotionWord, leg: Option<f64>, stance: Option<Stance>, step_time: Option<f64>) -> GaitInput {
    let or1 = |x: f64| if x == 0.0 || x.is_nan() { 1.0 } else { x };
    GaitInput {
        travel: w.travel,
        forward: w.forward,
        strafe: w.strafe,
        speed: w.speed,
        running: w.running,
        sneaking: w.sneaking,
        yaw: w.yaw,
        carried_yaw: w.carried_yaw,
        grounded: w.grounded,
        leg_m: leg.map_or(1.0, |l| (l * or1(w.height)) / MW_UNITS_PER_METER),
        units_per_m: MW_UNITS_PER_METER / or1(w.weight),
        units_per_mz: MW_UNITS_PER_METER / or1(w.height),
        kind: w.kind,
        stance,
        step_time: step_time.unwrap_or(f64::NAN),
    }
}
