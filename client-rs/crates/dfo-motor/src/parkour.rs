//! The enhanced climb's laws (src/player/parkour.js): the ledge sensor, the hand-hold, the eave, the edge, the leaps
//! and the moves they plan, step for step with the JS so the numbers land on the same bits.
//!
//! Every sensor asks the collider as the JS does, in the same order, the drawn ground included (`terrain.rs`).

use crate::collider::Collider;
use crate::jsmath::{ceil, cos, floor, hypot2, hypot3, max, min, sin, sqrt};
use std::f64::consts::PI;

pub const PARKOUR_REACH_MIN: f64 = 1.5;
pub const PARKOUR_REACH_MAX: f64 = 2.1;
pub const PARKOUR_AIR_REACH: f64 = 0.15;
pub const PARKOUR_AIR_LOW: f64 = 0.25;
pub const PARKOUR_WALL_REACH: f64 = 0.5;
pub const PARKOUR_FACE_MAX_NY: f64 = 0.5;
pub const PARKOUR_SCAN_STEP: f64 = 0.1;
pub const PARKOUR_FACE_LEAN: f64 = 0.08;
pub const PARKOUR_CRACK: f64 = 0.03;
pub const PARKOUR_CRACK_STEP: f64 = 0.0025;
pub const PARKOUR_EDGE_INSET: f64 = 0.03;
pub const PARKOUR_UNDER: f64 = 0.02;
pub const PARKOUR_TOP_INSET: f64 = 0.12;
pub const PARKOUR_TOP_PROBE: f64 = 0.3;
pub const PARKOUR_TOP_STEP: f64 = 0.1;
pub const PARKOUR_TOP_WALK: f64 = 1.0;
pub const PARKOUR_TOP_DROP: f64 = 0.1;
pub const PARKOUR_MIN_STAND_DEPTH: f64 = 0.28;
pub const PARKOUR_SLOPE_SLACK: f64 = 0.1;
pub const PARKOUR_FOOTING: f64 = 0.15;
pub const PARKOUR_NUDGE: [f64; 5] = [0.0, 0.15, -0.15, 0.3, -0.3];
pub const PARKOUR_UP_GAP: f64 = 0.04;
pub const PARKOUR_MANTLE_ARC: f64 = 0.03;
pub const PARKOUR_FIT_EPS: f64 = 0.03;
pub const PARKOUR_BODY_RADIUS: f64 = 0.35;
pub const PARKOUR_FIT_BAND: f64 = 0.1375;
pub const PARKOUR_BAND_SLACK: f64 = 0.02;
pub const PARKOUR_LEAN: [f64; 4] = [0.0, 0.02, 0.05, 0.1];
pub const PARKOUR_SIDESTEP_MAX: f64 = 0.45;
pub const PARKOUR_SIDESTEP_PROBE: f64 = 0.05;
pub const PARKOUR_SIDESTEP_RISE: f64 = 0.1;
pub const PARKOUR_SIDESTEP_CLEAR: f64 = 0.3;
pub const PARKOUR_HUG_PRESS: f64 = 0.01;
pub const PARKOUR_STEP_SCAN: f64 = 0.02;
pub const PARKOUR_TURN_HOLDS: f64 = 0.999;
pub const PARKOUR_PATH_STEP: f64 = 0.08;
pub const PARKOUR_QUIET_STEPS: i32 = 3;
pub const PARKOUR_ARM_GRACE_S: f64 = 0.05;
pub const PARKOUR_VAULT_MAX: f64 = 1.2;
pub const PARKOUR_VAULT_DEPTH: f64 = 0.9;
pub const PARKOUR_VAULT_CLEAR: f64 = 0.08;
pub const PARKOUR_VAULT_EXIT_VY: f64 = 1.0;
pub const PARKOUR_VAULT_EXIT_MIN: f64 = 3.5;
pub const PARKOUR_SAFE_DROP: f64 = 5.0;
pub const PARKOUR_OVER_DROP: f64 = 1.5;
pub const PARKOUR_OVER_EXIT: f64 = 0.8;
pub const PARKOUR_CATCH_HOLD_MIN: f64 = PARKOUR_SAFE_DROP;
pub const PARKOUR_CATCH_HOLD_MAX: f64 = 15.0;
pub const PARKOUR_HANG_DROP: f64 = 1.8;
pub const PARKOUR_HANG_GAP: f64 = PARKOUR_UP_GAP;
pub const PARKOUR_HANG_LOW: f64 = 1.2;
pub const PARKOUR_CATCH_S: f64 = 0.15;
pub const PARKOUR_GRIP_DEPTH: f64 = PARKOUR_FACE_LEAN;
pub const PARKOUR_LIP_FOLLOW: f64 = 0.15;
pub const PARKOUR_HAND_SPAN: f64 = 0.25;
pub const PARKOUR_GRIP_MIN_S: f64 = 6.0;
pub const PARKOUR_GRIP_MAX_S: f64 = 30.0;
pub const PARKOUR_GRIP_TIRED: f64 = 0.35;
pub const PARKOUR_GRIP_REST: f64 = 0.5;
pub const PARKOUR_GRIP_REGEN_S: f64 = 2.5;
pub const PARKOUR_GRIP_LOW: f64 = 0.25;
pub const PARKOUR_GRIP_LOW_TEXT: &str = "Your grip is failing.";
pub const PARKOUR_GRIP_MIN: f64 = 0.05;
pub const PARKOUR_SHIMMY_MIN: f64 = 0.6;
pub const PARKOUR_SHIMMY_MAX: f64 = 1.4;
pub const PARKOUR_CLIMB_MIN: f64 = 0.7;
pub const PARKOUR_CLIMB_MAX: f64 = 1.3;
pub const PARKOUR_START_MIN_S: f64 = 0.6;
pub const PARKOUR_START_MAX_S: f64 = 0.3;
pub const PARKOUR_LOAD_FREE: f64 = 0.5;
pub const PARKOUR_LOAD_CUT: f64 = 0.3;
pub const PARKOUR_CONTACT: f64 = 0.15;
pub const PARKOUR_CONTACT_AT: [f64; 3] = [0.8, 0.4, 0.2];
pub const PARKOUR_CREST_PAST: f64 = 0.03;
pub const PARKOUR_CREST_DROP: f64 = 0.05;
pub const PARKOUR_CREST_OPEN: f64 = 1.0;
pub const PARKOUR_CREST_BISECT: usize = 7;
pub const PARKOUR_GRIP_RUNG: f64 = 0.05;
pub const PARKOUR_RAY_SCATTER: f64 = 0.001;
pub const PARKOUR_EAVE_OUT: f64 = 0.8;
pub const PARKOUR_EAVE_STEP: f64 = 0.1;
pub const PARKOUR_EAVE_BISECT: usize = 5;
pub const PARKOUR_EAVE_IN: f64 = 0.2;
pub const PARKOUR_CORNER_PROBE: f64 = 0.1;
pub const PARKOUR_CORNER_OFF: f64 = 0.1;
pub const PARKOUR_CORNER_IN: f64 = 0.25;
pub const PARKOUR_CORNER_CLEAR: f64 = 0.1;
pub const PARKOUR_EDGE_DROP: f64 = 1.0;
pub const PARKOUR_EDGE_AHEAD: f64 = 0.1;
pub const PARKOUR_EDGE_BISECT: usize = 6;
pub const PARKOUR_EDGE_FACE_DROP: f64 = 0.1;
pub const PARKOUR_EDGE_FACE_OUT: f64 = 0.6;
pub const PARKOUR_LOWER_MIN_S: f64 = 1.0;
pub const PARKOUR_LOWER_MAX_S: f64 = 0.6;
pub const PARKOUR_LOWER_SPLIT: f64 = 0.4;
pub const PARKOUR_LEAP_SIDE_MIN: f64 = 1.5;
pub const PARKOUR_LEAP_SIDE_MAX: f64 = 2.5;
pub const PARKOUR_LEAP_UP_MIN: f64 = 1.0;
pub const PARKOUR_LEAP_UP_MAX: f64 = 1.8;
pub const PARKOUR_LEAP_SCAN: f64 = 0.1;
pub const PARKOUR_LEAP_HEIGHTS: [f64; 7] = [0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9];
pub const PARKOUR_LEAP_SPEED_MIN: f64 = 4.0;
pub const PARKOUR_LEAP_SPEED_MAX: f64 = 6.0;
pub const PARKOUR_LEAP_ARC: f64 = 0.25;
pub const PARKOUR_LEAP_GRIP: f64 = 0.1;
pub const PARKOUR_EJECT_OUT_MIN: f64 = 3.5;
pub const PARKOUR_EJECT_OUT_MAX: f64 = 5.5;
pub const PARKOUR_EJECT_UP_MIN: f64 = 3.0;
pub const PARKOUR_EJECT_UP_MAX: f64 = 4.5;
pub const PARKOUR_RUNLEAP_DIST_MIN: f64 = 4.0;
pub const PARKOUR_RUNLEAP_DIST_MAX: f64 = 7.0;
pub const PARKOUR_RUNLEAP_APEX_MIN: f64 = 0.45;
pub const PARKOUR_RUNLEAP_APEX_MAX: f64 = 0.8;
pub const PARKOUR_RUNLEAP_EDGE: f64 = 1.2;
pub const PARKOUR_COYOTE_S: f64 = 0.15;
pub const PARKOUR_RUN_SHARE: f64 = 0.75;
pub const PARKOUR_LEAP_REACH: f64 = 0.25;
pub const PARKOUR_WALLRUN_REACH: f64 = 1.0;
pub const PARKOUR_WALLRUN_MIN: f64 = 1.0;
pub const PARKOUR_WALLRUN_MAX: f64 = 2.0;
pub const PARKOUR_WALLRUN_SPEED: f64 = 5.0;
/// climbing.js KHAJIIT_CLIMBING_BONUS.
pub const KHAJIIT_CLIMBING_BONUS: f64 = 30.0;
/// skillSoftcap.js: the soft cap, the highest effective skill and the climb's pace a point past the cap.
const SKILL_SOFT_CAP: f64 = 100.0;
const EFFECTIVE_SKILL_MAX: f64 = 140.0;
const CLIMB_OVERCAP_SPEED_PER_POINT: f64 = 0.01;

const UP: [f64; 3] = [0.0, 1.0, 0.0];
const DOWN: [f64; 3] = [0.0, -1.0, 0.0];

/// `Math.cos((deg * Math.PI) / 180)`, as the JS works its angle constants out.
fn cos_deg(deg: f64) -> f64 {
    cos((deg * PI) / 180.0)
}
/// PARKOUR_FACING_DOT: the look meets the face within 50 degrees of square.
pub fn facing_dot() -> f64 {
    cos_deg(50.0)
}
/// PARKOUR_TOP_MIN_NY: a top pitched past 50 degrees is a roof the body slides off.
pub fn top_min_ny() -> f64 {
    cos_deg(50.0)
}
/// PARKOUR_WALL_MAX_NY: a face the free climber presses (what a top is not).
pub fn wall_max_ny() -> f64 {
    top_min_ny()
}
/// PARKOUR_TOP_RUN: the run of the steepest top for a unit rise.
pub fn top_run() -> f64 {
    let n = top_min_ny();
    n / sqrt(1.0 - n * n)
}
/// PARKOUR_CORNER_LOOK: sin 20 degrees.
pub fn corner_look() -> f64 {
    sin((20.0 * PI) / 180.0)
}
/// PARKOUR_FACE_FOLLOW: the turn a hold follows on its own.
pub fn face_follow() -> f64 {
    cos_deg(30.0)
}
/// PARKOUR_EDGE_FLOOR_NY: the walk's slope limit, 70 degrees.
pub fn edge_floor_ny() -> f64 {
    cos_deg(70.0)
}

fn clamp01(t: f64) -> f64 {
    min(1.0, max(0.0, t))
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
/// `x || 1`: zero and NaN are falsy.
fn or_one(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

// ---- the collider's answers -------------------------------------------------------------------------------------

/// A ray's answer: the distance (Infinity for none), the hit face's normal turned to the ray, the bucket.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub dist: f64,
    pub normal: Option<[f64; 3]>,
    pub key: Option<usize>,
}

fn ray_hit(c: &Collider, o: [f64; 3], d: [f64; 3], reach: f64) -> Hit {
    let (h, normal) = c.raycast_normal(o, d, reach, false);
    Hit {
        dist: h.dist,
        normal,
        key: h.bucket,
    }
}
fn ray(c: &Collider, o: [f64; 3], d: [f64; 3], reach: f64) -> f64 {
    c.raycast(o, d, reach, false)
}
/// collider.js surfaceHit: the meshes' ray, or the drawn ground nearer on the way down.
fn surface_hit(c: &Collider, o: [f64; 3], d: [f64; 3], reach: f64) -> Hit {
    let h = c.surface_hit(o, d, reach, false);
    Hit {
        dist: h.dist,
        normal: h.normal,
        key: h.bucket,
    }
}

// ---- the skill's laws -------------------------------------------------------------------------------------------

/// What the deps' `inputs` answer: the skills and the body's state the moves read.
#[derive(Clone, Copy, Debug)]
pub struct ParkourInputs {
    pub climbing: f64,
    pub jumping: f64,
    pub khajiit: bool,
    pub enhanced: bool,
    /// Fatigue over its most, 0..1.
    pub fatigue: f64,
    /// The pack's weight over what the body can carry.
    pub load: f64,
}

impl Default for ParkourInputs {
    fn default() -> Self {
        ParkourInputs {
            climbing: 0.0,
            jumping: 0.0,
            khajiit: false,
            enhanced: false,
            fatigue: 1.0,
            load: 0.0,
        }
    }
}

/// The Climbing skill the moves read, held to 0..100.
pub fn parkour_skill(i: &ParkourInputs) -> f64 {
    let mut s = i.climbing
        + if i.khajiit {
            KHAJIIT_CLIMBING_BONUS
        } else {
            0.0
        };
    if i.enhanced {
        s *= 2.0;
    }
    min(100.0, max(0.0, s))
}
/// The Jumping skill a vault and a leap read, held to 0..100.
pub fn jumping_skill(i: &ParkourInputs) -> f64 {
    min(100.0, max(0.0, i.jumping))
}
/// The lip height a standing body's hands reach, less under a heavy pack.
pub fn parkour_reach(skill: f64, load: f64) -> f64 {
    let cut = PARKOUR_LOAD_CUT * clamp01((load - PARKOUR_LOAD_FREE) / (1.0 - PARKOUR_LOAD_FREE));
    lerp(PARKOUR_REACH_MIN, PARKOUR_REACH_MAX, clamp01(skill / 100.0)) - cut
}
/// The fall a caught lip still holds at this skill.
pub fn parkour_catch_hold(skill: f64) -> f64 {
    lerp(
        PARKOUR_CATCH_HOLD_MIN,
        PARKOUR_CATCH_HOLD_MAX,
        clamp01(skill / 100.0),
    )
}
/// The seconds a fresh hold lasts at this skill and Fatigue.
pub fn grip_seconds(skill: f64, fatigue: f64) -> f64 {
    lerp(
        PARKOUR_GRIP_MIN_S,
        PARKOUR_GRIP_MAX_S,
        clamp01(skill / 100.0),
    ) * lerp(PARKOUR_GRIP_TIRED, 1.0, clamp01(fatigue))
}
/// skillSoftcap.js overcapClimbSpeed: the climb's pace for the points of the live Climbing past 100.
pub fn overcap_climb_speed(live: f64) -> f64 {
    let gain = min(EFFECTIVE_SKILL_MAX, live) - SKILL_SOFT_CAP;
    if gain > 0.0 {
        1.0 + gain * CLIMB_OVERCAP_SPEED_PER_POINT
    } else {
        1.0
    }
}
/// climbing.js climbingSpeed: the classic climb's pace.
pub fn climbing_speed(base: f64, enhanced: bool, live: f64) -> f64 {
    (base / 3.0) * (if enhanced { 2.0 } else { 1.0 }) * overcap_climb_speed(live)
}
/// The shimmy's pace along a lip, m/s.
pub fn shimmy_speed(skill: f64, live: f64) -> f64 {
    lerp(
        PARKOUR_SHIMMY_MIN,
        PARKOUR_SHIMMY_MAX,
        clamp01(skill / 100.0),
    ) * overcap_climb_speed(live)
}
/// The free climb's pace, m/s.
pub fn free_climb_speed(speed: f64, skill: f64, spell: bool, live: f64) -> f64 {
    climbing_speed(speed, spell, live)
        * lerp(PARKOUR_CLIMB_MIN, PARKOUR_CLIMB_MAX, clamp01(skill / 100.0))
}
/// How long Forward is held against a wall before the free climb.
pub fn free_start_seconds(skill: f64) -> f64 {
    lerp(
        PARKOUR_START_MIN_S,
        PARKOUR_START_MAX_S,
        clamp01(skill / 100.0),
    )
}
/// Seconds a mantle takes.
pub fn mantle_duration(rise: f64, skill: f64) -> f64 {
    (0.25 + 0.22 * max(0.0, rise)) * (1.3 - 0.5 * clamp01(skill / 100.0))
}
/// Seconds a vault takes.
pub fn vault_duration(rise: f64, skill: f64) -> f64 {
    (0.22 + 0.12 * max(0.0, rise)) * (1.2 - 0.3 * clamp01(skill / 100.0))
}
/// Seconds the lower into a hang takes.
pub fn lower_duration(skill: f64) -> f64 {
    lerp(
        PARKOUR_LOWER_MIN_S,
        PARKOUR_LOWER_MAX_S,
        clamp01(skill / 100.0),
    )
}
pub fn leap_side_reach(jumping: f64) -> f64 {
    lerp(
        PARKOUR_LEAP_SIDE_MIN,
        PARKOUR_LEAP_SIDE_MAX,
        clamp01(jumping / 100.0),
    )
}
pub fn leap_up_reach(jumping: f64) -> f64 {
    lerp(
        PARKOUR_LEAP_UP_MIN,
        PARKOUR_LEAP_UP_MAX,
        clamp01(jumping / 100.0),
    )
}
pub fn leap_speed(jumping: f64) -> f64 {
    lerp(
        PARKOUR_LEAP_SPEED_MIN,
        PARKOUR_LEAP_SPEED_MAX,
        clamp01(jumping / 100.0),
    )
}
/// The eject's launch, (out, up) m/s.
pub fn eject_launch(jumping: f64) -> (f64, f64) {
    let t = clamp01(jumping / 100.0);
    (
        lerp(PARKOUR_EJECT_OUT_MIN, PARKOUR_EJECT_OUT_MAX, t),
        lerp(PARKOUR_EJECT_UP_MIN, PARKOUR_EJECT_UP_MAX, t),
    )
}
/// The running leap's launch, (along, up) m/s, under this gravity.
pub fn run_leap_launch(jumping: f64, gravity: f64) -> (f64, f64) {
    let t = clamp01(jumping / 100.0);
    let apex = lerp(PARKOUR_RUNLEAP_APEX_MIN, PARKOUR_RUNLEAP_APEX_MAX, t);
    let dist = lerp(PARKOUR_RUNLEAP_DIST_MIN, PARKOUR_RUNLEAP_DIST_MAX, t);
    let up = sqrt(2.0 * gravity * apex);
    (dist / ((2.0 * up) / gravity), up)
}
/// The wall run's height at these skills.
pub fn wall_run_height(climbing: f64, jumping: f64) -> f64 {
    lerp(
        PARKOUR_WALLRUN_MIN,
        PARKOUR_WALLRUN_MAX,
        clamp01((clamp01(climbing / 100.0) + clamp01(jumping / 100.0)) / 2.0),
    )
}

// ---- the shapes the sensors answer ------------------------------------------------------------------------------

/// The ledge sensor's opts: the band, the capsule, its height now, and the stair check.
#[derive(Clone, Copy, Debug)]
pub struct Opts {
    pub low: f64,
    pub high: f64,
    pub radius: f64,
    pub stand: f64,
    pub crouch: f64,
    pub height: f64,
    pub footing: bool,
}

/// The two-segment path every move rides (movePoint).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Path {
    pub from: [f64; 3],
    pub up: [f64; 3],
    pub to: [f64; 3],
    pub split: f64,
    pub arc: f64,
}

fn path(from: [f64; 3], up: [f64; 3], to: [f64; 3], split: f64, arc: f64) -> Path {
    Path {
        from,
        up,
        to,
        split,
        arc,
    }
}
fn split_for(rise: f64) -> f64 {
    min(0.75, max(0.45, 0.35 + 0.2 * rise))
}

/// The way onto a top: where the body rises to, where it lands, and how.
#[derive(Clone, Copy, Debug)]
pub struct Mantle {
    pub up: [f64; 3],
    pub top: [f64; 3],
    pub crouch: bool,
    pub split: f64,
    pub arc: f64,
    pub key: Option<usize>,
}

/// A lip the ledge sensor found: `mantle` the way onto its top, or None with the reason in `why`.
#[derive(Clone, Copy, Debug)]
pub struct Ledge {
    pub lip_y: f64,
    pub rise: f64,
    pub normal: [f64; 3],
    pub into: [f64; 3],
    pub face: [f64; 3],
    pub depth: Option<f64>,
    pub face_key: Option<usize>,
    pub mantle: Option<Mantle>,
    pub why: Option<&'static str>,
    pub crest: bool,
}

/// The way over a thin top: up the near face, over to past the far edge.
#[derive(Clone, Copy, Debug)]
pub struct Over {
    pub up: [f64; 3],
    pub over: [f64; 3],
    pub depth: f64,
    pub floor_y: f64,
    pub key: Option<usize>,
}

/// A hand-hold: the lip, the face's normal (out of the wall), the face point under the lip, the hanging feet.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    pub lip_y: f64,
    pub normal: [f64; 3],
    pub face: [f64; 3],
    pub feet: [f64; 3],
    pub key: Option<usize>,
    pub eave: bool,
}

/// The hold a hang lives on: its wall's normal and its lip.
#[derive(Clone, Copy, Debug)]
pub struct Hang {
    pub normal: [f64; 3],
    pub lip_y: f64,
}

/// The kinds of move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Mantle,
    Vault,
    Catch,
    Corner,
    Lower,
    Leap,
    Wallrun,
    Reach,
}

impl MoveKind {
    /// The JS's name for it.
    pub fn name(self) -> &'static str {
        match self {
            MoveKind::Mantle => "mantle",
            MoveKind::Vault => "vault",
            MoveKind::Catch => "catch",
            MoveKind::Corner => "corner",
            MoveKind::Lower => "lower",
            MoveKind::Leap => "leap",
            MoveKind::Wallrun => "wallrun",
            MoveKind::Reach => "reach",
        }
    }
}

/// A scripted move: its path, its time, and how it ends (on a top, past it with an exit, held, or on the wall).
#[derive(Clone, Debug)]
pub struct Move {
    pub kind: MoveKind,
    pub path: Path,
    pub dur: f64,
    pub crouch: bool,
    /// The lower's: stood as its second leg begins.
    pub stand: bool,
    /// The horizontal speed it leaves with, past a far edge.
    pub exit: Option<[f64; 2]>,
    pub exit_vy: f64,
    pub hang: Option<Hang>,
    /// A wall run with no lip: the wall's normal the hands take.
    pub wall: Option<[f64; 3]>,
    /// False for a move that is no new exertion (a corner, a reach).
    pub bill: bool,
    pub key: Option<usize>,
    pub t: f64,
    pub next: Option<Box<Move>>,
    /// The speed the body came to it at (set as it begins).
    pub speed: f64,
    /// A corner's turn of the view.
    pub turn: f64,
    /// The pose of the bucket it goes onto, when that rides one: the move rides it from there (set as it begins).
    pub carrier: Option<Pose>,
}

impl Move {
    fn plain(kind: MoveKind, path: Path, dur: f64, key: Option<usize>) -> Move {
        Move {
            kind,
            path,
            dur,
            crouch: false,
            stand: false,
            exit: None,
            exit_vy: 0.0,
            hang: None,
            wall: None,
            bill: true,
            key,
            t: 0.0,
            next: None,
            speed: 0.0,
            turn: 0.0,
            carrier: None,
        }
    }
}

// ---- the fit ----------------------------------------------------------------------------------------------------

/// A capsule at these feet, this tall, stands in the open (the resolve's push, the bands, the headroom).
pub fn capsule_fits(c: &Collider, p: [f64; 3], height: f64) -> bool {
    if !(c.penetration_at(p, height) < PARKOUR_FIT_EPS) || !bands_clear(c, p, height) {
        return false;
    }
    !ray(c, [p[0], p[1] + 0.05, p[2]], UP, height - 0.1).is_finite()
}

/// The body between the collider's spheres: spheres a little inside the body, every PARKOUR_FIT_BAND up its axis.
pub fn bands_clear(c: &Collider, p: [f64; 3], height: f64) -> bool {
    let axis = max(0.0, height - 2.0 * PARKOUR_BODY_RADIUS);
    let n = ceil(axis / PARKOUR_FIT_BAND - 1e-9);
    let mut i = 1.0;
    while i < n {
        if c.sphere_overlaps(
            [p[0], p[1] + PARKOUR_BODY_RADIUS + (axis * i) / n, p[2]],
            PARKOUR_BODY_RADIUS - PARKOUR_BAND_SLACK,
        ) {
            return false;
        }
        i += 1.0;
    }
    true
}

/// A level hit that is a wall the look meets: its distance, its level normal toward the body, its bucket.
#[derive(Clone, Copy, Debug)]
struct Face {
    dist: f64,
    normal: [f64; 3],
    key: Option<usize>,
}

fn face_hit(c: &Collider, origin: [f64; 3], dir: [f64; 3], reach: f64) -> Option<Face> {
    let hit = ray_hit(c, origin, dir, reach);
    let n = hit.normal?;
    if !hit.dist.is_finite() {
        return None;
    }
    let (nx, ny, nz) = (n[0], n[1], n[2]);
    let l = hypot2(nx, nz);
    if ny.abs() > PARKOUR_FACE_MAX_NY || l < 1e-4 {
        return None;
    }
    if -(nx * dir[0] + nz * dir[2]) / l < facing_dot() {
        return None;
    }
    Some(Face {
        dist: hit.dist,
        normal: [nx / l, 0.0, nz / l],
        key: hit.key,
    })
}

/// The wall the scans found: its first rung, and where the face is no longer there.
#[derive(Clone, Copy, Debug)]
struct Wall {
    y: f64,
    normal: [f64; 3],
    key: Option<usize>,
    open_y: Option<f64>,
    face_dist: f64,
}

fn scan_face(
    c: &Collider,
    feet: [f64; 3],
    dir: [f64; 3],
    low: f64,
    high: f64,
    reach: f64,
) -> Option<Wall> {
    let mut wall: Option<Wall> = None;
    let mut face_dist = 0.0;
    let mut i = 0.0;
    loop {
        let h = low + i * PARKOUR_SCAN_STEP;
        i += 1.0;
        if h > high + PARKOUR_SCAN_STEP + 1e-9 {
            break;
        }
        let y = feet[1] + h;
        let Some(w) = wall else {
            if h > high + 1e-9 {
                break;
            }
            if let Some(f) = face_hit(c, [feet[0], y, feet[2]], dir, reach) {
                wall = Some(Wall {
                    y,
                    normal: f.normal,
                    key: f.key,
                    open_y: None,
                    face_dist: f.dist,
                });
                face_dist = f.dist;
            }
            continue;
        };
        let d = ray(c, [feet[0], y, feet[2]], dir, face_dist + PARKOUR_FACE_LEAN);
        if !d.is_finite() {
            if !face_goes_on(c, feet[0], y, feet[2], dir, face_dist, PARKOUR_SCAN_STEP) {
                return Some(Wall {
                    open_y: Some(y),
                    face_dist,
                    ..w
                });
            }
            continue;
        }
        face_dist = d;
    }
    wall.map(|w| Wall {
        open_y: None,
        face_dist,
        ..w
    })
}

/// Is the opening a level ray at `y` passed through a crack - the face going on over it, the slot no taller than a
/// crack's?
fn face_goes_on(
    c: &Collider,
    x: f64,
    y: f64,
    z: f64,
    dir: [f64; 3],
    dist: f64,
    below: f64,
) -> bool {
    let meets = |yy: f64| {
        let d = ray(c, [x, yy, z], dir, dist + PARKOUR_FACE_LEAN);
        d.is_finite() && (d - dist).abs() <= PARKOUR_FACE_LEAN
    };
    let mut top = None;
    let mut h = PARKOUR_CRACK_STEP;
    while h <= PARKOUR_CRACK + 1e-9 && top.is_none() {
        if meets(y + h) {
            top = Some(y + h);
        }
        h += PARKOUR_CRACK_STEP;
    }
    let Some(top) = top else {
        return false;
    };
    let mut foot = y - below;
    let mut h = PARKOUR_CRACK_STEP;
    while h < below - 1e-9 {
        if meets(y - h) {
            foot = y - h;
            break;
        }
        h += PARKOUR_CRACK_STEP;
    }
    top - foot <= PARKOUR_CRACK + 2.0 * PARKOUR_CRACK_STEP
}

#[allow(clippy::too_many_arguments)]
fn scan_slab(
    c: &Collider,
    feet: [f64; 3],
    dir: [f64; 3],
    low: f64,
    high: f64,
    reach: f64,
    radius: f64,
) -> Option<Wall> {
    let y0 = feet[1] + high + 0.05;
    for d in [radius + 0.1, radius + 0.25, reach] {
        if ray(c, [feet[0], y0, feet[2]], dir, d + 0.02).is_finite() {
            continue;
        }
        let down = surface_hit(
            c,
            [feet[0] + dir[0] * d, y0, feet[2] + dir[2] * d],
            DOWN,
            high + 0.05 - low,
        );
        let Some(n) = down.normal else { continue };
        if !down.dist.is_finite() || n[1] < top_min_ny() - PARKOUR_RAY_SCATTER {
            continue;
        }
        let top_y = y0 - down.dist;
        let Some(f) = face_hit(c, [feet[0], top_y - PARKOUR_UNDER, feet[2]], dir, reach) else {
            continue;
        };
        if ray(
            c,
            [feet[0], top_y + 0.05, feet[2]],
            dir,
            f.dist + PARKOUR_FACE_LEAN,
        )
        .is_finite()
        {
            continue;
        }
        return Some(Wall {
            y: top_y - PARKOUR_UNDER,
            normal: f.normal,
            key: f.key,
            open_y: Some(top_y + 0.05),
            face_dist: f.dist,
        });
    }
    None
}

/// The top's profile walked away from the face: its depth, None for a top that runs on past the walk.
fn top_profile(c: &Collider, face: [f64; 3], into: [f64; 3], lip_y: f64) -> Option<f64> {
    let on_top = |s: f64| {
        let oy = lip_y + PARKOUR_TOP_PROBE + s;
        surface_hit(
            c,
            [face[0] + into[0] * s, oy, face[2] + into[2] * s],
            DOWN,
            PARKOUR_TOP_PROBE + s + PARKOUR_TOP_DROP,
        )
        .dist
        .is_finite()
    };
    let mut last = 0.0;
    let mut i = 0.0;
    loop {
        let s = 0.05 + i * PARKOUR_TOP_STEP;
        if s > PARKOUR_TOP_WALK + 1e-9 {
            return None;
        }
        if on_top(s) {
            last = s;
            i += 1.0;
            continue;
        }
        let mut a = if i == 0.0 { PARKOUR_EDGE_INSET } else { last };
        let mut b = s;
        for _ in 0..4 {
            let mid = (a + b) / 2.0;
            if on_top(mid) {
                a = mid;
            } else {
                b = mid;
            }
        }
        return Some((a + b) / 2.0);
    }
}

/// THE CREST over a face a level ray from `o` along `dir` meets at about `dist`: its top's height, or None.
pub fn crest_top(
    c: &Collider,
    o: [f64; 3],
    dir: [f64; 3],
    dist: f64,
    lo: f64,
    hi: f64,
) -> Option<f64> {
    let reach = dist + PARKOUR_FACE_LEAN;
    let meets = |y: f64| ray(c, [o[0], y, o[2]], dir, reach);
    if !meets(lo).is_finite() || meets(hi).is_finite() {
        return None;
    }
    let (mut a, mut b) = (lo, hi);
    for _ in 0..PARKOUR_CREST_BISECT {
        let m = (a + b) / 2.0;
        if meets(m).is_finite() {
            a = m;
        } else {
            b = m;
        }
    }
    let d = meets(a) + PARKOUR_CREST_PAST;
    let px = o[0] + dir[0] * d;
    let pz = o[2] + dir[2] * d;
    if ray(c, [px, a + 0.005, pz], UP, PARKOUR_CREST_OPEN).is_finite() {
        return None;
    }
    if surface_hit(c, [px, a + 0.005, pz], DOWN, 0.005 + PARKOUR_CREST_DROP)
        .dist
        .is_finite()
    {
        None
    } else {
        Some(a)
    }
}

/// The landing on the top at `s` past the face at (fx, fz): the feet's height there and the bucket, if it is the
/// lip's own top.
fn landing_at(
    c: &Collider,
    fx: f64,
    fz: f64,
    into: [f64; 3],
    lip_y: f64,
    s: f64,
    radius: f64,
) -> Option<(f64, Option<usize>)> {
    let px = fx + into[0] * s;
    let pz = fz + into[2] * s;
    let floor = lip_y - PARKOUR_TOP_DROP;
    let mut oy = lip_y + PARKOUR_TOP_PROBE + s;
    for _ in 0..2 {
        let h = surface_hit(c, [px, oy, pz], DOWN, oy - floor);
        let n = h.normal?;
        if !h.dist.is_finite() {
            return None;
        }
        let ny = n[1];
        let y = oy - h.dist;
        let tan = if ny > 0.0 {
            sqrt(max(0.0, 1.0 - ny * ny)) / ny
        } else {
            f64::INFINITY
        };
        if ny >= top_min_ny() - PARKOUR_RAY_SCATTER && y - lip_y <= s * tan + PARKOUR_SLOPE_SLACK {
            // the ground's own arm (restFloor) never answers: this collider has no ground
            return Some((y + radius / ny - radius, h.key));
        }
        oy = y - 0.02;
        if oy <= floor {
            return None;
        }
    }
    None
}

/// The path, proven: the body fits at every point of it at least every PARKOUR_PATH_STEP.
fn path_clear(c: &Collider, m: &Path, body: f64) -> bool {
    let len = hypot3(
        m.up[0] - m.from[0],
        m.up[1] - m.from[1],
        m.up[2] - m.from[2],
    ) + hypot3(m.to[0] - m.up[0], m.to[1] - m.up[1], m.to[2] - m.up[2])
        + 2.0 * m.arc;
    let n = max(6.0, ceil(len / PARKOUR_PATH_STEP));
    let mut i = 1.0;
    while i <= n {
        if !capsule_fits(c, move_point(m, i / n), body) {
            return false;
        }
        i += 1.0;
    }
    true
}

// ---- the ledge sensor -------------------------------------------------------------------------------------------

/// THE LEDGE SENSOR: from the feet, looking along `dir`, the lip the hands can take and where the body would go.
/// Err is the reason there is no lip in reach.
pub fn sense_ledge(
    c: &Collider,
    feet: [f64; 3],
    dir: [f64; 3],
    opts: &Opts,
) -> Result<Ledge, &'static str> {
    let (low, high, radius) = (opts.low, opts.high, opts.radius);
    let reach = radius + PARKOUR_WALL_REACH;
    let wall = scan_face(c, feet, dir, low, high, reach)
        .or_else(|| scan_slab(c, feet, dir, low, high, reach, radius))
        .ok_or("no-wall")?;
    let open_y = wall.open_y.ok_or("too-high")?;
    let wn = wall.normal;
    let into = [-wn[0], 0.0, -wn[2]];
    let ey = open_y + 0.02;
    let ex = feet[0] + dir[0] * wall.face_dist + into[0] * PARKOUR_EDGE_INSET;
    let ez = feet[2] + dir[2] * wall.face_dist + into[2] * PARKOUR_EDGE_INSET;
    let down = surface_hit(c, [ex, ey, ez], DOWN, ey - (wall.y - 0.05));
    let mut lip_y = ey - down.dist;
    let mut crest = false;
    let flat = down.dist.is_finite()
        && down
            .normal
            .is_some_and(|n| !(n[1] < top_min_ny() - PARKOUR_RAY_SCATTER));
    if !flat {
        let c0 = crest_top(
            c,
            feet,
            dir,
            wall.face_dist,
            max(wall.y, open_y - PARKOUR_SCAN_STEP),
            open_y,
        );
        let Some(y) = c0 else {
            return Err(if down.dist.is_finite() {
                "steep-top"
            } else {
                "no-top"
            });
        };
        lip_y = y;
        crest = true;
    }
    let rise = lip_y - feet[1];
    if rise > high {
        return Err("too-high");
    }
    if rise < low - 0.05 {
        return Err("too-low");
    }
    let under = ray_hit(
        c,
        [feet[0], lip_y - PARKOUR_UNDER, feet[2]],
        dir,
        wall.face_dist + 0.3,
    );
    if !under.dist.is_finite() {
        return Err("no-lip");
    }
    let face = [
        feet[0] + dir[0] * under.dist,
        lip_y,
        feet[2] + dir[2] * under.dist,
    ];
    if opts.footing {
        let f = surface_hit(
            c,
            [
                face[0] + wn[0] * 0.1,
                lip_y - PARKOUR_UNDER,
                face[2] + wn[2] * 0.1,
            ],
            DOWN,
            lip_y - feet[1] + 0.5,
        );
        if f.dist.is_finite() && lip_y - PARKOUR_UNDER - f.dist - feet[1] > PARKOUR_FOOTING {
            return Err("riser");
        }
    }
    let depth = if crest {
        Some(0.0)
    } else {
        top_profile(c, face, into, lip_y)
    };
    let mut ledge = Ledge {
        lip_y,
        rise,
        normal: wn,
        into,
        face,
        depth,
        face_key: wall.key,
        mantle: None,
        why: None,
        crest,
    };
    land_on(c, feet, &mut ledge, opts);
    Ok(ledge)
}

/// An eave's hold as a ledge, and the way onto its roof from the hang under it.
pub fn sense_eave_ledge(c: &Collider, feet: [f64; 3], grip: &Grip, opts: &Opts) -> Ledge {
    let wn = grip.normal;
    let into = [-wn[0], 0.0, -wn[2]];
    let face = [grip.face[0], grip.lip_y, grip.face[2]];
    let depth = top_profile(c, face, into, grip.lip_y);
    let mut ledge = Ledge {
        lip_y: grip.lip_y,
        rise: grip.lip_y - feet[1],
        normal: wn,
        into,
        face,
        depth,
        face_key: grip.key,
        mantle: None,
        why: None,
        crest: false,
    };
    land_on(c, feet, &mut ledge, opts);
    ledge
}

/// The ledge sensor's landing: `mantle`, or the refusal's `why`.
fn land_on(c: &Collider, feet: [f64; 3], ledge: &mut Ledge, opts: &Opts) {
    let (radius, crouch, height) = (opts.radius, opts.crouch, opts.height);
    let (lip_y, rise, wn, into, face) = (
        ledge.lip_y,
        ledge.rise,
        ledge.normal,
        ledge.into,
        ledge.face,
    );
    let full = radius + PARKOUR_TOP_INSET;
    let s = match ledge.depth {
        None => full,
        Some(d) if d >= full + 0.05 => full,
        Some(d) if d >= PARKOUR_MIN_STAND_DEPTH => d / 2.0,
        Some(_) => {
            ledge.why = Some("no-top");
            return;
        }
    };
    let tangent = [-into[2], 0.0, into[0]];
    let bodies: &[f64] = if height > crouch + 1e-6 {
        &[height, crouch]
    } else {
        &[height]
    };
    let split = split_for(rise);
    let mut stage = 0;
    for &body in bodies {
        for n in PARKOUR_NUDGE {
            let fx = face[0] + tangent[0] * n;
            let fz = face[2] + tangent[2] * n;
            let Some((land_y, land_key)) = landing_at(c, fx, fz, into, lip_y, s, radius) else {
                continue;
            };
            stage = stage.max(1);
            let top = [fx + into[0] * s, land_y + 0.02, fz + into[2] * s];
            if !capsule_fits(c, top, body) {
                continue;
            }
            stage = 2;
            let up_off = radius + PARKOUR_UP_GAP;
            let up = [
                fx + wn[0] * up_off,
                lip_y + PARKOUR_UP_GAP,
                fz + wn[2] * up_off,
            ];
            if !capsule_fits(c, up, body) {
                continue;
            }
            if !path_clear(c, &path(feet, up, top, split, PARKOUR_MANTLE_ARC), body) {
                continue;
            }
            ledge.mantle = Some(Mantle {
                up,
                top,
                crouch: body < height - 1e-6,
                split,
                arc: PARKOUR_MANTLE_ARC,
                key: land_key,
            });
            return;
        }
    }
    ledge.why = Some(["no-top", "no-room", "no-room-up"][stage]);
}

/// Over a thin top: the way up and over to past its far edge, a floor behind it within `max_drop` of the lip.
pub fn sense_over(
    c: &Collider,
    feet: [f64; 3],
    ledge: &Ledge,
    opts: &Opts,
    max_drop: f64,
) -> Option<Over> {
    let depth = ledge.depth?;
    if depth > PARKOUR_VAULT_DEPTH {
        return None;
    }
    let (radius, height) = (opts.radius, opts.height);
    let (face, into, normal, lip_y) = (ledge.face, ledge.into, ledge.normal, ledge.lip_y);
    let y = lip_y + PARKOUR_VAULT_CLEAR;
    let out = depth + radius + 0.1;
    let tangent = [-into[2], 0.0, into[0]];
    for n in PARKOUR_NUDGE {
        let fx = face[0] + tangent[0] * n;
        let fz = face[2] + tangent[2] * n;
        let up = [
            fx + normal[0] * (radius + PARKOUR_UP_GAP),
            y,
            fz + normal[2] * (radius + PARKOUR_UP_GAP),
        ];
        let over = [fx + into[0] * out, y, fz + into[2] * out];
        let below = surface_hit(
            c,
            [over[0], y + 0.05, over[2]],
            DOWN,
            max_drop + PARKOUR_VAULT_CLEAR + 0.05,
        );
        if !below.dist.is_finite() {
            continue;
        }
        if !capsule_fits(c, up, height) || !capsule_fits(c, over, height) {
            continue;
        }
        if !path_clear(c, &path(feet, up, over, 0.4, 0.1), height) {
            continue;
        }
        return Some(Over {
            up,
            over,
            depth,
            floor_y: y + 0.05 - below.dist,
            key: ledge.face_key,
        });
    }
    None
}

/// The vault's own question: a lip at the waist or under, and a fall beyond that could not hurt.
pub fn sense_vault(c: &Collider, feet: [f64; 3], ledge: &Ledge, opts: &Opts) -> Option<Over> {
    if ledge.rise > PARKOUR_VAULT_MAX {
        return None;
    }
    sense_over(c, feet, ledge, opts, PARKOUR_SAFE_DROP)
}

/// A mantle's move onto the top the sensor proved. None when the ledge has no way onto its top.
pub fn plan_mantle(feet: [f64; 3], ledge: &Ledge, skill: f64) -> Option<Move> {
    let m = ledge.mantle?;
    let mut mv = Move::plain(
        MoveKind::Mantle,
        path(feet, m.up, m.top, m.split, m.arc),
        mantle_duration(ledge.rise, skill),
        m.key,
    );
    mv.crouch = m.crouch;
    Some(mv)
}

/// A clamber's move: up the face, over the thin top and off its far side at a step's pace.
pub fn plan_clamber(feet: [f64; 3], ledge: &Ledge, over: &Over, skill: f64) -> Move {
    let mut mv = Move::plain(
        MoveKind::Mantle,
        path(feet, over.up, over.over, 0.4, 0.1),
        mantle_duration(ledge.rise, skill) * 1.15,
        over.key,
    );
    mv.exit = Some([
        ledge.into[0] * PARKOUR_OVER_EXIT,
        ledge.into[2] * PARKOUR_OVER_EXIT,
    ]);
    mv
}

/// A vault's move: over the top and out past its far edge at `exit_speed` (at least the vault's slowest).
pub fn plan_vault(
    feet: [f64; 3],
    ledge: &Ledge,
    vault: &Over,
    skill: f64,
    exit_speed: f64,
) -> Move {
    let s = max(
        PARKOUR_VAULT_EXIT_MIN,
        if exit_speed == 0.0 || exit_speed.is_nan() {
            0.0
        } else {
            exit_speed
        },
    );
    let mut mv = Move::plain(
        MoveKind::Vault,
        path(feet, vault.up, vault.over, 0.4, 0.1),
        vault_duration(ledge.rise, skill),
        vault.key,
    );
    mv.exit = Some([ledge.into[0] * s, ledge.into[2] * s]);
    mv.exit_vy = PARKOUR_VAULT_EXIT_VY;
    mv
}

/// Where a move's feet are at normalised time t.
pub fn move_point(m: &Path, t: f64) -> [f64; 3] {
    let u = clamp01(t);
    if u <= m.split {
        let k = smooth(if m.split > 0.0 { u / m.split } else { 1.0 });
        [
            lerp(m.from[0], m.up[0], k),
            lerp(m.from[1], m.up[1], k),
            lerp(m.from[2], m.up[2], k),
        ]
    } else {
        let v = (u - m.split) / (1.0 - m.split);
        let k = smooth(v);
        [
            lerp(m.up[0], m.to[0], k),
            lerp(m.up[1], m.to[1], v) + m.arc * sin(PI * v),
            lerp(m.up[2], m.to[2], k),
        ]
    }
}

/// Shift a move (and the lip of the hang it ends in, and a move chained on) with the world.
pub fn offset_move(m: &mut Move, offset: [f64; 3]) {
    for p in [&mut m.path.from, &mut m.path.up, &mut m.path.to] {
        p[0] += offset[0];
        p[1] += offset[1];
        p[2] += offset[2];
    }
    if let Some(h) = &mut m.hang {
        h.lip_y += offset[1];
    }
    if let Some(nx) = &mut m.next {
        offset_move(nx, offset);
    }
}

/// A bucket's pose: its translation and its column-major turn (None for none).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub t: [f64; 3],
    pub r: Option<[f64; 9]>,
}

/// A move onto what moves rides it: carried by the bucket's rigid motion from `was` to `now`.
pub fn carry_move(m: &mut Move, was: &Pose, now: &Pose) {
    let y0 = m.path.to[1];
    for p in [&mut m.path.from, &mut m.path.up, &mut m.path.to] {
        carry_point(p, was, now, false);
    }
    let rise = m.path.to[1] - y0;
    if let Some(h) = &mut m.hang {
        carry_lip(&mut h.normal, Some(&mut h.lip_y), rise, was, now);
    }
    if let Some(nx) = &mut m.next {
        carry_move(nx, was, now);
    }
}

/// A hold's wall turned with its bucket, its lip raised as far as the body under it.
pub fn carry_lip(
    normal: &mut [f64; 3],
    lip_y: Option<&mut f64>,
    rise: f64,
    was: &Pose,
    now: &Pose,
) {
    let mut n = [normal[0], 0.0, normal[2]];
    carry_point(&mut n, was, now, true);
    let l = or_one(hypot2(n[0], n[2]));
    *normal = [n[0] / l, 0.0, n[2] / l];
    if let Some(y) = lip_y {
        *y += rise;
    }
}

/// A point carried by a bucket's rigid motion from `was` to `now` (turned only, with `turn`: a direction).
pub fn carry_point(p: &mut [f64; 3], was: &Pose, now: &Pose, turn: bool) {
    let x = p[0] - (if turn { 0.0 } else { was.t[0] });
    let y = p[1] - (if turn { 0.0 } else { was.t[1] });
    let z = p[2] - (if turn { 0.0 } else { was.t[2] });
    let (lx, ly, lz) = match &was.r {
        Some(wr) => (
            wr[0] * x + wr[1] * y + wr[2] * z,
            wr[3] * x + wr[4] * y + wr[5] * z,
            wr[6] * x + wr[7] * y + wr[8] * z,
        ),
        None => (x, y, z),
    };
    let (ax, ay, az) = match &now.r {
        Some(nr) => (
            nr[0] * lx + nr[3] * ly + nr[6] * lz,
            nr[1] * lx + nr[4] * ly + nr[7] * lz,
            nr[2] * lx + nr[5] * ly + nr[8] * lz,
        ),
        None => (lx, ly, lz),
    };
    p[0] = ax + (if turn { 0.0 } else { now.t[0] });
    p[1] = ay + (if turn { 0.0 } else { now.t[1] });
    p[2] = az + (if turn { 0.0 } else { now.t[2] });
}

/// A hold on what moves rides it: the body carried, the wall turned, the lip risen with the body.
pub fn carry_hold(
    pos: &mut [f64; 3],
    normal: &mut [f64; 3],
    lip_y: Option<&mut f64>,
    was: &Pose,
    now: &Pose,
) {
    let y0 = pos[1];
    carry_point(pos, was, now, false);
    carry_lip(normal, lip_y, pos[1] - y0, was, now);
}

// ---- the hand-hold ----------------------------------------------------------------------------------------------

/// The rungs a hand-hold cast, in the order they were cast (the eave's question walks them so).
type Seen = Vec<(i64, f64)>;

/// THE HAND-HOLD: a lip near `lip_y` on the face through `face` (normal out of the wall): where the body hangs from
/// it, or None. No lip on the face and the face no plain wall, the eave over it (`eave` false: the face's own law).
pub fn sense_grip(
    c: &Collider,
    face: [f64; 3],
    normal: [f64; 3],
    lip_y: f64,
    opts: &Opts,
    fit: bool,
    eave: bool,
) -> Option<Grip> {
    if !lip_y.is_finite() {
        return None;
    }
    let mut seen: Seen = Vec::new();
    let g = plain_grip(c, face, normal, lip_y, opts, fit, &mut seen);
    if g.is_some() || !eave {
        return g;
    }
    let back = opts.radius + PARKOUR_HANG_GAP;
    let dir = [-normal[0], 0.0, -normal[2]];
    let ox = face[0] + normal[0] * back;
    let oz = face[2] + normal[2] * back;
    for &(i, d) in &seen {
        if (d - back).abs() <= PARKOUR_EDGE_INSET {
            continue;
        }
        if !d.is_finite()
            && face_goes_on(
                c,
                ox,
                lip_y + PARKOUR_LIP_FOLLOW - i as f64 * PARKOUR_GRIP_RUNG,
                oz,
                dir,
                back,
                PARKOUR_GRIP_RUNG,
            )
        {
            continue;
        }
        return sense_eave(c, face, normal, lip_y, opts, fit);
    }
    None
}

/// `Math.round` for the positive counts here.
fn js_round(x: f64) -> f64 {
    floor(x + 0.5)
}

/// The hand-hold's own law: the lip on the face through `face`.
fn plain_grip(
    c: &Collider,
    face: [f64; 3],
    normal: [f64; 3],
    lip_y: f64,
    opts: &Opts,
    fit: bool,
    seen: &mut Seen,
) -> Option<Grip> {
    let (radius, stand) = (opts.radius, opts.stand);
    let dir = [-normal[0], 0.0, -normal[2]];
    let back = radius + PARKOUR_HANG_GAP;
    let ox = face[0] + normal[0] * back;
    let oz = face[2] + normal[2] * back;
    let far = back + PARKOUR_LIP_FOLLOW + PARKOUR_GRIP_DEPTH + 0.05;
    let rungs = js_round((2.0 * PARKOUR_LIP_FOLLOW) / PARKOUR_GRIP_RUNG) as i64;
    let rung_y = |i: i64| lip_y + PARKOUR_LIP_FOLLOW - i as f64 * PARKOUR_GRIP_RUNG;
    let mut at = |i: i64| -> f64 {
        if let Some(&(_, d)) = seen.iter().find(|(k, _)| *k == i) {
            return d;
        }
        let d = ray(c, [ox, rung_y(i), oz], dir, far);
        let d = if d.is_finite() { d } else { f64::INFINITY };
        seen.push((i, d));
        d
    };
    let mut hi_y = None;
    let mut lo_y = 0.0;
    let mut i = 1;
    while i <= rungs && hi_y.is_none() {
        let dist = at(i);
        if (dist - back).abs() > PARKOUR_LIP_FOLLOW || at(i - 1) - dist <= PARKOUR_RAY_SCATTER {
            i += 1;
            continue;
        }
        if dist - at(i + 1) > PARKOUR_EDGE_INSET {
            i += 1;
            continue;
        }
        if !at(i - 1).is_finite()
            && face_goes_on(c, ox, rung_y(i - 1), oz, dir, dist, PARKOUR_GRIP_RUNG)
        {
            i += 1;
            continue;
        }
        let mut deep = at(i - 1);
        let mut j = i - 2;
        while j >= i - 3 && deep - dist < PARKOUR_GRIP_DEPTH {
            if at(j) - deep < PARKOUR_GRIP_RUNG * top_run() - PARKOUR_RAY_SCATTER {
                break;
            }
            deep = at(j);
            j -= 1;
        }
        if deep - dist >= PARKOUR_GRIP_DEPTH {
            hi_y = Some(rung_y(i - 1));
            lo_y = rung_y(i);
        }
        i += 1;
    }
    let hi_y = hi_y?;
    let d0 = ray(c, [ox, lo_y, oz], dir, far);
    let ex = ox + dir[0] * (d0 + PARKOUR_EDGE_INSET);
    let ez = oz + dir[2] * (d0 + PARKOUR_EDGE_INSET);
    let top = surface_hit(c, [ex, hi_y + 0.01, ez], DOWN, hi_y - lo_y + 0.06);
    let flat = top.dist.is_finite()
        && top
            .normal
            .is_some_and(|n| n[1] >= top_min_ny() - PARKOUR_RAY_SCATTER);
    let y = if flat {
        hi_y + 0.01 - top.dist
    } else {
        crest_top(c, [ox, 0.0, oz], dir, d0, lo_y, hi_y)?
    };
    if (y - lip_y).abs() > PARKOUR_LIP_FOLLOW + 0.01 {
        return None;
    }
    let under = face_hit(c, [ox, y - PARKOUR_UNDER, oz], dir, far).or_else(|| {
        face_hit(
            c,
            [ox, min(y - PARKOUR_UNDER, lo_y - PARKOUR_GRIP_RUNG), oz],
            dir,
            far,
        )
    })?;
    if under.normal[0] * normal[0] + under.normal[2] * normal[2]
        < face_follow() - PARKOUR_RAY_SCATTER
    {
        return None;
    }
    let n = under.normal;
    let fx = ox + dir[0] * under.dist;
    let fz = oz + dir[2] * under.dist;
    let feet = [fx + n[0] * back, y - PARKOUR_HANG_DROP, fz + n[2] * back];
    if fit && !capsule_fits(c, feet, stand) {
        return None;
    }
    Some(Grip {
        lip_y: y,
        normal: n,
        face: [fx, y, fz],
        feet,
        key: (if flat { top.key } else { None }).or(under.key),
        eave: false,
    })
}

/// THE EAVE over the face through `face`: a lip near `lip_y` standing out from it.
fn sense_eave(
    c: &Collider,
    face: [f64; 3],
    normal: [f64; 3],
    lip_y: f64,
    opts: &Opts,
    fit: bool,
) -> Option<Grip> {
    let (radius, stand) = (opts.radius, opts.stand);
    let n = normal;
    let back = radius + PARKOUR_HANG_GAP;
    let y0 = lip_y + PARKOUR_LIP_FOLLOW + 0.3;
    let len = 2.0 * PARKOUR_LIP_FOLLOW + 0.3;
    let down = |s: f64| -> Option<Hit> {
        let h = ray_hit(c, [face[0] + n[0] * s, y0, face[2] + n[2] * s], DOWN, len);
        (h.dist.is_finite() && h.normal.is_some()).then_some(h)
    };
    let is_top = |h: &Option<Hit>| {
        h.and_then(|h| h.normal)
            .is_some_and(|n| n[1] >= top_min_ny() - PARKOUR_RAY_SCATTER)
    };
    let mut a = PARKOUR_EAVE_OUT + PARKOUR_EAVE_STEP;
    let mut b = None;
    if down(a).is_some() {
        return None;
    }
    let mut s = PARKOUR_EAVE_OUT;
    while s >= -PARKOUR_EAVE_IN - 1e-9 {
        let h = down(s);
        if h.is_none() {
            a = s;
            s -= PARKOUR_EAVE_STEP;
            continue;
        }
        if !is_top(&h) {
            return None;
        }
        b = Some(s);
        break;
    }
    let mut b = b?;
    for _ in 0..PARKOUR_EAVE_BISECT {
        let m = (a + b) / 2.0;
        if down(m).is_some() {
            b = m;
        } else {
            a = m;
        }
    }
    let ex = face[0] + n[0] * b;
    let ez = face[2] + n[2] * b;
    let at_edge = down(b - 0.005);
    let inset = down(b - PARKOUR_EDGE_INSET);
    let deep = down(b - PARKOUR_GRIP_DEPTH);
    if !is_top(&at_edge) || !is_top(&inset) || !is_top(&deep) {
        return None;
    }
    let (at_edge, inset, deep) = (at_edge?, inset?, deep?);
    let edge_y = y0 - at_edge.dist;
    let y = y0 - inset.dist;
    if (y - lip_y).abs() > PARKOUR_LIP_FOLLOW + 0.01 || y0 - deep.dist < y - PARKOUR_TOP_DROP {
        return None;
    }
    let q = [
        ex + n[0] * back,
        min(edge_y, y) - PARKOUR_UNDER,
        ez + n[2] * back,
    ];
    let under = ray_hit(c, q, [-n[0], 0.0, -n[2]], back + PARKOUR_GRIP_DEPTH);
    if under.dist.is_finite() {
        let mut fresh: Seen = Vec::new();
        return plain_grip(
            c,
            [q[0] - n[0] * under.dist, 0.0, q[2] - n[2] * under.dist],
            n,
            lip_y,
            opts,
            fit,
            &mut fresh,
        );
    }
    let tn = inset.normal?;
    let tl = hypot2(tn[0], tn[2]);
    let mut nn = n;
    if tl > 0.1 && (tn[0] * n[0] + tn[2] * n[2]) / tl >= face_follow() {
        nn = [tn[0] / tl, 0.0, tn[2] / tl];
    }
    let feet = [ex + nn[0] * back, y - PARKOUR_HANG_DROP, ez + nn[2] * back];
    let hangs = !fit || capsule_fits(c, feet, stand);
    hangs.then_some(Grip {
        lip_y: y,
        normal: nn,
        face: [ex, y, ez],
        feet,
        key: inset.key,
        eave: true,
    })
}

/// THE EAVE AHEAD: a roof met by down rays ahead, its edge toward the body the hold (an overhang's only).
pub fn sense_eave_ahead(c: &Collider, feet: [f64; 3], dir: [f64; 3], opts: &Opts) -> Option<Grip> {
    let (low, high, radius) = (opts.low, opts.high, opts.radius);
    let n = [-dir[0], 0.0, -dir[2]];
    let y0 = feet[1] + high + 0.05;
    for d in [radius + 0.1, radius + 0.25, radius + PARKOUR_WALL_REACH] {
        if ray(c, [feet[0], y0, feet[2]], dir, d + 0.02).is_finite() {
            return None;
        }
        let px = feet[0] + dir[0] * d;
        let pz = feet[2] + dir[2] * d;
        let h = ray_hit(c, [px, y0, pz], DOWN, high + 0.05 - low);
        let Some(hn) = h.normal else { continue };
        if !h.dist.is_finite() || hn[1] < top_min_ny() - PARKOUR_RAY_SCATTER {
            continue;
        }
        for k in 0..4 {
            let g = sense_grip(
                c,
                [px, 0.0, pz],
                n,
                y0 - h.dist - k as f64 * 2.0 * PARKOUR_LIP_FOLLOW,
                opts,
                true,
                true,
            );
            if let Some(g) = g {
                return (g.eave && g.lip_y - feet[1] >= low - 0.05).then_some(g);
            }
        }
    }
    None
}

/// Is the way from `feet` into the hang the grip found clear the whole way?
pub fn catch_clear(c: &Collider, feet: [f64; 3], grip: &Grip, height: f64) -> bool {
    path_clear(c, &path(feet, grip.feet, grip.feet, 1.0, 0.0), height)
}

fn hang_of(g: &Grip) -> Option<Hang> {
    Some(Hang {
        normal: g.normal,
        lip_y: g.lip_y,
    })
}

/// A catch's move into the hang under the lip.
pub fn plan_catch(feet: [f64; 3], grip: &Grip) -> Move {
    let mut mv = Move::plain(
        MoveKind::Catch,
        path(feet, grip.feet, grip.feet, 1.0, 0.0),
        PARKOUR_CATCH_S,
        grip.key,
    );
    mv.hang = hang_of(grip);
    mv
}

/// Is the whole of a move's path clear for a body this tall?
pub fn move_clear(c: &Collider, m: &Move, height: f64) -> bool {
    path_clear(c, &m.path, height)
}

/// A corner's move: the hang carried round by `mid` into the hang on the other face.
pub fn plan_corner(from: [f64; 3], mid: [f64; 3], grip: &Grip, skill: f64, live: f64) -> Move {
    let len = hypot3(mid[0] - from[0], mid[1] - from[1], mid[2] - from[2])
        + hypot3(
            grip.feet[0] - mid[0],
            grip.feet[1] - mid[1],
            grip.feet[2] - mid[2],
        );
    let mut mv = Move::plain(
        MoveKind::Corner,
        path(from, mid, grip.feet, 0.5, 0.0),
        max(0.2, len / shimmy_speed(skill, live)),
        grip.key,
    );
    mv.hang = hang_of(grip);
    mv.bill = false;
    mv
}

/// What the free climber's wall contact answers.
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub dist: f64,
    pub normal: [f64; 3],
    pub key: Option<usize>,
}

/// The free climber's wall: the nearest level ray at the contact heights to meet a wall within radius + reach.
pub fn wall_contact(
    c: &Collider,
    feet: [f64; 3],
    dir: [f64; 3],
    height: f64,
    radius: f64,
    reach: f64,
) -> Option<Contact> {
    let mut best: Option<Contact> = None;
    for k in PARKOUR_CONTACT_AT {
        let h = ray_hit(
            c,
            [feet[0], feet[1] + height * k, feet[2]],
            dir,
            radius + reach,
        );
        let Some(n) = h.normal else { continue };
        if !h.dist.is_finite() || n[1].abs() > wall_max_ny() {
            continue;
        }
        let l = hypot2(n[0], n[2]);
        if best.is_none_or(|b| h.dist < b.dist) {
            best = Some(Contact {
                dist: h.dist,
                normal: [n[0] / l, 0.0, n[2] / l],
                key: h.key,
            });
        }
    }
    best
}

// ---- the way down -----------------------------------------------------------------------------------------------

fn floor_at(c: &Collider, x: f64, top: f64, z: f64, reach: f64) -> Option<f64> {
    let h = surface_hit(c, [x, top, z], DOWN, reach);
    (h.dist.is_finite() && h.normal.is_some_and(|n| n[1] >= edge_floor_ny()))
        .then_some(top - h.dist)
}

/// The face under a lip, out from `edge` along `out`: (point, normal), or None.
fn face_under(
    c: &Collider,
    edge: [f64; 3],
    out: [f64; 3],
    lip_y: f64,
) -> Option<([f64; 3], [f64; 3])> {
    let o = [
        edge[0] + out[0] * PARKOUR_EDGE_FACE_OUT,
        lip_y - PARKOUR_EDGE_FACE_DROP,
        edge[2] + out[2] * PARKOUR_EDGE_FACE_OUT,
    ];
    let h = face_hit(
        c,
        o,
        [-out[0], 0.0, -out[2]],
        PARKOUR_EDGE_FACE_OUT + PARKOUR_WALL_REACH,
    )?;
    if h.normal[0] * out[0] + h.normal[2] * out[2] < facing_dot() {
        return None;
    }
    Some((
        [o[0] - out[0] * h.dist, lip_y, o[2] - out[2] * h.dist],
        h.normal,
    ))
}

/// THE EDGE: the floor ending at the body's front over a drop, with a lip there the hands can hang from.
pub fn sense_edge(c: &Collider, feet: [f64; 3], dir: [f64; 3], opts: &Opts) -> Option<Grip> {
    let top = feet[1] + PARKOUR_TOP_PROBE;
    let reach = PARKOUR_TOP_PROBE + PARKOUR_EDGE_DROP;
    let ahead = opts.radius + PARKOUR_EDGE_AHEAD;
    if floor_at(
        c,
        feet[0] + dir[0] * ahead,
        top,
        feet[2] + dir[2] * ahead,
        reach,
    )
    .is_some()
    {
        return None;
    }
    let mut lo = 0.0;
    let mut hi = ahead;
    let mut lip_y = floor_at(c, feet[0], top, feet[2], reach)?;
    for _ in 0..PARKOUR_EDGE_BISECT {
        let mid = (lo + hi) / 2.0;
        match floor_at(
            c,
            feet[0] + dir[0] * mid,
            top,
            feet[2] + dir[2] * mid,
            reach,
        ) {
            None => hi = mid,
            Some(y) => {
                lo = mid;
                lip_y = y;
            }
        }
    }
    let edge = [feet[0] + dir[0] * lo, lip_y, feet[2] + dir[2] * lo];
    let face = face_under(c, edge, dir, lip_y);
    let grip = match face {
        Some((point, normal)) => sense_grip(c, point, normal, lip_y, opts, true, true),
        None => sense_grip(c, edge, dir, lip_y, opts, true, true),
    };
    if face.is_none() && !grip.is_some_and(|g| g.eave) {
        return None;
    }
    let grip = grip?;
    let m = plan_lower(feet, &grip, 0.0);
    path_clear(c, &m.path, opts.stand).then_some(grip)
}

/// The lower's move: out over the edge at the lip's height, then down the face into the hang.
pub fn plan_lower(feet: [f64; 3], grip: &Grip, skill: f64) -> Move {
    let n = grip.normal;
    let off = PARKOUR_BODY_RADIUS + PARKOUR_UP_GAP;
    let up = [
        grip.face[0] + n[0] * off,
        max(feet[1], grip.lip_y) + PARKOUR_UP_GAP,
        grip.face[2] + n[2] * off,
    ];
    let mut mv = Move::plain(
        MoveKind::Lower,
        path(feet, up, grip.feet, PARKOUR_LOWER_SPLIT, 0.0),
        lower_duration(skill),
        grip.key,
    );
    mv.stand = true;
    mv.hang = hang_of(grip);
    mv
}

/// Over a thin top and into a hang on its far side.
#[derive(Clone, Copy, Debug)]
pub struct OverHang {
    pub up: [f64; 3],
    pub over: [f64; 3],
    pub grip: Grip,
}

/// OVER A THIN TOP, INTO A HANG: the near face's way up and over, and the far face's hold.
pub fn sense_over_hang(
    c: &Collider,
    feet: [f64; 3],
    ledge: &Ledge,
    opts: &Opts,
) -> Option<OverHang> {
    let depth = ledge.depth?;
    if depth > PARKOUR_VAULT_DEPTH {
        return None;
    }
    let (radius, stand) = (opts.radius, opts.stand);
    let (face, into, normal, lip_y) = (ledge.face, ledge.into, ledge.normal, ledge.lip_y);
    let y = lip_y + PARKOUR_VAULT_CLEAR;
    let tangent = [-into[2], 0.0, into[0]];
    for n in PARKOUR_NUDGE {
        let fx = face[0] + tangent[0] * n;
        let fz = face[2] + tangent[2] * n;
        let Some((point, fnorm)) = face_under(
            c,
            [fx + into[0] * depth, lip_y, fz + into[2] * depth],
            into,
            lip_y,
        ) else {
            continue;
        };
        let Some(grip) = sense_grip(c, point, fnorm, lip_y, opts, true, true) else {
            continue;
        };
        let off = radius + PARKOUR_UP_GAP;
        let up = [fx + normal[0] * off, y, fz + normal[2] * off];
        let over = [
            grip.face[0] + grip.normal[0] * off,
            y,
            grip.face[2] + grip.normal[2] * off,
        ];
        if !capsule_fits(c, up, stand) || !capsule_fits(c, over, stand) {
            continue;
        }
        if !path_clear(c, &path(feet, up, over, 0.4, 0.1), stand) {
            continue;
        }
        if !path_clear(c, &path(over, over, grip.feet, 0.0, 0.0), stand) {
            continue;
        }
        return Some(OverHang { up, over, grip });
    }
    None
}

/// Over a thin top (a clamber's move) and, chained on it, the drop into the hang on its far side.
pub fn plan_over_hang(feet: [f64; 3], ledge: &Ledge, oh: &OverHang, skill: f64) -> Move {
    let mut down = Move::plain(
        MoveKind::Lower,
        path(oh.over, oh.over, oh.grip.feet, 0.0, 0.0),
        lower_duration(skill) * (1.0 - PARKOUR_LOWER_SPLIT),
        oh.grip.key,
    );
    down.stand = true;
    down.hang = hang_of(&oh.grip);
    let mut mv = Move::plain(
        MoveKind::Mantle,
        path(feet, oh.up, oh.over, 0.4, 0.1),
        mantle_duration(ledge.rise, skill) * 1.15,
        ledge.face_key,
    );
    mv.next = Some(Box::new(down));
    mv
}

// ---- the leaps --------------------------------------------------------------------------------------------------

/// The hold a leap starts from: the face under the hands, its normal, the lip, the feet.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub face: [f64; 3],
    pub normal: [f64; 3],
    pub lip_y: f64,
    pub feet: [f64; 3],
}

/// The way a leap from a hold goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeapWay {
    Up,
    Side,
}

/// A hold a leap reaches: the grip, and its path's own `up` and split.
#[derive(Clone, Copy, Debug)]
pub struct LeapHold {
    pub grip: Grip,
    pub up: [f64; 3],
    pub split: f64,
}

/// THE LEAP'S HOLD: from the hang under `held`, a hand-hold the leap reaches up or along the wall (`side` +1/-1).
#[allow(clippy::too_many_arguments)]
pub fn sense_leap_hold(
    c: &Collider,
    feet: [f64; 3],
    held: &Held,
    way: LeapWay,
    reach: f64,
    opts: &Opts,
    side: f64,
) -> Option<LeapHold> {
    let stand = opts.stand;
    let n = held.normal;
    let t = [-n[2] * side, 0.0, n[0] * side];
    let back = opts.radius + PARKOUR_HANG_GAP;
    let up_way = way == LeapWay::Up;
    let face_near = |face: [f64; 3], lip_y: f64| -> [f64; 3] {
        let ox = face[0] + n[0] * back;
        let oz = face[2] + n[2] * back;
        let mut best: Option<f64> = None;
        let mut y = lip_y - PARKOUR_LIP_FOLLOW - PARKOUR_GRIP_RUNG;
        while y <= lip_y + PARKOUR_LIP_FOLLOW + 1e-9 {
            let h = face_hit(
                c,
                [ox, y, oz],
                [-n[0], 0.0, -n[2]],
                back + PARKOUR_WALL_REACH,
            );
            if let Some(h) = h {
                if best.is_none_or(|b| h.dist < b) {
                    best = Some(h.dist);
                }
            }
            y += PARKOUR_GRIP_RUNG;
        }
        match best {
            None => face,
            Some(b) => [ox - n[0] * b, lip_y, oz - n[2] * b],
        }
    };
    let try_grip = |face: [f64; 3], lip_y: f64, arc: f64| -> Option<LeapHold> {
        let g = sense_grip(c, face_near(face, lip_y), n, lip_y, opts, true, true)?;
        if (g.lip_y - held.lip_y).abs() < 1e-3
            && hypot2(g.feet[0] - feet[0], g.feet[2] - feet[2]) < 0.05
        {
            return None;
        }
        let out = max(
            feet[0] * n[0] + feet[2] * n[2],
            g.feet[0] * n[0] + g.feet[2] * n[2],
        );
        let mut mid = if up_way {
            [g.feet[0], feet[1] + 0.25 * (g.feet[1] - feet[1]), g.feet[2]]
        } else {
            [
                (feet[0] + g.feet[0]) / 2.0,
                max(feet[1], g.feet[1]) + arc,
                (feet[2] + g.feet[2]) / 2.0,
            ]
        };
        let shift = out - (mid[0] * n[0] + mid[2] * n[2]);
        mid[0] += n[0] * shift;
        mid[2] += n[2] * shift;
        let split = if up_way { 0.3 } else { 0.5 };
        path_clear(c, &path(feet, mid, g.feet, split, 0.0), stand).then_some(LeapHold {
            grip: g,
            up: mid,
            split,
        })
    };
    if up_way {
        let mut d = 2.0 * PARKOUR_LIP_FOLLOW;
        while d - PARKOUR_LIP_FOLLOW <= reach + 1e-9 {
            if let Some(g) = try_grip(held.face, held.lip_y + d, 0.0) {
                if g.grip.lip_y > held.lip_y + PARKOUR_LIP_FOLLOW
                    && g.grip.lip_y - held.lip_y <= reach + 1e-9
                {
                    return Some(g);
                }
            }
            d += 2.0 * PARKOUR_LIP_FOLLOW;
        }
        return None;
    }
    let mut runs = 0.0;
    let mut run: Vec<Grip> = Vec::new();
    let (mut at_face, mut at_normal, mut at_lip) = (held.face, n, held.lip_y);
    while runs + PARKOUR_HAND_SPAN <= reach {
        let tt = [-at_normal[2] * side, 0.0, at_normal[0] * side];
        let g = sense_grip(
            c,
            [
                at_face[0] + tt[0] * PARKOUR_HAND_SPAN,
                at_lip,
                at_face[2] + tt[2] * PARKOUR_HAND_SPAN,
            ],
            at_normal,
            at_lip,
            opts,
            false,
            true,
        );
        let Some(g) = g else { break };
        if g.normal[0] * at_normal[0] + g.normal[2] * at_normal[2]
            < face_follow() - PARKOUR_RAY_SCATTER
        {
            break;
        }
        run.push(g);
        at_face = g.face;
        at_normal = g.normal;
        at_lip = g.lip_y;
        runs += PARKOUR_HAND_SPAN;
    }
    let on_run = |g: &Grip| {
        run.iter().any(|r| {
            hypot2(r.face[0] - g.face[0], r.face[2] - g.face[2]) < PARKOUR_HAND_SPAN
                && (r.lip_y - g.lip_y).abs() < PARKOUR_LIP_FOLLOW
        })
    };
    let mut s = 2.0 * PARKOUR_HAND_SPAN;
    while s <= reach + 1e-9 {
        let face = [held.face[0] + t[0] * s, held.lip_y, held.face[2] + t[2] * s];
        for dy in PARKOUR_LEAP_HEIGHTS {
            if dy.abs() > reach - s + 0.3 {
                continue;
            }
            if dy.abs() < PARKOUR_LIP_FOLLOW && s <= runs + PARKOUR_HAND_SPAN {
                continue;
            }
            if let Some(g) = try_grip(face, held.lip_y + dy, PARKOUR_LEAP_ARC) {
                if !((g.grip.lip_y - held.lip_y).abs() < PARKOUR_LIP_FOLLOW
                    && s <= runs + PARKOUR_HAND_SPAN)
                    && !on_run(&g.grip)
                {
                    return Some(g);
                }
            }
        }
        s += PARKOUR_LEAP_SCAN;
    }
    None
}

/// A leap's move into the hold found, at the leap's pace.
pub fn plan_leap(feet: [f64; 3], g: &LeapHold, jumping: f64) -> Move {
    let len = hypot3(g.up[0] - feet[0], g.up[1] - feet[1], g.up[2] - feet[2])
        + hypot3(
            g.grip.feet[0] - g.up[0],
            g.grip.feet[1] - g.up[1],
            g.grip.feet[2] - g.up[2],
        );
    let mut mv = Move::plain(
        MoveKind::Leap,
        path(feet, g.up, g.grip.feet, g.split, 0.0),
        0.15 + len / leap_speed(jumping),
        g.grip.key,
    );
    mv.hang = hang_of(&g.grip);
    mv
}

/// A wall run: in to the wall and up it, to the hang at the lip it comes to (`grip`) or on the wall.
#[derive(Clone, Copy, Debug)]
pub struct WallRun {
    pub up: [f64; 3],
    pub to: [f64; 3],
    pub grip: Option<Grip>,
    pub normal: [f64; 3],
    pub key: Option<usize>,
}

/// THE WALL RUN: running at a wall along `dir`, up it `height`, and a lip the hands reach caught.
pub fn sense_wall_run(
    c: &Collider,
    feet: [f64; 3],
    dir: [f64; 3],
    height: f64,
    reach: f64,
    opts: &Opts,
) -> Option<WallRun> {
    let (radius, stand) = (opts.radius, opts.stand);
    let hit = face_hit(
        c,
        [feet[0], feet[1] + stand * 0.5, feet[2]],
        dir,
        radius + PARKOUR_WALLRUN_REACH,
    )?;
    let n = hit.normal;
    let back = radius + PARKOUR_HANG_GAP;
    let fx = feet[0] + dir[0] * hit.dist;
    let fz = feet[2] + dir[2] * hit.dist;
    let up = [fx + n[0] * back, feet[1] + 0.1, fz + n[2] * back];
    let mut lip_top = None;
    let mut y = feet[1] + stand * 0.5;
    while y <= feet[1] + height + reach + 1e-9 {
        if !ray(
            c,
            [up[0], y, up[2]],
            [-n[0], 0.0, -n[2]],
            back + PARKOUR_FACE_LEAN + 0.05,
        )
        .is_finite()
        {
            lip_top = Some(y);
            break;
        }
        y += PARKOUR_SCAN_STEP;
    }
    let mut grip = None;
    let mut top = feet[1] + height;
    if let Some(lt) = lip_top {
        let g = sense_grip(
            c,
            [fx, lt, fz],
            n,
            lt - PARKOUR_SCAN_STEP / 2.0,
            opts,
            true,
            true,
        )?;
        top = g.feet[1];
        grip = Some(g);
    }
    let to = match &grip {
        Some(g) => g.feet,
        None => [up[0], top, up[2]],
    };
    if to[1] <= feet[1] + 0.2 {
        return None;
    }
    path_clear(c, &path(feet, up, to, 0.25, 0.0), stand).then_some(WallRun {
        up,
        to,
        grip,
        normal: n,
        key: hit.key,
    })
}

/// The wall run's move.
pub fn plan_wall_run(feet: [f64; 3], run: &WallRun) -> Move {
    let len = hypot2(run.up[0] - feet[0], run.up[2] - feet[2]) + (run.to[1] - run.up[1]);
    let mut mv = Move::plain(
        MoveKind::Wallrun,
        path(feet, run.up, run.to, 0.25, 0.0),
        0.1 + len / PARKOUR_WALLRUN_SPEED,
        run.grip.and_then(|g| g.key).or(run.key),
    );
    match &run.grip {
        Some(g) => mv.hang = hang_of(g),
        None => mv.wall = Some(run.normal),
    }
    mv
}

/// Does the floor end within `ahead` of the body's front along `dir`, over a drop the walk would fall?
pub fn sense_drop(c: &Collider, feet: [f64; 3], dir: [f64; 3], radius: f64, ahead: f64) -> bool {
    let reach = PARKOUR_TOP_PROBE + PARKOUR_EDGE_DROP;
    let mut prev = feet[1];
    let mut s = radius;
    while s <= radius + ahead + 1e-9 {
        match floor_at(
            c,
            feet[0] + dir[0] * s,
            prev + PARKOUR_TOP_PROBE,
            feet[2] + dir[2] * s,
            reach,
        ) {
            None => return true,
            Some(y) => prev = y,
        }
        s += PARKOUR_LEAP_SCAN;
    }
    false
}
